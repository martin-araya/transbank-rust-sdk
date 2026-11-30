//! Oneclick Mall SDK clients (`cl.transbank.webpay.oneclick`).

use super::model::MallTransactionCreateDetails;
use super::requests::{
    InscriptionDeleteRequest, InscriptionStartRequest, MallTransactionRefundRequest,
    QueryBinRequest, TransactionAuthorizeRequest,
};
use super::responses::{
    OneclickMallInscriptionFinishResponse, OneclickMallInscriptionStartResponse,
    OneclickMallQueryBinResponse, OneclickMallTransactionAuthorizeResponse,
    OneclickMallTransactionCaptureResponse, OneclickMallTransactionRefundResponse,
    OneclickMallTransactionStatusResponse,
};
use crate::common::{api_constants, IntegrationType};
use crate::util::api_resource::{execute_as, execute_no_content_as};
use crate::util::http::{HttpClient, RequestMethod};
use crate::validation::{has_elements, has_text_trim_with_max_length, has_text_with_max_length};
use crate::webpay::common::{MallTransactionCaptureRequest, WebpayOptions};
use crate::webpay::exception::{WebpayError, WebpayErrorKind};

pub(crate) fn prepare_inscription_start(
    username: &str,
    email: &str,
    response_url: &str,
) -> Result<(String, InscriptionStartRequest), WebpayError> {
    has_text_trim_with_max_length(username, api_constants::USER_NAME_LENGTH, "username")?;
    has_text_trim_with_max_length(email, api_constants::EMAIL_LENGTH, "email")?;
    has_text_with_max_length(
        response_url,
        api_constants::RETURN_URL_LENGTH,
        "responseUrl",
    )?;
    let endpoint = format!("{}/inscriptions", api_constants::ONECLICK_ENDPOINT);
    let request = InscriptionStartRequest {
        username: username.to_string(),
        email: email.to_string(),
        response_url: response_url.to_string(),
    };
    Ok((endpoint, request))
}

pub(crate) fn prepare_inscription_finish(token: &str) -> Result<String, WebpayError> {
    has_text_with_max_length(
        token,
        api_constants::TOKEN_LENGTH,
        api_constants::TOKEN_TEXT,
    )?;
    Ok(format!(
        "{}/inscriptions/{token}",
        api_constants::ONECLICK_ENDPOINT
    ))
}

pub(crate) fn prepare_inscription_delete(
    tbk_user: &str,
    username: &str,
) -> Result<(String, InscriptionDeleteRequest), WebpayError> {
    has_text_trim_with_max_length(username, api_constants::USER_NAME_LENGTH, "username")?;
    has_text_with_max_length(tbk_user, api_constants::TBK_USER_LENGTH, "tbkUser")?;
    let endpoint = format!("{}/inscriptions", api_constants::ONECLICK_ENDPOINT);
    let request = InscriptionDeleteRequest {
        username: username.to_string(),
        tbk_user: tbk_user.to_string(),
    };
    Ok((endpoint, request))
}

pub(crate) fn prepare_authorize(
    username: &str,
    tbk_user: &str,
    parent_buy_order: &str,
    details: &MallTransactionCreateDetails,
) -> Result<(String, TransactionAuthorizeRequest), WebpayError> {
    has_text_with_max_length(username, api_constants::USER_NAME_LENGTH, "username")?;
    has_text_with_max_length(tbk_user, api_constants::TBK_USER_LENGTH, "tbkUser")?;
    has_text_with_max_length(
        parent_buy_order,
        api_constants::BUY_ORDER_LENGTH,
        "parentBuyOrder",
    )?;
    has_elements(details.details(), "details")?;

    for item in details.details() {
        has_text_with_max_length(
            &item.commerce_code,
            api_constants::COMMERCE_CODE_LENGTH,
            "details.commerceCode",
        )?;
        has_text_with_max_length(
            &item.buy_order,
            api_constants::BUY_ORDER_LENGTH,
            "details.buyOrder",
        )?;
    }

    let endpoint = format!("{}/transactions", api_constants::ONECLICK_ENDPOINT);
    let request = TransactionAuthorizeRequest {
        username: username.to_string(),
        tbk_user: tbk_user.to_string(),
        buy_order: parent_buy_order.to_string(),
        details: details.details().to_vec(),
    };
    Ok((endpoint, request))
}

