//! Payloads JSON de petición para **Patpass Comercio** (`cl.transbank.patpass.requests`).

use serde::{Deserialize, Serialize};

/// Payload para `PatpassComercio.Inscription.start` (`POST restpatpass/v1/services/patInscription`).
///
/// Conserva exactamente las claves camelCase (`@SerializedName`) esperadas por la API de Patpass Comercio.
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

/// Payload para `PatpassComercio.Inscription.status` (`POST restpatpass/v1/services/status`).
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub struct PatpassComercioTransactionStatusRequest {
    pub token: String,
}

/// Payload para creación de transacción Patpass by Webpay.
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

/// Estructura anidada `wpm_detail` dentro de [`PatpassTransactionCreateRequest`].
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

impl PatpassTransactionCreateRequest {
    /// Adjunta `wpm_detail` usando estilo builder encadenable.
    pub fn with_details(mut self, detail: PatpassWpmDetail) -> Self {
        self.wpm_detail = Some(detail);
        self
    }

    /// Asigna `wpm_detail` in-place (espejo de Java `setDetails`).
    #[allow(clippy::too_many_arguments)]
    pub fn set_details(
        &mut self,
        service_id: impl Into<String>,
        card_holder_id: impl Into<String>,
        card_holder_name: impl Into<String>,
        card_holder_last_name1: impl Into<String>,
        card_holder_last_name2: impl Into<String>,
        card_holder_mail: impl Into<String>,
        cellphone_number: impl Into<String>,
        expiration_date: impl Into<String>,
        commerce_mail: impl Into<String>,
        uf_flag: bool,
    ) {
        self.wpm_detail = Some(PatpassWpmDetail {
            service_id: service_id.into(),
            card_holder_id: card_holder_id.into(),
            card_holder_name: card_holder_name.into(),
            card_holder_last_name1: card_holder_last_name1.into(),
            card_holder_last_name2: card_holder_last_name2.into(),
            card_holder_mail: card_holder_mail.into(),
            cellphone_number: cellphone_number.into(),
            expiration_date: expiration_date.into(),
            commerce_mail: commerce_mail.into(),
            uf_flag,
        });
    }
}
