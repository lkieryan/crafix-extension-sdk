use super::*;
use serde::{Serialize, de::DeserializeOwned};

pub struct HttpBody {
    inner: Option<wire::HttpBody>,
}
pub struct JsonResponse<T> {
    pub status: u16,
    pub headers: Vec<HttpHeader>,
    pub body: T,
}

impl HttpBody {
    pub fn read(&mut self, max_bytes: u32) -> ProviderResult<Option<Vec<u8>>> {
        self.inner
            .as_ref()
            .ok_or_else(|| invalid_data("HTTP body is closed"))?
            .read(max_bytes)
            .map_err(Into::into)
    }
    pub fn close(&mut self) -> ProviderResult<()> {
        self.inner
            .take()
            .map_or(Ok(()), |body| body.close().map_err(Into::into))
    }
}
impl Drop for HttpBody {
    fn drop(&mut self) {
        if let Err(error) = self.close() {
            report_cleanup_error("HTTP body", &error);
        }
    }
}
impl EncodedStream for HttpBody {
    fn read(&mut self, max_bytes: u32) -> ProviderResult<Option<Vec<u8>>> {
        HttpBody::read(self, max_bytes)
    }
    fn close(&mut self) -> ProviderResult<()> {
        HttpBody::close(self)
    }
}
pub fn http(request: HttpRequest) -> ProviderResult<HttpResponse> {
    let response: wire::HttpResponse = imported!(http(&request.into()))?;
    Ok(response.into())
}
pub fn http_open(request: HttpStreamRequest) -> ProviderResult<HttpStreamingResponse> {
    let response: wire::HttpStreamingResponse = imported!(http_open(&request.into()))?;
    Ok(HttpStreamingResponse {
        status: response.status,
        headers: response.headers.into_iter().map(Into::into).collect(),
        body: HttpBody {
            inner: Some(response.body),
        },
    })
}
pub fn with_json_body<T: Serialize>(
    mut request: HttpRequest,
    body: &T,
) -> ProviderResult<HttpRequest> {
    request.body = serde_json::to_vec(body)
        .map_err(|_| invalid_data("request body could not be serialized as JSON"))?;
    if !request
        .headers
        .iter()
        .any(|header| header.name.eq_ignore_ascii_case("content-type"))
    {
        request.headers.push(HttpHeader {
            name: "content-type".into(),
            value: "application/json".into(),
        });
    }
    Ok(request)
}
pub fn http_json<T: DeserializeOwned>(request: HttpRequest) -> ProviderResult<JsonResponse<T>> {
    let response = http(request)?;
    let body = serde_json::from_slice(&response.body)
        .map_err(|_| invalid_data("response body was not valid JSON"))?;
    Ok(JsonResponse {
        status: response.status,
        headers: response.headers,
        body,
    })
}