pub(crate) fn prepare_refund(
    buy_order: &str,
    child_commerce_code: &str,
    child_buy_order: &str,
    amount: f64,
) -> Result<(String, MallTransactionRefundRequest), WebpayError> {
    has_text_with_max_length(
        child_commerce_code,
        api_constants::COMMERCE_CODE_LENGTH,
        "childCommerceCode",
    )?;
    has_text_with_max_length(buy_order, api_constants::BUY_ORDER_LENGTH, "buyOrder")?;
    has_text_with_max_length(
        child_buy_order,
        api_constants::BUY_ORDER_LENGTH,
        "childBuyOrder",
    )?;

    let endpoint = format!(
        "{}/transactions/{buy_order}/refunds",
        api_constants::ONECLICK_ENDPOINT
    );
    let request = MallTransactionRefundRequest {
        commerce_code: child_commerce_code.to_string(),
        detail_buy_order: child_buy_order.to_string(),
        amount,
    };
    Ok((endpoint, request))
}

pub(crate) fn prepare_status(buy_order: &str) -> Result<String, WebpayError> {
    has_text_with_max_length(buy_order, api_constants::BUY_ORDER_LENGTH, "buyOrder")?;
    Ok(format!(
        "{}/transactions/{buy_order}",
        api_constants::ONECLICK_ENDPOINT
    ))
}

pub(crate) fn prepare_capture(
    child_commerce_code: &str,
    child_buy_order: &str,
    authorization_code: &str,
    capture_amount: f64,
) -> Result<(String, MallTransactionCaptureRequest), WebpayError> {
    has_text_with_max_length(
        child_commerce_code,
        api_constants::COMMERCE_CODE_LENGTH,
        "childCommerceCode",
    )?;
    has_text_with_max_length(
        child_buy_order,
        api_constants::BUY_ORDER_LENGTH,
        "childBuyOrder",
    )?;
    has_text_with_max_length(
        authorization_code,
        api_constants::AUTHORIZATION_CODE_LENGTH,
        "authorizationCode",
    )?;

    let endpoint = format!("{}/transactions/capture", api_constants::ONECLICK_ENDPOINT);
    let request = MallTransactionCaptureRequest {
        commerce_code: child_commerce_code.to_string(),
        buy_order: child_buy_order.to_string(),
        authorization_code: authorization_code.to_string(),
        capture_amount,
    };
    Ok((endpoint, request))
}

pub(crate) fn prepare_query_bin(tbk_user: &str) -> Result<(String, QueryBinRequest), WebpayError> {
    has_text_trim_with_max_length(tbk_user, api_constants::TBK_USER_LENGTH, "tbkUser")?;
    let endpoint = format!("{}/bin_info", api_constants::ONECLICK_ENDPOINT);
    let request = QueryBinRequest {
        tbk_user: tbk_user.to_string(),
    };
    Ok((endpoint, request))
}

/// Cliente asíncrono para inscripciones **Oneclick Mall** (`Oneclick.MallInscription`).
///
/// Gestiona el ciclo de vida del enrolamiento (`start` → redirección POST `TBK_TOKEN` → `finish` → `delete`)
/// sobre `rswebpaytransaction/api/oneclick/v1.2/inscriptions`.
///
/// # Examples
/// ```rust,no_run
/// # async fn ejemplo() -> Result<(), transbank_rust_sdk::WebpayError> {
/// use transbank_rust_sdk::{
///     integration_api_keys, integration_commerce_codes, OneclickMallInscription,
/// };
///
/// let ins = OneclickMallInscription::build_for_integration(
///     integration_commerce_codes::ONECLICK_MALL,
///     integration_api_keys::WEBPAY,
/// );
/// let started = ins
///     .start("juanperez", "juan@comercio.cl", "https://mi-comercio.cl/fin-inscripcion")
///     .await?;
/// println!("url={:?}, token={:?}", started.url_webpay, started.token);
/// # Ok(())
/// # }
/// ```
#[derive(Debug, Clone)]
pub struct MallInscription {
    options: WebpayOptions,
    client: HttpClient,
}

impl MallInscription {
    /// Crea un cliente reutilizando el pool HTTP compartido de [`HttpClient::new`].
    pub fn new(options: WebpayOptions) -> Self {
        Self {
            options,
            client: HttpClient::new(),
        }
    }

    /// Crea un cliente inyectando un [`HttpClient`] personalizado.
    pub fn with_client(options: WebpayOptions, client: HttpClient) -> Self {
        Self { options, client }
    }

    /// Construye un cliente para el ambiente de integración (`IntegrationType::Test`).
    pub fn build_for_integration(
        commerce_code: impl Into<String>,
        api_key: impl Into<String>,
    ) -> Self {
        Self::new(WebpayOptions::new(
            commerce_code,
            api_key,
            IntegrationType::Test,
        ))
    }

