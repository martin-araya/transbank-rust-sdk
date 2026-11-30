//! Implementación de cliente HTTP (`cl.transbank.util.HttpUtil`, `HttpUtilImpl`).
//!
//! Gestiona pools de conexiones reutilizables sobre `reqwest` + `rustls-tls`, redacción de
//! cabeceras sensibles en trazas `tracing` y decodificación estándar de errores API (`error_message` / `mensaje` / `message`).

use crate::common::api_constants;
use crate::exception::TransbankError;
use crate::webpay::exception::WebpayError;
use reqwest::header::{HeaderMap, HeaderName, HeaderValue, ACCEPT, CONTENT_TYPE};
use reqwest::Method;
use serde::de::DeserializeOwned;
use serde::Serialize;
use serde_json::Value;
use std::collections::BTreeMap;
use std::sync::OnceLock;
use std::time::Duration;

const ERROR_MESSAGE_KEY: &str = "error_message";
const ALT_ERROR_MESSAGE_KEY: &str = "mensaje";
const FALLBACK_ERROR_MESSAGE_KEY: &str = "message";

static DEFAULT_ASYNC_CLIENT: OnceLock<reqwest::Client> = OnceLock::new();

/// Métodos HTTP soportados por el cliente de Transbank (`HttpUtil.RequestMethod`).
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

/// Tipos de contenido soportados para cuerpos salientes (`HttpUtil.ContentType`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum ContentType {
    Json,
}

impl ContentType {
    /// Retorna la representación MIME del tipo de contenido (`"application/json"`).
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Json => "application/json",
        }
    }
}

/// Retorna una copia de las cabeceras con los secretos redactados para logging seguro.
///
/// Enmascara `Tbk-Api-Key-Secret` y `Authorization` con `"NOT DISPLAYED BY SECURITY REASON"`.
///
/// # Examples
/// ```rust
/// use std::collections::BTreeMap;
/// use transbank_rust_sdk::util::http::redact_headers;
///
/// let mut headers = BTreeMap::new();
/// headers.insert("Tbk-Api-Key-Id".into(), "597055555532".into());
/// headers.insert("Tbk-Api-Key-Secret".into(), "super-secreto".into());
/// let safe = redact_headers(&headers);
/// assert_eq!(safe["Tbk-Api-Key-Secret"], "NOT DISPLAYED BY SECURITY REASON");
/// ```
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

fn encode_optional<Req: Serialize + ?Sized>(
    request: Option<&Req>,
) -> Result<Option<String>, WebpayError> {
    request
        .map(|req| super::json::json_encode(req).map_err(WebpayError::from))
        .transpose()
}

