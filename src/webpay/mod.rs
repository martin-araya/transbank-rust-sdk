//! Módulos de productos Webpay (`cl.transbank.webpay`).
//!
//! Agrupa:
//! - [`webpayplus`]: Webpay Plus Normal, Diferido, Mall y Mall Diferido (`api/webpay/v1.2`).
//! - [`oneclick`]: Oneclick Mall Inscripción, Pagos Mall y Consulta BIN (`api/oneclick/v1.2`).
//! - [`transaccioncompleta`]: Transacción Completa Normal/Sin CVV/Diferida/Mall (`api/webpay/v1.2`)
//!   y [`transaccioncompleta::estandar_marca`] (`api/webpay/v1.4`).
//! - [`common`]: [`common::WebpayOptions`] y requests compartidos de captura/reembolso.
//! - [`exception`]: [`exception::WebpayError`] y [`exception::WebpayErrorKind`].

pub mod common;
pub mod exception;
pub mod oneclick;
pub mod transaccioncompleta;
pub mod webpayplus;