    /// Construye un cliente para el ambiente productivo (`IntegrationType::Live`).
    pub fn build_for_production(
        commerce_code: impl Into<String>,
        api_key: impl Into<String>,
    ) -> Self {
        Self::new(WebpayOptions::new(
            commerce_code,
            api_key,
            IntegrationType::Live,
        ))
    }

    /// Retorna las opciones Webpay configuradas.
    pub fn options(&self) -> &WebpayOptions {
        &self.options
    }

    /// Inicia una inscripción de tarjeta Oneclick (`POST /rswebpaytransaction/api/oneclick/v1.2/inscriptions`).
    ///
    /// # Parámetros y límites
    /// - `username`: identificador del cliente en el comercio (sin espacios al borde `<= U+0020`, máx. 40 UTF-16).
    /// - `email`: correo electrónico del cliente (sin espacios al borde `<= U+0020`, máx. 100 UTF-16).
    /// - `response_url`: URL de retorno post-enrolamiento (no vacía, máx. 256 UTF-16).
    ///
    /// # Errors
    /// Retorna [`WebpayError`] con [`WebpayErrorKind::InscriptionStart`].
    pub async fn start(
        &self,
        username: &str,
        email: &str,
        response_url: &str,
    ) -> Result<OneclickMallInscriptionStartResponse, WebpayError> {
        let (endpoint, request) = prepare_inscription_start(username, email, response_url)?;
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

    /// Confirma y obtiene el `tbk_user` definitivo (`PUT /rswebpaytransaction/api/oneclick/v1.2/inscriptions/{token}`).
    ///
    /// # Parámetros y límites
    /// - `token`: parámetro `TBK_TOKEN` recibido al retornar desde Webpay (no vacío, máx. 64 UTF-16).
    ///
    /// # Errors
    /// Retorna [`WebpayError`] con [`WebpayErrorKind::InscriptionFinish`].
    pub async fn finish(
        &self,
        token: &str,
    ) -> Result<OneclickMallInscriptionFinishResponse, WebpayError> {
        let endpoint = prepare_inscription_finish(token)?;
        execute_as(
            &self.client,
            &endpoint,
            RequestMethod::Put,
            Option::<&()>::None,
            &self.options,
            WebpayErrorKind::InscriptionFinish,
        )
        .await
    }

    /// Elimina una inscripción activa (`DELETE /rswebpaytransaction/api/oneclick/v1.2/inscriptions`).
    ///
    /// Transbank responde HTTP `204 No Content` en caso de éxito y este método retorna `Ok(true)`.
    ///
    /// # Parámetros y límites
    /// - `tbk_user`: identificador obtenido en `finish` (no vacío, máx. 40 UTF-16).
    /// - `username`: usuario asociado (sin espacios al borde `<= U+0020`, máx. 40 UTF-16).
    ///
    /// # Errors
    /// Retorna [`WebpayError`] con [`WebpayErrorKind::InscriptionDelete`].
    pub async fn delete(&self, tbk_user: &str, username: &str) -> Result<bool, WebpayError> {
        let (endpoint, request) = prepare_inscription_delete(tbk_user, username)?;
        execute_no_content_as(
            &self.client,
            &endpoint,
            RequestMethod::Delete,
            Some(&request),
            &self.options,
            WebpayErrorKind::InscriptionDelete,
        )
        .await?;
        Ok(true)
    }
}

/// Cliente asíncrono para transacciones **Oneclick Mall y Mall Diferido** (`Oneclick.MallTransaction`).
///
/// Ejecuta cobros sin interacción del tarjetahabiente usando `username` + `tbk_user`
/// sobre `rswebpaytransaction/api/oneclick/v1.2/transactions`.
///
/// # Examples
/// ```rust,no_run
/// # async fn ejemplo() -> Result<(), transbank_rust_sdk::WebpayError> {
/// use transbank_rust_sdk::webpay::oneclick::model::MallTransactionCreateDetails;
/// use transbank_rust_sdk::{
///     integration_api_keys, integration_commerce_codes, OneclickMallTransaction,
/// };
///
/// let tx = OneclickMallTransaction::build_for_integration(
///     integration_commerce_codes::ONECLICK_MALL,
///     integration_api_keys::WEBPAY,
/// );
/// let details = MallTransactionCreateDetails::build_without_installments(
///     1_500.0,
///     integration_commerce_codes::ONECLICK_MALL_CHILD1,
///     "child-order-1",
/// );
/// let auth = tx
///     .authorize("juanperez", "tbk-user-token", "parent-order-1", &details)
///     .await?;
/// println!("details={:?}", auth.details);
/// # Ok(())
/// # }
/// ```
#[derive(Debug, Clone)]
pub struct MallTransaction {
    options: WebpayOptions,
    client: HttpClient,
}

impl MallTransaction {
    /// Crea un cliente reutilizando el pool HTTP compartido.
    pub fn new(options: WebpayOptions) -> Self {
        Self {
            options,
            client: HttpClient::new(),
        }
    }

