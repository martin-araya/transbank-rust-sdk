//! Payloads JSON de petición para **Transacción Completa `v1.2`** (`cl.transbank.webpay.transaccioncompleta.requests`).

use super::model::MallCommitDetail;
use crate::model::MallDetail;
use serde::{Deserialize, Serialize};

/// Payload para `FullTransaction::create` y `create_without_cvv` (`POST /transactions`).
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub struct TransactionCreateRequest {
    pub buy_order: String,
    pub session_id: String,
    pub amount: f64,
    pub card_number: String,
    /// Código CVV opcional (omitido cuando es `None` para comercios Sin CVV).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub cvv: Option<i16>,
    pub card_expiration_date: String,
}

/// Payload para `FullTransaction::installments` (`POST /transactions/{token}/installments`).
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub struct TransactionInstallmentsRequest {
    pub installments_number: i8,
}

/// Payload para `FullTransaction::commit` (`PUT /transactions/{token}`).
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

/// Payload para `MallFullTransaction::create` (`POST /transactions`).
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub struct MallFullTransactionCreateRequest {
    pub buy_order: String,
    pub session_id: String,
    pub card_number: String,
    pub card_expiration_date: String,
    pub details: Vec<MallDetail>,
    /// Código CVV opcional (`None` en comercios Mall Sin CVV).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub cvv: Option<i16>,
}

/// Payload unitario para consultar cuotas de una tienda hija en `MallFullTransaction::installments`.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub struct MallFullTransactionInstallmentsRequest {
    pub commerce_code: String,
    pub buy_order: String,
    pub installments_number: i8,
}

/// Payload para confirmar tiendas hijas en `MallFullTransaction::commit` (`PUT /transactions/{token}`).
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub struct MallFullTransactionCommitRequest {
    pub details: Vec<MallCommitDetail>,
}
