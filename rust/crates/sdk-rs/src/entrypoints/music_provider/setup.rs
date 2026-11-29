use super::*;

pub trait SetupSession: 'static {
    /// Release local resources without remote I/O when the component resource is dropped.
    /// Use the explicit lifecycle methods for fallible remote cleanup.
    fn close(&mut self);

    fn view(&mut self) -> Result<SetupView, ProviderError>;

    fn submit(
        &mut self,
        context: &RequestContext,
        submission: SetupSubmission,
    ) -> Result<SetupOutcome, ProviderError>;

    fn poll(&mut self, _context: &RequestContext) -> Result<Option<SetupOutcome>, ProviderError> {
        Err(not_supported("poll"))
    }

    fn external(
        &mut self,
        _context: &RequestContext,
        _request: SetupExternalRequest,
    ) -> Result<SetupExternalResponse, ProviderError> {
        Err(not_supported("external"))
    }

    fn cancel(&mut self, context: &RequestContext) -> Result<(), ProviderError>;

    fn committed(&mut self, context: &RequestContext) -> Result<(), ProviderError>;
}