    /// Crea un cliente inyectando un [`HttpClient`] personalizado.
    pub fn with_client(options: WebpayOptions, client: HttpClient) -> Self {
        Self { options, client }
    }

    /// Construye un cliente para integración (`IntegrationType::Test`).
    pub fn build_for_integration(
        commerce_code: impl Into<String>,
        api_key: impl Into<String>,
    ) -> Self {
        Self::new(WebpayOptions::new(
            commerce_code,
            api_key,
            IntegrationType::Test,
        ))
    }

    /// Construye un cliente para producción (`IntegrationType::Live`).
    pub fn build_for_production(
        commerce_code: impl Into<String>,
        api_key: impl Into<String>,
    ) -> Self {
        Self::new(WebpayOptions::new(
            commerce_code,
            api_key,
            IntegrationType::Live,
        ))
    }

    /// Retorna las opciones Webpay configuradas.
    pub fn options(&self) -> &WebpayOptions {
        &self.options
    }

    /// Autoriza un pago Oneclick Mall (`POST /rswebpaytransaction/api/oneclick/v1.2/transactions`).
    ///
    /// # Parámetros y límites
    /// - `username`: usuario enrolado (no vacío, máx. 40 UTF-16).
    /// - `tbk_user`: token de inscripción obtenido en `finish` (no vacío, máx. 40 UTF-16).
    /// - `parent_buy_order`: orden de compra padre (no vacía, máx. 26 UTF-16).
    /// - `details`: lista no vacía de tiendas hijas (`commerce_code` máx. 12, `buy_order` máx. 26).
    ///
    /// # Errors
    /// Retorna [`WebpayError`] con [`WebpayErrorKind::TransactionAuthorize`].
    pub async fn authorize(
        &self,
        username: &str,
        tbk_user: &str,
        parent_buy_order: &str,
        details: &MallTransactionCreateDetails,
    ) -> Result<OneclickMallTransactionAuthorizeResponse, WebpayError> {
        let (endpoint, request) = prepare_authorize(username, tbk_user, parent_buy_order, details)?;
        execute_as(
            &self.client,
            &endpoint,
            RequestMethod::Post,
            Some(&request),
            &self.options,
            WebpayErrorKind::TransactionAuthorize,
        )
        .await
    }

    /// Reversa o anula un cobro hijo Oneclick (`POST /rswebpaytransaction/api/oneclick/v1.2/transactions/{buy_order}/refunds`).
    ///
    /// # Parámetros y límites
    /// - `buy_order`: orden de compra padre (máx. 26 UTF-16).
    /// - `child_commerce_code`: código de comercio de la tienda hija (máx. 12 UTF-16).
    /// - `child_buy_order`: orden de compra de la tienda hija (máx. 26 UTF-16).
    /// - `amount`: monto a reversar o anular.
    ///
    /// # Errors
    /// Retorna [`WebpayError`] con [`WebpayErrorKind::TransactionRefund`].
    pub async fn refund(
        &self,
        buy_order: &str,
        child_commerce_code: &str,
        child_buy_order: &str,
        amount: f64,
    ) -> Result<OneclickMallTransactionRefundResponse, WebpayError> {
        let (endpoint, request) =
            prepare_refund(buy_order, child_commerce_code, child_buy_order, amount)?;
        execute_as(
            &self.client,
            &endpoint,
            RequestMethod::Post,
            Some(&request),
            &self.options,
            WebpayErrorKind::TransactionRefund,
        )
        .await
    }

    /// Consulta el estado de una transacción Oneclick Mall (`GET /rswebpaytransaction/api/oneclick/v1.2/transactions/{buy_order}`).
    ///
    /// # Parámetros y límites
    /// - `buy_order`: orden de compra padre (máx. 26 UTF-16).
    ///
    /// # Errors
    /// Retorna [`WebpayError`] con [`WebpayErrorKind::TransactionStatus`].
    pub async fn status(
        &self,
        buy_order: &str,
    ) -> Result<OneclickMallTransactionStatusResponse, WebpayError> {
        let endpoint = prepare_status(buy_order)?;
        execute_as(
            &self.client,
            &endpoint,
            RequestMethod::Get,
            Option::<&()>::None,
            &self.options,
            WebpayErrorKind::TransactionStatus,
        )
        .await
    }