/// Valida el código de estado HTTP y la convención de error JSON (`error_message`, `mensaje` o `message`).
///
/// # Errors
/// Retorna [`WebpayError`] cuando `status_code` está fuera de `200..300` o cuando un JSON `2xx`
/// incluye un campo `error_message` no nulo.
pub fn handle_response(status_code: u16, response_body: &str) -> Result<(), WebpayError> {
    let is_http_error = !(200..300).contains(&status_code);
    if is_http_error {
        let message = if response_body.trim().is_empty() {
            "Could not obtain a response message from Webpay API".to_string()
        } else if let Ok(Value::Object(map)) = serde_json::from_str::<Value>(response_body) {
            match map
                .get(ERROR_MESSAGE_KEY)
                .or_else(|| map.get(ALT_ERROR_MESSAGE_KEY))
                .or_else(|| map.get(FALLBACK_ERROR_MESSAGE_KEY))
            {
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

/// Cliente HTTP asíncrono equivalente a `HttpUtilImpl`, respaldado por un pool de conexiones compartido.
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
    /// Retorna un cliente que reutiliza el pool de conexiones global del SDK (`HttpUtilImpl.getInstance()`).
    pub fn new() -> Self {
        Self {
            client: DEFAULT_ASYNC_CLIENT
                .get_or_init(reqwest::Client::new)
                .clone(),
        }
    }

    /// Crea un cliente HTTP con un pool de conexiones aislado.
    pub fn fresh() -> Self {
        Self {
            client: reqwest::Client::new(),
        }
    }

    /// Envía una petición HTTP arbitraria retornando el cuerpo crudo (`None` si el body está vacío).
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

    /// Serializa `request` (si existe), ejecuta la petición HTTP y deserializa la respuesta JSON en `Resp`.
    pub async fn request_json<Req: Serialize + ?Sized, Resp: DeserializeOwned>(
        &self,
        url: &str,
        method: RequestMethod,
        request: Option<&Req>,
        headers: &BTreeMap<String, String>,
        timeout_ms: u64,
    ) -> Result<Option<Resp>, WebpayError> {
        let encoded = encode_optional(request)?;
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
        raw.map(|json| super::json::json_decode::<Resp>(&json).map_err(WebpayError::from))
            .transpose()
    }

    /// Serializa `request` (si existe), ejecuta la petición HTTP y decodifica un arreglo JSON en `Vec<Resp>`.
    pub async fn request_list<Req: Serialize + ?Sized, Resp: DeserializeOwned>(
        &self,
        url: &str,
        method: RequestMethod,
        request: Option<&Req>,
        headers: &BTreeMap<String, String>,
        timeout_ms: u64,
    ) -> Result<Vec<Resp>, WebpayError> {
        let encoded = encode_optional(request)?;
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

    static DEFAULT_BLOCKING_CLIENT: OnceLock<reqwest::blocking::Client> = OnceLock::new();

    /// Blocking HTTP client enabled via the `blocking` Cargo feature.
    #[derive(Debug, Clone)]
    pub struct BlockingHttpClient {
        client: reqwest::blocking::Client,
    }

    impl Default for BlockingHttpClient {
        fn default() -> Self {
            Self::new()
        }
    }

    impl BlockingHttpClient {
        /// Returns a blocking client sharing the SDK's default connection pool.
        pub fn new() -> Self {
            Self {
                client: DEFAULT_BLOCKING_CLIENT
                    .get_or_init(reqwest::blocking::Client::new)
                    .clone(),
            }
        }

        /// Creates a blocking client with an isolated connection pool.
        pub fn fresh() -> Self {
            Self {
                client: reqwest::blocking::Client::new(),
            }
        }

        /// Equivalente síncrono de [`HttpClient::request_raw`].
        pub fn request_raw(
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
                "Sending blocking Transbank HTTP request"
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
                .map_err(|e| WebpayError::from(TransbankError::Transport(e.to_string())))?;

            let status = response.status().as_u16();
            let text = response
                .text()
                .map_err(|e| WebpayError::from(TransbankError::Transport(e.to_string())))?;

            tracing::debug!(
                status_code = status,
                "Received blocking Transbank HTTP response"
            );
            handle_response(status, &text)?;
            if text.is_empty() {
                Ok(None)
            } else {
                Ok(Some(text))
            }
        }

        /// Equivalente síncrono de [`HttpClient::request_json`].
        pub fn request_json<Req: Serialize + ?Sized, Resp: DeserializeOwned>(
            &self,
            url: &str,
            method: RequestMethod,
            request: Option<&Req>,
            headers: &BTreeMap<String, String>,
            timeout_ms: u64,
        ) -> Result<Option<Resp>, WebpayError> {
            let encoded = encode_optional(request)?;
            let raw = self.request_raw(
                url,
                method,
                encoded.as_deref(),
                ContentType::Json,
                headers,
                timeout_ms,
            )?;
            raw.map(|json| crate::util::json::json_decode::<Resp>(&json).map_err(WebpayError::from))
                .transpose()
        }

        /// Equivalente síncrono de [`HttpClient::request_list`].
        pub fn request_list<Req: Serialize + ?Sized, Resp: DeserializeOwned>(
            &self,
            url: &str,
            method: RequestMethod,
            request: Option<&Req>,
            headers: &BTreeMap<String, String>,
            timeout_ms: u64,
        ) -> Result<Vec<Resp>, WebpayError> {
            let encoded = encode_optional(request)?;
            let raw = self.request_raw(
                url,
                method,
                encoded.as_deref(),
                ContentType::Json,
                headers,
                timeout_ms,
            )?;
            match raw {
                Some(json) => {
                    crate::util::json::json_decode_to_list::<Resp>(&json).map_err(WebpayError::from)
                }
                None => Ok(Vec::new()),
            }
        }
    }
}
