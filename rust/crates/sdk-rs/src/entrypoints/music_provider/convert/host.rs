use super::super::__bindings::crafix::music_provider::host_types as wit;
use super::super::types::host as api;

impl From<api::HttpHeader> for wit::HttpHeader {
    fn from(value: api::HttpHeader) -> Self {
        Self {
            name: value.name,
            value: value.value,
        }
    }
}

impl From<wit::HttpHeader> for api::HttpHeader {
    fn from(value: wit::HttpHeader) -> Self {
        Self {
            name: value.name,
            value: value.value,
        }
    }
}

impl From<api::HttpMethod> for wit::HttpMethod {
    fn from(value: api::HttpMethod) -> Self {
        match value {
            api::HttpMethod::Get => Self::Get,
            api::HttpMethod::Head => Self::Head,
            api::HttpMethod::Post => Self::Post,
            api::HttpMethod::Put => Self::Put,
            api::HttpMethod::Patch => Self::Patch,
            api::HttpMethod::Delete => Self::Delete,
            api::HttpMethod::Options => Self::Options,
            api::HttpMethod::Propfind => Self::Propfind,
        }
    }
}

impl From<wit::HttpMethod> for api::HttpMethod {
    fn from(value: wit::HttpMethod) -> Self {
        match value {
            wit::HttpMethod::Get => Self::Get,
            wit::HttpMethod::Head => Self::Head,
            wit::HttpMethod::Post => Self::Post,
            wit::HttpMethod::Put => Self::Put,
            wit::HttpMethod::Patch => Self::Patch,
            wit::HttpMethod::Delete => Self::Delete,
            wit::HttpMethod::Options => Self::Options,
            wit::HttpMethod::Propfind => Self::Propfind,
        }
    }
}

impl From<api::HttpRequest> for wit::HttpRequest {
    fn from(value: api::HttpRequest) -> Self {
        Self {
            method: value.method.into(),
            url: value.url,
            headers: value
                .headers
                .into_iter()
                .map(|value| value.into())
                .collect(),
            body: value.body,
            timeout_ms: value.timeout_ms,
            max_response_bytes: value.max_response_bytes,
        }
    }
}

impl From<wit::HttpRequest> for api::HttpRequest {
    fn from(value: wit::HttpRequest) -> Self {
        Self {
            method: value.method.into(),
            url: value.url,
            headers: value
                .headers
                .into_iter()
                .map(|value| value.into())
                .collect(),
            body: value.body,
            timeout_ms: value.timeout_ms,
            max_response_bytes: value.max_response_bytes,
        }
    }
}

impl From<api::HttpResponse> for wit::HttpResponse {
    fn from(value: api::HttpResponse) -> Self {
        Self {
            status: value.status,
            headers: value
                .headers
                .into_iter()
                .map(|value| value.into())
                .collect(),
            body: value.body,
        }
    }
}

impl From<wit::HttpResponse> for api::HttpResponse {
    fn from(value: wit::HttpResponse) -> Self {
        Self {
            status: value.status,
            headers: value
                .headers
                .into_iter()
                .map(|value| value.into())
                .collect(),
            body: value.body,
        }
    }
}

impl From<api::HttpStreamRequest> for wit::HttpStreamRequest {
    fn from(value: api::HttpStreamRequest) -> Self {
        Self {
            method: value.method.into(),
            url: value.url,
            headers: value
                .headers
                .into_iter()
                .map(|value| value.into())
                .collect(),
            body: value.body,
            connect_timeout_ms: value.connect_timeout_ms,
            read_timeout_ms: value.read_timeout_ms,
            max_response_bytes: value.max_response_bytes,
        }
    }
}

impl From<wit::HttpStreamRequest> for api::HttpStreamRequest {
    fn from(value: wit::HttpStreamRequest) -> Self {
        Self {
            method: value.method.into(),
            url: value.url,
            headers: value
                .headers
                .into_iter()
                .map(|value| value.into())
                .collect(),
            body: value.body,
            connect_timeout_ms: value.connect_timeout_ms,
            read_timeout_ms: value.read_timeout_ms,
            max_response_bytes: value.max_response_bytes,
        }
    }
}

impl From<api::LogLevel> for wit::LogLevel {
    fn from(value: api::LogLevel) -> Self {
        match value {
            api::LogLevel::Trace => Self::Trace,
            api::LogLevel::Debug => Self::Debug,
            api::LogLevel::Info => Self::Info,
            api::LogLevel::Warn => Self::Warn,
            api::LogLevel::Error => Self::Error,
        }
    }
}