    /// Captura un cobro hijo previamente autorizado en modalidad Oneclick Mall Diferido
    /// (`PUT /rswebpaytransaction/api/oneclick/v1.2/transactions/capture`).
    ///
    /// # Parámetros y límites
    /// - `child_commerce_code`: código de comercio hijo diferido (máx. 12 UTF-16).
    /// - `child_buy_order`: orden de compra hija (máx. 26 UTF-16).
    /// - `authorization_code`: código de autorización obtenido en `authorize` (máx. 6 UTF-16).
    /// - `capture_amount`: monto a capturar.
    ///
    /// # Errors
    /// Retorna [`WebpayError`] con [`WebpayErrorKind::TransactionCapture`].
    pub async fn capture(
        &self,
        child_commerce_code: &str,
        child_buy_order: &str,
        authorization_code: &str,
        capture_amount: f64,
    ) -> Result<OneclickMallTransactionCaptureResponse, WebpayError> {
        let (endpoint, request) = prepare_capture(
            child_commerce_code,
            child_buy_order,
            authorization_code,
            capture_amount,
        )?;
        execute_as(
            &self.client,
            &endpoint,
            RequestMethod::Put,
            Some(&request),
            &self.options,
            WebpayErrorKind::TransactionCapture,
        )
        .await
    }
}

/// Cliente asíncrono para consultar información de BIN en **Oneclick Mall** (`Oneclick.MallBinInfo`).
///
/// Permite conocer banco emisor, marca y tipo de producto de una tarjeta ya inscrita antes de autorizar cobros.
#[derive(Debug, Clone)]
pub struct MallBinInfo {
    options: WebpayOptions,
    client: HttpClient,
}

impl MallBinInfo {
    /// Crea un cliente reutilizando el pool HTTP compartido.
    pub fn new(options: WebpayOptions) -> Self {
        Self {
            options,
            client: HttpClient::new(),
        }
    }

    /// Crea un cliente inyectando un [`HttpClient`] personalizado.
    pub fn with_client(options: WebpayOptions, client: HttpClient) -> Self {
        Self { options, client }
    }

    /// Construye un cliente para integración (`IntegrationType::Test`).
    pub fn build_for_integration(
        commerce_code: impl Into<String>,
        api_key: impl Into<String>,
    ) -> Self {
        Self::new(WebpayOptions::new(
            commerce_code,
            api_key,
            IntegrationType::Test,
        ))
    }

    /// Construye un cliente para producción (`IntegrationType::Live`).
    pub fn build_for_production(
        commerce_code: impl Into<String>,
        api_key: impl Into<String>,
    ) -> Self {
        Self::new(WebpayOptions::new(
            commerce_code,
            api_key,
            IntegrationType::Live,
        ))
    }

    /// Retorna las opciones Webpay configuradas.
    pub fn options(&self) -> &WebpayOptions {
        &self.options
    }

    /// Consulta el emisor, marca y tipo de pago de una tarjeta inscrita (`POST /rswebpaytransaction/api/oneclick/v1.2/bin_info`).
    ///
    /// # Parámetros y límites
    /// - `tbk_user`: token `tbk_user` obtenido en `MallInscription::finish` (sin espacios al borde `<= U+0020`, máx. 40 UTF-16).
    ///
    /// # Errors
    /// Retorna [`WebpayError`] con [`WebpayErrorKind::QueryBin`].
    ///
    /// # Examples
    /// ```rust,no_run
    /// # async fn ejemplo() -> Result<(), transbank_rust_sdk::WebpayError> {
    /// use transbank_rust_sdk::{integration_api_keys, integration_commerce_codes, OneclickMallBinInfo};
    ///
    /// let bin = OneclickMallBinInfo::build_for_integration(
    ///     integration_commerce_codes::ONECLICK_MALL,
    ///     integration_api_keys::WEBPAY,
    /// );
    /// let info = bin.query_bin("b6bd6ba3-e718-4107-9386-d2b099a8dd42").await?;
    /// println!("emisor={:?}, marca={:?}", info.bin_issuer, info.bin_brand);
    /// # Ok(())
    /// # }
    /// ```
    pub async fn query_bin(
        &self,
        tbk_user: &str,
    ) -> Result<OneclickMallQueryBinResponse, WebpayError> {
        let (endpoint, request) = prepare_query_bin(tbk_user)?;
        execute_as(
            &self.client,
            &endpoint,
            RequestMethod::Post,
            Some(&request),
            &self.options,
            WebpayErrorKind::QueryBin,
        )
        .await
    }
}

#[cfg(test)]
mod tests {
    use super::{
        prepare_authorize, prepare_capture, prepare_inscription_delete, prepare_inscription_finish,
        prepare_inscription_start, prepare_query_bin, prepare_refund, prepare_status,
    };
    use crate::common::api_constants;
    use crate::webpay::oneclick::model::{MallTransactionCreateDetails, OneclickDetail};
    use crate::webpay::oneclick::responses::{
        InscriptionStartResponse, OneclickMallInscriptionDeleteResponse,
    };

