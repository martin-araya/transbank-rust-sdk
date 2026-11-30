//! Payloads JSON de petición para **Oneclick Mall** (`cl.transbank.webpay.oneclick.requests`).

use super::model::OneclickDetail;
use serde::{Deserialize, Serialize};

/// Payload para iniciar una inscripción Oneclick (`POST /inscriptions`).
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub struct InscriptionStartRequest {
    /// Identificador único del usuario en el comercio (sin espacios al borde, máx. 40).
    pub username: String,
    /// Correo electrónico del usuario (sin espacios al borde, máx. 100).
    pub email: String,
    /// URL de retorno posterior al formulario de inscripción (máx. 256).
    pub response_url: String,
}

/// Payload para eliminar una inscripción Oneclick (`DELETE /inscriptions`).
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub struct InscriptionDeleteRequest {
    /// Nombre de usuario registrado en la inscripción.
    pub username: String,
    /// Token `tbk_user` obtenido al confirmar la inscripción.
    pub tbk_user: String,
}

/// Payload para autorizar un cobro Oneclick Mall (`POST /transactions`).
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub struct TransactionAuthorizeRequest {
    /// Nombre de usuario del cliente inscrito (máx. 40).
    pub username: String,
    /// Identificador `tbk_user` de la tarjeta inscrita (máx. 40).
    pub tbk_user: String,
    /// Orden de compra padre (máx. 26).
    pub buy_order: String,
    /// Comercios hijos a cobrar en la transacción Mall.
    pub details: Vec<OneclickDetail>,
}

/// Payload para reversar o anular un cobro hijo Oneclick (`POST /transactions/{buyOrder}/refunds`).
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub struct MallTransactionRefundRequest {
    /// Código de comercio de la tienda hija (máx. 12).
    pub commerce_code: String,
    /// Orden de compra de la tienda hija (`detail_buy_order` en la API REST de Oneclick).
    pub detail_buy_order: String,
    /// Monto a reversar o anular.
    pub amount: f64,
}

/// Payload para consultar información BIN en Oneclick (`POST /bin_info`).
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub struct QueryBinRequest {
    /// Token `tbk_user` asociado a la inscripción consultada (máx. 40).
    pub tbk_user: String,
}
