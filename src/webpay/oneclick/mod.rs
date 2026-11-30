//! Cliente y modelos de **Oneclick Mall** (`cl.transbank.webpay.oneclick`, API REST `v1.2`).
//!
//! Implementa los 8 endpoints de Oneclick Mall agrupados en 3 clientes:
//! - [`MallInscription`]: inscripción (`start`, `finish`) y desinscripción (`delete`) de tarjetas.
//! - [`MallTransaction`]: cobros Mall recurrentes (`authorize`), estado (`status`), anulación (`refund`)
//!   y captura diferida (`capture`).
//! - [`MallBinInfo`]: consulta de información BIN (`query_bin`) a partir de `tbk_user`.

pub mod client;
pub mod model;
pub mod requests;
pub mod responses;

pub use client::{MallBinInfo, MallInscription, MallTransaction};
