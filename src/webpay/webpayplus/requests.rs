//! Webpay Plus request payloads (`cl.transbank.webpay.webpayplus.requests`).

use crate::model::MallDetail;
use serde::{Deserialize, Serialize};

/// Request payload for `WebpayPlus.Transaction.create`.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub struct TransactionCreateRequest {
    pub buy_order: String,
    pub session_id: String,
    pub amount: f64,
    pub return_url: String,
}

/// Request payload for `WebpayPlus.MallTransaction.create`.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub struct MallTransactionCreateRequest {
    pub buy_order: String,
    pub session_id: String,
    pub return_url: String,
    pub details: Vec<MallDetail>,
}
