//! Patpass Comercio request payloads (`cl.transbank.patpass.requests`).

use serde::{Deserialize, Serialize};

/// Request payload for `PatpassComercio.Inscription.start`.
///
/// Preserves the exact `@SerializedName` camelCase keys expected by Patpass REST endpoints.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct PatpassComercioInscriptionStartRequest {
    pub url: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub nombre: Option<String>,
    #[serde(rename = "pApellido", skip_serializing_if = "Option::is_none")]
    pub p_apellido: Option<String>,
    #[serde(rename = "sApellido", skip_serializing_if = "Option::is_none")]
    pub s_apellido: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub rut: Option<String>,
    #[serde(rename = "serviceId")]
    pub service_id: String,
    #[serde(rename = "finalUrl")]
    pub final_url: String,
    #[serde(rename = "commerceCode")]
    pub commerce_code: String,
    #[serde(rename = "montoMaximo", skip_serializing_if = "Option::is_none")]
    pub monto_maximo: Option<f64>,
    #[serde(rename = "telefonoFijo", skip_serializing_if = "Option::is_none")]
    pub telefono_fijo: Option<String>,
    #[serde(rename = "telefonoCelular", skip_serializing_if = "Option::is_none")]
    pub telefono_celular: Option<String>,
    #[serde(rename = "nombrePatPass", skip_serializing_if = "Option::is_none")]
    pub nombre_pat_pass: Option<String>,
    #[serde(rename = "correoPersona", skip_serializing_if = "Option::is_none")]
    pub correo_persona: Option<String>,
    #[serde(rename = "correoComercio", skip_serializing_if = "Option::is_none")]
    pub correo_comercio: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub direccion: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub ciudad: Option<String>,
}

/// Request payload for `PatpassComercio.Inscription.status`.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub struct PatpassComercioTransactionStatusRequest {
    pub token: String,
}

/// Request payload for Patpass by Webpay transaction creation.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub struct PatpassTransactionCreateRequest {
    pub buy_order: String,
    pub session_id: String,
    pub amount: f64,
    pub return_url: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub wpm_detail: Option<PatpassWpmDetail>,
}

/// Nested `wpm_detail` inside [`PatpassTransactionCreateRequest`].
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub struct PatpassWpmDetail {
    pub service_id: String,
    pub card_holder_id: String,
    pub card_holder_name: String,
    pub card_holder_last_name1: String,
    pub card_holder_last_name2: String,
    pub card_holder_mail: String,
    pub cellphone_number: String,
    pub expiration_date: String,
    pub commerce_mail: String,
    pub uf_flag: bool,
}
