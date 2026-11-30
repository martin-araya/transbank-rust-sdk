//! Modelos de respuesta, formularios HTML POST y tabla oficial de errores de **Patpass Comercio** (`cl.transbank.patpass.responses`).

use serde::{Deserialize, Serialize};

/// Nombre del campo `<input type="hidden">` esperado por Patpass Comercio en redirecciones POST (`"tokenComercio"`).
pub const PATPASS_TOKEN_FIELD_NAME: &str = "tokenComercio";

fn escape_html_attr(value: &str) -> String {
    value
        .replace('&', "&amp;")
        .replace('"', "&quot;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
}

/// Especificación y generador HTML de redirección POST hacia formulario de enrolamiento o voucher Patpass Comercio.
///
/// # Examples
/// ```rust
/// use transbank_rust_sdk::PatpassRedirectForm;
///
/// let form = PatpassRedirectForm::new("https://pagoautomaticocontarjetasint.transbank.cl/form", "tok-123");
/// let html = form.to_html("Continuar");
/// assert!(html.contains("name=\"tokenComercio\""));
/// assert!(html.contains("value=\"tok-123\""));
/// ```
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PatpassRedirectForm {
    /// URL destino de Patpass para el `POST` del formulario.
    pub action_url: String,
    /// Nombre del parámetro oculto (`"tokenComercio"`).
    pub token_field_name: String,
    /// Token de inscripción entregado por `start` / `start_full`.
    pub token: String,
}

impl PatpassRedirectForm {
    /// Crea un formulario de redirección apuntando a `action_url` con campo oculto `tokenComercio`.
    pub fn new(action_url: impl Into<String>, token: impl Into<String>) -> Self {
        Self {
            action_url: action_url.into(),
            token_field_name: PATPASS_TOKEN_FIELD_NAME.to_string(),
            token: token.into(),
        }
    }

    /// Renderiza un formulario HTML POST listo para enviar `tokenComercio` escapando atributos HTML.
    pub fn to_html(&self, submit_label: &str) -> String {
        format!(
            "<form action=\"{}\" method=\"post\" name=\"tokenForm\">\n  <input type=\"hidden\" name=\"{}\" value=\"{}\"/>\n  <input type=\"submit\" value=\"{}\"/>\n</form>",
            escape_html_attr(&self.action_url),
            escape_html_attr(&self.token_field_name),
            escape_html_attr(&self.token),
            escape_html_attr(submit_label),
        )
    }
}

/// Mapea códigos de error documentados de Patpass Comercio (`-1`, `-101..=-111`) a su glosa oficial.
///
/// # Examples
/// ```rust
/// use transbank_rust_sdk::patpass_error_message;
///
/// assert_eq!(patpass_error_message(-106), Some("Rut inválido"));
/// assert_eq!(patpass_error_message(0), None);
/// ```
pub fn patpass_error_message(code: i32) -> Option<&'static str> {
    match code {
        -1 => Some("Error interno"),
        -101 => Some("URL final incorrecta"),
        -102 => Some("URL retorno incorrecta"),
        -103 => Some("Nombre Incorrecto"),
        -104 => Some("Apellido Paterno incorrecto"),
        -105 => Some("Apellido Materno incorrecto"),
        -106 => Some("Rut inválido"),
        -107 => Some("Id de Servicio incorrecto"),
        -108 => Some("Código de comercio inválido"),
        -109 => Some("Monto tope inválido"),
        -110 => Some("Headers de autentificación requeridos"),
        -111 => Some("Headers de autentificación erróneos"),
        _ => None,
    }
}

/// Respuesta devuelta al iniciar una inscripción en Patpass Comercio (`start` / `start_full`).
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub struct PatpassComercioInscriptionStartResponse {
    /// Token único de inscripción (64 caracteres).
    pub token: Option<String>,
    /// URL del formulario de inscripción donde enviar `tokenComercio`.
    pub url: Option<String>,
}

impl PatpassComercioInscriptionStartResponse {
    /// Construye el [`PatpassRedirectForm`] (`action = url`, `tokenComercio = token`) si ambos campos son válidos.
    pub fn redirect_form(&self) -> Option<PatpassRedirectForm> {
        let token = self
            .token
            .as_deref()
            .map(str::trim)
            .filter(|s| !s.is_empty())?;
        let url = self
            .url
            .as_deref()
            .map(str::trim)
            .filter(|s| !s.is_empty())?;
        Some(PatpassRedirectForm::new(url, token))
    }
}

/// Respuesta devuelta al consultar/finalizar el estado de una inscripción Patpass (`status`).
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct PatpassComercioTransactionStatusResponse {
    /// Indica si el enrolamiento quedó autorizado (acepta booleano o string `"true"`/`"false"`).
    #[serde(
        default,
        deserialize_with = "crate::util::json::deserialize_bool_or_string_default"
    )]
    pub authorized: bool,
    /// URL del comprobante/voucher Patpass donde redirigir vía POST con `tokenComercio`.
    #[serde(rename = "voucherUrl")]
    pub voucher_url: Option<String>,
}

impl PatpassComercioTransactionStatusResponse {
    /// Construye el formulario POST hacia el voucher (`action = voucherUrl`, `tokenComercio = token`) si existe.
    pub fn voucher_form(&self, token: &str) -> Option<PatpassRedirectForm> {
        let trimmed_token = token.trim();
        if trimmed_token.is_empty() {
            return None;
        }
        let voucher_url = self
            .voucher_url
            .as_deref()
            .map(str::trim)
            .filter(|s| !s.is_empty())?;
        Some(PatpassRedirectForm::new(voucher_url, trimmed_token))
    }
}

/// Constructor/contenedor para detalles de creación de transacciones Patpass.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct PatpassTransactionCreateDetails {
    detail_list: Vec<PatpassDetail>,
}

/// Ítem individual de detalle Patpass para creación de transacción.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub struct PatpassDetail {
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

impl PatpassTransactionCreateDetails {
    /// Crea un constructor vacío de detalles Patpass.
    pub fn build() -> Self {
        Self::default()
    }

    /// Crea un constructor inicializado con una primera inscripción/servicio Patpass.
    #[allow(clippy::too_many_arguments)]
    pub fn build_with(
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
    ) -> Self {
        Self::build().add(
            service_id,
            card_holder_id,
            card_holder_name,
            card_holder_last_name1,
            card_holder_last_name2,
            card_holder_mail,
            cellphone_number,
            expiration_date,
            commerce_mail,
            uf_flag,
        )
    }

    /// Agrega una entrada de servicio/titular al listado Patpass.
    #[allow(clippy::too_many_arguments)]
    pub fn add(
        mut self,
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
    ) -> Self {
        self.detail_list.push(PatpassDetail {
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
        self
    }

    /// Elimina la primera entrada que coincida en `service_id` y `card_holder_id`.
    pub fn remove(&mut self, service_id: &str, card_holder_id: &str) -> bool {
        if let Some(pos) = self
            .detail_list
            .iter()
            .position(|d| d.service_id == service_id && d.card_holder_id == card_holder_id)
        {
            self.detail_list.remove(pos);
            true
        } else {
            false
        }
    }

    /// Retorna un slice inmutable con los detalles agregados.
    pub fn details(&self) -> &[PatpassDetail] {
        &self.detail_list
    }
}