    #[test]
    fn model_containers_and_legacy_responses_work_correctly() {
        let mut details = MallTransactionCreateDetails::build()
            .add(1000.0, "597055555542", "bo-1", 3)
            .add_without_installments(2000.0, "597055555543", "bo-2")
            .add_optional(3000.0, "597055555548", "bo-3", Some(6));
        assert_eq!(details.details().len(), 3);
        assert_eq!(details.details()[0].installments_number, Some(3));
        assert_eq!(details.details()[1].installments_number, None);
        assert_eq!(details.details()[2].installments_number, Some(6));

        // Ensure JSON skips installments_number when None.
        let detail_json = serde_json::to_value(&details.details()[1]).expect("serialize detail");
        assert!(detail_json.get("installments_number").is_none());

        // ADR-006: matching commerce_code != buy_order mismatch must not wrongly remove.
        assert!(!details.remove(1000.0, "597055555542", "597055555542", 3));
        assert!(!details.remove(1000.0, "597055555542", "bo-1", 4));
        assert!(!details.remove(999.0, "597055555542", "bo-1", 3));
        assert!(details.remove(1000.0, "597055555542", "bo-1", 3));
        assert!(!details.remove_optional(2000.0, "597055555543", "bo-2", Some(0)));
        assert!(details.remove_optional(2000.0, "597055555543", "bo-2", None));
        assert!(details.remove_optional(3000.0, "597055555548", "bo-3", Some(6)));
        assert!(details.details().is_empty());

        let with_opt =
            MallTransactionCreateDetails::build_with_optional(500.0, "597055555542", "bo", None);
        assert_eq!(
            with_opt.details(),
            &[OneclickDetail {
                amount: 500.0,
                commerce_code: "597055555542".to_string(),
                buy_order: "bo".to_string(),
                installments_number: None,
            }]
        );

        let legacy: InscriptionStartResponse = serde_json::from_str(
            r#"{"token":"t","url_webpay":"https://u","error_message":"warn"}"#,
        )
        .expect("legacy start response");
        assert_eq!(legacy.token.as_deref(), Some("t"));
        assert_eq!(legacy.error_message.as_deref(), Some("warn"));

        let empty_del: OneclickMallInscriptionDeleteResponse =
            serde_json::from_str("{}").expect("empty delete response");
        assert_eq!(empty_del, OneclickMallInscriptionDeleteResponse::default());
    }

