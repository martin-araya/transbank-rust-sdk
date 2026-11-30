//! Jerarquía de errores tipados Webpay (`cl.transbank.webpay.exception`).
//!
//! Cada operación REST asigna su variante específica de [`WebpayErrorKind`] sobre un [`WebpayError`]
//! conservando la causa raíz en [`TransbankError`].

use crate::exception::TransbankError;
use thiserror::Error;

/// Operación específica en la que se produjo un error de Webpay, Oneclick, Patpass o Transacción Completa.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum WebpayErrorKind {
    /// Error genérico de despacho HTTP o conversión implícita desde [`TransbankError`].
    General,
    /// Error HTTP directo devuelto por utilidades de bajo nivel (`WebpayError::http_api`).
    HttpApi,
    /// Falla al iniciar inscripción Oneclick o Patpass (`start` / `start_full`).
    InscriptionStart,
    /// Falla al finalizar inscripción Oneclick (`finish`).
    InscriptionFinish,
    /// Falla al eliminar inscripción Oneclick (`delete`).
    InscriptionDelete,
    /// Falla al consultar información BIN Oneclick (`query_bin`).
    QueryBin,
    /// Falla al crear una transacción (`create` en Webpay Plus o Transacción Completa).
    TransactionCreate,
    /// Falla al confirmar una transacción (`commit`).
    TransactionCommit,
    /// Falla al consultar el estado de una transacción o inscripción (`status`).
    TransactionStatus,
    /// Falla al reversar o anular una transacción (`refund`).
    TransactionRefund,
    /// Falla al capturar una transacción diferida (`capture`).
    TransactionCapture,
    /// Falla al autorizar un cobro Oneclick Mall (`authorize`).
    TransactionAuthorize,
    /// Falla al consultar cuotas en Transacción Completa (`installments`).
    TransactionInstallment,
    /// Falla al verificar tarjeta/cuenta `$0` en Estándar Marca `v1.4` (`account_verify`).
    AccountVerify,
}

/// Error estructurado devuelto por los clientes REST del SDK (Webpay Plus, Oneclick, Patpass y Transacción Completa).
///
/// Su formato `Display` replica la convención Java `"{source} | code : {code}"`.
///
/// # Examples
/// ```rust
/// use transbank_rust_sdk::{WebpayError, WebpayErrorKind};
///
/// let err = WebpayError::http_api(422, "Invalid token");
/// assert_eq!(err.kind, WebpayErrorKind::HttpApi);
/// assert_eq!(err.http_status(), Some(422));
/// assert!(err.is_http_api());
/// assert_eq!(err.message(), "Invalid token");
/// ```
#[derive(Debug, Error, Clone, PartialEq, Eq)]
#[error("{source} | code : {code}", code = .source.code())]
pub struct WebpayError {
    /// Tipo de operación que originó el error.
    pub kind: WebpayErrorKind,
    /// Detalle técnico subyacente (`Api`, `Validation`, `Serialization` o `Transport`).
    #[source]
    pub source: TransbankError,
}

impl WebpayError {
    /// Construye un [`WebpayError`] asociando explícitamente `kind` y `source`.
    pub fn new(kind: WebpayErrorKind, source: TransbankError) -> Self {
        Self { kind, source }
    }

    /// Construye un error [`WebpayErrorKind::HttpApi`] a partir de un código HTTP y mensaje.
    pub fn http_api(status_code: i32, message: impl Into<String>) -> Self {
        Self::new(
            WebpayErrorKind::HttpApi,
            TransbankError::with_code(status_code, message),
        )
    }

    /// Envuelve un [`TransbankError`] asignando el [`WebpayErrorKind`] de la operación.
    pub fn from_transbank(kind: WebpayErrorKind, err: TransbankError) -> Self {
        Self::new(kind, err)
    }

    /// Retorna el código numérico del error (`-1` si no proviene de una respuesta HTTP).
    pub fn code(&self) -> i32 {
        self.source.code()
    }

    /// Retorna el código HTTP (`Some(u16)`) cuando el error proviene de una respuesta HTTP `>= 100`.
    pub fn http_status(&self) -> Option<u16> {
        match &self.source {
            TransbankError::Api { code, .. } if *code >= 100 => u16::try_from(*code).ok(),
            _ => None,
        }
    }

    /// Retorna `true` si el error se originó en una respuesta HTTP no-2xx de la API.
    pub fn is_http_api(&self) -> bool {
        self.http_status().is_some()
    }

