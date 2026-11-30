//! Webpay exception hierarchy mapped to structured Rust errors (`cl.transbank.webpay.exception`).

use crate::exception::TransbankError;
use thiserror::Error;

/// Operation-specific Webpay error kinds corresponding to `cl.transbank.webpay.exception.*`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum WebpayErrorKind {
    General,
    HttpApi,
    InscriptionStart,
    InscriptionFinish,
    InscriptionDelete,
    QueryBin,
    TransactionCreate,
    TransactionCommit,
    TransactionStatus,
    TransactionRefund,
    TransactionCapture,
    TransactionAuthorize,
    TransactionInstallment,
}

/// Structured error returned by Webpay, Oneclick, Patpass, and Transacción Completa operations.
#[derive(Debug, Error, Clone, PartialEq, Eq)]
#[error("{source} | code : {code}", code = .source.code())]
pub struct WebpayError {
    pub kind: WebpayErrorKind,
    #[source]
    pub source: TransbankError,
}

impl WebpayError {
    pub fn new(kind: WebpayErrorKind, source: TransbankError) -> Self {
        Self { kind, source }
    }

    pub fn http_api(status_code: i32, message: impl Into<String>) -> Self {
        Self::new(
            WebpayErrorKind::HttpApi,
            TransbankError::with_code(status_code, message),
        )
    }

    pub fn from_transbank(kind: WebpayErrorKind, err: TransbankError) -> Self {
        Self::new(kind, err)
    }

    pub fn code(&self) -> i32 {
        self.source.code()
    }
}

impl From<TransbankError> for WebpayError {
    fn from(source: TransbankError) -> Self {
        Self::new(WebpayErrorKind::General, source)
    }
}
