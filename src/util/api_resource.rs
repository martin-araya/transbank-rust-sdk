//! Central API dispatcher (`cl.transbank.util.WebpayApiResource`).

use super::http::{HttpClient, RequestMethod};
use crate::common::{api_constants, get_patpass_integration_url, get_webpay_integration_url};
use crate::exception::TransbankError;
use crate::model::Options;
use crate::patpass::model::PatpassOptions;
use crate::webpay::common::WebpayOptions;
use crate::webpay::exception::{WebpayError, WebpayErrorKind};
use serde::de::DeserializeOwned;
use serde::Serialize;
use std::collections::BTreeMap;

/// Distinguishes Webpay vs Patpass base URL and header conventions (`instanceof WebpayOptions`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum ProductKind {
    Webpay,
    Patpass,
}

/// Trait implemented by [`WebpayOptions`], [`PatpassOptions`], and explicit `(Options, ProductKind)` pairs.
pub trait ApiOptions {
    fn options(&self) -> &Options;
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

/// Builds the authentication headers for Webpay REST requests.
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

/// Builds the authentication headers for Patpass Comercio REST requests.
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
) -> (String, BTreeMap<String, String>) {
    let base_url = match &options.base_url {
        Some(custom) => custom.trim_end_matches('/').to_string(),
        None => match product {
            ProductKind::Webpay => get_webpay_integration_url(options.integration_type).to_string(),
            ProductKind::Patpass => {
                get_patpass_integration_url(options.integration_type).to_string()
            }
        },
    };
    let headers = match product {
        ProductKind::Webpay => build_headers(Some(options)),
        ProductKind::Patpass => build_patpass_headers(Some(options)),
    };
    (base_url, headers)
}

/// Executes a Transbank API request returning a single decoded response `Resp`.
pub async fn execute<Req: Serialize + ?Sized, Resp: DeserializeOwned>(
    client: &HttpClient,
    endpoint: &str,
    method: RequestMethod,
    request: Option<&Req>,
    api_options: &dyn ApiOptions,
) -> Result<Resp, WebpayError> {
    let opts = api_options.options();
    let (base_url, headers) = build_request_context(opts, api_options.product_kind());
    let url = format!("{base_url}/{}", endpoint.trim_start_matches('/'));
    let out = client
        .request_json::<Req, Resp>(&url, method, request, &headers, opts.timeout_ms)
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
    let opts = api_options.options();
    let (base_url, headers) = build_request_context(opts, api_options.product_kind());
    let url = format!("{base_url}/{}", endpoint.trim_start_matches('/'));
    let encoded = match request {
        Some(req) => Some(super::json::json_encode(req).map_err(WebpayError::from)?),
        None => None,
    };
    client
        .request_raw(
            &url,
            method,
            encoded.as_deref(),
            super::http::ContentType::Json,
            &headers,
            opts.timeout_ms,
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
    let opts = api_options.options();
    let (base_url, headers) = build_request_context(opts, api_options.product_kind());
    let url = format!("{base_url}/{}", endpoint.trim_start_matches('/'));
    client
        .request_list::<Req, Resp>(&url, method, request, &headers, opts.timeout_ms)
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
