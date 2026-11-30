//! Modelos y opciones de configuración para **Patpass Comercio** (`cl.transbank.patpass.model`).

use crate::common::IntegrationType;
use crate::model::Options;
use serde::{Deserialize, Serialize};

/// Opciones de configuración para **Patpass Comercio** (`PatpassOptions` en Java).
///
/// Envuelve a [`Options`] seleccionando los hosts de Patpass (`pagoautomaticocontarjetas*.cl`)
/// y las cabeceras HTTP `Commercecode` + `Authorization`.
///
/// # Examples
/// ```rust
/// use transbank_rust_sdk::{
///     integration_api_keys, integration_commerce_codes, IntegrationType, PatpassOptions,
/// };
///
/// let opts = PatpassOptions::new(
///     integration_commerce_codes::PATPASS_COMERCIO,
///     integration_api_keys::PATPASS_COMERCIO,
///     IntegrationType::Test,
/// );
/// assert_eq!(opts.as_options().commerce_code, "28299257");
/// ```
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PatpassOptions(pub Options);

impl PatpassOptions {
    /// Crea opciones Patpass Comercio con el timeout por defecto (`600_000` ms).
    pub fn new(
        commerce_code: impl Into<String>,
        api_key: impl Into<String>,
        integration_type: IntegrationType,
    ) -> Self {
        Self(Options::new(commerce_code, api_key, integration_type))
    }

    /// Crea opciones Patpass Comercio con un timeout HTTP explícito en milisegundos.
    pub fn with_timeout(
        commerce_code: impl Into<String>,
        api_key: impl Into<String>,
        integration_type: IntegrationType,
        timeout_ms: u64,
    ) -> Self {
        Self(Options::with_timeout(
            commerce_code,
            api_key,
            integration_type,
            timeout_ms,
        ))
    }

    /// Retorna una referencia al [`Options`] subyacente.
    pub fn as_options(&self) -> &Options {
        &self.0
    }

    /// Sobrescribe la URL base resuelta desde `IntegrationType` (obligatorio en `IntegrationType::Mock`).
    pub fn with_base_url(mut self, base_url: impl Into<String>) -> Self {
        self.0 = self.0.with_base_url(base_url);
        self
    }
}

impl From<PatpassOptions> for Options {
    fn from(value: PatpassOptions) -> Self {
        value.0
    }
}

/// Metadatos legados de titular PatPass (`PatPassInfo` en Java).
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct PatPassInfo {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub service_id: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub card_holder_id: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub card_holder_name: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub card_holder_last_name1: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub card_holder_last_name2: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub card_holder_mail: Option<String>,
    #[serde(rename = "cell_phone_number", skip_serializing_if = "Option::is_none")]
    pub cell_phone_number: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub expiration_date: Option<String>,
}
