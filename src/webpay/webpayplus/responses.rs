//! Webpay Plus response payloads (`cl.transbank.webpay.webpayplus.responses`).

use crate::model::{BaseRefundResponse, CardDetail};
use serde::{Deserialize, Serialize};

/// Response returned by `WebpayPlus.Transaction.create`.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub struct WebpayPlusTransactionCreateResponse {
    pub token: Option<String>,
    pub url: Option<String>,
}

/// Response returned by `WebpayPlus.Transaction.status`.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub struct WebpayPlusTransactionStatusResponse {
    pub vci: Option<String>,
    #[serde(default)]
    pub amount: f64,
    pub status: Option<String>,
    pub buy_order: Option<String>,
    pub session_id: Option<String>,
    pub card_detail: Option<CardDetail>,
    pub accounting_date: Option<String>,
    pub transaction_date: Option<String>,
    pub authorization_code: Option<String>,
    pub payment_type_code: Option<String>,
    #[serde(default)]
    pub response_code: i8,
    #[serde(default)]
    pub installments_amount: f64,
    #[serde(default)]
    pub installments_number: i8,
    #[serde(default)]
    pub balance: f64,
}

/// Response returned by `WebpayPlus.Transaction.commit`.
pub type WebpayPlusTransactionCommitResponse = WebpayPlusTransactionStatusResponse;

/// Response returned by `WebpayPlus.Transaction.refund`.
pub type WebpayPlusTransactionRefundResponse = BaseRefundResponse;

/// Response returned by `WebpayPlus.Transaction.capture`.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub struct WebpayPlusTransactionCaptureResponse {
    pub authorization_code: Option<String>,
    pub authorization_date: Option<String>,
    #[serde(default)]
    pub captured_amount: f64,
    #[serde(default)]
    pub response_code: i8,
}

/// Response returned by `WebpayPlus.MallTransaction.create`.
pub type WebpayPlusMallTransactionCreateResponse = WebpayPlusTransactionCreateResponse;

/// Response returned by `WebpayPlus.MallTransaction.refund`.
pub type WebpayPlusMallTransactionRefundResponse = WebpayPlusTransactionRefundResponse;

/// Response returned by `WebpayPlus.MallTransaction.capture`.
pub type WebpayPlusMallTransactionCaptureResponse = WebpayPlusTransactionCaptureResponse;

/// Response returned by `WebpayPlus.MallTransaction.status`.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub struct WebpayPlusMallTransactionStatusResponse {
    pub vci: Option<String>,
    pub buy_order: Option<String>,
    pub session_id: Option<String>,
    pub card_detail: Option<CardDetail>,
    pub accounting_date: Option<String>,
    pub transaction_date: Option<String>,
    #[serde(default)]
    pub details: Vec<WebpayPlusMallStatusDetail>,
}

/// Child commerce detail inside [`WebpayPlusMallTransactionStatusResponse`].
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub struct WebpayPlusMallStatusDetail {
    #[serde(default)]
    pub amount: f64,
    pub status: Option<String>,
    pub authorization_code: Option<String>,
    pub payment_type_code: Option<String>,
    #[serde(default)]
    pub response_code: i8,
    #[serde(default)]
    pub installments_amount: f64,
    #[serde(default)]
    pub installments_number: i8,
    pub commerce_code: Option<String>,
    pub buy_order: Option<String>,
    pub prepaid_balance: Option<f64>,
    pub balance: Option<f64>,
}

/// Response returned by `WebpayPlus.MallTransaction.commit`.
pub type WebpayPlusMallTransactionCommitResponse = WebpayPlusMallTransactionStatusResponse;
