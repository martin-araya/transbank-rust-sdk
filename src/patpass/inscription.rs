//! Fachada SDK de **Patpass Comercio** (`cl.transbank.patpass.PatpassComercio`).

use super::model::PatpassOptions;
use super::requests::{
    PatpassComercioInscriptionStartRequest, PatpassComercioTransactionStatusRequest,
};
use super::responses::{
    PatpassComercioInscriptionStartResponse, PatpassComercioTransactionStatusResponse,
};
use crate::common::{api_constants, IntegrationType};
use crate::exception::TransbankError;
use crate::util::api_resource::execute_as;
use crate::util::http::{HttpClient, RequestMethod};
use crate::validation::{has_text, has_text_with_max_length};
use crate::webpay::exception::{WebpayError, WebpayErrorKind};

/// Parámetros de entrada para [`Inscription::start`] (el `commerce_code` se toma de [`PatpassOptions`]).
#[derive(Debug, Clone, Default, PartialEq)]
pub struct PatpassStartInput {
    /// URL de retorno del comercio posterior al enrolamiento (`http`/`https`, prohíbe `localhost`/`127.0.0.1`).
    pub url: String,
    /// Primer nombre del titular (opcional en `new`, validado no vacío si `Some`).
    pub nombre: Option<String>,
    /// Apellido paterno del titular.
    pub p_apellido: Option<String>,
    /// Apellido materno del titular.
    pub s_apellido: Option<String>,
    /// RUT chileno del titular (validado con dígito verificador Módulo 11, acepta formato con/sin puntos y `11111111-1`).
    pub rut: Option<String>,
    /// Identificador del servicio suscrito por el cliente en el comercio.
    pub service_id: String,
    /// URL final donde redirigir al usuario tras visualizar el voucher (`http`/`https`, prohíbe `localhost`/`127.0.0.1`).
    pub final_url: String,
    /// Monto máximo tope de cargo mensual (`>= 0.0` finito).
    pub monto_maximo: Option<f64>,
    pub telefono_fijo: Option<String>,
    pub telefono_celular: Option<String>,
    /// Glosa visible para el cliente en su cartola PAT.
    pub nombre_pat_pass: Option<String>,
    pub correo_persona: Option<String>,
    pub correo_comercio: Option<String>,
    pub direccion: Option<String>,
    pub ciudad: Option<String>,
}

impl PatpassStartInput {
    /// Crea un input mínimo con `url`, `service_id` y `final_url` (dejando metadatos opcionales en `None`).
    pub fn new(
        url: impl Into<String>,
        service_id: impl Into<String>,
        final_url: impl Into<String>,
    ) -> Self {
        Self {
            url: url.into(),
            service_id: service_id.into(),
            final_url: final_url.into(),
            ..Default::default()
        }
    }

    /// Crea un [`PatpassStartInput`] completo con los 15 parámetros de referencia del SDK `Inscription.start`.
    #[allow(clippy::too_many_arguments)]
    pub fn full(
        url: impl Into<String>,
        name: impl Into<String>,
        first_last_name: impl Into<String>,
        second_last_name: impl Into<String>,
        rut: impl Into<String>,
        service_id: impl Into<String>,
        final_url: impl Into<String>,
        max_amount: f64,
        phone_number: impl Into<String>,
        mobile_number: impl Into<String>,
        patpass_name: impl Into<String>,
        person_email: impl Into<String>,
        commerce_email: impl Into<String>,
        address: impl Into<String>,
        city: impl Into<String>,
    ) -> Self {
        Self {
            url: url.into(),
            nombre: Some(name.into()),
            p_apellido: Some(first_last_name.into()),
            s_apellido: Some(second_last_name.into()),
            rut: Some(rut.into()),
            service_id: service_id.into(),
            final_url: final_url.into(),
            monto_maximo: Some(max_amount),
            telefono_fijo: Some(phone_number.into()),
            telefono_celular: Some(mobile_number.into()),
            nombre_pat_pass: Some(patpass_name.into()),
            correo_persona: Some(person_email.into()),
            correo_comercio: Some(commerce_email.into()),
            direccion: Some(address.into()),
            ciudad: Some(city.into()),
        }
    }
}

