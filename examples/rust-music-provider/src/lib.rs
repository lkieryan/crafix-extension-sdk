use extension_sdk::music_provider::*;
use serde::Deserialize;

mod runtime;
mod setup;
mod streams;

extension_sdk::register_music_provider_extension!(FixtureProvider);

pub struct FixtureProvider;

#[derive(Deserialize)]
struct Config {
    label: String,
    #[serde(default)]
    http_url: Option<String>,
    #[serde(default)]
    file_grant: Option<String>,
    #[serde(default)]
    fail_load: bool,
}

fn error(code: ErrorCode, message: &str) -> ProviderError {
    ProviderError {
        code,
        message: message.into(),
        retryable: false,
        retry_after_ms: None,
    }
}
fn contribution(id: &str) -> ProviderResult<()> {
    if id != "fixture" {
        return Err(error(ErrorCode::NotFound, "unknown fixture contribution"));
    }
    Ok(())
}
fn config(value: &str) -> ProviderResult<Config> {
    serde_json::from_str(value)
        .map_err(|_| error(ErrorCode::InvalidData, "invalid fixture configuration"))
}
fn capabilities() -> Capabilities {
    Capabilities {
        search: Some(SearchCapability {
            intents: vec![ContentTarget::Track],
            results: SearchResultSemantics::TypedMedia,
        }),
        details: vec![ContentTarget::Track, ContentTarget::PlatformItem],
        lyrics: vec![ContentTarget::Track, ContentTarget::PlatformItem],
        relations: vec![RelationCapability { parent: ContentTarget::PlatformItem, relation: RelationKind::Similar, child: ContentTarget::PlatformItem }],
        library_sync: vec![ContentTarget::Track],
        stream_resolve: vec![ResolveCapability {
            target: ContentTarget::Track,
            outputs: vec![
                OutputKind::File,
                OutputKind::Http,
                OutputKind::Hls,
                OutputKind::EncryptedHttp,
                OutputKind::EncodedStream,
                OutputKind::RandomAccess,
                OutputKind::Multipart,
            ],
            seek: CapabilitySupport::Supported,
        }],
        offline_downloads: vec![ContentTarget::Track],
        mutations: vec![
            MutationCapability {
                action: MutationAction::AddPlaylistItems,
                targets: vec![ContentTarget::Playlist],
            },
            MutationCapability {
                action: MutationAction::SetFavorite,
                targets: vec![ContentTarget::Track],
            },
            MutationCapability {
                action: MutationAction::TrackMetadata,
                targets: vec![ContentTarget::Track],
            },
        ],
        ..Capabilities::default()
    }
}
fn evidence() -> CapabilityEvidence {
    CapabilityEvidence {
        capabilities: capabilities(),
        undetermined_targets: vec![],
    }
}
fn lifecycle(kind: &str, id: &str) {
    let _ = host::log(LogRecord {
        level: LogLevel::Info,
        target: "fixture.lifecycle".into(),
        message: kind.into(),
        fields: vec![KeyValue {
            key: "id".into(),
            value: id.into(),
        }],
    });
}
impl MusicProvider for FixtureProvider {
    fn new() -> Self {
        Self
    }
    fn definition(
        &mut self,
        contribution_id: String,
        _locale: Option<String>,
    ) -> ProviderResult<Definition> {
        contribution(&contribution_id)?;
        Ok(Definition {
            contribution_id,
            provider_domain: "fixture.invalid".into(),
            display_name: "Music provider integration fixture".into(),
            description: None,
            version: "0.2.0".into(),
            supports_multi_instance: true,
            catalog_scope: CatalogScope::InstancePrivate,
            access_scope: AccessScope::UserPrivate,
            setup_schema_version: 1,
            icon_ref: None,
            icon_svg: None,
            strings: vec![],
            capabilities: capabilities(),
            supports_setup: true,
            credential_operations: vec![
                CredentialOperation::Validate,
                CredentialOperation::ValidateCurrent,
                CredentialOperation::Refresh,
                CredentialOperation::Revoke,
            ],
        })
    }
    fn configuration_form(
        &mut self, _: &RequestContext, contribution_id: String, existing: Option<InstanceConfig>,
    ) -> ProviderResult<PublicForm> {
        contribution(&contribution_id)?;
        Ok(PublicForm {
            fields: vec![PublicField { pointer: "/label".into(), label: "Label".into(), kind: PublicFieldKind::Text, required: true, placeholder: None }],
            public_config: existing.map_or_else(|| serde_json::json!({"label":""}).to_string(), |instance| instance.public_config),
        })
    }

