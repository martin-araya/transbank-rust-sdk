//! HTTP client implementation (`cl.transbank.util.HttpUtil`, `HttpUtilImpl`).

use crate::common::api_constants;
use crate::exception::TransbankError;
use crate::webpay::exception::WebpayError;
use reqwest::header::{HeaderMap, HeaderName, HeaderValue, ACCEPT, CONTENT_TYPE};
use reqwest::Method;
use serde::de::DeserializeOwned;
use serde::Serialize;
use serde_json::Value;
use std::collections::BTreeMap;
use std::time::Duration;

const ERROR_MESSAGE_KEY: &str = "error_message";

/// Supported HTTP request methods (`HttpUtil.RequestMethod`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum RequestMethod {
    Get,
    Post,
    Delete,
    Put,
}

impl From<RequestMethod> for Method {
    fn from(method: RequestMethod) -> Self {
        match method {
            RequestMethod::Get => Method::GET,
            RequestMethod::Post => Method::POST,
            RequestMethod::Delete => Method::DELETE,
            RequestMethod::Put => Method::PUT,
        }
    }
}

/// Supported content types (`HttpUtil.ContentType`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum ContentType {
    Json,
}

impl ContentType {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Json => "application/json",
        }
    }
}

/// Returns a redacted copy of request headers for safe debug logging.
pub fn redact_headers(headers: &BTreeMap<String, String>) -> BTreeMap<String, String> {
    headers
        .iter()
        .filter(|(k, _)| !k.trim().is_empty())
        .map(|(k, v)| {
            let redacted = if k.eq_ignore_ascii_case(api_constants::HEADER_API_KEY_NAME)
                || k.eq_ignore_ascii_case(api_constants::HEADER_PATPASS_API_KEY_NAME)
            {
                "NOT DISPLAYED BY SECURITY REASON".to_string()
            } else {
                v.clone()
            };
            (k.clone(), redacted)
        })
        .collect()
}

fn build_header_map(
    method: RequestMethod,
    content_type: ContentType,
    headers: &BTreeMap<String, String>,
) -> Result<HeaderMap, WebpayError> {
    let mut map = HeaderMap::new();
    if method != RequestMethod::Get {
        map.insert(
            HeaderName::from_static("accept-charset"),
            HeaderValue::from_static("UTF-8"),
        );
        map.insert(ACCEPT, HeaderValue::from_static("application/json"));
        let ct = format!("{};charset=utf-8", content_type.as_str());
        let ct_val = HeaderValue::from_str(&ct)
            .map_err(|e| WebpayError::from(TransbankError::Transport(e.to_string())))?;
        map.insert(CONTENT_TYPE, ct_val);
    }

    for (key, value) in headers {
        if key.trim().is_empty() {
            continue;
        }
        let name = HeaderName::from_bytes(key.as_bytes())
            .map_err(|e| WebpayError::from(TransbankError::Transport(e.to_string())))?;
        let val = HeaderValue::from_str(value)
            .map_err(|e| WebpayError::from(TransbankError::Transport(e.to_string())))?;
        map.insert(name, val);
    }

    Ok(map)
}

fn format_get_url(url: &str, query: Option<&str>) -> String {
    match query.map(str::trim).filter(|q| !q.is_empty()) {
        Some(q) => {
            let separator = if url.contains('?') { '&' } else { '?' };
            format!("{url}{separator}{q}")
        }
        None => url.to_string(),
    }
}

/// Validates HTTP status and Transbank's JSON `error_message` convention (`HttpUtilImpl.handleResponse`).
pub fn handle_response(status_code: u16, response_body: &str) -> Result<(), WebpayError> {
    let is_http_error = !(200..300).contains(&status_code);
    if is_http_error {
        let message = if response_body.trim().is_empty() {
            "Could not obtain a response message from Webpay API".to_string()
        } else if let Ok(Value::Object(map)) = serde_json::from_str::<Value>(response_body) {
            match map.get(ERROR_MESSAGE_KEY) {
                Some(Value::String(s)) => s.clone(),
                Some(other) if !other.is_null() => other.to_string(),
                _ => "Unspecified message by Webpay API".to_string(),
            }
        } else {
            "Unspecified message by Webpay API".to_string()
        };
        return Err(WebpayError::http_api(i32::from(status_code), message));
    }

    let trimmed = response_body.trim();
    if !trimmed.is_empty() && !trimmed.starts_with('[') {
        if let Ok(Value::Object(map)) = serde_json::from_str::<Value>(trimmed) {
            if let Some(err_val) = map.get(ERROR_MESSAGE_KEY) {
                if !err_val.is_null() {
                    let message = match err_val {
                        Value::String(s) => s.clone(),
                        other => other.to_string(),
                    };
                    return Err(WebpayError::from(TransbankError::with_message(message)));
                }
            }
        }
    }

    Ok(())
}

