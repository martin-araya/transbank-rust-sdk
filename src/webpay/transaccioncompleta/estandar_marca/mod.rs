//! Módulo **Transacción Completa Estándar Marca** (Webpay API `v1.4`).
//!
//! Implementa [`FullTransactionEstandarMarca`] sobre `rswebpaytransaction/api/webpay/v1.4` con
//! soporte completo para:
//! - Autenticación **3D Secure (3DS)** (`eci`, `authentication_value`, `message_version`, `trans_status`, `ds_trans_id`, `authentication_type`).
//! - Pagos **COF** (*Credential on File*, `pmnt_ind = "C"`) y **MIT** (*Merchant Initiated Transaction*, `pmnt_ind = "R"`, `recur_pmnt`, `tid`).
//! - Comercios **Mall mixtos** (1 o más tiendas en `details`, con cuotas diferenciadas).
//! - **Verificación de cuenta / tarjeta (`account_verify`)** (`$0`).
//!
//! > **Nota sobre ambiente público de integración (`webpay3gint.transbank.cl`)**:
//! > Aunque las rutas `rswebpaytransaction/api/webpay/v1.4/transactions` y `.../account-verify`
//! > coinciden con la especificación oficial de Transbank, el servidor público de integración con el código
//! > genérico `597055555530` actualmente responde HTTP `404 {"error_message":"Resource not found"}`
//! > si el comercio no tiene la API `v1.4` habilitada por Transbank.

pub mod client;
pub mod model;
pub mod requests;
pub mod responses;

pub use client::FullTransactionEstandarMarca;