    #[test]
    fn prepare_inscription_and_bin_enforce_utf16_and_trim_boundaries() {
        // Exact UTF-16 & control-char trim boundaries for start(username, email, response_url)
        let exact_user_utf16 = format!("{}👍", "u".repeat(api_constants::USER_NAME_LENGTH - 2));
        let over_user_utf16 = format!("{}👍", "u".repeat(api_constants::USER_NAME_LENGTH - 1));
        let exact_email_utf16 = format!("{}👍", "e".repeat(api_constants::EMAIL_LENGTH - 2));
        let over_email_utf16 = format!("{}👍", "e".repeat(api_constants::EMAIL_LENGTH - 1));
        let exact_url_utf16 = format!("{}👍", "r".repeat(api_constants::RETURN_URL_LENGTH - 2));
        let over_url_utf16 = format!("{}👍", "r".repeat(api_constants::RETURN_URL_LENGTH - 1));

        let (endpoint, req) =
            prepare_inscription_start(&exact_user_utf16, &exact_email_utf16, &exact_url_utf16)
                .expect("exact utf16 start limits");
        assert_eq!(
            endpoint,
            "rswebpaytransaction/api/oneclick/v1.2/inscriptions"
        );
        assert_eq!(req.username, exact_user_utf16);
        assert_eq!(req.email, exact_email_utf16);
        assert_eq!(req.response_url, exact_url_utf16);

        // Non-breaking space (U+00A0) is NOT trimmed by Java String.trim()
        assert!(
            prepare_inscription_start("\u{00a0}user", "a@b.cl", "https://ret.cl").is_ok(),
            "NBSP must not trigger trim validation error"
        );
        // Leading/trailing control whitespace (<= U+0020) IS rejected on username and email
        for bad_ws in [" user", "user ", "\tuser", "user\u{001f}"] {
            assert!(
                prepare_inscription_start(bad_ws, "a@b.cl", "https://ret.cl")
                    .unwrap_err()
                    .message()
                    .contains("username")
            );
            assert!(prepare_inscription_start("user", bad_ws, "https://ret.cl")
                .unwrap_err()
                .message()
                .contains("email"));
        }
        // responseUrl uses has_text_with_max_length (allows leading/trailing spaces if text exists)
        assert!(prepare_inscription_start("user", "a@b.cl", " https://ret.cl ").is_ok());

        for blank in ["", "   \n\t "] {
            assert!(prepare_inscription_start(blank, "a@b.cl", "https://ret.cl").is_err());
            assert!(prepare_inscription_start("user", blank, "https://ret.cl").is_err());
            assert!(prepare_inscription_start("user", "a@b.cl", blank).is_err());
        }
        assert!(
            prepare_inscription_start(&over_user_utf16, "a@b.cl", "https://ret.cl")
                .unwrap_err()
                .message()
                .contains("username")
        );
        assert!(
            prepare_inscription_start("user", &over_email_utf16, "https://ret.cl")
                .unwrap_err()
                .message()
                .contains("email")
        );
        assert!(prepare_inscription_start("user", "a@b.cl", &over_url_utf16)
            .unwrap_err()
            .message()
            .contains("responseUrl"));

        // finish(token)
        let exact_token_utf16 = format!("{}👍", "t".repeat(api_constants::TOKEN_LENGTH - 2));
        let over_token_utf16 = format!("{}👍", "t".repeat(api_constants::TOKEN_LENGTH - 1));
        assert_eq!(
            prepare_inscription_finish(&exact_token_utf16).expect("exact token"),
            format!("rswebpaytransaction/api/oneclick/v1.2/inscriptions/{exact_token_utf16}")
        );
        assert!(prepare_inscription_finish("   ").is_err());
        assert!(prepare_inscription_finish(&over_token_utf16)
            .unwrap_err()
            .message()
            .contains("token"));

        // delete(tbk_user, username): username enforces trim, tbkUser does not trim
        let exact_tbk_utf16 = format!("{}👍", "k".repeat(api_constants::TBK_USER_LENGTH - 2));
        let over_tbk_utf16 = format!("{}👍", "k".repeat(api_constants::TBK_USER_LENGTH - 1));
        let (del_ep, del_req) =
            prepare_inscription_delete(&exact_tbk_utf16, &exact_user_utf16).expect("exact delete");
        assert_eq!(del_ep, "rswebpaytransaction/api/oneclick/v1.2/inscriptions");
        assert_eq!(del_req.tbk_user, exact_tbk_utf16);
        assert!(prepare_inscription_delete(" tbk ", "user").is_ok());
        assert!(prepare_inscription_delete("tbk", " user ")
            .unwrap_err()
            .message()
            .contains("username"));
        assert!(prepare_inscription_delete(&over_tbk_utf16, "user")
            .unwrap_err()
            .message()
            .contains("tbkUser"));
        assert!(prepare_inscription_delete("tbk", &over_user_utf16)
            .unwrap_err()
            .message()
            .contains("username"));

        // query_bin(tbk_user): enforces trim + TBK_USER_LENGTH
        let (bin_ep, bin_req) = prepare_query_bin(&exact_tbk_utf16).expect("exact query_bin");
        assert_eq!(bin_ep, "rswebpaytransaction/api/oneclick/v1.2/bin_info");
        assert_eq!(bin_req.tbk_user, exact_tbk_utf16);
        assert!(prepare_query_bin("   ")
            .unwrap_err()
            .message()
            .contains("tbkUser"));
        assert!(prepare_query_bin(" tbk")
            .unwrap_err()
            .message()
            .contains("tbkUser"));
        assert!(prepare_query_bin(&over_tbk_utf16)
            .unwrap_err()
            .message()
            .contains("tbkUser"));
    }

