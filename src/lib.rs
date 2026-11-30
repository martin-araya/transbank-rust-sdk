//! Transbank API integration SDK for Rust.
//!
//! Pure Rust implementation covering Webpay Plus (Normal, Deferred, Mall, Mall Deferred),
//! Oneclick (Mall Inscription, Mall Transaction, Mall BIN Info), Patpass Comercio, and
//! Transacción Completa (Normal and Mall).

#![forbid(unsafe_code)]

pub mod common;
pub mod exception;
pub mod model;
pub mod patpass;
pub mod util;
pub mod validation;
pub mod webpay;

pub use common::{
    api_constants, get_patpass_integration_url, get_webpay_integration_url, integration_api_keys,
    integration_commerce_codes, IntegrationType,
};
pub use exception::TransbankError;
pub use model::{
    BaseRefundResponse, CardDetail, MallDetail, MallTransactionCreateDetails, Options,
};
pub use patpass::model::PatpassOptions;
pub use patpass::{Inscription as PatpassInscription, PatpassStartInput};
pub use util::http::{HttpClient, RequestMethod};
pub use webpay::common::WebpayOptions;
pub use webpay::exception::{WebpayError, WebpayErrorKind};
pub use webpay::oneclick::{
    MallBinInfo as OneclickMallBinInfo, MallInscription as OneclickMallInscription,
    MallTransaction as OneclickMallTransaction,
};
pub use webpay::transaccioncompleta::{FullTransaction, MallFullTransaction};
pub use webpay::webpayplus::{
    MallTransaction as WebpayPlusMallTransaction, Transaction as WebpayPlusTransaction,
};
