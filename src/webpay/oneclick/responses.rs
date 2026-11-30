//! Oneclick Mall response payloads (`cl.transbank.webpay.oneclick.responses`).

use crate::model::{BaseRefundResponse, CardDetail};
use serde::{Deserialize, Serialize};

/// Legacy/internal inscription start response (`InscriptionStartResponse`).
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub struct InscriptionStartResponse {
    pub token: Option<String>,
    pub url_webpay: Option<String>,
    pub error_message: Option<String>,
}

/// Response returned by `Oneclick.MallInscription.start`.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub struct OneclickMallInscriptionStartResponse {
    pub token: Option<String>,
    pub url_webpay: Option<String>,
}

/// Response returned by `Oneclick.MallInscription.finish`.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub struct OneclickMallInscriptionFinishResponse {
    #[serde(default)]
    pub response_code: i8,
    pub tbk_user: Option<String>,
    pub authorization_code: Option<String>,
    pub card_type: Option<String>,
    pub card_number: Option<String>,
}

/// Empty response returned by `Oneclick.MallInscription.delete`.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct OneclickMallInscriptionDeleteResponse {}

/// Response returned by `Oneclick.MallBinInfo.queryBin`.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub struct OneclickMallQueryBinResponse {
    pub bin_issuer: Option<String>,
    pub bin_payment_type: Option<String>,
    pub bin_brand: Option<String>,
}

/// Response returned by `Oneclick.MallTransaction.authorize`.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub struct OneclickMallTransactionAuthorizeResponse {
    pub transaction_date: Option<String>,
    pub accounting_date: Option<String>,
    pub card_detail: Option<CardDetail>,
    pub buy_order: Option<String>,
    #[serde(default)]
    pub details: Vec<OneclickAuthorizeDetail>,
}

/// Child commerce result inside [`OneclickMallTransactionAuthorizeResponse`].
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub struct OneclickAuthorizeDetail {
    #[serde(default)]
    pub amount: f64,
    pub status: Option<String>,
    pub authorization_code: Option<String>,
    pub payment_type_code: Option<String>,
    #[serde(default)]
    pub installments_number: i8,
    pub commerce_code: Option<String>,
    pub buy_order: Option<String>,
    #[serde(default)]
    pub response_code: i8,
    #[serde(default)]
    pub installments_amount: f64,
}

/// Response returned by `Oneclick.MallTransaction.status`.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub struct OneclickMallTransactionStatusResponse {
    pub buy_order: Option<String>,
    pub card_detail: Option<CardDetail>,
    pub accounting_date: Option<String>,
    pub transaction_date: Option<String>,
    #[serde(default)]
    pub details: Vec<OneclickStatusDetail>,
}

/// Child commerce result inside [`OneclickMallTransactionStatusResponse`].
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub struct OneclickStatusDetail {
    #[serde(default)]
    pub amount: f64,
    pub status: Option<String>,
    pub authorization_code: Option<String>,
    pub payment_type_code: Option<String>,
    #[serde(default)]
    pub response_code: i8,
    #[serde(default)]
    pub installments_number: i8,
    pub commerce_code: Option<String>,
    pub buy_order: Option<String>,
    pub balance: Option<f64>,
    #[serde(default)]
    pub installments_amount: f64,
}

/// Response returned by `Oneclick.MallTransaction.capture`.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub struct OneclickMallTransactionCaptureResponse {
    pub authorization_code: Option<String>,
    pub authorization_date: Option<String>,
    #[serde(default)]
    pub captured_amount: f64,
    #[serde(default)]
    pub response_code: i8,
}

/// Response returned by `Oneclick.MallTransaction.refund`.
pub type OneclickMallTransactionRefundResponse = BaseRefundResponse;
