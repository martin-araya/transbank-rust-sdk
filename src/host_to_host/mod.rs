//! SDK para el protocolo **Transbank Host-to-Host Pinpad WiFi** (`referencia-host-to-host-wifi`).
//!
//! Implementa la mensajería bidireccional TCP/IP (y TLS mutuo 1.2+ con la feature `host-to-host-tls`)
//! sobre tramas con prefijo ASCII de longitud (`<LARGO_DATA><DATA>`), confirmación `"0004ACK "`
//! y keep-alive `"0000"`:
//! - **Caja → Pinpad** ([`HostToHostClient`]): lectura de tarjeta (`0100`), venta/anulación SPDH (`0200`),
//!   reversa (`0400`), validación estándar/aprobación oculta/extendida (`0500`, `0520`, `0560`),
//!   cierre de lote (`0600`/`0700`), display de mensajes (`1100`), `ECHO`, sesiones `ISES`/`FSES`,
//!   impresión `VOUC` y reinicio `REST`.
//! - **Pinpad → Caja** ([`HostToHostServerHandler`] y [`PinpadEventHandler`]): atención de eventos
//!   entrantes `CONN`, `REIM`, `LKEY`, `CLSB` y `0000` keep-alive.
//! - **Tablas y framing**: [`tables`], [`protocol`], [`messages`], [`error`] y `tls` (feature `host-to-host-tls`).

pub mod client;
pub mod error;
pub mod messages;
pub mod protocol;
pub mod tables;
#[cfg(feature = "host-to-host-tls")]
pub mod tls;

pub use client::{HostToHostClient, HostToHostServerHandler, PinpadEventHandler};
pub use error::H2hError;
pub use messages::{
    ConnResponse, H2hDeferredTier, H2hDisplayMessageResponse, H2hEchoResponse,
    H2hExtendedValidationRequest, H2hExtendedValidationResponse, H2hInstallmentConfig,
    H2hPromotionDetails, H2hReadCardRequest, H2hReadCardResponse, H2hSaleRequest,
    H2hSessionResponse, H2hSimpleResponse, H2hSpdhResponse, H2hValidationResponse,
    H2hVoucherPrintRequest, PinpadInboundRequest, ReimResponse,
};
pub use protocol::{
    encode_tcp_frame, read_tcp_frame, H2hFrameMode, H2hPacket, H2hTransport, TcpH2hTransport,
    TCP_ACK_FRAME, TCP_KEEPALIVE_FRAME,
};
pub use tables::{
    h2h_card_brand_name, h2h_card_type_name, h2h_command_response_message, h2h_display_message,
};
#[cfg(feature = "host-to-host-tls")]
pub use tls::{H2hTlsConfig, H2hTlsServer, H2hTlsTransport};
