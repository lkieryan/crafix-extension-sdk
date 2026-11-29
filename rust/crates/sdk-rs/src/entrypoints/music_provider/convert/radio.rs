use super::super::__bindings::crafix::music_provider::radio as wit;
use super::super::types::radio as api;

impl From<api::RadioEntryInput> for wit::RadioEntryInput {
    fn from(value: api::RadioEntryInput) -> Self {
        Self {
            entry_id: value.entry_id,
            name: value.name,
            stream_url: value.stream_url,
            artwork_url: value.artwork_url,
            headers: value
                .headers
                .into_iter()
                .map(|value| value.into())
                .collect(),
        }
    }
}

impl From<wit::RadioEntryInput> for api::RadioEntryInput {
    fn from(value: wit::RadioEntryInput) -> Self {
        Self {
            entry_id: value.entry_id,
            name: value.name,
            stream_url: value.stream_url,
            artwork_url: value.artwork_url,
            headers: value
                .headers
                .into_iter()
                .map(|value| value.into())
                .collect(),
        }
    }
}

impl From<api::RadioMutation> for wit::RadioMutation {
    fn from(value: api::RadioMutation) -> Self {
        match value {
            api::RadioMutation::Upsert(value) => Self::Upsert(value.into()),
            api::RadioMutation::Delete(value) => Self::Delete(value),
            api::RadioMutation::ImportM3u(value) => Self::ImportM3u(value),
        }
    }
}

impl From<wit::RadioMutation> for api::RadioMutation {
    fn from(value: wit::RadioMutation) -> Self {
        match value {
            wit::RadioMutation::Upsert(value) => Self::Upsert(value.into()),
            wit::RadioMutation::Delete(value) => Self::Delete(value),
            wit::RadioMutation::ImportM3u(value) => Self::ImportM3u(value),
        }
    }
}

impl From<api::RadioImportFailure> for wit::RadioImportFailure {
    fn from(value: api::RadioImportFailure) -> Self {
        Self {
            line: value.line,
            reason: value.reason,
        }
    }
}

impl From<wit::RadioImportFailure> for api::RadioImportFailure {
    fn from(value: wit::RadioImportFailure) -> Self {
        Self {
            line: value.line,
            reason: value.reason,
        }
    }
}

impl From<api::RadioMutationReceipt> for wit::RadioMutationReceipt {
    fn from(value: api::RadioMutationReceipt) -> Self {
        Self {
            affected_entry_ids: value.affected_entry_ids,
            rejected_entries: value
                .rejected_entries
                .into_iter()
                .map(|value| value.into())
                .collect(),
        }
    }
}

impl From<wit::RadioMutationReceipt> for api::RadioMutationReceipt {
    fn from(value: wit::RadioMutationReceipt) -> Self {
        Self {
            affected_entry_ids: value.affected_entry_ids,
            rejected_entries: value
                .rejected_entries
                .into_iter()
                .map(|value| value.into())
                .collect(),
        }
    }
}

impl From<api::RadioMutationPlan> for wit::RadioMutationPlan {
    fn from(value: api::RadioMutationPlan) -> Self {
        Self {
            replacement: value.replacement.into(),
            receipt: value.receipt.into(),
        }
    }
}

impl From<wit::RadioMutationPlan> for api::RadioMutationPlan {
    fn from(value: wit::RadioMutationPlan) -> Self {
        Self {
            replacement: value.replacement.into(),
            receipt: value.receipt.into(),
        }
    }
}

impl From<api::FirstRadioSave> for wit::FirstRadioSave {
    fn from(value: api::FirstRadioSave) -> Self {
        Self {
            public_config: value.public_config,
            artifact: value.artifact.into(),
            receipt: value.receipt.into(),
        }
    }
}

impl From<wit::FirstRadioSave> for api::FirstRadioSave {
    fn from(value: wit::FirstRadioSave) -> Self {
        Self {
            public_config: value.public_config,
            artifact: value.artifact.into(),
            receipt: value.receipt.into(),
        }
    }
}