fn validate_patpass_url(url: &str, field_name: &str) -> Result<(), TransbankError> {
    has_text_with_max_length(url, api_constants::RETURN_URL_LENGTH, field_name)?;
    let lower = url.trim().to_ascii_lowercase();
    let Some((scheme, rest)) = lower.split_once("://") else {
        return Err(TransbankError::Validation(format!(
            "'{field_name}' must be a valid http or https URL"
        )));
    };
    if scheme != "http" && scheme != "https" {
        return Err(TransbankError::Validation(format!(
            "'{field_name}' must use http or https scheme"
        )));
    }
    let authority = rest.split(['/', '?', '#']).next().unwrap_or("");
    let host_port = authority.rsplit_once('@').map_or(authority, |(_, hp)| hp);
    let host = host_port
        .split_once(':')
        .map_or(host_port, |(h, _)| h)
        .trim_end_matches('.');
    if host.is_empty() {
        return Err(TransbankError::Validation(format!(
            "'{field_name}' must contain a valid host"
        )));
    }
    if host == "localhost" || host == "127.0.0.1" {
        return Err(TransbankError::Validation(format!(
            "'{field_name}' cannot use 'localhost' or '127.0.0.1'"
        )));
    }
    Ok(())
}

fn validate_patpass_rut(rut: &str) -> Result<(), TransbankError> {
    has_text(rut, "rut")?;
    let trimmed = rut.trim();
    let Some((raw_body, raw_dv)) = trimmed.split_once('-') else {
        return Err(TransbankError::Validation(
            "'rut' must follow the format '<digits>-<dv>'".into(),
        ));
    };
    let digits: String = raw_body.chars().filter(|&c| c != '.').collect();
    if digits.is_empty() || !digits.bytes().all(|b| b.is_ascii_digit()) || raw_dv.len() != 1 {
        return Err(TransbankError::Validation(
            "'rut' has invalid format".into(),
        ));
    }
    let dv = raw_dv
        .chars()
        .next()
        .unwrap_or_default()
        .to_ascii_uppercase();
    if digits == "11111111" && dv == '1' {
        return Ok(());
    }
    let mut sum: u32 = 0;
    let mut factor: u32 = 2;
    for byte in digits.bytes().rev() {
        sum += u32::from(byte - b'0') * factor;
        factor = if factor == 7 { 2 } else { factor + 1 };
    }
    let expected = match 11 - (sum % 11) {
        11 => '0',
        10 => 'K',
        n => char::from_digit(n, 10).unwrap_or('0'),
    };
    if dv != expected {
        return Err(TransbankError::Validation(
            "'rut' failed Modulo 11 check digit verification".into(),
        ));
    }
    Ok(())
}

