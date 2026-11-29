use std::fmt;
use std::time::Duration;

pub type Result<T> = std::result::Result<T, Error>;

#[derive(Debug, Clone)]
pub enum Error {
    InvalidArgument {
        message: String,
    },
    Denied {
        operation: &'static str,
        message: String,
    },
    Timeout {
        operation: &'static str,
        message: String,
    },
    RateLimited {
        operation: &'static str,
        retry_after: Option<Duration>,
        message: String,
    },
    HttpStatus {
        status: u16,
        message: String,
    },
    Json {
        message: String,
    },
    Host {
        operation: &'static str,
        message: String,
    },
}

impl Error {
    pub fn invalid_argument(message: impl Into<String>) -> Self {
        Self::InvalidArgument {
            message: message.into(),
        }
    }

    pub fn host(operation: &'static str, message: impl Into<String>) -> Self {
        let message = message.into();
        classify_host_error(operation, message)
    }

    pub fn is_denied(&self) -> bool {
        matches!(self, Self::Denied { .. })
    }

    pub fn is_timeout(&self) -> bool {
        matches!(self, Self::Timeout { .. })
    }

    pub fn is_rate_limited(&self) -> bool {
        matches!(self, Self::RateLimited { .. })
    }
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::InvalidArgument { message } => write!(f, "invalid argument: {message}"),
            Self::Denied { operation, message } => write!(f, "{operation}: denied: {message}"),
            Self::Timeout { operation, message } => write!(f, "{operation}: timeout: {message}"),
            Self::RateLimited {
                operation,
                retry_after,
                message,
            } => match retry_after {
                Some(d) => write!(
                    f,
                    "{operation}: rate limited (retry_after={}ms): {message}",
                    d.as_millis()
                ),
                None => write!(f, "{operation}: rate limited: {message}"),
            },
            Self::HttpStatus { status, message } => write!(f, "http status {status}: {message}"),
            Self::Json { message } => write!(f, "json error: {message}"),
            Self::Host { operation, message } => write!(f, "{operation}: {message}"),
        }
    }
}

impl std::error::Error for Error {}

fn classify_host_error(operation: &'static str, message: String) -> Error {
    let normalized = message.to_ascii_lowercase();

    if normalized.contains("is not allowed")
        || normalized.starts_with("host not allowed:")
        || normalized.starts_with("program not allowed:")
    {
        return Error::Denied { operation, message };
    }

    if normalized.contains("timed out") || normalized.contains("timeout") {
        return Error::Timeout { operation, message };
    }

    Error::Host { operation, message }
}
