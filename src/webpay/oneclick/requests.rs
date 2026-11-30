//! Oneclick Mall request payloads (`cl.transbank.webpay.oneclick.requests`).

use super::model::OneclickDetail;
use serde::{Deserialize, Serialize};

/// Request payload for `Oneclick.MallInscription.start`.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub struct InscriptionStartRequest {
    pub username: String,
    pub email: String,
    pub response_url: String,
}

/// Request payload for `Oneclick.MallInscription.delete`.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub struct InscriptionDeleteRequest {
    pub username: String,
    pub tbk_user: String,
}

/// Request payload for `Oneclick.MallTransaction.authorize`.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub struct TransactionAuthorizeRequest {
    pub username: String,
    pub tbk_user: String,
    pub buy_order: String,
    pub details: Vec<OneclickDetail>,
}

/// Request payload for `Oneclick.MallTransaction.refund`.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub struct MallTransactionRefundRequest {
    pub commerce_code: String,
    pub detail_buy_order: String,
    pub amount: f64,
}

/// Request payload for `Oneclick.MallBinInfo.queryBin`.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub struct QueryBinRequest {
    pub tbk_user: String,
}
