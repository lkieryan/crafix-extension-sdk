use std::time::Duration;

use crate::runtime::error::{Error, Result};
use crate::runtime::sys::ProcessExecRequest;
pub use crate::runtime::sys::ProcessExecResponse;

const DEFAULT_TIMEOUT: Duration = Duration::from_millis(30_000);

#[derive(Debug, Clone)]
pub struct Command {
    program: String,
    args: Vec<String>,
    env: Vec<(String, String)>,
    stdin: Option<Vec<u8>>,
    timeout: Option<Duration>,
    max_output_bytes: Option<u64>,
    current_dir: Option<String>,
}

impl Command {
    pub fn new(program: impl Into<String>) -> Self {
        Self {
            program: program.into(),
            args: Vec::new(),
            env: Vec::new(),
            stdin: None,
            timeout: None,
            max_output_bytes: None,
            current_dir: None,
        }
    }

    pub fn arg(mut self, arg: impl Into<String>) -> Self {
        self.args.push(arg.into());
        self
    }

    pub fn args(mut self, args: impl IntoIterator<Item = impl Into<String>>) -> Self {
        self.args.extend(args.into_iter().map(Into::into));
        self
    }

    pub fn env(mut self, key: impl Into<String>, value: impl Into<String>) -> Self {
        self.env.push((key.into(), value.into()));
        self
    }

    pub fn envs(
        mut self,
        envs: impl IntoIterator<Item = (impl Into<String>, impl Into<String>)>,
    ) -> Self {
        self.env
            .extend(envs.into_iter().map(|(k, v)| (k.into(), v.into())));
        self
    }

    pub fn stdin_bytes(mut self, bytes: impl Into<Vec<u8>>) -> Self {
        self.stdin = Some(bytes.into());
        self
    }

    pub fn stdin_string(mut self, text: impl Into<String>) -> Self {
        self.stdin = Some(text.into().into_bytes());
        self
    }

    pub fn timeout(mut self, timeout: Duration) -> Self {
        self.timeout = Some(timeout);
        self
    }

    pub fn max_output_bytes(mut self, max_output_bytes: u64) -> Self {
        self.max_output_bytes = Some(max_output_bytes);
        self
    }

    pub fn current_dir(mut self, current_dir: impl Into<String>) -> Self {
        self.current_dir = Some(current_dir.into());
        self
    }

    pub fn output(self) -> Result<ProcessExecResponse> {
        let program = normalize_program_path(&self.program)?;
        let current_dir = self
            .current_dir
            .as_deref()
            .map(normalize_dir_path)
            .transpose()?;

        let timeout_ms = self
            .timeout
            .unwrap_or(DEFAULT_TIMEOUT)
            .as_millis()
            .min(u32::MAX as u128) as u32;

        let request = ProcessExecRequest {
            program,
            args: self.args,
            env: self.env,
            stdin: self.stdin,
            timeout_ms: Some(timeout_ms),
            max_output_bytes: self.max_output_bytes,
            current_dir,
        };

        crate::runtime::sys::process_exec(request).map_err(|e| Error::host("process_exec", e))
    }
}

fn normalize_program_path(raw: &str) -> Result<String> {
    let raw = raw.trim();
    if raw.is_empty() {
        return Err(Error::invalid_argument("missing program"));
    }

    let raw = raw.replace('\\', "/");

    if raw == "*" || raw.ends_with("/*") || raw.contains('*') {
        return Err(Error::invalid_argument(
            "program must be an exact relative path (wildcards not allowed in requests)",
        ));
    }

    if raw.starts_with('/') {
        return Err(Error::invalid_argument("program must be relative"));
    }
    if raw.contains(':') {
        return Err(Error::invalid_argument("program must not contain ':'"));
    }
    if raw.chars().any(|c| c.is_whitespace()) {
        return Err(Error::invalid_argument(
            "program must not contain whitespace",
        ));
    }

    for part in raw.split('/') {
        if part.is_empty() || part == "." || part == ".." {
            return Err(Error::invalid_argument(
                "program contains forbidden path component",
            ));
        }
    }

    Ok(raw)
}

fn normalize_dir_path(raw: &str) -> Result<String> {
    let raw = raw.trim();
    if raw.is_empty() {
        return Err(Error::invalid_argument("current_dir must not be empty"));
    }

    let raw = raw.replace('\\', "/");

    if raw == "." {
        return Ok(".".to_string());
    }

    if raw.starts_with('/') {
        return Err(Error::invalid_argument("current_dir must be relative"));
    }
    if raw.contains(':') {
        return Err(Error::invalid_argument("current_dir must not contain ':'"));
    }

    for part in raw.split('/') {
        if part.is_empty() || part == ".." {
            return Err(Error::invalid_argument(
                "current_dir contains forbidden path component",
            ));
        }
    }

    Ok(raw)
}
