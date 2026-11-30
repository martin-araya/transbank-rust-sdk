//! Shared Webpay options and common capture/refund requests (`cl.transbank.webpay.common`).

use crate::common::IntegrationType;
use crate::model::Options;
use serde::{Deserialize, Serialize};

/// Webpay configuration options (`WebpayOptions` in Java).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WebpayOptions(pub Options);

impl WebpayOptions {
    pub fn new(
        commerce_code: impl Into<String>,
        api_key: impl Into<String>,
        integration_type: IntegrationType,
    ) -> Self {
        Self(Options::new(commerce_code, api_key, integration_type))
    }

    pub fn with_timeout(
        commerce_code: impl Into<String>,
        api_key: impl Into<String>,
        integration_type: IntegrationType,
        timeout_ms: u64,
    ) -> Self {
        Self(Options::with_timeout(
            commerce_code,
            api_key,
            integration_type,
            timeout_ms,
        ))
    }

    pub fn as_options(&self) -> &Options {
        &self.0
    }

    pub fn with_base_url(mut self, base_url: impl Into<String>) -> Self {
        self.0 = self.0.with_base_url(base_url);
        self
    }
}

impl From<WebpayOptions> for Options {
    fn from(value: WebpayOptions) -> Self {
        value.0
    }
}

/// Request payload for capturing a Webpay Plus or FullTransaction transaction.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub struct TransactionCaptureRequest {
    pub buy_order: String,
    pub authorization_code: String,
    pub capture_amount: f64,
}

/// Request payload for refunding a Webpay Plus or FullTransaction transaction.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub struct TransactionRefundRequest {
    pub amount: f64,
}

/// Request payload for capturing a child transaction in Mall flows.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub struct MallTransactionCaptureRequest {
    pub commerce_code: String,
    pub buy_order: String,
    pub authorization_code: String,
    pub capture_amount: f64,
}

/// Request payload for refunding a child transaction in Webpay Plus Mall or FullTransaction Mall.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub struct MallTransactionRefundRequest {
    pub buy_order: String,
    pub commerce_code: String,
    pub amount: f64,
}
