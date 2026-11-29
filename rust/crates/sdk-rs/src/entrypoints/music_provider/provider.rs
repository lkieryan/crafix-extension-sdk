use super::*;

pub trait MusicProvider: 'static {
    fn new() -> Self
    where
        Self: Sized;

    fn definition(
        &mut self,
        contribution_id: String,
        locale: Option<String>,
    ) -> Result<Definition, ProviderError>;

    fn configuration_form(
        &mut self,
        context: &RequestContext,
        contribution_id: String,
        existing: Option<InstanceConfig>,
    ) -> Result<PublicForm, ProviderError>;

    fn prepare(
        &mut self,
        context: &RequestContext,
        request: PrepareRequest,
    ) -> Result<PreparedConfiguration, ProviderError>;

    fn begin_setup(
        &mut self,
        _context: &RequestContext,
        _request: SetupBeginRequest,
    ) -> Result<Box<dyn SetupSession>, ProviderError> {
        Err(not_supported("begin_setup"))
    }

    fn validate_credential(
        &mut self,
        _context: &RequestContext,
        _config: InstanceConfig,
        _artifact: AuthArtifact,
        _generation: u64,
    ) -> Result<ValidatedCredential, ProviderError> {
        Err(not_supported("validate_credential"))
    }

    fn validate_current_credential(
        &mut self,
        _context: &RequestContext,
        _config: InstanceConfig,
        _credential: CredentialEnvelope,
    ) -> Result<(), ProviderError> {
        Err(not_supported("validate_current_credential"))
    }

    fn refresh_credential(
        &mut self,
        _context: &RequestContext,
        _config: InstanceConfig,
        _credential: CredentialEnvelope,
        _next_generation: u64,
    ) -> Result<ValidatedCredential, ProviderError> {
        Err(not_supported("refresh_credential"))
    }

    fn revoke_credential(
        &mut self,
        _context: &RequestContext,
        _config: InstanceConfig,
        _credential: CredentialEnvelope,
    ) -> Result<(), ProviderError> {
        Err(not_supported("revoke_credential"))
    }

    fn prepare_first_radio_save(
        &mut self,
        _context: &RequestContext,
        _contribution_id: String,
        _mutation: RadioMutation,
        _allow_private_network: bool,
    ) -> Result<FirstRadioSave, ProviderError> {
        Err(not_supported("prepare_first_radio_save"))
    }

    fn create_runtime(
        &mut self,
        context: &RequestContext,
        snapshot: InstanceSnapshot,
    ) -> Result<Box<dyn Runtime>, ProviderError>;
}
