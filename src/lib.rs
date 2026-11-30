//! SDK oficial en Rust puro para la integración con los servicios y dispositivos de Transbank Chile.
//!
//! Implementa con `#![forbid(unsafe_code)]` y HTTP sobre `reqwest` + `rustls-tls` los distintos
//! productos de pagos presenciales y no presenciales de Transbank:
//!
//! | Producto | Clientes principales | Protocolo / Versión |
//! | --- | --- | --- |
//! | **Webpay Plus** (Normal, Diferido, Mall, Mall Diferido) | [`WebpayPlusTransaction`], [`WebpayPlusMallTransaction`] | REST `api/webpay/v1.2` |
//! | **Oneclick Mall** (Inscripción, Pagos Mall, Consulta BIN) | [`OneclickMallInscription`], [`OneclickMallTransaction`], [`OneclickMallBinInfo`] | REST `api/oneclick/v1.2` |
//! | **Transacción Completa** (Normal, Sin CVV, Diferido, Mall) | [`FullTransaction`], [`MallFullTransaction`] | REST `api/webpay/v1.2` |
//! | **Transacción Completa Estándar Marca** (3DS / COF / MIT / Account Verify) | [`FullTransactionEstandarMarca`] | REST `api/webpay/v1.4` |
//! | **Patpass Comercio** (Inscripción PAT + formulario POST) | [`PatpassInscription`], [`PatpassRedirectForm`] | REST `restpatpass/v1/services` |
//! | **POS Integrado y Autoservicio** | [`POSIntegrado`], [`POSAutoservicio`] | Serial RS-232 (`STX`/`ETX`/`LRC`) |
//! | **Host-to-Host Pinpad WiFi** (Caja ↔ Pinpad) | [`HostToHostClient`], [`HostToHostServerHandler`] | TCP/IP o mTLS SPDH (`<LARGO><DATA>`) |
//!
//! # Ambientes de ejecución ([`IntegrationType`])
//!
//! - [`IntegrationType::Test`]: ambiente de integración oficial de Transbank (`webpay3gint.transbank.cl` / `pagoautomaticocontarjetasint.transbank.cl`).
//! - [`IntegrationType::Live`]: ambiente productivo (`webpay3g.transbank.cl` / `www.pagoautomaticocontarjetas.cl`).
//! - [`IntegrationType::Mock`]: exige configurar [`Options::with_base_url`] (de lo contrario falla en validación local sin tocar la red).
//! - [`IntegrationType::ServerMock`]: apunta por defecto a `http://localhost:8888` o a una URL personalizada mediante `with_base_url`.
//!
//! # Features de Cargo
//!
//! - `blocking`: habilita el módulo `crate::blocking` con clientes HTTP síncronos equivalentes (`reqwest/blocking`).
//! - `pos-serial`: habilita puertos seriales físicos RS-232 vía `serialport` en `POSIntegrado::open_port` y `POSAutoservicio::open_port`.
//! - `host-to-host-tls`: habilita autenticación mutua TLS 1.2+ (`H2hTlsConfig`, `H2hTlsServer`, `H2hTlsTransport`) sobre `rustls`.
//!
//! # Reglas de validación y seguridad
//!
//! - Los límites de texto siguen la semántica del SDK Java (`ValidationUtil`): conteo de unidades UTF-16 (`encode_utf16().count()`) y espacios de control `<= U+0020`.
//! - Las cabeceras sensibles (`Tbk-Api-Key-Secret` y `Authorization`) se redactan automáticamente en las trazas `tracing`.
//! - Los códigos de respuesta de API no-2xx se mapean en [`WebpayError`] conservando el código HTTP y [`WebpayErrorKind`] de la operación.
//!
//! # Ejemplo rápido (`async` — Webpay Plus)
//!
//! ```rust,no_run
//! use transbank_rust_sdk::{
//!     integration_api_keys, integration_commerce_codes, WebpayPlusTransaction,
//! };
//!
//! # async fn demo() -> Result<(), transbank_rust_sdk::WebpayError> {
//! let tx = WebpayPlusTransaction::build_for_integration(
//!     integration_commerce_codes::WEBPAY_PLUS,
//!     integration_api_keys::WEBPAY,
//! );
//! let created = tx
//!     .create("order-1", "session-1", 1_000.0, "https://example.com/return")
//!     .await?;
//! assert!(created.token.is_some());
//! # Ok(())
//! # }
//! ```
//!
//! # Ejemplo rápido (`WebpayOptions` local y `MallTransactionCreateDetails`)
//!
//! ```rust
//! use transbank_rust_sdk::{IntegrationType, MallTransactionCreateDetails, WebpayOptions};
//!
//! let opts = WebpayOptions::with_timeout("597055555535", "secret", IntegrationType::Test, 30_000);
//! assert_eq!(opts.as_options().timeout_ms, 30_000);
//!
//! let details = MallTransactionCreateDetails::build_with(1_000.0, "597055555536", "child-1")
//!     .add(2_000.0, "597055555537", "child-2");
//! assert_eq!(details.details().len(), 2);
//! ```

#![forbid(unsafe_code)]

#[cfg(feature = "blocking")]
pub mod blocking;
pub mod common;
pub mod exception;
pub mod host_to_host;
pub mod model;
pub mod patpass;
pub mod pos;
pub mod util;
pub mod validation;
pub mod webpay;

pub use common::{
    api_constants, get_patpass_integration_url, get_webpay_integration_url, integration_api_keys,
    integration_commerce_codes, IntegrationType,
};
pub use exception::TransbankError;
pub use host_to_host::{H2hError, HostToHostClient, HostToHostServerHandler};
#[cfg(feature = "host-to-host-tls")]
pub use host_to_host::{H2hTlsConfig, H2hTlsServer};
pub use model::{
    BaseRefundResponse, CardDetail, MallDetail, MallTransactionCreateDetails, Options,
};
pub use patpass::model::PatpassOptions;
pub use patpass::{
    patpass_error_message, Inscription as PatpassInscription, PatpassRedirectForm,
    PatpassStartInput,
};
pub use pos::{POSAutoservicio, POSIntegrado, PosError, TbkBaudRate};
pub use util::http::{HttpClient, RequestMethod};
pub use webpay::common::WebpayOptions;
pub use webpay::exception::{WebpayError, WebpayErrorKind};
pub use webpay::oneclick::{
    MallBinInfo as OneclickMallBinInfo, MallInscription as OneclickMallInscription,
    MallTransaction as OneclickMallTransaction,
};
pub use webpay::transaccioncompleta::{
    FullTransaction, FullTransactionEstandarMarca, MallFullTransaction,
};
pub use webpay::webpayplus::{
    MallTransaction as WebpayPlusMallTransaction, Transaction as WebpayPlusTransaction,
};