pub(crate) fn prepare_start(
    options: &PatpassOptions,
    input: PatpassStartInput,
) -> Result<(String, PatpassComercioInscriptionStartRequest), WebpayError> {
    let validate = || -> Result<(), TransbankError> {
        validate_patpass_url(&input.url, "url")?;
        validate_patpass_url(&input.final_url, "finalUrl")?;
        has_text(&input.service_id, "serviceId")?;
        has_text(&options.as_options().commerce_code, "commerceCode")?;
        for (value, field_name) in [
            (&input.nombre, "firstName"),
            (&input.p_apellido, "fLastname"),
            (&input.s_apellido, "sLastname"),
            (&input.telefono_fijo, "phoneNumber"),
            (&input.telefono_celular, "mobileNumber"),
            (&input.nombre_pat_pass, "patPassName"),
            (&input.correo_persona, "userEmail"),
            (&input.correo_comercio, "commerceEmail"),
            (&input.direccion, "userAddress"),
            (&input.ciudad, "userCity"),
        ] {
            if let Some(text) = value {
                has_text(text, field_name)?;
            }
        }
        if let Some(rut) = &input.rut {
            validate_patpass_rut(rut)?;
        }
        if let Some(max_amount) = input.monto_maximo {
            if !max_amount.is_finite() || max_amount < 0.0 {
                return Err(TransbankError::Validation(
                    "'maxAmount' must be a non-negative finite number".into(),
                ));
            }
        }
        Ok(())
    };
    validate()
        .map_err(|err| WebpayError::from_transbank(WebpayErrorKind::InscriptionStart, err))?;

    let endpoint = format!(
        "{}/patInscription",
        api_constants::PATPASS_COMERCIO_ENDPOINT
    );
    let request = PatpassComercioInscriptionStartRequest {
        url: input.url,
        nombre: input.nombre,
        p_apellido: input.p_apellido,
        s_apellido: input.s_apellido,
        rut: input.rut,
        service_id: input.service_id,
        final_url: input.final_url,
        commerce_code: options.as_options().commerce_code.clone(),
        monto_maximo: input.monto_maximo,
        telefono_fijo: input.telefono_fijo,
        telefono_celular: input.telefono_celular,
        nombre_pat_pass: input.nombre_pat_pass,
        correo_persona: input.correo_persona,
        correo_comercio: input.correo_comercio,
        direccion: input.direccion,
        ciudad: input.ciudad,
    };
    Ok((endpoint, request))
}

pub(crate) fn prepare_status(
    token: &str,
) -> Result<(String, PatpassComercioTransactionStatusRequest), WebpayError> {
    has_text_with_max_length(
        token,
        api_constants::TOKEN_LENGTH,
        api_constants::TOKEN_TEXT,
    )
    .map_err(|err| WebpayError::from_transbank(WebpayErrorKind::TransactionStatus, err))?;
    let endpoint = format!("{}/status", api_constants::PATPASS_COMERCIO_ENDPOINT);
    let request = PatpassComercioTransactionStatusRequest {
        token: token.to_string(),
    };
    Ok((endpoint, request))
}

/// Cliente asíncrono para inscripciones **Patpass Comercio** (`PatpassComercio.Inscription`).
///
/// Envía cabeceras `Commercecode` y `Authorization` sobre `restpatpass/v1/services`.
///
/// # Examples
/// ```rust,no_run
/// # async fn ejemplo() -> Result<(), transbank_rust_sdk::WebpayError> {
/// use transbank_rust_sdk::{
///     integration_api_keys, integration_commerce_codes, PatpassInscription, PatpassStartInput,
/// };
///
/// let patpass = PatpassInscription::build_for_integration(
///     integration_commerce_codes::PATPASS_COMERCIO,
///     integration_api_keys::PATPASS_COMERCIO,
/// );
/// let started = patpass
///     .start(PatpassStartInput::new(
///         "https://mi-comercio.cl/retorno",
///         "srv-luz-100",
///         "https://mi-comercio.cl/final",
///     ))
///     .await?;
/// if let Some(form) = started.redirect_form() {
///     println!("{}", form.to_html("Ir a Patpass"));
/// }
/// # Ok(())
/// # }
/// ```
#[derive(Debug, Clone)]
pub struct Inscription {
    options: PatpassOptions,
    client: HttpClient,
}

impl Inscription {
    /// Crea un cliente reutilizando el pool HTTP por defecto.
    pub fn new(options: PatpassOptions) -> Self {
        Self {
            options,
            client: HttpClient::new(),
        }
    }

    /// Crea un cliente inyectando un [`HttpClient`] personalizado.
    pub fn with_client(options: PatpassOptions, client: HttpClient) -> Self {
        Self { options, client }
    }

