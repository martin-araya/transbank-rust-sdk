//! Payloads JSON de respuesta para **Webpay Plus** (`cl.transbank.webpay.webpayplus.responses`).

use crate::model::{BaseRefundResponse, CardDetail};
use crate::util::json::deserialize_null_default;
use serde::{Deserialize, Serialize};

/// Respuesta al crear una transacción Webpay Plus (`Transaction::create`).
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub struct WebpayPlusTransactionCreateResponse {
    /// Token único de la sesión de pago (64 caracteres). Debe enviarse como `token_ws` hacia `url`.
    pub token: Option<String>,
    /// URL del formulario Webpay donde redirigir al tarjetahabiente vía POST.
    pub url: Option<String>,
}

/// Respuesta de confirmación (`commit`) o consulta de estado (`status`) en Webpay Plus Normal/Diferido.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub struct WebpayPlusTransactionStatusResponse {
    /// Resultado de autenticación 3DS (`TSY`, `TSN`, `TO`, `AB`, `U3`, etc.).
    pub vci: Option<String>,
    /// Monto de la transacción.
    #[serde(default, deserialize_with = "deserialize_null_default")]
    pub amount: f64,
    /// Estado de la transacción (`INITIALIZED`, `AUTHORIZED`, `REVERSED`, `FAILED`, `NULLIFIED`, `PARTIALLY_NULLIFIED`, `CAPTURED`).
    pub status: Option<String>,
    /// Orden de compra informada al crear la transacción.
    pub buy_order: Option<String>,
    /// Identificador de sesión del comercio.
    pub session_id: Option<String>,
    /// Datos enmascarados de la tarjeta utilizada.
    pub card_detail: Option<CardDetail>,
    /// Fecha contable (`MMdd`).
    pub accounting_date: Option<String>,
    /// Fecha y hora ISO-8601 de autorización.
    pub transaction_date: Option<String>,
    /// Código de autorización emitido por el banco emisor.
    pub authorization_code: Option<String>,
    /// Código del tipo de pago (`VD`, `VN`, `VC`, `SI`, `S2`, `NC`, `VP`).
    pub payment_type_code: Option<String>,
    /// Código de respuesta de autorización (`0` = transacción aprobada).
    #[serde(default, deserialize_with = "deserialize_null_default")]
    pub response_code: i8,
    /// Monto de cada cuota cuando aplica pago en cuotas.
    #[serde(default, deserialize_with = "deserialize_null_default")]
    pub installments_amount: f64,
    /// Cantidad de cuotas seleccionada.
    #[serde(default, deserialize_with = "deserialize_null_default")]
    pub installments_number: i8,
    /// Saldo remanente luego de anulaciones parciales o totales.
    #[serde(default, deserialize_with = "deserialize_null_default")]
    pub balance: f64,
}

/// Respuesta devuelta por [`crate::WebpayPlusTransaction::commit`].
pub type WebpayPlusTransactionCommitResponse = WebpayPlusTransactionStatusResponse;

/// Respuesta devuelta por [`crate::WebpayPlusTransaction::refund`].
pub type WebpayPlusTransactionRefundResponse = BaseRefundResponse;

/// Respuesta al capturar una transacción diferida Webpay Plus Normal o Mall (`capture`).
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub struct WebpayPlusTransactionCaptureResponse {
    /// Token de la transacción capturada (cuando la API lo retorna).
    #[serde(default)]
    pub token: Option<String>,
    /// Código de autorización de la captura.
    pub authorization_code: Option<String>,
    /// Fecha y hora ISO-8601 de la captura.
    pub authorization_date: Option<String>,
    /// Monto efectivamente capturado.
    #[serde(default, deserialize_with = "deserialize_null_default")]
    pub captured_amount: f64,
    /// Código de respuesta de autorización (`0` = captura aprobada).
    #[serde(default, deserialize_with = "deserialize_null_default")]
    pub response_code: i8,
}

/// Respuesta devuelta por [`crate::WebpayPlusMallTransaction::create`].
pub type WebpayPlusMallTransactionCreateResponse = WebpayPlusTransactionCreateResponse;

/// Respuesta devuelta por [`crate::WebpayPlusMallTransaction::refund`].
pub type WebpayPlusMallTransactionRefundResponse = WebpayPlusTransactionRefundResponse;

/// Respuesta devuelta por [`crate::WebpayPlusMallTransaction::capture`].
pub type WebpayPlusMallTransactionCaptureResponse = WebpayPlusTransactionCaptureResponse;

/// Respuesta de confirmación (`commit`) o estado (`status`) en Webpay Plus Mall.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub struct WebpayPlusMallTransactionStatusResponse {
    /// Resultado de autenticación 3DS (`vci`).
    pub vci: Option<String>,
    /// Orden de compra padre de la transacción Mall.
    pub buy_order: Option<String>,
    /// Identificador de sesión padre.
    pub session_id: Option<String>,
    /// Datos enmascarados de la tarjeta utilizada.
    pub card_detail: Option<CardDetail>,
    /// Fecha contable (`MMdd`).
    pub accounting_date: Option<String>,
    /// Fecha y hora ISO-8601 de la transacción.
    pub transaction_date: Option<String>,
    /// Resultados individuales por cada tienda hija incluida en el pago Mall.
    #[serde(default, deserialize_with = "deserialize_null_default")]
    pub details: Vec<WebpayPlusMallStatusDetail>,
}

/// Resultado individual de una tienda hija dentro de [`WebpayPlusMallTransactionStatusResponse`].
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub struct WebpayPlusMallStatusDetail {
    /// Monto de la orden hija.
    #[serde(default, deserialize_with = "deserialize_null_default")]
    pub amount: f64,
    /// Estado de esta orden hija (`AUTHORIZED`, `FAILED`, `NULLIFIED`, `CAPTURED`, etc.).
    pub status: Option<String>,
    /// Código de autorización de la tienda hija.
    pub authorization_code: Option<String>,
    /// Tipo de pago (`VD`, `VN`, `VC`, `NC`, etc.).
    pub payment_type_code: Option<String>,
    /// Código de respuesta de la tienda hija (`0` = aprobada).
    #[serde(default, deserialize_with = "deserialize_null_default")]
    pub response_code: i8,
    /// Monto de cuota para la tienda hija.
    #[serde(default, deserialize_with = "deserialize_null_default")]
    pub installments_amount: f64,
    /// Cantidad de cuotas para la tienda hija.
    #[serde(default, deserialize_with = "deserialize_null_default")]
    pub installments_number: i8,
    /// Código de comercio de la tienda hija.
    pub commerce_code: Option<String>,
    /// Orden de compra de la tienda hija.
    pub buy_order: Option<String>,
    /// Saldo prepago cuando aplica.
    pub prepaid_balance: Option<f64>,
    /// Saldo remanente luego de anulaciones parciales o totales.
    pub balance: Option<f64>,
}

/// Respuesta devuelta por [`crate::WebpayPlusMallTransaction::commit`].
pub type WebpayPlusMallTransactionCommitResponse = WebpayPlusMallTransactionStatusResponse;
