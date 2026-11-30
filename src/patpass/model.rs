//! Patpass Comercio models and options (`cl.transbank.patpass.model`).

use crate::common::IntegrationType;
use crate::model::Options;
use serde::{Deserialize, Serialize};

/// Patpass Comercio configuration options (`PatpassOptions` in Java).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PatpassOptions(pub Options);

impl PatpassOptions {
    pub fn new(
        commerce_code: impl Into<String>,
        api_key: impl Into<String>,
        integration_type: IntegrationType,
    ) -> Self {
        Self(Options::new(commerce_code, api_key, integration_type))
    }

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

    pub fn as_options(&self) -> &Options {
        &self.0
    }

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

/// Legacy PatPass holder metadata (`PatPassInfo` in Java).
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
