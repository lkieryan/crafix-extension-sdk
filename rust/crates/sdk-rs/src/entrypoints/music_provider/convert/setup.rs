use super::super::__bindings::crafix::music_provider::setup as wit;
use super::super::types::setup as api;

impl From<api::SetupFieldKind> for wit::SetupFieldKind {
    fn from(value: api::SetupFieldKind) -> Self {
        match value {
            api::SetupFieldKind::Text => Self::Text,
            api::SetupFieldKind::Password => Self::Password,
            api::SetupFieldKind::Boolean => Self::Boolean,
            api::SetupFieldKind::Select => Self::Select,
        }
    }
}

impl From<wit::SetupFieldKind> for api::SetupFieldKind {
    fn from(value: wit::SetupFieldKind) -> Self {
        match value {
            wit::SetupFieldKind::Text => Self::Text,
            wit::SetupFieldKind::Password => Self::Password,
            wit::SetupFieldKind::Boolean => Self::Boolean,
            wit::SetupFieldKind::Select => Self::Select,
        }
    }
}

impl From<api::SetupFieldValue> for wit::SetupFieldValue {
    fn from(value: api::SetupFieldValue) -> Self {
        match value {
            api::SetupFieldValue::Text(value) => Self::Text(value),
            api::SetupFieldValue::Boolean(value) => Self::Boolean(value),
        }
    }
}

impl From<wit::SetupFieldValue> for api::SetupFieldValue {
    fn from(value: wit::SetupFieldValue) -> Self {
        match value {
            wit::SetupFieldValue::Text(value) => Self::Text(value),
            wit::SetupFieldValue::Boolean(value) => Self::Boolean(value),
        }
    }
}

impl From<api::SetupField> for wit::SetupField {
    fn from(value: api::SetupField) -> Self {
        Self {
            key: value.key,
            label: value.label,
            kind: value.kind.into(),
            required: value.required,
            placeholder: value.placeholder,
            initial_value: value.initial_value.map(|value| value.into()),
            options: value
                .options
                .into_iter()
                .map(|value| value.into())
                .collect(),
        }
    }
}

impl From<wit::SetupField> for api::SetupField {
    fn from(value: wit::SetupField) -> Self {
        Self {
            key: value.key,
            label: value.label,
            kind: value.kind.into(),
            required: value.required,
            placeholder: value.placeholder,
            initial_value: value.initial_value.map(|value| value.into()),
            options: value
                .options
                .into_iter()
                .map(|value| value.into())
                .collect(),
        }
    }
}

impl From<api::SetupForm> for wit::SetupForm {
    fn from(value: api::SetupForm) -> Self {
        Self {
            title: value.title,
            fields: value.fields.into_iter().map(|value| value.into()).collect(),
        }
    }
}

impl From<wit::SetupForm> for api::SetupForm {
    fn from(value: wit::SetupForm) -> Self {
        Self {
            title: value.title,
            fields: value.fields.into_iter().map(|value| value.into()).collect(),
        }
    }
}

impl From<api::SetupExternal> for wit::SetupExternal {
    fn from(value: api::SetupExternal) -> Self {
        Self {
            title: value.title,
            url: value.url,
            device_code: value.device_code,
            qr_payload: value.qr_payload,
            expires_at_ms: value.expires_at_ms,
            poll_after_ms: value.poll_after_ms,
        }
    }
}

impl From<wit::SetupExternal> for api::SetupExternal {
    fn from(value: wit::SetupExternal) -> Self {
        Self {
            title: value.title,
            url: value.url,
            device_code: value.device_code,
            qr_payload: value.qr_payload,
            expires_at_ms: value.expires_at_ms,
            poll_after_ms: value.poll_after_ms,
        }
    }
}

impl From<api::SetupProgress> for wit::SetupProgress {
    fn from(value: api::SetupProgress) -> Self {
        Self {
            message: value.message,
            retry_after_ms: value.retry_after_ms,
        }
    }
}

impl From<wit::SetupProgress> for api::SetupProgress {
    fn from(value: wit::SetupProgress) -> Self {
        Self {
            message: value.message,
            retry_after_ms: value.retry_after_ms,
        }
    }
}

impl From<api::SetupReady> for wit::SetupReady {
    fn from(value: api::SetupReady) -> Self {
        Self {
            title: value.title,
            account: value.account.map(|value| value.into()),
        }
    }
}

impl From<wit::SetupReady> for api::SetupReady {
    fn from(value: wit::SetupReady) -> Self {
        Self {
            title: value.title,
            account: value.account.map(|value| value.into()),
        }
    }
}

