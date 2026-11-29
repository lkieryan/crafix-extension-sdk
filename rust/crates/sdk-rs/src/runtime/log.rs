use crate::runtime::sys;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Level {
    Trace,
    Debug,
    Info,
    Warn,
    Error,
}

impl Level {
    fn to_host(self) -> sys::HostLogLevel {
        match self {
            Self::Trace => sys::HostLogLevel::Trace,
            Self::Debug => sys::HostLogLevel::Debug,
            Self::Info => sys::HostLogLevel::Info,
            Self::Warn => sys::HostLogLevel::Warn,
            Self::Error => sys::HostLogLevel::Error,
        }
    }
}

pub fn log(level: Level, message: impl AsRef<str>) {
    sys::host_log(level.to_host(), message.as_ref());
}

pub fn trace(message: impl AsRef<str>) {
    log(Level::Trace, message);
}

pub fn debug(message: impl AsRef<str>) {
    log(Level::Debug, message);
}

pub fn info(message: impl AsRef<str>) {
    log(Level::Info, message);
}

pub fn warn(message: impl AsRef<str>) {
    log(Level::Warn, message);
}

pub fn error(message: impl AsRef<str>) {
    log(Level::Error, message);
}
