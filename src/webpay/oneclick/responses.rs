//! Payloads JSON de respuesta para **Oneclick Mall** (`cl.transbank.webpay.oneclick.responses`).

use crate::model::CardDetail;
use crate::util::json::{deserialize_null_default, deserialize_optional_string_or_number};
use serde::{Deserialize, Serialize};

/// Respuesta interna/legada de inicio de inscripción (`InscriptionStartResponse`).
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub struct InscriptionStartResponse {
    pub token: Option<String>,
    pub url_webpay: Option<String>,
    pub error_message: Option<String>,
}

/// Respuesta devuelta por [`crate::OneclickMallInscription::start`].
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub struct OneclickMallInscriptionStartResponse {
    /// Token de inscripción (64 caracteres) que debe enviarse como `TBK_TOKEN` hacia `url_webpay`.
    pub token: Option<String>,
    /// URL del formulario de enrolamiento Oneclick donde redirigir vía POST.
    pub url_webpay: Option<String>,
}

/// Respuesta devuelta por [`crate::OneclickMallInscription::finish`].
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub struct OneclickMallInscriptionFinishResponse {
    /// Código de respuesta del enrolamiento (`0` = aprobado).
    #[serde(default, deserialize_with = "deserialize_null_default")]
    pub response_code: i8,
    /// Identificador persistente de la tarjeta inscrita (acepta alias `transbank_user`).
    #[serde(alias = "transbank_user")]
    pub tbk_user: Option<String>,
    /// Código de autorización del enrolamiento.
    pub authorization_code: Option<String>,
    /// Marca o tipo de tarjeta (`Visa`, `MasterCard`, `Redcompra`, etc.).
    pub card_type: Option<String>,
    /// Últimos 4 dígitos o máscara de la tarjeta inscrita.
    pub card_number: Option<String>,
}

/// Respuesta vacía para [`crate::OneclickMallInscription::delete`].
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct OneclickMallInscriptionDeleteResponse {}

/// Respuesta devuelta por [`crate::OneclickMallBinInfo::query_bin`].
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub struct OneclickMallQueryBinResponse {
    /// Banco emisor de la tarjeta asociada al BIN.
    pub bin_issuer: Option<String>,
    /// Tipo de producto (`CREDITO`, `DEBITO`, `PREPAGO`).
    pub bin_payment_type: Option<String>,
    /// Marca de tarjeta (`VISA`, `MASTERCARD`, etc.).
    pub bin_brand: Option<String>,
}

/// Respuesta devuelta por [`crate::OneclickMallTransaction::authorize`].
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub struct OneclickMallTransactionAuthorizeResponse {
    /// Fecha y hora ISO-8601 de autorización.
    pub transaction_date: Option<String>,
    /// Fecha contable (`MMdd`).
    pub accounting_date: Option<String>,
    /// Detalles enmascarados de tarjeta (`card_number`).
    pub card_detail: Option<CardDetail>,
    /// Orden de compra padre enviada en la petición.
    pub buy_order: Option<String>,
    /// Resultados individuales por cada tienda hija cobrada.
    #[serde(default, deserialize_with = "deserialize_null_default")]
    pub details: Vec<OneclickAuthorizeDetail>,
}

/// Resultado de una tienda hija dentro de [`OneclickMallTransactionAuthorizeResponse`].
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub struct OneclickAuthorizeDetail {
    /// Monto cobrado a la tienda hija.
    #[serde(default, deserialize_with = "deserialize_null_default")]
    pub amount: f64,
    /// Estado de autorización de la tienda hija (`AUTHORIZED`, `FAILED`, etc.).
    pub status: Option<String>,
    /// Código de autorización emitido para la tienda hija.
    pub authorization_code: Option<String>,
    /// Código de tipo de pago (`VN`, `VC`, `NC`, `SI`, etc.).
    pub payment_type_code: Option<String>,
    /// Cantidad de cuotas aplicadas.
    #[serde(default, deserialize_with = "deserialize_null_default")]
    pub installments_number: i8,
    /// Código de comercio hijo (acepta string o número JSON).
    #[serde(default, deserialize_with = "deserialize_optional_string_or_number")]
    pub commerce_code: Option<String>,
    /// Orden de compra de la tienda hija.
    pub buy_order: Option<String>,
    /// Código de respuesta de la tienda hija (`0` = aprobada).
    #[serde(default, deserialize_with = "deserialize_null_default")]
    pub response_code: i8,
    /// Monto por cuota cuando aplica.
    #[serde(default, deserialize_with = "deserialize_null_default")]
    pub installments_amount: f64,
}

/// Respuesta devuelta por [`crate::OneclickMallTransaction::status`].
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub struct OneclickMallTransactionStatusResponse {
    /// Orden de compra padre.
    pub buy_order: Option<String>,
    /// Detalle enmascarado de tarjeta.
    pub card_detail: Option<CardDetail>,
    /// Fecha contable (`MMdd`).
    pub accounting_date: Option<String>,
    /// Fecha y hora ISO-8601 de la transacción.
    pub transaction_date: Option<String>,
    /// Estado por cada tienda hija incluida en la autorización.
    #[serde(default, deserialize_with = "deserialize_null_default")]
    pub details: Vec<OneclickStatusDetail>,
}

/// Detalle individual por tienda hija dentro de [`OneclickMallTransactionStatusResponse`].
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub struct OneclickStatusDetail {
    #[serde(default, deserialize_with = "deserialize_null_default")]
    pub amount: f64,
    pub status: Option<String>,
    pub authorization_code: Option<String>,
    pub payment_type_code: Option<String>,
    #[serde(default, deserialize_with = "deserialize_null_default")]
    pub response_code: i8,
    #[serde(default, deserialize_with = "deserialize_null_default")]
    pub installments_number: i8,
    #[serde(default, deserialize_with = "deserialize_optional_string_or_number")]
    pub commerce_code: Option<String>,
    pub buy_order: Option<String>,
    /// Saldo remanente tras anulaciones parciales o totales (si existe).
    pub balance: Option<f64>,
    #[serde(default, deserialize_with = "deserialize_null_default")]
    pub installments_amount: f64,
}

/// Respuesta devuelta por [`crate::OneclickMallTransaction::capture`].
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub struct OneclickMallTransactionCaptureResponse {
    pub authorization_code: Option<String>,
    pub authorization_date: Option<String>,
    #[serde(default, deserialize_with = "deserialize_null_default")]
    pub captured_amount: f64,
    #[serde(default, deserialize_with = "deserialize_null_default")]
    pub response_code: i8,
}

/// Respuesta devuelta por [`crate::OneclickMallTransaction::refund`].
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub struct OneclickMallTransactionRefundResponse {
    /// Tipo de devolución (`REVERSED` o `NULLIFIED`).
    #[serde(rename = "type")]
    pub refund_type: Option<String>,
    /// Saldo remanente luego del reembolso.
    #[serde(default, deserialize_with = "deserialize_null_default")]
    pub balance: f64,
    pub authorization_code: Option<String>,
    #[serde(default, deserialize_with = "deserialize_null_default")]
    pub response_code: i8,
    pub authorization_date: Option<String>,
    #[serde(default, deserialize_with = "deserialize_null_default")]
    pub nullified_amount: f64,
    pub prepaid_balance: Option<f64>,
    /// Orden de compra hija asociada al reembolso (presente típicamente en `NULLIFIED`).
    pub buy_order: Option<String>,
}