impl From<wit::LogLevel> for api::LogLevel {
    fn from(value: wit::LogLevel) -> Self {
        match value {
            wit::LogLevel::Trace => Self::Trace,
            wit::LogLevel::Debug => Self::Debug,
            wit::LogLevel::Info => Self::Info,
            wit::LogLevel::Warn => Self::Warn,
            wit::LogLevel::Error => Self::Error,
        }
    }
}

impl From<api::LogRecord> for wit::LogRecord {
    fn from(value: api::LogRecord) -> Self {
        Self {
            level: value.level.into(),
            target: value.target,
            message: value.message,
            fields: value.fields.into_iter().map(|value| value.into()).collect(),
        }
    }
}

impl From<wit::LogRecord> for api::LogRecord {
    fn from(value: wit::LogRecord) -> Self {
        Self {
            level: value.level.into(),
            target: value.target,
            message: value.message,
            fields: value.fields.into_iter().map(|value| value.into()).collect(),
        }
    }
}

impl From<api::StoredValue> for wit::StoredValue {
    fn from(value: api::StoredValue) -> Self {
        Self {
            revision: value.revision,
            bytes: value.bytes,
            expires_at_ms: value.expires_at_ms,
        }
    }
}

impl From<wit::StoredValue> for api::StoredValue {
    fn from(value: wit::StoredValue) -> Self {
        Self {
            revision: value.revision,
            bytes: value.bytes,
            expires_at_ms: value.expires_at_ms,
        }
    }
}

impl From<api::WriteCondition> for wit::WriteCondition {
    fn from(value: api::WriteCondition) -> Self {
        match value {
            api::WriteCondition::Any => Self::Any,
            api::WriteCondition::Absent => Self::Absent,
            api::WriteCondition::Revision(value) => Self::Revision(value),
        }
    }
}

impl From<wit::WriteCondition> for api::WriteCondition {
    fn from(value: wit::WriteCondition) -> Self {
        match value {
            wit::WriteCondition::Any => Self::Any,
            wit::WriteCondition::Absent => Self::Absent,
            wit::WriteCondition::Revision(value) => Self::Revision(value),
        }
    }
}

impl From<api::StorageWrite> for wit::StorageWrite {
    fn from(value: api::StorageWrite) -> Self {
        Self {
            key: value.key,
            bytes: value.bytes,
            condition: value.condition.into(),
            expires_at_ms: value.expires_at_ms,
        }
    }
}

impl From<wit::StorageWrite> for api::StorageWrite {
    fn from(value: wit::StorageWrite) -> Self {
        Self {
            key: value.key,
            bytes: value.bytes,
            condition: value.condition.into(),
            expires_at_ms: value.expires_at_ms,
        }
    }
}

impl From<api::StorageDelete> for wit::StorageDelete {
    fn from(value: api::StorageDelete) -> Self {
        Self {
            key: value.key,
            condition: value.condition.into(),
        }
    }
}

impl From<wit::StorageDelete> for api::StorageDelete {
    fn from(value: wit::StorageDelete) -> Self {
        Self {
            key: value.key,
            condition: value.condition.into(),
        }
    }
}

impl From<api::StoragePage> for wit::StoragePage {
    fn from(value: api::StoragePage) -> Self {
        Self {
            keys: value.keys,
            next_cursor: value.next_cursor,
        }
    }
}

impl From<wit::StoragePage> for api::StoragePage {
    fn from(value: wit::StoragePage) -> Self {
        Self {
            keys: value.keys,
            next_cursor: value.next_cursor,
        }
    }
}

impl From<api::CacheWrite> for wit::CacheWrite {
    fn from(value: api::CacheWrite) -> Self {
        Self {
            key: value.key,
            bytes: value.bytes,
            expires_at_ms: value.expires_at_ms,
        }
    }
}

impl From<wit::CacheWrite> for api::CacheWrite {
    fn from(value: wit::CacheWrite) -> Self {
        Self {
            key: value.key,
            bytes: value.bytes,
            expires_at_ms: value.expires_at_ms,
        }
    }
}

impl From<api::FileAccess> for wit::FileAccess {
    fn from(value: api::FileAccess) -> Self {
        match value {
            api::FileAccess::Read => Self::Read,
            api::FileAccess::ReadWrite => Self::ReadWrite,
        }
    }
}

impl From<wit::FileAccess> for api::FileAccess {
    fn from(value: wit::FileAccess) -> Self {
        match value {
            wit::FileAccess::Read => Self::Read,
            wit::FileAccess::ReadWrite => Self::ReadWrite,
        }
    }
}
