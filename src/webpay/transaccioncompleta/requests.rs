//! Transacción Completa request payloads (`cl.transbank.webpay.transaccioncompleta.requests`).

use super::model::MallCommitDetail;
use crate::model::MallDetail;
use serde::{Deserialize, Serialize};

/// Request payload for `FullTransaction.create`.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub struct TransactionCreateRequest {
    pub buy_order: String,
    pub session_id: String,
    pub amount: f64,
    pub card_number: String,
    pub cvv: i16,
    pub card_expiration_date: String,
}

/// Request payload for `FullTransaction.installments`.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub struct TransactionInstallmentsRequest {
    pub installments_number: i8,
}

/// Request payload for `FullTransaction.commit`.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub struct TransactionCommitRequest {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub id_query_installments: Option<i64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub deferred_period_index: Option<i8>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub grace_period: Option<bool>,
}

/// Request payload for `MallFullTransaction.create` (`cvv` optional for sin-CVV flows).
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub struct MallFullTransactionCreateRequest {
    pub buy_order: String,
    pub session_id: String,
    pub card_number: String,
    pub card_expiration_date: String,
    pub details: Vec<MallDetail>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub cvv: Option<i16>,
}

/// Request payload for `MallFullTransaction.installments`.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub struct MallFullTransactionInstallmentsRequest {
    pub commerce_code: String,
    pub buy_order: String,
    pub installments_number: i8,
}

/// Request payload for `MallFullTransaction.commit`.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub struct MallFullTransactionCommitRequest {
    pub details: Vec<MallCommitDetail>,
}
