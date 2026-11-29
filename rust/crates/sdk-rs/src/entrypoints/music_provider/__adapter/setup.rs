use super::*;
use wire::crafix::music_provider::{common, setup};

impl guest::GuestSetupSession for SetupResource {
    fn view(&self) -> Result<setup::SetupView, common::ProviderError> {
        self.0
            .borrow_mut()
            .view()
            .map(Into::into)
            .map_err(Into::into)
    }

    fn submit(
        &self,
        context: common::RequestContext,
        submission: setup::SetupSubmission,
    ) -> Result<setup::SetupOutcome, common::ProviderError> {
        self.0
            .borrow_mut()
            .submit(&context.into(), submission.into())
            .map(Into::into)
            .map_err(Into::into)
    }

    fn poll(
        &self,
        context: common::RequestContext,
    ) -> Result<Option<setup::SetupOutcome>, common::ProviderError> {
        self.0
            .borrow_mut()
            .poll(&context.into())
            .map(|value| value.map(Into::into))
            .map_err(Into::into)
    }

    fn external(
        &self,
        context: common::RequestContext,
        request: setup::SetupExternalRequest,
    ) -> Result<setup::SetupExternalResponse, common::ProviderError> {
        self.0
            .borrow_mut()
            .external(&context.into(), request.into())
            .map(Into::into)
            .map_err(Into::into)
    }

    fn cancel(&self, context: common::RequestContext) -> Result<(), common::ProviderError> {
        self.0
            .borrow_mut()
            .cancel(&context.into())
            .map(Into::into)
            .map_err(Into::into)
    }

    fn committed(&self, context: common::RequestContext) -> Result<(), common::ProviderError> {
        self.0
            .borrow_mut()
            .committed(&context.into())
            .map(Into::into)
            .map_err(Into::into)
    }
}
