use extension_sdk::music_provider::{self as api, __bindings::crafix::music_provider as wire};

fn failure() -> api::MutationError {
    api::MutationError {
        error: api::ProviderError {
            code: api::ErrorCode::RateLimited,
            message: "retry mutation".into(),
            retryable: true,
            retry_after_ms: Some(250),
        },
        state: api::CommitState::PartiallyApplied,
        applied_item_ids: vec!["occurrence-2".into()],
        revision: Some("revision-5".into()),
    }
}
#[test]
fn playlist_occurrence_selection_and_partial_failure_survive_the_sdk_boundary() {
    let mutation = api::PlaylistMutation::RemoveItems(api::PlaylistRemoveItems {
        playlist_id: "playlist".into(),
        selection: api::PlaylistRemoval::Items(vec!["occurrence-2".into()]),
        expected_revision: Some("revision-4".into()),
    });
    let encoded: wire::mutations::PlaylistMutation = mutation.clone().into();
    let wire::mutations::PlaylistMutation::RemoveItems(request) = &encoded else {
        panic!("wrong mutation variant")
    };
    assert!(
        matches!(&request.selection, wire::mutations::PlaylistRemoval::Items(ids) if ids == &["occurrence-2"])
    );
    assert_eq!(request.expected_revision.as_deref(), Some("revision-4"));
    assert_eq!(api::PlaylistMutation::from(encoded), mutation);
    let encoded: wire::mutations::MutationError = failure().into();
    assert_eq!(encoded.applied_item_ids, ["occurrence-2"]);
    assert_eq!(encoded.error.retry_after_ms, Some(250));
    assert_eq!(api::MutationError::from(encoded), failure());
}
#[test]
fn membership_failure_preserves_duplicate_input_indexes_and_completed_results() {
    let item = api::ItemRef {
        target: api::ContentTarget::Track,
        item_id: "same-track".into(),
    };
    let failure = api::MembershipFailure {
        error: failure().error,
        state: api::CommitState::PartiallyApplied,
        results: vec![
            api::MembershipResult {
                change_index: 0,
                item: item.clone(),
                outcome: api::MembershipOutcome::Applied,
            },
            api::MembershipResult {
                change_index: 2,
                item,
                outcome: api::MembershipOutcome::Failed(failure()),
            },
        ],
    };
    let encoded: wire::mutations::MembershipFailure = failure.clone().into();
    assert_eq!(
        encoded
            .results
            .iter()
            .map(|result| result.change_index)
            .collect::<Vec<_>>(),
        [0, 2]
    );
    assert!(matches!(
        encoded.results[0].outcome,
        wire::mutations::MembershipOutcome::Applied
    ));
    assert!(matches!(
        encoded.results[1].outcome,
        wire::mutations::MembershipOutcome::Failed(_)
    ));
    assert_eq!(api::MembershipFailure::from(encoded), failure);
}
#[test]
fn podcast_details_keep_ordering_chapters_and_unknown_states() {
    let episode = api::PodcastEpisode {
        item_id: "episode".into(),
        podcast_id: "podcast".into(),
        podcast_name: "节目".into(),
        name: "第一集".into(),
        sort_name: Some("001".into()),
        description: Some("description".into()),
        published_at_ms: Some(-1),
        duration_ms: Some(u64::MAX),
        season_number: Some(2),
        episode_number: Some(3),
        episode_type: api::PodcastEpisodeType::Bonus,
        explicit: api::PodcastExplicitness::Unknown,
        chapters: vec![api::Chapter {
            position: 7,
            name: "chapter".into(),
            start_ms: 123,
            end_ms: 456,
        }],
        artwork: Some(api::ArtworkRef {
            url: "https://fixture.invalid/art".into(),
            resolver_token: Some("opaque-artwork-token".into()),
            width: Some(1200),
            height: Some(800),
        }),
        audio: Some(api::AudioHints {
            content_type: Some("audio/flac".into()),
            codec: Some("flac".into()),
            bitrate: Some(1000),
            sample_rate: Some(96_000),
            bit_depth: Some(24),
            channels: Some(2),
            lossless: true,
        }),
        external_ids: vec![api::ExternalId {
            kind: "guid".into(),
            value: "id-123".into(),
        }],
        availability: api::Availability::SubscriptionRequired,
    };
    let encoded: wire::spoken::PodcastEpisode = episode.clone().into();
    assert_eq!(encoded.sort_name.as_deref(), Some("001"));
    assert_eq!(encoded.chapters[0].position, 7);
    assert_eq!(encoded.duration_ms, Some(u64::MAX));
    assert_eq!(api::PodcastEpisode::from(encoded), episode);
}
#[test]
fn setup_poll_interval_and_credentials_roundtrip_without_json_coercion() {
    let step = api::SetupStep::External(api::SetupExternal {
        title: "Device login".into(),
        url: None,
        device_code: Some("ABCD".into()),
        qr_payload: None,
        expires_at_ms: Some(i64::MAX),
        poll_after_ms: Some(u64::MAX),
    });
    let encoded: wire::setup::SetupStep = step.clone().into();
    let wire::setup::SetupStep::External(external) = &encoded else {
        panic!("wrong setup step")
    };
    assert_eq!(external.poll_after_ms, Some(u64::MAX));
    assert!(api::SetupStep::from(encoded) == step);
    let credential = api::CredentialEnvelope {
        generation: u64::MAX,
        scheme: api::AuthScheme::OAuth2AuthorizationCodePkce,
        secret: vec![0, 255, 128, 1],
    };
    let encoded: wire::credentials::CredentialEnvelope = credential.clone().into();
    assert_eq!(encoded.secret, [0, 255, 128, 1]);
    assert!(api::CredentialEnvelope::from(encoded) == credential);
}
#[test]
fn metadata_fractional_numbers_and_field_clear_are_preserved() {
    let patch = api::TrackMetadataMutation {
        item_id: "track".into(),
        patch: api::TrackMetadataPatch {
            title: None,
            album: Some("album".into()),
            artists: Some(vec![]),
            album_artists: None,
            genres: None,
            year: Some("2026".into()),
            track_number: Some(1.5),
            disc_number: Some(2.75),
            lyrics: None,
            cover_bytes: Some(vec![0, 255]),
        },
        clear_fields: vec!["title".into()],
    };
    let encoded: wire::mutations::TrackMetadataMutation = patch.clone().into();
    assert_eq!(encoded.patch.track_number, Some(1.5));
    assert_eq!(encoded.patch.artists, Some(vec![]));
    assert_eq!(encoded.clear_fields, ["title"]);
    assert_eq!(api::TrackMetadataMutation::from(encoded), patch);
}
#[test]
fn native_host_helpers_report_unavailable_instead_of_success() {
    let Err(error) = api::host::storage_get("key") else {
        panic!("native storage unexpectedly succeeded")
    };
    assert_eq!(error.code, api::ErrorCode::NotSupported);
    let error = api::host::cache_delete("key").unwrap_err();
    assert_eq!(error.code, api::ErrorCode::NotSupported);
}
