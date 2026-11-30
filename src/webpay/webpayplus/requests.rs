//! Payloads JSON de petición para **Webpay Plus** (`cl.transbank.webpay.webpayplus.requests`).

use crate::model::MallDetail;
use serde::{Deserialize, Serialize};

/// Payload para crear una transacción Webpay Plus normal o diferida (`POST /transactions`).
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub struct TransactionCreateRequest {
    /// Orden de compra única del comercio (máx. 26 unidades UTF-16).
    pub buy_order: String,
    /// Identificador de sesión del comercio (máx. 61 unidades UTF-16).
    pub session_id: String,
    /// Monto de la transacción.
    pub amount: f64,
    /// URL de retorno al comercio luego del flujo en formulario Webpay (máx. 256 unidades UTF-16).
    pub return_url: String,
}

/// Payload para crear una transacción Webpay Plus Mall o Mall Diferida (`POST /transactions`).
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub struct MallTransactionCreateRequest {
    /// Orden de compra padre del comercio Mall (máx. 26 unidades UTF-16).
    pub buy_order: String,
    /// Identificador de sesión del comercio Mall (máx. 61 unidades UTF-16).
    pub session_id: String,
    /// URL de retorno al comercio luego del flujo en formulario Webpay (máx. 256 unidades UTF-16).
    pub return_url: String,
    /// Detalle de comercios hijos participantes en la transacción Mall.
    pub details: Vec<MallDetail>,
}
