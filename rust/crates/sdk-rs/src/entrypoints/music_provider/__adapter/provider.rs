use super::*;
use wire::crafix::music_provider::{common, configuration, credentials, radio, setup};

impl<P: MusicProvider> guest::Guest for Component<P> {
    type SetupSession = SetupResource;

    type Runtime = RuntimeResource;

    fn configuration_form(
        context: common::RequestContext,
        contribution_id: String,
        existing: Option<configuration::InstanceConfig>,
    ) -> Result<configuration::PublicForm, common::ProviderError> {
        P::new()
            .configuration_form(&context.into(), contribution_id, existing.map(Into::into))
            .map(Into::into)
            .map_err(Into::into)
    }

    fn definition(
        contribution_id: String,
        locale: Option<String>,
    ) -> Result<configuration::Definition, common::ProviderError> {
        P::new()
            .definition(contribution_id.into(), locale.map(Into::into))
            .map(Into::into)
            .map_err(Into::into)
    }

    fn prepare(
        context: common::RequestContext,
        request: configuration::PrepareRequest,
    ) -> Result<configuration::PreparedConfiguration, common::ProviderError> {
        P::new()
            .prepare(&context.into(), request.into())
            .map(Into::into)
            .map_err(Into::into)
    }

    fn begin_setup(
        context: common::RequestContext,
        request: setup::SetupBeginRequest,
    ) -> Result<guest::SetupSession, common::ProviderError> {
        P::new()
            .begin_setup(&context.into(), request.into())
            .map(|value| guest::SetupSession::new(SetupResource(RefCell::new(value))))
            .map_err(Into::into)
    }

    fn validate_credential(
        context: common::RequestContext,
        config: configuration::InstanceConfig,
        artifact: credentials::AuthArtifact,
        generation: u64,
    ) -> Result<credentials::ValidatedCredential, common::ProviderError> {
        P::new()
            .validate_credential(
                &context.into(),
                config.into(),
                artifact.into(),
                generation.into(),
            )
            .map(Into::into)
            .map_err(Into::into)
    }

    fn validate_current_credential(
        context: common::RequestContext,
        config: configuration::InstanceConfig,
        credential: credentials::CredentialEnvelope,
    ) -> Result<(), common::ProviderError> {
        P::new()
            .validate_current_credential(&context.into(), config.into(), credential.into())
            .map(Into::into)
            .map_err(Into::into)
    }

    fn refresh_credential(
        context: common::RequestContext,
        config: configuration::InstanceConfig,
        credential: credentials::CredentialEnvelope,
        next_generation: u64,
    ) -> Result<credentials::ValidatedCredential, common::ProviderError> {
        P::new()
            .refresh_credential(
                &context.into(),
                config.into(),
                credential.into(),
                next_generation.into(),
            )
            .map(Into::into)
            .map_err(Into::into)
    }

    fn revoke_credential(
        context: common::RequestContext,
        config: configuration::InstanceConfig,
        credential: credentials::CredentialEnvelope,
    ) -> Result<(), common::ProviderError> {
        P::new()
            .revoke_credential(&context.into(), config.into(), credential.into())
            .map(Into::into)
            .map_err(Into::into)
    }

    fn prepare_first_radio_save(
        context: common::RequestContext,
        contribution_id: String,
        mutation: radio::RadioMutation,
        allow_private_network: bool,
    ) -> Result<radio::FirstRadioSave, common::ProviderError> {
        P::new()
            .prepare_first_radio_save(
                &context.into(),
                contribution_id.into(),
                mutation.into(),
                allow_private_network,
            )
            .map(Into::into)
            .map_err(Into::into)
    }

    fn create_runtime(
        context: common::RequestContext,
        snapshot: configuration::InstanceSnapshot,
    ) -> Result<guest::Runtime, common::ProviderError> {
        P::new()
            .create_runtime(&context.into(), snapshot.into())
            .map(|value| guest::Runtime::new(RuntimeResource(RefCell::new(value))))
            .map_err(Into::into)
    }
}
