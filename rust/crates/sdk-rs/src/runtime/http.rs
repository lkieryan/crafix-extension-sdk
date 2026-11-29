use std::time::Duration;

use crate::runtime::error::{Error, Result};

pub use crate::runtime::sys::{HttpMethod, HttpRequest, HttpResponse};

const DEFAULT_TIMEOUT: Duration = Duration::from_millis(15_000);
const DEFAULT_MAX_RETRIES: u32 = 2;
const DEFAULT_INITIAL_BACKOFF: Duration = Duration::from_millis(200);
const DEFAULT_MAX_BACKOFF: Duration = Duration::from_millis(2_000);
const DEFAULT_MAX_RETRY_AFTER: Duration = Duration::from_secs(30);

#[derive(Debug, Clone)]
pub struct RetryPolicy {
    pub max_retries: u32,
    pub initial_backoff: Duration,
    pub max_backoff: Duration,
    pub respect_retry_after: bool,
    pub max_retry_after: Duration,
}

impl Default for RetryPolicy {
    fn default() -> Self {
        Self {
            max_retries: DEFAULT_MAX_RETRIES,
            initial_backoff: DEFAULT_INITIAL_BACKOFF,
            max_backoff: DEFAULT_MAX_BACKOFF,
            respect_retry_after: true,
            max_retry_after: DEFAULT_MAX_RETRY_AFTER,
        }
    }
}

impl RetryPolicy {
    fn backoff_for_attempt(&self, attempt: u32) -> Duration {
        let exp = 1u32 << attempt.min(30);
        let candidate = self.initial_backoff.saturating_mul(exp);
        candidate.min(self.max_backoff)
    }
}

#[derive(Debug, Clone)]
pub struct HttpClient {
    default_timeout: Duration,
    retry_policy: RetryPolicy,
}

impl Default for HttpClient {
    fn default() -> Self {
        Self {
            default_timeout: DEFAULT_TIMEOUT,
            retry_policy: RetryPolicy::default(),
        }
    }
}

impl HttpClient {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn with_default_timeout(mut self, timeout: Duration) -> Self {
        self.default_timeout = timeout;
        self
    }

    pub fn with_retry_policy(mut self, retry_policy: RetryPolicy) -> Self {
        self.retry_policy = retry_policy;
        self
    }

    pub fn request(&self) -> HttpRequestBuilder {
        HttpRequestBuilder::new()
    }

    pub fn get(&self, url: impl Into<String>) -> HttpRequestBuilder {
        HttpRequestBuilder::new().method(HttpMethod::Get).url(url)
    }

    pub fn send(&self, request: HttpRequest) -> Result<HttpResponse> {
        self.send_inner(request, true)
    }

    pub fn send_no_retry(&self, request: HttpRequest) -> Result<HttpResponse> {
        self.send_inner(request, false)
    }

    fn send_inner(&self, request: HttpRequest, allow_retry: bool) -> Result<HttpResponse> {
        let mut attempt: u32 = 0;
        let request = apply_default_timeout(request, self.default_timeout);

        loop {
            let resp = crate::runtime::sys::http_fetch(request.clone());
            let should_retry = allow_retry && attempt < self.retry_policy.max_retries;

            match resp {
                Ok(resp) => {
                    if should_retry && should_retry_status(&request, &resp) {
                        let delay = retry_delay_for_status(&resp, &self.retry_policy, attempt);
                        std::thread::sleep(delay);
                        attempt += 1;
                        continue;
                    }
                    return Ok(resp);
                }
                Err(message) => {
                    let err = Error::host("http_fetch", message);
                    if should_retry && should_retry_error(&request, &err) {
                        std::thread::sleep(self.retry_policy.backoff_for_attempt(attempt));
                        attempt += 1;
                        continue;
                    }
                    return Err(err);
                }
            }
        }
    }
}

fn apply_default_timeout(mut request: HttpRequest, default_timeout: Duration) -> HttpRequest {
    if request.timeout_ms.is_none() {
        let ms = default_timeout.as_millis().min(u32::MAX as u128) as u32;
        request.timeout_ms = Some(ms);
    }
    request
}

fn should_retry_status(request: &HttpRequest, response: &HttpResponse) -> bool {
    if !is_idempotent_method(request.method) {
        return false;
    }

    matches!(response.status, 429 | 500 | 502 | 503 | 504)
}

fn should_retry_error(request: &HttpRequest, error: &Error) -> bool {
    if !is_idempotent_method(request.method) {
        return false;
    }

    matches!(error, Error::Timeout { .. } | Error::Host { .. })
}

fn is_idempotent_method(method: HttpMethod) -> bool {
    matches!(
        method,
        HttpMethod::Get | HttpMethod::Head | HttpMethod::Options | HttpMethod::Propfind
    )
}

