//! Cliente y modelos de **Transacción Completa** (`cl.transbank.webpay.transaccioncompleta`).
//!
//! Agrupa dos variantes de API REST de Transacción Completa:
//! - API **`v1.2`** (Normal, Sin CVV, Diferida y Mall): [`FullTransaction`] y [`MallFullTransaction`].
//! - API **`v1.4` Estándar Marca** ([`estandar_marca`]): [`FullTransactionEstandarMarca`] con soporte para
//!   3DS, COF, MIT, comercios Mall mixtos y verificación de cuenta (`$0`).
//!
//! # Flujo típico `v1.2`
//! 1. [`FullTransaction::create`] o [`FullTransaction::create_without_cvv`] (`POST /transactions`) enviando datos de tarjeta.
//! 2. Opcionalmente consultar cuotas con [`FullTransaction::installments`] (`POST /transactions/{token}/installments`).
//! 3. Confirmar con [`FullTransaction::commit`] (`PUT /transactions/{token}`).
//! 4. Consultar (`status`), anular (`refund`) o capturar (`capture`).

pub mod client;
pub mod estandar_marca;
pub mod model;
pub mod requests;
pub mod responses;

pub use client::{FullTransaction, MallFullTransaction};
pub use estandar_marca::FullTransactionEstandarMarca;
