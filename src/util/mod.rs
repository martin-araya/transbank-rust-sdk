//! Utilidades internas y cliente HTTP base del SDK (`cl.transbank.util`).
//!
//! Agrupa el despachador central [`api_resource`], el transporte [`http`] sobre `reqwest` + `rustls`
//! y las ayudas de serialización tolerante a nulos en [`json`].

pub mod api_resource;
pub mod http;
pub mod json;
