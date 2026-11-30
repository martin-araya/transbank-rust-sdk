//! Despachador central de llamadas REST (`cl.transbank.util.WebpayApiResource`).
//!
//! Resuelve el host base a partir de [`IntegrationType`], construye las cabeceras de autenticación
//! según [`ProductKind`] (`Webpay` vs `Patpass`) y traduce respuestas de error HTTP o cuerpos vacíos
//! en [`WebpayError`] tipados con [`WebpayErrorKind`].

use super::http::{ContentType, HttpClient, RequestMethod};
use crate::common::{
    api_constants, get_patpass_integration_url, get_webpay_integration_url, IntegrationType,
};
use crate::exception::TransbankError;
use crate::model::Options;
use crate::patpass::model::PatpassOptions;
use crate::webpay::common::WebpayOptions;
use crate::webpay::exception::{WebpayError, WebpayErrorKind};
use serde::de::DeserializeOwned;
use serde::Serialize;
use std::collections::BTreeMap;

/// Distingue las convenciones de URL base y cabeceras HTTP entre productos Webpay y Patpass Comercio.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum ProductKind {
    /// Productos Webpay Plus, Oneclick Mall, Transacción Completa y Estándar Marca (`Tbk-Api-Key-*`).
    Webpay,
    /// Patpass Comercio (`Commercecode` + `Authorization`).
    Patpass,
}

/// Trait implementado por [`WebpayOptions`] y [`PatpassOptions`] para abstraer el despacho REST.
pub trait ApiOptions {
    /// Retorna las opciones base subyacentes.
    fn options(&self) -> &Options;
    /// Indica la familia de producto (`Webpay` o `Patpass`) para seleccionar host y cabeceras.
    fn product_kind(&self) -> ProductKind;
}

impl ApiOptions for WebpayOptions {
    fn options(&self) -> &Options {
        self.as_options()
    }

    fn product_kind(&self) -> ProductKind {
        ProductKind::Webpay
    }
}

impl ApiOptions for PatpassOptions {
    fn options(&self) -> &Options {
        self.as_options()
    }

    fn product_kind(&self) -> ProductKind {
        ProductKind::Patpass
    }
}

/// Construye las cabeceras de autenticación para peticiones REST Webpay (`Tbk-Api-Key-Id`, `Tbk-Api-Key-Secret`).
///
/// # Examples
/// ```rust
/// use transbank_rust_sdk::util::api_resource::build_headers;
/// use transbank_rust_sdk::{IntegrationType, Options};
///
/// let opts = Options::new("597055555532", "secret", IntegrationType::Test);
/// let headers = build_headers(Some(&opts));
/// assert_eq!(headers.get("Tbk-Api-Key-Id").map(String::as_str), Some("597055555532"));
/// ```
pub fn build_headers(options: Option<&Options>) -> BTreeMap<String, String> {
    let mut headers = BTreeMap::new();
    if let Some(opts) = options {
        headers.insert(
            api_constants::HEADER_COMMERCE_CODE_NAME.to_string(),
            opts.commerce_code.clone(),
        );
        headers.insert(
            api_constants::HEADER_API_KEY_NAME.to_string(),
            opts.api_key.clone(),
        );
    }
    headers
}

/// Construye las cabeceras de autenticación para peticiones REST Patpass Comercio (`Commercecode`, `Authorization`).
pub fn build_patpass_headers(options: Option<&Options>) -> BTreeMap<String, String> {
    let mut headers = BTreeMap::new();
    if let Some(opts) = options {
        headers.insert(
            api_constants::HEADER_PATPASS_COMMERCE_CODE_NAME.to_string(),
            opts.commerce_code.clone(),
        );
        headers.insert(
            api_constants::HEADER_PATPASS_API_KEY_NAME.to_string(),
            opts.api_key.clone(),
        );
    }
    headers
}

fn build_request_context(
    options: &Options,
    product: ProductKind,
) -> Result<(String, BTreeMap<String, String>), WebpayError> {
    let base_url = match &options.base_url {
        Some(custom) => custom.trim_end_matches('/').to_string(),
        None => {
            if options.integration_type == IntegrationType::Mock {
                return Err(WebpayError::from(TransbankError::Validation(
                    "IntegrationType::Mock requires Options::with_base_url(...)".into(),
                )));
            }
            match product {
                ProductKind::Webpay => {
                    get_webpay_integration_url(options.integration_type).to_string()
                }
                ProductKind::Patpass => {
                    get_patpass_integration_url(options.integration_type).to_string()
                }
            }
        }
    };
    let headers = match product {
        ProductKind::Webpay => build_headers(Some(options)),
        ProductKind::Patpass => build_patpass_headers(Some(options)),
    };
    Ok((base_url, headers))
}

fn prepare_dispatch(
    api_options: &dyn ApiOptions,
    endpoint: &str,
) -> Result<(String, BTreeMap<String, String>, u64), WebpayError> {
    let opts = api_options.options();
    let (base_url, headers) = build_request_context(opts, api_options.product_kind())?;
    let url = format!("{base_url}/{}", endpoint.trim_start_matches('/'));
    Ok((url, headers, opts.timeout_ms))
}

/// Executes a Transbank API request returning a single decoded response `Resp`.
pub async fn execute<Req: Serialize + ?Sized, Resp: DeserializeOwned>(
    client: &HttpClient,
    endpoint: &str,
    method: RequestMethod,
    request: Option<&Req>,
    api_options: &dyn ApiOptions,
) -> Result<Resp, WebpayError> {
    let (url, headers, timeout_ms) = prepare_dispatch(api_options, endpoint)?;
    let out = client
        .request_json::<Req, Resp>(&url, method, request, &headers, timeout_ms)
        .await?;
    out.ok_or_else(|| {
        WebpayError::from(TransbankError::Serialization("Empty response body".into()))
    })
}