    #[test]
    fn prepare_transaction_endpoints_enforce_exact_boundaries_and_multi_child() {
        let exact_user = "u".repeat(api_constants::USER_NAME_LENGTH);
        let over_user = "u".repeat(api_constants::USER_NAME_LENGTH + 1);
        let exact_tbk = "k".repeat(api_constants::TBK_USER_LENGTH);
        let over_tbk = "k".repeat(api_constants::TBK_USER_LENGTH + 1);
        let exact_bo_utf16 = format!("{}👍", "b".repeat(api_constants::BUY_ORDER_LENGTH - 2));
        let over_bo_utf16 = format!("{}👍", "b".repeat(api_constants::BUY_ORDER_LENGTH - 1));
        let exact_cc = "5".repeat(api_constants::COMMERCE_CODE_LENGTH);
        let over_cc = "5".repeat(api_constants::COMMERCE_CODE_LENGTH + 1);
        let exact_auth_utf16 = format!(
            "{}👍",
            "a".repeat(api_constants::AUTHORIZATION_CODE_LENGTH - 2)
        );
        let over_auth_utf16 = format!(
            "{}👍",
            "a".repeat(api_constants::AUTHORIZATION_CODE_LENGTH - 1)
        );

        // authorize
        let ok_details =
            MallTransactionCreateDetails::build_with(1000.0, &exact_cc, &exact_bo_utf16, 3)
                .add_without_installments(2000.0, &exact_cc, "child-2");
        let (auth_ep, auth_req) =
            prepare_authorize(&exact_user, &exact_tbk, &exact_bo_utf16, &ok_details)
                .expect("exact authorize");
        assert_eq!(
            auth_ep,
            "rswebpaytransaction/api/oneclick/v1.2/transactions"
        );
        assert_eq!(auth_req.details.len(), 2);

        assert!(
            prepare_authorize("user", "tbk", "bo", &MallTransactionCreateDetails::build())
                .unwrap_err()
                .message()
                .contains("details")
        );
        assert!(prepare_authorize(&over_user, "tbk", "bo", &ok_details)
            .unwrap_err()
            .message()
            .contains("username"));
        assert!(prepare_authorize("user", &over_tbk, "bo", &ok_details)
            .unwrap_err()
            .message()
            .contains("tbkUser"));
        assert!(
            prepare_authorize("user", "tbk", &over_bo_utf16, &ok_details)
                .unwrap_err()
                .message()
                .contains("parentBuyOrder")
        );

        // Validate second child detail is checked as strictly as the first
        let bad_second_cc = MallTransactionCreateDetails::build_with(100.0, &exact_cc, "c1", 1)
            .add_without_installments(200.0, &over_cc, "c2");
        assert!(prepare_authorize("user", "tbk", "bo", &bad_second_cc)
            .unwrap_err()
            .message()
            .contains("details.commerceCode"));

        let bad_second_bo = MallTransactionCreateDetails::build_with(100.0, &exact_cc, "c1", 1)
            .add_without_installments(200.0, &exact_cc, &over_bo_utf16);
        assert!(prepare_authorize("user", "tbk", "bo", &bad_second_bo)
            .unwrap_err()
            .message()
            .contains("details.buyOrder"));

        let blank_first_cc =
            MallTransactionCreateDetails::build_without_installments(10.0, " ", "c1");
        assert!(prepare_authorize("user", "tbk", "bo", &blank_first_cc).is_err());

        // status
        assert_eq!(
            prepare_status(&exact_bo_utf16).expect("exact status"),
            format!("rswebpaytransaction/api/oneclick/v1.2/transactions/{exact_bo_utf16}")
        );
        assert!(prepare_status(" ").is_err());
        assert!(prepare_status(&over_bo_utf16)
            .unwrap_err()
            .message()
            .contains("buyOrder"));

        // refund
        let (ref_ep, ref_req) = prepare_refund(&exact_bo_utf16, &exact_cc, &exact_bo_utf16, 500.0)
            .expect("exact refund");
        assert_eq!(
            ref_ep,
            format!("rswebpaytransaction/api/oneclick/v1.2/transactions/{exact_bo_utf16}/refunds")
        );
        assert_eq!(ref_req.commerce_code, exact_cc);
        assert!(prepare_refund("bo", &over_cc, "cbo", 10.0)
            .unwrap_err()
            .message()
            .contains("childCommerceCode"));
        assert!(prepare_refund(&over_bo_utf16, &exact_cc, "cbo", 10.0)
            .unwrap_err()
            .message()
            .contains("buyOrder"));
        assert!(prepare_refund("bo", &exact_cc, &over_bo_utf16, 10.0)
            .unwrap_err()
            .message()
            .contains("childBuyOrder"));

        // capture
        let (cap_ep, cap_req) =
            prepare_capture(&exact_cc, &exact_bo_utf16, &exact_auth_utf16, 100.0)
                .expect("exact capture");
        assert_eq!(
            cap_ep,
            "rswebpaytransaction/api/oneclick/v1.2/transactions/capture"
        );
        assert_eq!(cap_req.authorization_code, exact_auth_utf16);
        assert!(prepare_capture(&over_cc, "cbo", "123456", 10.0)
            .unwrap_err()
            .message()
            .contains("childCommerceCode"));
        assert!(prepare_capture(&exact_cc, &over_bo_utf16, "123456", 10.0)
            .unwrap_err()
            .message()
            .contains("childBuyOrder"));
        assert!(prepare_capture(&exact_cc, "cbo", &over_auth_utf16, 10.0)
            .unwrap_err()
            .message()
            .contains("authorizationCode"));
        assert!(prepare_capture(&exact_cc, "cbo", "  ", 10.0).is_err());
    }
}