impl From<api::SetupStep> for wit::SetupStep {
    fn from(value: api::SetupStep) -> Self {
        match value {
            api::SetupStep::Form(value) => Self::Form(value.into()),
            api::SetupStep::External(value) => Self::External(value.into()),
            api::SetupStep::Progress(value) => Self::Progress(value.into()),
            api::SetupStep::Ready(value) => Self::Ready(value.into()),
            api::SetupStep::Finish(value) => Self::Finish(value.map(|value| value.into())),
            api::SetupStep::Abort(value) => Self::Abort(value),
        }
    }
}

impl From<wit::SetupStep> for api::SetupStep {
    fn from(value: wit::SetupStep) -> Self {
        match value {
            wit::SetupStep::Form(value) => Self::Form(value.into()),
            wit::SetupStep::External(value) => Self::External(value.into()),
            wit::SetupStep::Progress(value) => Self::Progress(value.into()),
            wit::SetupStep::Ready(value) => Self::Ready(value.into()),
            wit::SetupStep::Finish(value) => Self::Finish(value.map(|value| value.into())),
            wit::SetupStep::Abort(value) => Self::Abort(value),
        }
    }
}

impl From<api::SetupView> for wit::SetupView {
    fn from(value: api::SetupView) -> Self {
        Self {
            revision: value.revision,
            step: value.step.into(),
            created_at_ms: value.created_at_ms,
            expires_at_ms: value.expires_at_ms,
        }
    }
}

impl From<wit::SetupView> for api::SetupView {
    fn from(value: wit::SetupView) -> Self {
        Self {
            revision: value.revision,
            step: value.step.into(),
            created_at_ms: value.created_at_ms,
            expires_at_ms: value.expires_at_ms,
        }
    }
}

impl From<api::SetupBeginRequest> for wit::SetupBeginRequest {
    fn from(value: api::SetupBeginRequest) -> Self {
        Self {
            session_id: value.session_id,
            contribution_id: value.contribution_id,
            existing_instance: value.existing_instance.map(|value| value.into()),
            draft: value.draft.into(),
        }
    }
}

impl From<wit::SetupBeginRequest> for api::SetupBeginRequest {
    fn from(value: wit::SetupBeginRequest) -> Self {
        Self {
            session_id: value.session_id,
            contribution_id: value.contribution_id,
            existing_instance: value.existing_instance.map(|value| value.into()),
            draft: value.draft.into(),
        }
    }
}

impl From<api::SetupSubmission> for wit::SetupSubmission {
    fn from(value: api::SetupSubmission) -> Self {
        Self {
            expected_revision: value.expected_revision,
            secret_payload: value.secret_payload,
        }
    }
}

impl From<wit::SetupSubmission> for api::SetupSubmission {
    fn from(value: wit::SetupSubmission) -> Self {
        Self {
            expected_revision: value.expected_revision,
            secret_payload: value.secret_payload,
        }
    }
}

impl From<api::SetupComplete> for wit::SetupComplete {
    fn from(value: api::SetupComplete) -> Self {
        Self {
            view: value.view.into(),
            display_name: value.display_name,
            public_config: value.public_config,
            artifact: value.artifact.map(|value| value.into()),
        }
    }
}

impl From<wit::SetupComplete> for api::SetupComplete {
    fn from(value: wit::SetupComplete) -> Self {
        Self {
            view: value.view.into(),
            display_name: value.display_name,
            public_config: value.public_config,
            artifact: value.artifact.map(|value| value.into()),
        }
    }
}

impl From<api::SetupOutcome> for wit::SetupOutcome {
    fn from(value: api::SetupOutcome) -> Self {
        match value {
            api::SetupOutcome::Continue(value) => Self::Continue(value.into()),
            api::SetupOutcome::Complete(value) => Self::Complete(value.into()),
        }
    }
}

impl From<wit::SetupOutcome> for api::SetupOutcome {
    fn from(value: wit::SetupOutcome) -> Self {
        match value {
            wit::SetupOutcome::Continue(value) => Self::Continue(value.into()),
            wit::SetupOutcome::Complete(value) => Self::Complete(value.into()),
        }
    }
}

impl From<api::SetupExternalRequest> for wit::SetupExternalRequest {
    fn from(value: api::SetupExternalRequest) -> Self {
        Self {
            method: value.method,
            path: value.path,
            content_type: value.content_type,
            body: value.body,
        }
    }
}

impl From<wit::SetupExternalRequest> for api::SetupExternalRequest {
    fn from(value: wit::SetupExternalRequest) -> Self {
        Self {
            method: value.method,
            path: value.path,
            content_type: value.content_type,
            body: value.body,
        }
    }
}

impl From<api::SetupExternalResponse> for wit::SetupExternalResponse {
    fn from(value: api::SetupExternalResponse) -> Self {
        Self {
            status: value.status,
            content_type: value.content_type,
            body: value.body,
        }
    }
}

impl From<wit::SetupExternalResponse> for api::SetupExternalResponse {
    fn from(value: wit::SetupExternalResponse) -> Self {
        Self {
            status: value.status,
            content_type: value.content_type,
            body: value.body,
        }
    }
}
