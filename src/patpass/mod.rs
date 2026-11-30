//! Cliente, formularios POST y modelos de **Patpass Comercio** (`cl.transbank.patpass`).
//!
//! Opera sobre `restpatpass/v1/services` autenticándose con cabeceras `Commercecode` y `Authorization`:
//! 1. Iniciar inscripción mediante [`Inscription::start`] o [`Inscription::start_full`] (`POST restpatpass/v1/services/patInscription`).
//! 2. Redirigir al tarjetahabiente vía POST hacia `url` con el campo oculto `tokenComercio` usando [`PatpassRedirectForm`].
//! 3. Confirmar el estado final con [`Inscription::status`] (`POST restpatpass/v1/services/status`) y opcionalmente renderizar el voucher con `voucher_form`.

pub mod inscription;
pub mod model;
pub mod requests;
pub mod responses;

pub use inscription::{Inscription, PatpassStartInput};
pub use responses::{patpass_error_message, PatpassRedirectForm, PATPASS_TOKEN_FIELD_NAME};