    fn prepare(
        &mut self,
        _context: &RequestContext,
        request: PrepareRequest,
    ) -> ProviderResult<PreparedConfiguration> {
        contribution(&request.candidate.contribution_id)?;
        config(&request.candidate.public_config)?;
        if request
            .peers
            .iter()
            .any(|peer| peer.instance_id == request.candidate.instance_id)
        {
            return Err(error(ErrorCode::Conflict, "duplicate instance identity"));
        }
        Ok(PreparedConfiguration {
            public_config: request.candidate.public_config,
            capability_evidence: evidence(),
        })
    }
    fn begin_setup(
        &mut self,
        _context: &RequestContext,
        request: SetupBeginRequest,
    ) -> ProviderResult<Box<dyn SetupSession>> {
        contribution(&request.contribution_id)?;
        config(&request.draft.public_config)?;
        Ok(Box::new(setup::Session::new(request.session_id, request.draft)))
    }
    fn validate_credential(
        &mut self,
        _context: &RequestContext,
        instance_config: InstanceConfig,
        artifact: AuthArtifact,
        generation: u64,
    ) -> ProviderResult<ValidatedCredential> {
        contribution(&instance_config.contribution_id)?;
        config(&instance_config.public_config)?;
        if artifact.secret.is_empty() {
            return Err(error(
                ErrorCode::Unauthenticated,
                "empty fixture credential",
            ));
        }
        Ok(ValidatedCredential {
            credential: CredentialEnvelope {
                generation,
                scheme: artifact.scheme,
                secret: artifact.secret,
            },
            summary: AccountSummary {
                account_subject: Some(format!("fixture-account-{generation}")),
                ..AccountSummary::default()
            },
        })
    }
    fn validate_current_credential(
        &mut self,
        context: &RequestContext,
        instance_config: InstanceConfig,
        credential: CredentialEnvelope,
    ) -> ProviderResult<()> {
        self.validate_credential(
            context,
            instance_config,
            AuthArtifact {
                scheme: credential.scheme,
                secret: credential.secret,
            },
            credential.generation,
        )
        .map(|_| ())
    }
    fn refresh_credential(
        &mut self,
        context: &RequestContext,
        instance_config: InstanceConfig,
        credential: CredentialEnvelope,
        next_generation: u64,
    ) -> ProviderResult<ValidatedCredential> {
        if next_generation <= credential.generation {
            return Err(error(
                ErrorCode::Conflict,
                "credential generation did not advance",
            ));
        }
        self.validate_credential(
            context,
            instance_config,
            AuthArtifact {
                scheme: credential.scheme,
                secret: credential.secret,
            },
            next_generation,
        )
    }
    fn revoke_credential(
        &mut self,
        context: &RequestContext,
        instance_config: InstanceConfig,
        credential: CredentialEnvelope,
    ) -> ProviderResult<()> {
        self.validate_current_credential(context, instance_config, credential)?;
        host::storage_put(StorageWrite {
            key: "fixture.revoked".into(),
            bytes: vec![1],
            condition: WriteCondition::Any,
            expires_at_ms: None,
        })?;
        Ok(())
    }
    fn create_runtime(
        &mut self,
        _context: &RequestContext,
        snapshot: InstanceSnapshot,
    ) -> ProviderResult<Box<dyn Runtime>> {
        contribution(&snapshot.config.contribution_id)?;
        let configuration = config(&snapshot.config.public_config)?;
        Ok(Box::new(runtime::Instance::new(snapshot, configuration)))
    }
}