/// Async HTTP client matching `HttpUtilImpl` semantics.
#[derive(Debug, Clone)]
pub struct HttpClient {
    client: reqwest::Client,
}

impl Default for HttpClient {
    fn default() -> Self {
        Self::new()
    }
}

impl HttpClient {
    pub fn new() -> Self {
        Self {
            client: reqwest::Client::new(),
        }
    }

    pub async fn request_raw(
        &self,
        url: &str,
        method: RequestMethod,
        body: Option<&str>,
        content_type: ContentType,
        headers: &BTreeMap<String, String>,
        timeout_ms: u64,
    ) -> Result<Option<String>, WebpayError> {
        let safe_headers = redact_headers(headers);
        tracing::debug!(
            url = %url,
            method = ?method,
            headers = ?safe_headers,
            "Sending Transbank HTTP request"
        );

        let header_map = build_header_map(method, content_type, headers)?;
        let target_url = if method == RequestMethod::Get {
            format_get_url(url, body)
        } else {
            url.to_string()
        };

        let mut builder = self
            .client
            .request(Method::from(method), &target_url)
            .headers(header_map)
            .timeout(Duration::from_millis(timeout_ms));

        if method != RequestMethod::Get {
            if let Some(payload) = body {
                builder = builder.body(payload.to_owned());
            }
        }

        let response = builder
            .send()
            .await
            .map_err(|e| WebpayError::from(TransbankError::Transport(e.to_string())))?;

        let status = response.status().as_u16();
        let text = response
            .text()
            .await
            .map_err(|e| WebpayError::from(TransbankError::Transport(e.to_string())))?;

        tracing::debug!(status_code = status, "Received Transbank HTTP response");
        handle_response(status, &text)?;

        if text.is_empty() {
            Ok(None)
        } else {
            Ok(Some(text))
        }
    }

    pub async fn request_json<Req: Serialize + ?Sized, Resp: DeserializeOwned>(
        &self,
        url: &str,
        method: RequestMethod,
        request: Option<&Req>,
        headers: &BTreeMap<String, String>,
        timeout_ms: u64,
    ) -> Result<Option<Resp>, WebpayError> {
        let encoded = match request {
            Some(req) => Some(super::json::json_encode(req).map_err(WebpayError::from)?),
            None => None,
        };
        let raw = self
            .request_raw(
                url,
                method,
                encoded.as_deref(),
                ContentType::Json,
                headers,
                timeout_ms,
            )
            .await?;
        match raw {
            Some(json) => super::json::json_decode::<Resp>(&json)
                .map(Some)
                .map_err(WebpayError::from),
            None => Ok(None),
        }
    }

    pub async fn request_list<Req: Serialize + ?Sized, Resp: DeserializeOwned>(
        &self,
        url: &str,
        method: RequestMethod,
        request: Option<&Req>,
        headers: &BTreeMap<String, String>,
        timeout_ms: u64,
    ) -> Result<Vec<Resp>, WebpayError> {
        let encoded = match request {
            Some(req) => Some(super::json::json_encode(req).map_err(WebpayError::from)?),
            None => None,
        };
        let raw = self
            .request_raw(
                url,
                method,
                encoded.as_deref(),
                ContentType::Json,
                headers,
                timeout_ms,
            )
            .await?;
        match raw {
            Some(json) => {
                super::json::json_decode_to_list::<Resp>(&json).map_err(WebpayError::from)
            }
            None => Ok(Vec::new()),
        }
    }
}

#[cfg(feature = "blocking")]
pub mod blocking {
    use super::*;

    /// Blocking HTTP client enabled via the `blocking` Cargo feature.
    #[derive(Debug, Clone, Default)]
    pub struct BlockingHttpClient {
        client: reqwest::blocking::Client,
    }

    impl BlockingHttpClient {
        pub fn new() -> Self {
            Self::default()
        }

        pub fn request_raw(
            &self,
            url: &str,
            method: RequestMethod,
            body: Option<&str>,
            content_type: ContentType,
            headers: &BTreeMap<String, String>,
            timeout_ms: u64,
        ) -> Result<Option<String>, WebpayError> {
            let header_map = build_header_map(method, content_type, headers)?;
            let target_url = if method == RequestMethod::Get {
                format_get_url(url, body)
            } else {
                url.to_string()
            };

            let mut builder = self
                .client
                .request(Method::from(method), &target_url)
                .headers(header_map)
                .timeout(Duration::from_millis(timeout_ms));

            if method != RequestMethod::Get {
                if let Some(payload) = body {
                    builder = builder.body(payload.to_owned());
                }
            }

            let response = builder
                .send()
                .map_err(|e| WebpayError::from(TransbankError::Transport(e.to_string())))?;

            let status = response.status().as_u16();
            let text = response
                .text()
                .map_err(|e| WebpayError::from(TransbankError::Transport(e.to_string())))?;

            handle_response(status, &text)?;
            if text.is_empty() {
                Ok(None)
            } else {
                Ok(Some(text))
            }
        }
    }
}
