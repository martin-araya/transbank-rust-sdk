//! Patpass Comercio SDK facade (`cl.transbank.patpass.PatpassComercio`).

use super::model::PatpassOptions;
use super::requests::{
    PatpassComercioInscriptionStartRequest, PatpassComercioTransactionStatusRequest,
};
use super::responses::{
    PatpassComercioInscriptionStartResponse, PatpassComercioTransactionStatusResponse,
};
use crate::common::{api_constants, IntegrationType};
use crate::util::api_resource::execute_as;
use crate::util::http::{HttpClient, RequestMethod};
use crate::webpay::exception::{WebpayError, WebpayErrorKind};

/// Input parameters for [`Inscription::start`] (`commerce_code` is supplied by [`PatpassOptions`]).
#[derive(Debug, Clone, Default, PartialEq)]
pub struct PatpassStartInput {
    pub url: String,
    pub nombre: Option<String>,
    pub p_apellido: Option<String>,
    pub s_apellido: Option<String>,
    pub rut: Option<String>,
    pub service_id: String,
    pub final_url: String,
    pub monto_maximo: Option<f64>,
    pub telefono_fijo: Option<String>,
    pub telefono_celular: Option<String>,
    pub nombre_pat_pass: Option<String>,
    pub correo_persona: Option<String>,
    pub correo_comercio: Option<String>,
    pub direccion: Option<String>,
    pub ciudad: Option<String>,
}

impl PatpassStartInput {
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
}

/// Client for Patpass Comercio inscription operations (`PatpassComercio.Inscription`).
#[derive(Debug, Clone)]
pub struct Inscription {
    options: PatpassOptions,
    client: HttpClient,
}

impl Inscription {
    pub fn new(options: PatpassOptions) -> Self {
        Self {
            options,
            client: HttpClient::new(),
        }
    }

    pub fn with_client(options: PatpassOptions, client: HttpClient) -> Self {
        Self { options, client }
    }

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

    pub fn options(&self) -> &PatpassOptions {
        &self.options
    }

    pub async fn start(
        &self,
        input: PatpassStartInput,
    ) -> Result<PatpassComercioInscriptionStartResponse, WebpayError> {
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
            commerce_code: self.options.as_options().commerce_code.clone(),
            monto_maximo: input.monto_maximo,
            telefono_fijo: input.telefono_fijo,
            telefono_celular: input.telefono_celular,
            nombre_pat_pass: input.nombre_pat_pass,
            correo_persona: input.correo_persona,
            correo_comercio: input.correo_comercio,
            direccion: input.direccion,
            ciudad: input.ciudad,
        };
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

    pub async fn status(
        &self,
        token: &str,
    ) -> Result<PatpassComercioTransactionStatusResponse, WebpayError> {
        let endpoint = format!("{}/status", api_constants::PATPASS_COMERCIO_ENDPOINT);
        let request = PatpassComercioTransactionStatusRequest {
            token: token.to_string(),
        };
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
