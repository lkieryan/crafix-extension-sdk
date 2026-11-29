use super::super::__bindings::crafix::music_provider::configuration as wit;
use super::super::types::configuration as api;

impl From<wit::ConfigurationDraft> for api::ConfigurationDraft {
    fn from(value: wit::ConfigurationDraft) -> Self {
        Self { display_name: value.display_name, enabled: value.enabled, public_config: value.public_config }
    }
}

impl From<wit::PublicForm> for api::PublicForm {
    fn from(value: wit::PublicForm) -> Self {
        Self { fields: value.fields.into_iter().map(Into::into).collect(), public_config: value.public_config }
    }
}

impl From<api::ConfigurationDraft> for wit::ConfigurationDraft {
    fn from(value: api::ConfigurationDraft) -> Self {
        Self { display_name: value.display_name, enabled: value.enabled, public_config: value.public_config }
    }
}

impl From<api::PublicForm> for wit::PublicForm {
    fn from(value: api::PublicForm) -> Self {
        Self { fields: value.fields.into_iter().map(Into::into).collect(), public_config: value.public_config }
    }
}

impl From<api::AccessScope> for wit::AccessScope {
    fn from(value: api::AccessScope) -> Self {
        match value {
            api::AccessScope::SourceShared => Self::SourceShared,
            api::AccessScope::UserPrivate => Self::UserPrivate,
        }
    }
}

impl From<wit::AccessScope> for api::AccessScope {
    fn from(value: wit::AccessScope) -> Self {
        match value {
            wit::AccessScope::SourceShared => Self::SourceShared,
            wit::AccessScope::UserPrivate => Self::UserPrivate,
        }
    }
}

impl From<api::CatalogScope> for wit::CatalogScope {
    fn from(value: api::CatalogScope) -> Self {
        match value {
            api::CatalogScope::SharedDomain => Self::SharedDomain,
            api::CatalogScope::InstancePrivate => Self::InstancePrivate,
        }
    }
}

impl From<wit::CatalogScope> for api::CatalogScope {
    fn from(value: wit::CatalogScope) -> Self {
        match value {
            wit::CatalogScope::SharedDomain => Self::SharedDomain,
            wit::CatalogScope::InstancePrivate => Self::InstancePrivate,
        }
    }
}

impl From<api::Definition> for wit::Definition {
    fn from(value: api::Definition) -> Self {
        Self {
            contribution_id: value.contribution_id,
            provider_domain: value.provider_domain,
            display_name: value.display_name,
            description: value.description,
            version: value.version,
            supports_multi_instance: value.supports_multi_instance,
            catalog_scope: value.catalog_scope.into(),
            access_scope: value.access_scope.into(),
            setup_schema_version: value.setup_schema_version,
            icon_ref: value.icon_ref,
            icon_svg: value.icon_svg,
            strings: value
                .strings
                .into_iter()
                .map(|value| value.into())
                .collect(),
            capabilities: value.capabilities.into(),
            supports_setup: value.supports_setup,
            credential_operations: value
                .credential_operations
                .into_iter()
                .map(|value| value.into())
                .collect(),
        }
    }
}

impl From<wit::Definition> for api::Definition {
    fn from(value: wit::Definition) -> Self {
        Self {
            contribution_id: value.contribution_id,
            provider_domain: value.provider_domain,
            display_name: value.display_name,
            description: value.description,
            version: value.version,
            supports_multi_instance: value.supports_multi_instance,
            catalog_scope: value.catalog_scope.into(),
            access_scope: value.access_scope.into(),
            setup_schema_version: value.setup_schema_version,
            icon_ref: value.icon_ref,
            icon_svg: value.icon_svg,
            strings: value
                .strings
                .into_iter()
                .map(|value| value.into())
                .collect(),
            capabilities: value.capabilities.into(),
            supports_setup: value.supports_setup,
            credential_operations: value
                .credential_operations
                .into_iter()
                .map(|value| value.into())
                .collect(),
        }
    }
}

impl From<api::CredentialOperation> for wit::CredentialOperation {
    fn from(value: api::CredentialOperation) -> Self {
        match value {
            api::CredentialOperation::Validate => Self::Validate,
            api::CredentialOperation::ValidateCurrent => Self::ValidateCurrent,
            api::CredentialOperation::Refresh => Self::Refresh,
            api::CredentialOperation::Revoke => Self::Revoke,
        }
    }
}

impl From<wit::CredentialOperation> for api::CredentialOperation {
    fn from(value: wit::CredentialOperation) -> Self {
        match value {
            wit::CredentialOperation::Validate => Self::Validate,
            wit::CredentialOperation::ValidateCurrent => Self::ValidateCurrent,
            wit::CredentialOperation::Refresh => Self::Refresh,
            wit::CredentialOperation::Revoke => Self::Revoke,
        }
    }
}

impl From<api::InstanceConfig> for wit::InstanceConfig {
    fn from(value: api::InstanceConfig) -> Self {
        Self {
            instance_id: value.instance_id,
            contribution_id: value.contribution_id,
            public_config: value.public_config,
            account: value.account.map(|value| value.into()),
        }
    }
}

impl From<wit::InstanceConfig> for api::InstanceConfig {
    fn from(value: wit::InstanceConfig) -> Self {
        Self {
            instance_id: value.instance_id,
            contribution_id: value.contribution_id,
            public_config: value.public_config,
            account: value.account.map(|value| value.into()),
        }
    }
}

