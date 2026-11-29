use super::super::__bindings::crafix::music_provider::forms as wit;
use super::super::types::forms as api;

impl From<api::FieldOption> for wit::FieldOption {
    fn from(value: api::FieldOption) -> Self {
        Self {
            value: value.value,
            label: value.label,
        }
    }
}

impl From<wit::FieldOption> for api::FieldOption {
    fn from(value: wit::FieldOption) -> Self {
        Self {
            value: value.value,
            label: value.label,
        }
    }
}

impl From<api::PublicFieldKind> for wit::PublicFieldKind {
    fn from(value: api::PublicFieldKind) -> Self {
        match value {
            api::PublicFieldKind::Text => Self::Text,
            api::PublicFieldKind::Boolean => Self::Boolean,
            api::PublicFieldKind::Select(options) => Self::Select(options.into_iter().map(Into::into).collect()),
        }
    }
}

impl From<api::PublicField> for wit::PublicField {
    fn from(value: api::PublicField) -> Self {
        Self { pointer: value.pointer, label: value.label, kind: value.kind.into(), required: value.required, placeholder: value.placeholder }
    }
}

impl From<wit::PublicFieldKind> for api::PublicFieldKind {
    fn from(value: wit::PublicFieldKind) -> Self {
        match value {
            wit::PublicFieldKind::Text => Self::Text,
            wit::PublicFieldKind::Boolean => Self::Boolean,
            wit::PublicFieldKind::Select(options) => Self::Select(options.into_iter().map(Into::into).collect()),
        }
    }
}

impl From<wit::PublicField> for api::PublicField {
    fn from(value: wit::PublicField) -> Self {
        Self { pointer: value.pointer, label: value.label, kind: value.kind.into(), required: value.required, placeholder: value.placeholder }
    }
}