fn retry_delay_for_status(response: &HttpResponse, policy: &RetryPolicy, attempt: u32) -> Duration {
    if response.status == 429 && policy.respect_retry_after {
        if let Some(delay) = parse_retry_after(response) {
            return delay.min(policy.max_retry_after);
        }
    }

    policy.backoff_for_attempt(attempt)
}

fn parse_retry_after(response: &HttpResponse) -> Option<Duration> {
    let value = header_value(response, "retry-after")?;
    let secs: u64 = value.trim().parse().ok()?;
    Some(Duration::from_secs(secs))
}

fn header_value<'a>(response: &'a HttpResponse, name: &str) -> Option<&'a str> {
    response
        .headers
        .iter()
        .find(|(k, _)| k.eq_ignore_ascii_case(name))
        .map(|(_, v)| v.as_str())
}

#[derive(Clone, Debug)]
pub struct HttpRequestBuilder {
    method: Option<HttpMethod>,
    url: Option<String>,
    headers: Vec<(String, String)>,
    body: Option<Vec<u8>>,
    timeout_ms: Option<u32>,
}

impl Default for HttpRequestBuilder {
    fn default() -> Self {
        Self::new()
    }
}

impl HttpRequestBuilder {
    pub fn new() -> Self {
        Self {
            method: None,
            url: None,
            headers: Vec::new(),
            body: None,
            timeout_ms: None,
        }
    }

    pub fn method(mut self, method: HttpMethod) -> Self {
        self.method = Some(method);
        self
    }

    pub fn url(mut self, url: impl Into<String>) -> Self {
        self.url = Some(url.into());
        self
    }

    pub fn header(mut self, name: impl Into<String>, value: impl Into<String>) -> Self {
        self.headers.push((name.into(), value.into()));
        self
    }

    pub fn headers(mut self, headers: impl IntoIterator<Item = (String, String)>) -> Self {
        self.headers.extend(headers);
        self
    }

    pub fn bearer_auth(mut self, token: &str) -> Self {
        self.headers
            .push(("Authorization".to_string(), format!("Bearer {token}")));
        self
    }

    pub fn timeout_ms(mut self, timeout_ms: u32) -> Self {
        self.timeout_ms = Some(timeout_ms);
        self
    }

    pub fn timeout(mut self, timeout: Duration) -> Self {
        let ms = timeout.as_millis().min(u32::MAX as u128) as u32;
        self.timeout_ms = Some(ms);
        self
    }

    pub fn body_bytes(mut self, body: impl Into<Vec<u8>>) -> Self {
        self.body = Some(body.into());
        self
    }

    pub fn body_json<T: serde::Serialize>(mut self, value: &T) -> Result<Self> {
        let json = serde_json::to_vec(value).map_err(|e| Error::Json {
            message: format!("serialize request json failed: {e}"),
        })?;
        self.headers
            .push(("Content-Type".to_string(), "application/json".to_string()));
        self.body = Some(json);
        Ok(self)
    }

    pub fn build(self) -> Result<HttpRequest> {
        let method = self
            .method
            .ok_or_else(|| Error::invalid_argument("HttpRequest.method is not set"))?;
        let url = self
            .url
            .ok_or_else(|| Error::invalid_argument("HttpRequest.url is not set"))?;

        Ok(HttpRequest {
            method,
            url,
            headers: self.headers,
            body: self.body,
            timeout_ms: self.timeout_ms,
        })
    }

    pub fn send(self, client: &HttpClient) -> Result<HttpResponse> {
        client.send(self.build()?)
    }

    pub fn send_no_retry(self, client: &HttpClient) -> Result<HttpResponse> {
        client.send_no_retry(self.build()?)
    }
}

impl HttpRequest {
    pub fn builder() -> HttpRequestBuilder {
        HttpRequestBuilder::new()
    }

    pub fn fetch(&self) -> Result<HttpResponse> {
        HttpClient::default().send_no_retry(self.clone())
    }

    pub fn fetch_with(&self, client: &HttpClient) -> Result<HttpResponse> {
        client.send(self.clone())
    }
}

impl HttpResponse {
    pub fn header(&self, name: &str) -> Option<&str> {
        header_value(self, name)
    }

    pub fn text_lossy(&self) -> String {
        String::from_utf8_lossy(&self.body).into_owned()
    }

    pub fn json<T: serde::de::DeserializeOwned>(&self) -> Result<T> {
        serde_json::from_slice(&self.body).map_err(|e| Error::Json {
            message: format!("decode response json failed: {e}"),
        })
    }

    pub fn error_for_status(self) -> Result<Self> {
        if (200..=299).contains(&self.status) {
            return Ok(self);
        }

        let body_preview = if self.body.is_empty() {
            "<empty>".to_string()
        } else {
            let text = String::from_utf8_lossy(&self.body);
            let trimmed = text.trim();
            if trimmed.is_empty() {
                "<non-utf8 or whitespace>".to_string()
            } else {
                trimmed.chars().take(512).collect()
            }
        };

        Err(Error::HttpStatus {
            status: self.status,
            message: body_preview,
        })
    }
}
