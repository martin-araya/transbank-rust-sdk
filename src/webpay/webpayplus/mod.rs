//! Cliente y modelos de **Webpay Plus** (`cl.transbank.webpay.webpayplus`, API REST `v1.2`).
//!
//! Soporta pagos Webpay Plus Normal, Captura Diferida, Mall y Mall Diferido mediante
//! [`Transaction`] y [`MallTransaction`].
//!
//! # Flujo típico (Normal)
//! 1. [`Transaction::create`] (`POST /transactions`) → obtiene `token` y `url`.
//! 2. Redirección del tarjetahabiente vía POST hacia `url` enviando `token_ws = token`.
//! 3. Al retornar al comercio con `token_ws`, confirmar con [`Transaction::commit`] (`PUT /transactions/{token}`).
//! 4. Opcionalmente consultar con [`Transaction::status`], reversar/anular con [`Transaction::refund`]
//!    o capturar en comercios diferidos con [`Transaction::capture`].

pub mod requests;
pub mod responses;
pub mod transaction;

pub use transaction::{MallTransaction, Transaction};