/// Executes a Transbank API request that expects no response body (e.g. `204 No Content`).
pub async fn execute_no_content<Req: Serialize + ?Sized>(
    client: &HttpClient,
    endpoint: &str,
    method: RequestMethod,
    request: Option<&Req>,
    api_options: &dyn ApiOptions,
) -> Result<(), WebpayError> {
    let (url, headers, timeout_ms) = prepare_dispatch(api_options, endpoint)?;
    let encoded = request
        .map(|req| super::json::json_encode(req).map_err(WebpayError::from))
        .transpose()?;
    client
        .request_raw(
            &url,
            method,
            encoded.as_deref(),
            ContentType::Json,
            &headers,
            timeout_ms,
        )
        .await?;
    Ok(())
}

/// Executes a Transbank API request returning a JSON array decoded into `Vec<Resp>`.
pub async fn execute_to_list<Req: Serialize + ?Sized, Resp: DeserializeOwned>(
    client: &HttpClient,
    endpoint: &str,
    method: RequestMethod,
    request: Option<&Req>,
    api_options: &dyn ApiOptions,
) -> Result<Vec<Resp>, WebpayError> {
    let (url, headers, timeout_ms) = prepare_dispatch(api_options, endpoint)?;
    client
        .request_list::<Req, Resp>(&url, method, request, &headers, timeout_ms)
        .await
}

/// Executes a request and maps any error into the requested [`WebpayErrorKind`].
pub async fn execute_as<Req: Serialize + ?Sized, Resp: DeserializeOwned>(
    client: &HttpClient,
    endpoint: &str,
    method: RequestMethod,
    request: Option<&Req>,
    api_options: &dyn ApiOptions,
    kind: WebpayErrorKind,
) -> Result<Resp, WebpayError> {
    execute(client, endpoint, method, request, api_options)
        .await
        .map_err(|err| WebpayError::new(kind, err.source))
}

/// Executes a no-content request and maps any error into the requested [`WebpayErrorKind`].
pub async fn execute_no_content_as<Req: Serialize + ?Sized>(
    client: &HttpClient,
    endpoint: &str,
    method: RequestMethod,
    request: Option<&Req>,
    api_options: &dyn ApiOptions,
    kind: WebpayErrorKind,
) -> Result<(), WebpayError> {
    execute_no_content(client, endpoint, method, request, api_options)
        .await
        .map_err(|err| WebpayError::new(kind, err.source))
}

#[cfg(feature = "blocking")]
pub mod blocking {
    use super::*;
    use crate::util::http::blocking::BlockingHttpClient;

    /// Blocking equivalent of [`super::execute`].
    pub fn execute<Req: Serialize + ?Sized, Resp: DeserializeOwned>(
        client: &BlockingHttpClient,
        endpoint: &str,
        method: RequestMethod,
        request: Option<&Req>,
        api_options: &dyn ApiOptions,
    ) -> Result<Resp, WebpayError> {
        let (url, headers, timeout_ms) = prepare_dispatch(api_options, endpoint)?;
        let out = client.request_json::<Req, Resp>(&url, method, request, &headers, timeout_ms)?;
        out.ok_or_else(|| {
            WebpayError::from(TransbankError::Serialization("Empty response body".into()))
        })
    }

    /// Blocking equivalent of [`super::execute_no_content`].
    pub fn execute_no_content<Req: Serialize + ?Sized>(
        client: &BlockingHttpClient,
        endpoint: &str,
        method: RequestMethod,
        request: Option<&Req>,
        api_options: &dyn ApiOptions,
    ) -> Result<(), WebpayError> {
        let (url, headers, timeout_ms) = prepare_dispatch(api_options, endpoint)?;
        let encoded = request
            .map(|req| super::super::json::json_encode(req).map_err(WebpayError::from))
            .transpose()?;
        client.request_raw(
            &url,
            method,
            encoded.as_deref(),
            ContentType::Json,
            &headers,
            timeout_ms,
        )?;
        Ok(())
    }

    /// Blocking equivalent of [`super::execute_to_list`].
    pub fn execute_to_list<Req: Serialize + ?Sized, Resp: DeserializeOwned>(
        client: &BlockingHttpClient,
        endpoint: &str,
        method: RequestMethod,
        request: Option<&Req>,
        api_options: &dyn ApiOptions,
    ) -> Result<Vec<Resp>, WebpayError> {
        let (url, headers, timeout_ms) = prepare_dispatch(api_options, endpoint)?;
        client.request_list::<Req, Resp>(&url, method, request, &headers, timeout_ms)
    }

    /// Blocking equivalent of [`super::execute_as`].
    pub fn execute_as<Req: Serialize + ?Sized, Resp: DeserializeOwned>(
        client: &BlockingHttpClient,
        endpoint: &str,
        method: RequestMethod,
        request: Option<&Req>,
        api_options: &dyn ApiOptions,
        kind: WebpayErrorKind,
    ) -> Result<Resp, WebpayError> {
        execute(client, endpoint, method, request, api_options)
            .map_err(|err| WebpayError::new(kind, err.source))
    }

    /// Blocking equivalent of [`super::execute_no_content_as`].
    pub fn execute_no_content_as<Req: Serialize + ?Sized>(
        client: &BlockingHttpClient,
        endpoint: &str,
        method: RequestMethod,
        request: Option<&Req>,
        api_options: &dyn ApiOptions,
        kind: WebpayErrorKind,
    ) -> Result<(), WebpayError> {
        execute_no_content(client, endpoint, method, request, api_options)
            .map_err(|err| WebpayError::new(kind, err.source))
    }
}
