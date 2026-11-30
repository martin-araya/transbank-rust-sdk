//! Payloads JSON de respuesta para **Transacción Completa Estándar Marca (`Webpay v1.4`)**.

use crate::model::CardDetail;
use crate::util::json::deserialize_null_default;
use serde::{Deserialize, Serialize};

/// Respuesta devuelta por [`crate::FullTransactionEstandarMarca::create`].
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub struct EstandarMarcaCreateResponse {
    /// Token de la transacción `v1.4` creada (64 caracteres).
    pub token: Option<String>,
}

/// Respuesta devuelta por [`crate::FullTransactionEstandarMarca::installments`].
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub struct EstandarMarcaInstallmentResponse {
    /// Valor calculado por cuota.
    #[serde(default, deserialize_with = "deserialize_null_default")]
    pub installments_amount: f64,
    /// Identificador de consulta utilizable en `commit`.
    pub id_query_installments: Option<i64>,
    /// Tipo de cuota (`"CC"` comercio, `"CE"` emisor).
    pub installment_type: Option<String>,
}

/// Detalle individual por tienda dentro de [`EstandarMarcaStatusResponse`].
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub struct EstandarMarcaStatusDetail {
    #[serde(default, deserialize_with = "deserialize_null_default")]
    pub amount: f64,
    pub status: Option<String>,
    pub sli: Option<String>,
    pub eci: Option<String>,
    pub authentication_value: Option<String>,
    /// Identificador de recurrencia asignado para flujos COF/MIT.
    pub recurrence_id: Option<String>,
    /// Identificador de transacción inicial (`tid`) reutilizable en cobros subsecuentes.
    pub tid: Option<String>,
    pub buy_order: Option<String>,
    pub session_id: Option<String>,
    pub authorization_code: Option<String>,
    pub payment_type_code: Option<String>,
    pub installment_type: Option<String>,
    /// Glosa de respuesta (acepta alias `"Glosa"`).
    #[serde(alias = "Glosa")]
    pub glosa: Option<String>,
    pub response_code_reference: Option<String>,
    #[serde(default, deserialize_with = "deserialize_null_default")]
    pub installments_number: i8,
    pub prepaid_balance: Option<f64>,
    #[serde(default, deserialize_with = "deserialize_null_default")]
    pub authentication_mode: i32,
}

/// Respuesta de estado o confirmación (`status` / `commit`) en `Webpay v1.4`.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub struct EstandarMarcaStatusResponse {
    #[serde(default, deserialize_with = "deserialize_null_default")]
    pub amount: f64,
    pub status: Option<String>,
    /// Orden de compra padre (acepta alias `"buyorder"`).
    #[serde(alias = "buyorder")]
    pub buy_order: Option<String>,
    pub card_detail: Option<CardDetail>,
    pub accounting_date: Option<String>,
    pub transaction_date: Option<String>,
    #[serde(default, deserialize_with = "deserialize_null_default")]
    pub details: Vec<EstandarMarcaStatusDetail>,
}

/// Respuesta devuelta por [`crate::FullTransactionEstandarMarca::commit`].
pub type EstandarMarcaCommitResponse = EstandarMarcaStatusResponse;

/// Respuesta devuelta por [`crate::FullTransactionEstandarMarca::refund`].
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub struct EstandarMarcaRefundResponse {
    #[serde(rename = "type")]
    pub refund_type: Option<String>,
    #[serde(default, deserialize_with = "deserialize_null_default")]
    pub balance: f64,
    #[serde(alias = "Glosa")]
    pub glosa: Option<String>,
    pub authorization_code: Option<String>,
    pub authorization_date: Option<String>,
    #[serde(default, deserialize_with = "deserialize_null_default")]
    pub nullified_amount: f64,
    pub response_code_reference: Option<String>,
}

/// Respuesta devuelta por [`crate::FullTransactionEstandarMarca::account_verify`] (`$0`).
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub struct AccountVerifyResponse {
    #[serde(alias = "cardnumber")]
    pub card_number: Option<String>,
    #[serde(alias = "responsecode")]
    pub response_code: Option<String>,
    #[serde(alias = "Glosa")]
    pub glosa: Option<String>,
    #[serde(alias = "fechahoraconsulta")]
    pub fecha_hora_consulta: Option<String>,
}
