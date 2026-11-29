use super::*;

enum State {
    Open,
    AwaitingExternal,
    Complete,
    Committed,
    Cancelled,
}
pub struct Session {
    id: String,
    revision: u64,
    state: State,
    secret: Vec<u8>,
    draft: ConfigurationDraft,
}
impl Session {
    pub fn new(id: String, draft: ConfigurationDraft) -> Self {
        Self {
            draft,
            id,
            revision: 1,
            state: State::Open,
            secret: vec![],
        }
    }
    fn current_view(&self) -> SetupView {
        let step = match self.state {
            State::Open => SetupStep::Form(SetupForm {
                title: "Fixture account".into(),
                fields: vec![SetupField {
                    key: "secret".into(),
                    label: "Test credential".into(),
                    kind: SetupFieldKind::Password,
                    required: true,
                    placeholder: None,
                    initial_value: None,
                    options: vec![],
                }],
            }),
            State::AwaitingExternal => SetupStep::External(SetupExternal {
                title: "Fixture external setup".into(),
                url: Some("https://fixture.invalid/authorize".into()),
                device_code: Some("TEST-CODE".into()),
                qr_payload: None,
                expires_at_ms: Some(60_000),
                poll_after_ms: Some(20),
            }),
            State::Complete => SetupStep::Ready(SetupReady {
                title: "Ready".into(),
                account: None,
            }),
            State::Committed => SetupStep::Finish(None),
            State::Cancelled => SetupStep::Abort("cancelled".into()),
        };
        SetupView {
            revision: self.revision,
            step,
            created_at_ms: 1_000,
            expires_at_ms: None,
        }
    }
    fn complete(&mut self) -> SetupOutcome {
        self.state = State::Complete;
        self.revision += 1;
        SetupOutcome::Complete(SetupComplete {
            view: self.current_view(),
            display_name: Some(self.draft.display_name.clone()),
            public_config: self.draft.public_config.clone(),
            artifact: Some(AuthArtifact {
                scheme: AuthScheme::ProviderOpaque,
                secret: self.secret.clone(),
            }),
        })
    }
}
impl SetupSession for Session {
    fn close(&mut self) {
        if !matches!(self.state, State::Committed | State::Cancelled) {
            self.state = State::Cancelled;
            lifecycle("setup.drop-cancel", &self.id);
        }
        self.secret.fill(0);
        self.secret.clear();
    }
    fn view(&mut self) -> ProviderResult<SetupView> {
        Ok(self.current_view())
    }
    fn submit(
        &mut self,
        _context: &RequestContext,
        submission: SetupSubmission,
    ) -> ProviderResult<SetupOutcome> {
        if submission.expected_revision != self.revision {
            return Err(error(ErrorCode::Conflict, "stale setup revision"));
        }
        if !matches!(self.state, State::Open) {
            return Err(error(
                ErrorCode::Conflict,
                "setup does not accept submissions",
            ));
        }
        if submission.secret_payload.is_empty() {
            return Err(error(ErrorCode::InvalidData, "empty setup submission"));
        }
        self.secret = submission.secret_payload;
        if self.secret == b"external" {
            self.state = State::AwaitingExternal;
            self.revision += 1;
            return Ok(SetupOutcome::Continue(self.current_view()));
        }
        Ok(self.complete())
    }
    fn poll(&mut self, _context: &RequestContext) -> ProviderResult<Option<SetupOutcome>> {
        match self.state {
            State::AwaitingExternal if self.secret != b"external" => Ok(Some(self.complete())),
            State::AwaitingExternal => Ok(None),
            _ => Err(error(
                ErrorCode::Conflict,
                "setup is not awaiting an external result",
            )),
        }
    }
    fn external(
        &mut self,
        _context: &RequestContext,
        request: SetupExternalRequest,
    ) -> ProviderResult<SetupExternalResponse> {
        if !matches!(self.state, State::AwaitingExternal) {
            return Err(error(
                ErrorCode::Conflict,
                "setup is not awaiting external input",
            ));
        }
        if request.method != "POST" || request.path != "/complete" || request.body.is_empty() {
            return Err(error(
                ErrorCode::InvalidData,
                "invalid fixture setup callback",
            ));
        }
        self.secret = request.body;
        Ok(SetupExternalResponse {
            status: 204,
            content_type: "text/plain".into(),
            body: vec![],
        })
    }
    fn cancel(&mut self, _context: &RequestContext) -> ProviderResult<()> {
        if matches!(self.state, State::Committed) {
            return Err(error(ErrorCode::Conflict, "setup already committed"));
        }
        if !matches!(self.state, State::Cancelled) {
            lifecycle("setup.cancel", &self.id);
        }
        self.state = State::Cancelled;
        self.secret.fill(0);
        self.secret.clear();
        Ok(())
    }
    fn committed(&mut self, _context: &RequestContext) -> ProviderResult<()> {
        if matches!(self.state, State::Committed) {
            return Ok(());
        }
        if !matches!(self.state, State::Complete) {
            return Err(error(ErrorCode::Conflict, "setup is not complete"));
        }
        self.state = State::Committed;
        self.secret.fill(0);
        self.secret.clear();
        lifecycle("setup.committed", &self.id);
        Ok(())
    }
}