    /// Retorna `true` cuando falló la validación local antes de emitir tráfico HTTP.
    pub fn is_validation(&self) -> bool {
        matches!(self.source, TransbankError::Validation(_))
    }

    /// Retorna `true` cuando falló el transporte HTTP/TLS o expiró el timeout configurado.
    pub fn is_transport(&self) -> bool {
        matches!(self.source, TransbankError::Transport(_))
    }

    /// Retorna el mensaje legible sin el sufijo `" | code : N"`.
    pub fn message(&self) -> &str {
        match &self.source {
            TransbankError::Api { message, .. }
            | TransbankError::Validation(message)
            | TransbankError::Serialization(message)
            | TransbankError::Transport(message) => message.as_str(),
        }
    }
}

impl From<TransbankError> for WebpayError {
    fn from(source: TransbankError) -> Self {
        Self::new(WebpayErrorKind::General, source)
    }
}

#[cfg(test)]
mod tests {
    use super::{WebpayError, WebpayErrorKind};
    use crate::exception::TransbankError;

    #[test]
    fn webpay_error_constructors_helpers_and_display_cover_all_sources() {
        let api_err = WebpayError::http_api(422, "Invalid token");
        assert_eq!(api_err.kind, WebpayErrorKind::HttpApi);
        assert_eq!(api_err.code(), 422);
        assert_eq!(api_err.http_status(), Some(422));
        assert!(api_err.is_http_api());
        assert!(!api_err.is_validation());
        assert!(!api_err.is_transport());
        assert_eq!(api_err.message(), "Invalid token");
        assert_eq!(api_err.to_string(), "Invalid token | code : 422");

        let sub_100_api = WebpayError::from_transbank(
            WebpayErrorKind::QueryBin,
            TransbankError::with_code(99, "odd"),
        );
        assert_eq!(sub_100_api.code(), 99);
        assert_eq!(sub_100_api.http_status(), None);
        assert!(!sub_100_api.is_http_api());

        let neg_api = WebpayError::new(
            WebpayErrorKind::General,
            TransbankError::Api {
                code: -1,
                message: "negative".to_string(),
            },
        );
        assert_eq!(neg_api.http_status(), None);
        assert_eq!(neg_api.message(), "negative");

        let val_err = WebpayError::from_transbank(
            WebpayErrorKind::InscriptionStart,
            TransbankError::Validation("bad field".to_string()),
        );
        assert!(val_err.is_validation());
        assert!(!val_err.is_http_api());
        assert!(!val_err.is_transport());
        assert_eq!(val_err.code(), -1);
        assert_eq!(val_err.http_status(), None);
        assert_eq!(val_err.message(), "bad field");
        assert_eq!(
            val_err.to_string(),
            "Validation error: bad field | code : -1"
        );

        let ser_err = WebpayError::new(
            WebpayErrorKind::TransactionCommit,
            TransbankError::Serialization("bad json".to_string()),
        );
        assert!(!ser_err.is_validation());
        assert!(!ser_err.is_http_api());
        assert!(!ser_err.is_transport());
        assert_eq!(ser_err.code(), -1);
        assert_eq!(ser_err.message(), "bad json");

        let tr_err = WebpayError::from(TransbankError::Transport("timed out".to_string()));
        assert_eq!(tr_err.kind, WebpayErrorKind::General);
        assert!(tr_err.is_transport());
        assert!(!tr_err.is_http_api());
        assert!(!tr_err.is_validation());
        assert_eq!(tr_err.code(), -1);
        assert_eq!(tr_err.message(), "timed out");
    }

    #[test]
    fn all_webpay_error_kind_variants_are_distinct() {
        let variants = [
            WebpayErrorKind::General,
            WebpayErrorKind::HttpApi,
            WebpayErrorKind::InscriptionStart,
            WebpayErrorKind::InscriptionFinish,
            WebpayErrorKind::InscriptionDelete,
            WebpayErrorKind::QueryBin,
            WebpayErrorKind::TransactionCreate,
            WebpayErrorKind::TransactionCommit,
            WebpayErrorKind::TransactionStatus,
            WebpayErrorKind::TransactionRefund,
            WebpayErrorKind::TransactionCapture,
            WebpayErrorKind::TransactionAuthorize,
            WebpayErrorKind::TransactionInstallment,
            WebpayErrorKind::AccountVerify,
        ];
        for (i, &left) in variants.iter().enumerate() {
            for (j, &right) in variants.iter().enumerate() {
                if i == j {
                    assert_eq!(left, right);
                } else {
                    assert_ne!(left, right);
                }
            }
        }
    }
}