    /// Construye un cliente apuntando al ambiente de integración Patpass (`IntegrationType::Test`).
    pub fn build_for_integration(
        commerce_code: impl Into<String>,
        api_key: impl Into<String>,
    ) -> Self {
        Self::new(PatpassOptions::new(
            commerce_code,
            api_key,
            IntegrationType::Test,
        ))
    }

    /// Construye un cliente apuntando al ambiente productivo Patpass (`IntegrationType::Live`).
    pub fn build_for_production(
        commerce_code: impl Into<String>,
        api_key: impl Into<String>,
    ) -> Self {
        Self::new(PatpassOptions::new(
            commerce_code,
            api_key,
            IntegrationType::Live,
        ))
    }

    /// Retorna las opciones Patpass Comercio configuradas.
    pub fn options(&self) -> &PatpassOptions {
        &self.options
    }

    /// Inicia una inscripción Patpass Comercio (`POST /restpatpass/v1/services/patInscription`).
    ///
    /// Valida localmente URLs `http`/`https` sin `localhost`/`127.0.0.1`, campos de texto no vacíos,
    /// dígito verificador RUT Módulo 11 (si está presente) y `monto_maximo >= 0.0` finito.
    ///
    /// # Errors
    /// Retorna [`WebpayError`] con [`WebpayErrorKind::InscriptionStart`].
    pub async fn start(
        &self,
        input: PatpassStartInput,
    ) -> Result<PatpassComercioInscriptionStartResponse, WebpayError> {
        let (endpoint, request) = prepare_start(&self.options, input)?;
        execute_as(
            &self.client,
            &endpoint,
            RequestMethod::Post,
            Some(&request),
            &self.options,
            WebpayErrorKind::InscriptionStart,
        )
        .await
    }

    /// Inicia una inscripción Patpass Comercio recibiendo explícitamente los 15 parámetros del SDK Java.
    ///
    /// Delega internamente en [`Self::start`] tras construir [`PatpassStartInput::full`].
    ///
    /// # Errors
    /// Retorna [`WebpayError`] con [`WebpayErrorKind::InscriptionStart`].
    #[allow(clippy::too_many_arguments)]
    pub async fn start_full(
        &self,
        url: impl Into<String>,
        name: impl Into<String>,
        first_last_name: impl Into<String>,
        second_last_name: impl Into<String>,
        rut: impl Into<String>,
        service_id: impl Into<String>,
        final_url: impl Into<String>,
        max_amount: f64,
        phone_number: impl Into<String>,
        mobile_number: impl Into<String>,
        patpass_name: impl Into<String>,
        person_email: impl Into<String>,
        commerce_email: impl Into<String>,
        address: impl Into<String>,
        city: impl Into<String>,
    ) -> Result<PatpassComercioInscriptionStartResponse, WebpayError> {
        self.start(PatpassStartInput::full(
            url,
            name,
            first_last_name,
            second_last_name,
            rut,
            service_id,
            final_url,
            max_amount,
            phone_number,
            mobile_number,
            patpass_name,
            person_email,
            commerce_email,
            address,
            city,
        ))
        .await
    }

    /// Consulta y finaliza el estado de una inscripción Patpass (`POST /restpatpass/v1/services/status`).
    ///
    /// # Parámetros y límites
    /// - `token`: token recibido en `tokenComercio` al retornar del formulario Patpass (máx. 64 UTF-16).
    ///
    /// # Errors
    /// Retorna [`WebpayError`] con [`WebpayErrorKind::TransactionStatus`].
    pub async fn status(
        &self,
        token: &str,
    ) -> Result<PatpassComercioTransactionStatusResponse, WebpayError> {
        let (endpoint, request) = prepare_status(token)?;
        execute_as(
            &self.client,
            &endpoint,
            RequestMethod::Post,
            Some(&request),
            &self.options,
            WebpayErrorKind::TransactionStatus,
        )
        .await
    }
}
