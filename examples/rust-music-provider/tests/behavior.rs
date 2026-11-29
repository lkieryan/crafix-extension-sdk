use example_rust_music_provider::FixtureProvider;
use extension_sdk::music_provider::*;

fn context() -> RequestContext {
    RequestContext {
        request_id: "request-1".into(),
        deadline_ms: None,
        locale: Some("zh-CN".into()),
        actor_user_id: None,
        external_base_url: None,
    }
}
#[test]
fn credential_operations_receive_and_validate_instance_configuration() {
    let mut provider = FixtureProvider::new();
    let config = InstanceConfig {
        instance_id: "credential-instance".into(), contribution_id: "fixture".into(),
        public_config: r#"{"label":"credential-label"}"#.into(), account: None,
    };
    let validated = provider.validate_credential(&context(), config.clone(), AuthArtifact {
        scheme: AuthScheme::ProviderOpaque, secret: vec![1, 2, 3],
    }, 1).unwrap();
    provider.validate_current_credential(&context(), config.clone(), validated.credential.clone()).unwrap();
    let refreshed = provider.refresh_credential(&context(), config.clone(), validated.credential.clone(), 2).unwrap();
    assert_eq!(refreshed.credential.generation, 2);
    let invalid = InstanceConfig { public_config: "{}".into(), ..config };
    assert_eq!(provider.validate_current_credential(&context(), invalid, validated.credential).unwrap_err().code, ErrorCode::InvalidData);
}
fn runtime(id: &str, generation: u64) -> Box<dyn Runtime> {
    let snapshot = InstanceSnapshot {
        config: InstanceConfig {
            instance_id: id.into(),
            contribution_id: "fixture".into(),
            public_config: serde_json::json!({"label": format!("label-{id}")}).to_string(),
            account: Some(AccountSummary {
                account_subject: Some(format!("subject-{id}")),
                ..AccountSummary::default()
            }),
        },
        configuration_revision: format!("revision-{id}"),
        credential: Some(CredentialEnvelope {
            generation,
            scheme: AuthScheme::ProviderOpaque,
            secret: vec![generation as u8],
        }),
    };
    let mut runtime = FixtureProvider::new()
        .create_runtime(&context(), snapshot)
        .unwrap();
    runtime.load(&context()).unwrap();
    runtime
}
#[test]
fn runtimes_keep_account_configuration_and_credential_generation_isolated() {
    let mut a = runtime("a", 1);
    let mut b = runtime("b", 7);
    let search = || SearchRequest {
        query: "hello".into(),
        targets: vec![ContentTarget::Track],
        page: PageRequest {
            limit: 20,
            cursor: None,
        },
    };
    assert_eq!(
        a.search(&context(), search()).unwrap().tracks[0].name,
        "label-a|a|subject-a|1|revision-a|request-1|hello"
    );
    assert_eq!(
        b.search(&context(), search()).unwrap().tracks[0].name,
        "label-b|b|subject-b|7|revision-b|request-1|hello"
    );
    a.unload(&context()).unwrap();
    assert_eq!(
        a.search(&context(), search()).unwrap_err().code,
        ErrorCode::Unavailable
    );
    assert_eq!(b.search(&context(), search()).unwrap().tracks.len(), 1);
}
#[test]
fn setup_rejects_stale_revision_and_commits_only_after_external_completion() {
    let mut session = FixtureProvider::new()
        .begin_setup(
            &context(),
            SetupBeginRequest {
                session_id: "session-a".into(),
                draft: ConfigurationDraft { display_name: "Source".into(), enabled: true, public_config: r#"{"label":"session-a"}"#.into() },
                contribution_id: "fixture".into(),
                existing_instance: None,
            },
        )
        .unwrap();
    let Err(error) = session.submit(
        &context(),
        SetupSubmission {
            expected_revision: 0,
            secret_payload: b"external".to_vec(),
        },
    ) else {
        panic!("stale revision accepted")
    };
    assert_eq!(error.code, ErrorCode::Conflict);
    let outcome = session
        .submit(
            &context(),
            SetupSubmission {
                expected_revision: 1,
                secret_payload: b"external".to_vec(),
            },
        )
        .unwrap();
    let SetupOutcome::Continue(view) = outcome else {
        panic!("expected external continuation")
    };
    assert!(matches!(
        view.step,
        SetupStep::External(SetupExternal {
            poll_after_ms: Some(20),
            ..
        })
    ));
    assert!(session.poll(&context()).unwrap().is_none());
    assert!(session.committed(&context()).is_err());
    session
        .external(
            &context(),
            SetupExternalRequest {
                method: "POST".into(),
                path: "/complete".into(),
                content_type: None,
                body: vec![0, 255, 128],
            },
        )
        .unwrap();
    let Some(SetupOutcome::Complete(complete)) = session.poll(&context()).unwrap() else {
        panic!("setup did not complete")
    };
    assert_eq!(complete.artifact.unwrap().secret, [0, 255, 128]);
    session.committed(&context()).unwrap();
    session.committed(&context()).unwrap();
    assert!(session.cancel(&context()).is_err());
    assert!(matches!(
        session.view().unwrap().step,
        SetupStep::Finish(None)
    ));
}
#[test]
fn partial_playlist_failure_preserves_applied_occurrences_and_membership_indexes() {
    let mut runtime = runtime("a", 1);
    let failure = runtime
        .mutate_playlist(
            &context(),
            PlaylistMutation::AddItems(PlaylistAddItems {
                playlist_id: "p".into(),
                items: vec!["same".into(), "same".into(), "fail".into()],
                position: None,
                expected_revision: Some("1".into()),
            }),
        )
        .unwrap_err();
    assert_eq!(failure.state, CommitState::PartiallyApplied);
    assert_eq!(failure.applied_item_ids, ["p:0:same", "p:1:same"]);
    let mutation = MembershipMutation {
        changes: ["same", "fail", "same", "top-failure"]
            .into_iter()
            .map(|id| MembershipChange {
                item: ItemRef {
                    target: ContentTarget::Track,
                    item_id: id.into(),
                },
                membership: MembershipKind::Favorite,
                enabled: true,
            })
            .collect(),
    };
    let failure = runtime.mutate_membership(&context(), mutation).unwrap_err();
    assert_eq!(failure.state, CommitState::PartiallyApplied);
    assert_eq!(
        failure
            .results
            .iter()
            .map(|r| r.change_index)
            .collect::<Vec<_>>(),
        [0, 1, 2]
    );
    assert!(matches!(
        failure.results[1].outcome,
        MembershipOutcome::Failed(_)
    ));
    assert!(matches!(
        failure.results[2].outcome,
        MembershipOutcome::Applied
    ));
}
#[test]
fn guest_reader_retains_its_instance_and_encoded_stream_has_eof_and_close() {
    let mut runtime = runtime("a", 1);
    let request = |id: &str| ResolveRequest {
        item: ItemRef {
            target: ContentTarget::Track,
            item_id: id.into(),
        },
        seek_position_ms: None,
        quality: None,
        bypass_cache: false,
    };
    let resolved = runtime
        .resolve_stream(&context(), request("reader"))
        .unwrap();
    let PlaybackSource::Single(MediaSource::RandomAccess(mut source)) = resolved.source else {
        panic!("expected reader")
    };
    runtime.unload(&context()).unwrap();
    assert_eq!(source.reader.read_at(8, 7).unwrap(), b"a|fixtu");
    assert_eq!(source.reader.content_length().unwrap(), 23);
    source.reader.close().unwrap();
    assert!(source.reader.read_at(0, 1).is_err());
    runtime.load(&context()).unwrap();
    let resolved = runtime
        .resolve_stream(&context(), request("encoded"))
        .unwrap();
    let PlaybackSource::Single(MediaSource::EncodedStream(mut stream)) = resolved.source else {
        panic!("expected stream")
    };
    assert_eq!(
        stream.read(100).unwrap().unwrap(),
        b"label-a|a|fixture-media"
    );
    assert!(stream.read(100).unwrap().is_none());
    stream.close().unwrap();
    assert!(stream.read(1).is_err());
}