impl From<api::ExistingInstance> for wit::ExistingInstance {
    fn from(value: api::ExistingInstance) -> Self {
        Self {
            instance_id: value.instance_id,
            public_config: value.public_config,
        }
    }
}

impl From<wit::ExistingInstance> for api::ExistingInstance {
    fn from(value: wit::ExistingInstance) -> Self {
        Self {
            instance_id: value.instance_id,
            public_config: value.public_config,
        }
    }
}

impl From<api::PrepareRequest> for wit::PrepareRequest {
    fn from(value: api::PrepareRequest) -> Self {
        Self {
            candidate: value.candidate.into(),
            previous: value.previous.map(|value| value.into()),
            peers: value.peers.into_iter().map(|value| value.into()).collect(),
        }
    }
}

impl From<wit::PrepareRequest> for api::PrepareRequest {
    fn from(value: wit::PrepareRequest) -> Self {
        Self {
            candidate: value.candidate.into(),
            previous: value.previous.map(|value| value.into()),
            peers: value.peers.into_iter().map(|value| value.into()).collect(),
        }
    }
}

impl From<api::PreparedConfiguration> for wit::PreparedConfiguration {
    fn from(value: api::PreparedConfiguration) -> Self {
        Self {
            public_config: value.public_config,
            capability_evidence: value.capability_evidence.into(),
        }
    }
}

impl From<wit::PreparedConfiguration> for api::PreparedConfiguration {
    fn from(value: wit::PreparedConfiguration) -> Self {
        Self {
            public_config: value.public_config,
            capability_evidence: value.capability_evidence.into(),
        }
    }
}

impl From<api::InstanceSnapshot> for wit::InstanceSnapshot {
    fn from(value: api::InstanceSnapshot) -> Self {
        Self {
            config: value.config.into(),
            configuration_revision: value.configuration_revision,
            credential: value.credential.map(|value| value.into()),
        }
    }
}

impl From<wit::InstanceSnapshot> for api::InstanceSnapshot {
    fn from(value: wit::InstanceSnapshot) -> Self {
        Self {
            config: value.config.into(),
            configuration_revision: value.configuration_revision,
            credential: value.credential.map(|value| value.into()),
        }
    }
}

impl From<api::RuntimeState> for wit::RuntimeState {
    fn from(value: api::RuntimeState) -> Self {
        match value {
            api::RuntimeState::Unknown => Self::Unknown,
            api::RuntimeState::Loading => Self::Loading,
            api::RuntimeState::Ready => Self::Ready,
            api::RuntimeState::Degraded => Self::Degraded,
            api::RuntimeState::Offline => Self::Offline,
            api::RuntimeState::AuthRequired => Self::AuthRequired,
            api::RuntimeState::Disabled => Self::Disabled,
            api::RuntimeState::Error => Self::Error,
        }
    }
}

impl From<wit::RuntimeState> for api::RuntimeState {
    fn from(value: wit::RuntimeState) -> Self {
        match value {
            wit::RuntimeState::Unknown => Self::Unknown,
            wit::RuntimeState::Loading => Self::Loading,
            wit::RuntimeState::Ready => Self::Ready,
            wit::RuntimeState::Degraded => Self::Degraded,
            wit::RuntimeState::Offline => Self::Offline,
            wit::RuntimeState::AuthRequired => Self::AuthRequired,
            wit::RuntimeState::Disabled => Self::Disabled,
            wit::RuntimeState::Error => Self::Error,
        }
    }
}

impl From<api::StatusDetail> for wit::StatusDetail {
    fn from(value: api::StatusDetail) -> Self {
        Self {
            code: value.code,
            title: value.title,
            message: value.message,
        }
    }
}

impl From<wit::StatusDetail> for api::StatusDetail {
    fn from(value: wit::StatusDetail) -> Self {
        Self {
            code: value.code,
            title: value.title,
            message: value.message,
        }
    }
}

impl From<api::RuntimeHealth> for wit::RuntimeHealth {
    fn from(value: api::RuntimeHealth) -> Self {
        Self {
            state: value.state.into(),
            message: value.message,
            error: value.error.map(|value| value.into()),
            status_code: value.status_code,
            status_details: value
                .status_details
                .into_iter()
                .map(|value| value.into())
                .collect(),
        }
    }
}

impl From<wit::RuntimeHealth> for api::RuntimeHealth {
    fn from(value: wit::RuntimeHealth) -> Self {
        Self {
            state: value.state.into(),
            message: value.message,
            error: value.error.map(|value| value.into()),
            status_code: value.status_code,
            status_details: value
                .status_details
                .into_iter()
                .map(|value| value.into())
                .collect(),
        }
    }
}

impl From<api::RuntimeDescriptor> for wit::RuntimeDescriptor {
    fn from(value: api::RuntimeDescriptor) -> Self {
        Self {
            capability_evidence: value.capability_evidence.into(),
            sync_policy: value.sync_policy.into(),
            health: value.health.into(),
        }
    }
}

impl From<wit::RuntimeDescriptor> for api::RuntimeDescriptor {
    fn from(value: wit::RuntimeDescriptor) -> Self {
        Self {
            capability_evidence: value.capability_evidence.into(),
            sync_policy: value.sync_policy.into(),
            health: value.health.into(),
        }
    }
}
