//! Transacción Completa SDK clients (`FullTransaction`, `MallFullTransaction`).

use super::model::MallTransactionCommitDetails;
use super::requests::{
    MallFullTransactionCommitRequest, MallFullTransactionCreateRequest,
    MallFullTransactionInstallmentsRequest, TransactionCommitRequest, TransactionCreateRequest,
    TransactionInstallmentsRequest,
};
use super::responses::{
    FullTransactionCaptureResponse, FullTransactionCommitResponse, FullTransactionCreateResponse,
    FullTransactionInstallmentResponse, FullTransactionRefundResponse,
    FullTransactionStatusResponse, MallFullTransactionCaptureResponse,
    MallFullTransactionCommitResponse, MallFullTransactionCreateResponse,
    MallFullTransactionInstallmentResponse, MallFullTransactionInstallmentsDetails,
    MallFullTransactionInstallmentsResponse, MallFullTransactionRefundResponse,
    MallFullTransactionStatusResponse,
};
use crate::common::{api_constants, IntegrationType};
use crate::model::MallTransactionCreateDetails;
use crate::util::api_resource::execute_as;
use crate::util::http::{HttpClient, RequestMethod};
use crate::validation::{has_elements, has_text_with_max_length};
use crate::webpay::common::WebpayOptions;
use crate::webpay::exception::{WebpayError, WebpayErrorKind};
use crate::webpay::webpayplus::transaction::{
    prepare_capture, prepare_mall_capture, prepare_mall_refund, prepare_refund,
    prepare_token_endpoint, validate_mall_details,
};

fn validate_mall_child_identifiers(
    commerce_code: &str,
    buy_order: &str,
) -> Result<(), WebpayError> {
    has_text_with_max_length(
        commerce_code,
        api_constants::COMMERCE_CODE_LENGTH,
        "details.commerceCode",
    )?;
    has_text_with_max_length(
        buy_order,
        api_constants::BUY_ORDER_LENGTH,
        "details.buyOrder",
    )?;
    Ok(())
}

pub(crate) fn prepare_full_create(
    buy_order: &str,
    session_id: &str,
    amount: f64,
    cvv: Option<i16>,
    card_number: &str,
    card_expiration_date: &str,
) -> Result<(String, TransactionCreateRequest), WebpayError> {
    has_text_with_max_length(buy_order, api_constants::BUY_ORDER_LENGTH, "buyOrder")?;
    has_text_with_max_length(session_id, api_constants::SESSION_ID_LENGTH, "sessionId")?;
    has_text_with_max_length(card_number, api_constants::CARD_NUMBER_LENGTH, "cardNumber")?;
    has_text_with_max_length(
        card_expiration_date,
        api_constants::CARD_EXPIRATION_DATE_LENGTH,
        "cardExpirationDate",
    )?;

    let endpoint = format!("{}/transactions", api_constants::WEBPAY_ENDPOINT);
    let request = TransactionCreateRequest {
        buy_order: buy_order.to_string(),
        session_id: session_id.to_string(),
        amount,
        card_number: card_number.to_string(),
        cvv,
        card_expiration_date: card_expiration_date.to_string(),
    };
    Ok((endpoint, request))
}

pub(crate) fn prepare_full_installments(
    token: &str,
    installments_number: i8,
) -> Result<(String, TransactionInstallmentsRequest), WebpayError> {
    let endpoint = prepare_token_endpoint(token, "/installments")?;
    Ok((
        endpoint,
        TransactionInstallmentsRequest {
            installments_number,
        },
    ))
}

pub(crate) fn prepare_full_commit(
    token: &str,
    id_query_installments: Option<i64>,
    deferred_period_index: Option<i8>,
    grace_period: Option<bool>,
) -> Result<(String, TransactionCommitRequest), WebpayError> {
    let endpoint = prepare_token_endpoint(token, "")?;
    let request = TransactionCommitRequest {
        id_query_installments,
        deferred_period_index,
        grace_period,
    };
    Ok((endpoint, request))
}

pub(crate) fn prepare_mall_full_create(
    buy_order: &str,
    session_id: &str,
    card_number: &str,
    card_expiration_date: &str,
    details: &MallTransactionCreateDetails,
    cvv: Option<i16>,
) -> Result<(String, MallFullTransactionCreateRequest), WebpayError> {
    has_text_with_max_length(
        buy_order,
        api_constants::BUY_ORDER_LENGTH,
        api_constants::BUY_ORDER_TEXT,
    )?;
    has_text_with_max_length(session_id, api_constants::SESSION_ID_LENGTH, "sessionId")?;
    has_text_with_max_length(card_number, api_constants::CARD_NUMBER_LENGTH, "cardNumber")?;
    has_text_with_max_length(
        card_expiration_date,
        api_constants::CARD_EXPIRATION_DATE_LENGTH,
        "cardExpirationDate",
    )?;
    validate_mall_details(details)?;

    let endpoint = format!("{}/transactions", api_constants::WEBPAY_ENDPOINT);
    let request = MallFullTransactionCreateRequest {
        buy_order: buy_order.to_string(),
        session_id: session_id.to_string(),
        card_number: card_number.to_string(),
        card_expiration_date: card_expiration_date.to_string(),
        details: details.details().to_vec(),
        cvv,
    };
    Ok((endpoint, request))
}

pub(crate) fn prepare_mall_full_installments(
    token: &str,
    details: &MallFullTransactionInstallmentsDetails,
) -> Result<(String, Vec<MallFullTransactionInstallmentsRequest>), WebpayError> {
    let endpoint = prepare_token_endpoint(token, "/installments")?;
    has_elements(details.details(), "details")?;
    let requests = details
        .details()
        .iter()
        .map(|detail| {
            validate_mall_child_identifiers(&detail.commerce_code, &detail.buy_order)?;
            Ok(MallFullTransactionInstallmentsRequest {
                commerce_code: detail.commerce_code.clone(),
                buy_order: detail.buy_order.clone(),
                installments_number: detail.installments_number,
            })
        })
        .collect::<Result<Vec<_>, WebpayError>>()?;
    Ok((endpoint, requests))
}

pub(crate) fn prepare_mall_full_commit(
    token: &str,
    details: &MallTransactionCommitDetails,
) -> Result<(String, MallFullTransactionCommitRequest), WebpayError> {
    let endpoint = prepare_token_endpoint(token, "")?;
    has_elements(details.details(), "details")?;
    for detail in details.details() {
        validate_mall_child_identifiers(&detail.commerce_code, &detail.buy_order)?;
    }
    let request = MallFullTransactionCommitRequest {
        details: details.details().to_vec(),
    };
    Ok((endpoint, request))
}

/// Client for standard and deferred Transacción Completa flows (`FullTransaction`).
/// Cliente asíncrono para **Transacción Completa Normal, Sin CVV y Diferida (`v1.2`)** (`FullTransaction`).
///
/// Permite procesar pagos enviando directamente los datos de tarjeta desde el comercio sin
/// redirección a formulario Webpay, operando sobre `rswebpaytransaction/api/webpay/v1.2/transactions`.
///
/// # Examples
/// ```rust,no_run
/// # async fn ejemplo() -> Result<(), transbank_rust_sdk::WebpayError> {
/// use transbank_rust_sdk::{integration_api_keys, integration_commerce_codes, FullTransaction};
///
/// let tx = FullTransaction::build_for_integration(
///     integration_commerce_codes::TRANSACCION_COMPLETA,
///     integration_api_keys::WEBPAY,
/// );
/// let created = tx
///     .create("bo-tc-1", "sess-1", 10_000.0, 123, "4239000000000000", "25/12")
///     .await?;
/// let token = created.token.as_deref().unwrap_or_default();
/// let committed = tx.commit(token, None, None, None).await?;
/// assert_eq!(committed.response_code, 0);
/// # Ok(())
/// # }
/// ```
#[derive(Debug, Clone)]
pub struct FullTransaction {
    options: WebpayOptions,
    client: HttpClient,
}

impl FullTransaction {
    /// Crea un cliente reutilizando el pool HTTP por defecto.
    pub fn new(options: WebpayOptions) -> Self {
        Self {
            options,
            client: HttpClient::new(),
        }
    }

    /// Crea un cliente inyectando una instancia personalizada de [`HttpClient`].
    pub fn with_client(options: WebpayOptions, client: HttpClient) -> Self {
        Self { options, client }
    }

    /// Construye un cliente apuntando al ambiente de integración (`IntegrationType::Test`).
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

    /// Construye un cliente apuntando al ambiente productivo (`IntegrationType::Live`).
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

    async fn send_create(
        &self,
        buy_order: &str,
        session_id: &str,
        amount: f64,
        cvv: Option<i16>,
        card_number: &str,
        card_expiration_date: &str,
    ) -> Result<FullTransactionCreateResponse, WebpayError> {
        let (endpoint, request) = prepare_full_create(
            buy_order,
            session_id,
            amount,
            cvv,
            card_number,
            card_expiration_date,
        )?;
        execute_as(
            &self.client,
            &endpoint,
            RequestMethod::Post,
            Some(&request),
            &self.options,
            WebpayErrorKind::TransactionCreate,
        )
        .await
    }

    /// Crea una transacción enviando `cvv` (`POST /rswebpaytransaction/api/webpay/v1.2/transactions`).
    ///
    /// # Parámetros y límites
    /// - `buy_order`: orden de compra (máx. 26 UTF-16).
    /// - `session_id`: sesión del comercio (máx. 61 UTF-16).
    /// - `amount`: monto de la transacción.
    /// - `cvv`: código de verificación de la tarjeta.
    /// - `card_number`: número de tarjeta (máx. 19 UTF-16 en API `v1.2`).
    /// - `card_expiration_date`: expiración en formato `YY/MM` (máx. 5 UTF-16).
    ///
    /// # Errors
    /// Retorna [`WebpayError`] con [`WebpayErrorKind::TransactionCreate`].
    pub async fn create(
        &self,
        buy_order: &str,
        session_id: &str,
        amount: f64,
        cvv: i16,
        card_number: &str,
        card_expiration_date: &str,
    ) -> Result<FullTransactionCreateResponse, WebpayError> {
        self.send_create(
            buy_order,
            session_id,
            amount,
            Some(cvv),
            card_number,
            card_expiration_date,
        )
        .await
    }

    /// Crea una transacción omitiendo `cvv` para comercios habilitados Sin CVV (`POST /rswebpaytransaction/api/webpay/v1.2/transactions`).
    ///
    /// Omite la clave `cvv` del JSON saliente (compatible por ejemplo con [`crate::integration_commerce_codes::TRANSACCION_COMPLETA_SIN_CVV`]).
    ///
    /// # Errors
    /// Retorna [`WebpayError`] con [`WebpayErrorKind::TransactionCreate`].
    pub async fn create_without_cvv(
        &self,
        buy_order: &str,
        session_id: &str,
        amount: f64,
        card_number: &str,
        card_expiration_date: &str,
    ) -> Result<FullTransactionCreateResponse, WebpayError> {
        self.send_create(
            buy_order,
            session_id,
            amount,
            None,
            card_number,
            card_expiration_date,
        )
        .await
    }

    /// Consulta cuotas y períodos diferidos disponibles (`POST /rswebpaytransaction/api/webpay/v1.2/transactions/{token}/installments`).
    ///
    /// Devuelve `id_query_installments` y `deferred_periods` reutilizables en [`Self::commit`].
    ///
    /// # Parámetros y límites
    /// - `token`: token devuelto por `create` (máx. 64 UTF-16).
    /// - `installments_number`: número de cuotas solicitadas.
    ///
    /// # Errors
    /// Retorna [`WebpayError`] con [`WebpayErrorKind::TransactionInstallment`].
    pub async fn installments(
        &self,
        token: &str,
        installments_number: i8,
    ) -> Result<FullTransactionInstallmentResponse, WebpayError> {
        let (endpoint, request) = prepare_full_installments(token, installments_number)?;
        execute_as(
            &self.client,
            &endpoint,
            RequestMethod::Post,
            Some(&request),
            &self.options,
            WebpayErrorKind::TransactionInstallment,
        )
        .await
    }

    /// Confirma y autoriza la transacción (`PUT /rswebpaytransaction/api/webpay/v1.2/transactions/{token}`).
    ///
    /// # Parámetros y límites
    /// - `token`: token de la transacción (máx. 64 UTF-16).
    /// - `id_query_installments`: opcional, obtenido en `installments`.
    /// - `deferred_period_index`: opcional, índice de período diferido elegido.
    /// - `grace_period`: opcional, período de gracia (`Some(true/false)` o `None` para omitir).
    ///
    /// # Errors
    /// Retorna [`WebpayError`] con [`WebpayErrorKind::TransactionCommit`].
    pub async fn commit(
        &self,
        token: &str,
        id_query_installments: Option<i64>,
        deferred_period_index: Option<i8>,
        grace_period: Option<bool>,
    ) -> Result<FullTransactionCommitResponse, WebpayError> {
        let (endpoint, request) = prepare_full_commit(
            token,
            id_query_installments,
            deferred_period_index,
            grace_period,
        )?;
        execute_as(
            &self.client,
            &endpoint,
            RequestMethod::Put,
            Some(&request),
            &self.options,
            WebpayErrorKind::TransactionCommit,
        )
        .await
    }

    /// Consulta el estado de la transacción (`GET /rswebpaytransaction/api/webpay/v1.2/transactions/{token}`).
    ///
    /// # Errors
    /// Retorna [`WebpayError`] con [`WebpayErrorKind::TransactionStatus`].
    pub async fn status(&self, token: &str) -> Result<FullTransactionStatusResponse, WebpayError> {
        let endpoint = prepare_token_endpoint(token, "")?;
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

    /// Reversa o anula total o parcialmente (`POST /rswebpaytransaction/api/webpay/v1.2/transactions/{token}/refunds`).
    ///
    /// # Errors
    /// Retorna [`WebpayError`] con [`WebpayErrorKind::TransactionRefund`].
    pub async fn refund(
        &self,
        token: &str,
        amount: f64,
    ) -> Result<FullTransactionRefundResponse, WebpayError> {
        let (endpoint, request) = prepare_refund(token, amount)?;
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

    /// Captura una transacción diferida previamente autorizada (`PUT /rswebpaytransaction/api/webpay/v1.2/transactions/{token}/capture`).
    ///
    /// # Errors
    /// Retorna [`WebpayError`] con [`WebpayErrorKind::TransactionCapture`].
    pub async fn capture(
        &self,
        token: &str,
        buy_order: &str,
        authorization_code: &str,
        capture_amount: f64,
    ) -> Result<FullTransactionCaptureResponse, WebpayError> {
        let (endpoint, request) =
            prepare_capture(token, buy_order, authorization_code, capture_amount)?;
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

/// Cliente asíncrono para **Transacción Completa Mall y Mall Diferido (`v1.2`)** (`MallFullTransaction`).
///
/// # Examples
/// ```rust,no_run
/// # async fn ejemplo() -> Result<(), transbank_rust_sdk::WebpayError> {
/// use transbank_rust_sdk::webpay::transaccioncompleta::model::MallTransactionCommitDetails;
/// use transbank_rust_sdk::{
///     integration_api_keys, integration_commerce_codes, MallFullTransaction,
///     MallTransactionCreateDetails,
/// };
///
/// let mall = MallFullTransaction::build_for_integration(
///     integration_commerce_codes::TRANSACCION_COMPLETA_MALL,
///     integration_api_keys::WEBPAY,
/// );
/// let details = MallTransactionCreateDetails::build_with(
///     5_000.0,
///     integration_commerce_codes::TRANSACCION_COMPLETA_MALL_CHILD1,
///     "child-1",
/// );
/// let created = mall
///     .create("parent-1", "sess-1", "4239000000000000", "25/12", &details, Some(123))
///     .await?;
/// let token = created.token.as_deref().unwrap_or_default();
/// let commit_details = MallTransactionCommitDetails::build_without_installments(
///     integration_commerce_codes::TRANSACCION_COMPLETA_MALL_CHILD1,
///     "child-1",
/// );
/// let committed = mall.commit(token, &commit_details).await?;
/// assert!(!committed.details.is_empty());
/// # Ok(())
/// # }
/// ```
#[derive(Debug, Clone)]
pub struct MallFullTransaction {
    options: WebpayOptions,
    client: HttpClient,
}

impl MallFullTransaction {
    /// Crea un cliente Mall reutilizando el pool HTTP por defecto.
    pub fn new(options: WebpayOptions) -> Self {
        Self {
            options,
            client: HttpClient::new(),
        }
    }

    /// Crea un cliente Mall con un [`HttpClient`] personalizado.
    pub fn with_client(options: WebpayOptions, client: HttpClient) -> Self {
        Self { options, client }
    }

    /// Construye un cliente Mall apuntando a integración (`IntegrationType::Test`).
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

    /// Construye un cliente Mall apuntando a producción (`IntegrationType::Live`).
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

    /// Crea una transacción Mall (`POST /rswebpaytransaction/api/webpay/v1.2/transactions`).
    ///
    /// Pasar `cvv: None` para comercios Mall Sin CVV o `Some(cvv)` para comercios con CVV.
    ///
    /// # Errors
    /// Retorna [`WebpayError`] con [`WebpayErrorKind::TransactionCreate`].
    pub async fn create(
        &self,
        buy_order: &str,
        session_id: &str,
        card_number: &str,
        card_expiration_date: &str,
        details: &MallTransactionCreateDetails,
        cvv: Option<i16>,
    ) -> Result<MallFullTransactionCreateResponse, WebpayError> {
        let (endpoint, request) = prepare_mall_full_create(
            buy_order,
            session_id,
            card_number,
            card_expiration_date,
            details,
            cvv,
        )?;
        execute_as(
            &self.client,
            &endpoint,
            RequestMethod::Post,
            Some(&request),
            &self.options,
            WebpayErrorKind::TransactionCreate,
        )
        .await
    }

    /// Consulta cuotas por cada tienda hija (`POST /rswebpaytransaction/api/webpay/v1.2/transactions/{token}/installments`).
    ///
    /// Ejecuta secuencialmente una llamada REST por cada entrada en `details` y acumula sus resultados
    /// en [`MallFullTransactionInstallmentsResponse`].
    ///
    /// # Errors
    /// Retorna [`WebpayError`] con [`WebpayErrorKind::TransactionInstallment`].
    pub async fn installments(
        &self,
        token: &str,
        details: &MallFullTransactionInstallmentsDetails,
    ) -> Result<MallFullTransactionInstallmentsResponse, WebpayError> {
        let (endpoint, requests) = prepare_mall_full_installments(token, details)?;
        let mut response = MallFullTransactionInstallmentsResponse::build();
        for request in requests {
            let item: MallFullTransactionInstallmentResponse = execute_as(
                &self.client,
                &endpoint,
                RequestMethod::Post,
                Some(&request),
                &self.options,
                WebpayErrorKind::TransactionInstallment,
            )
            .await?;
            response = response.add(item);
        }
        Ok(response)
    }

    /// Confirma una o más tiendas hijas (`PUT /rswebpaytransaction/api/webpay/v1.2/transactions/{token}`).
    ///
    /// # Errors
    /// Retorna [`WebpayError`] con [`WebpayErrorKind::TransactionCommit`].
    pub async fn commit(
        &self,
        token: &str,
        details: &MallTransactionCommitDetails,
    ) -> Result<MallFullTransactionCommitResponse, WebpayError> {
        let (endpoint, request) = prepare_mall_full_commit(token, details)?;
        execute_as(
            &self.client,
            &endpoint,
            RequestMethod::Put,
            Some(&request),
            &self.options,
            WebpayErrorKind::TransactionCommit,
        )
        .await
    }

    /// Consulta el estado de la transacción Mall (`GET /rswebpaytransaction/api/webpay/v1.2/transactions/{token}`).
    ///
    /// # Errors
    /// Retorna [`WebpayError`] con [`WebpayErrorKind::TransactionStatus`].
    pub async fn status(
        &self,
        token: &str,
    ) -> Result<MallFullTransactionStatusResponse, WebpayError> {
        let endpoint = prepare_token_endpoint(token, "")?;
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

    /// Reversa o anula el cobro de una tienda hija (`POST /rswebpaytransaction/api/webpay/v1.2/transactions/{token}/refunds`).
    ///
    /// # Errors
    /// Retorna [`WebpayError`] con [`WebpayErrorKind::TransactionRefund`].
    pub async fn refund(
        &self,
        token: &str,
        buy_order: &str,
        child_commerce_code: &str,
        amount: f64,
    ) -> Result<MallFullTransactionRefundResponse, WebpayError> {
        let (endpoint, request) = prepare_mall_refund(
            token,
            buy_order,
            child_commerce_code,
            amount,
            api_constants::BUY_ORDER_TEXT,
        )?;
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

    /// Captura el monto de una tienda hija diferida (`PUT /rswebpaytransaction/api/webpay/v1.2/transactions/{token}/capture`).
    ///
    /// # Errors
    /// Retorna [`WebpayError`] con [`WebpayErrorKind::TransactionCapture`].
    pub async fn capture(
        &self,
        token: &str,
        commerce_code: &str,
        buy_order: &str,
        authorization_code: &str,
        capture_amount: f64,
    ) -> Result<MallFullTransactionCaptureResponse, WebpayError> {
        let (endpoint, request) = prepare_mall_capture(
            token,
            commerce_code,
            "commerceCode",
            buy_order,
            api_constants::BUY_ORDER_TEXT,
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn model_and_response_containers_add_and_remove_work() {
        let mut commits = MallTransactionCommitDetails::build_with_optional(
            "597055555574",
            "bo-1",
            Some(11),
            Some(1),
            Some(false),
        )
        .add_optional("597055555575", "bo-2", None, None, None)
        .add_without_installments("597055555576", "bo-3");
        assert_eq!(commits.details().len(), 3);
        assert!(commits.remove("597055555574", "bo-1", Some(11), Some(1), false));
        assert!(!commits.remove("597055555574", "bo-1", Some(11), Some(1), false));
        assert!(commits.remove_optional("597055555575", "bo-2", None, None, None));
        assert_eq!(commits.details().len(), 1);
        assert_eq!(commits.details()[0].buy_order, "bo-3");

        let mut inst_details = MallFullTransactionInstallmentsDetails::build_with(
            "597055555574",
            "bo-1",
            6,
        )
        .add("597055555575", "bo-2", 3);
        assert_eq!(inst_details.details().len(), 2);
        assert!(inst_details.remove("597055555574", "bo-1", 6));
        assert!(!inst_details.remove("597055555574", "bo-1", 6));
        assert_eq!(inst_details.details().len(), 1);

        let r1 = MallFullTransactionInstallmentResponse {
            installments_amount: 1000.0,
            id_query_installments: Some(1),
            deferred_periods: vec![],
        };
        let r2 = MallFullTransactionInstallmentResponse {
            installments_amount: 2000.0,
            id_query_installments: Some(2),
            deferred_periods: vec![],
        };
        let mut resp_list =
            MallFullTransactionInstallmentsResponse::from_vec(vec![r1.clone()]).add(r2.clone());
        assert_eq!(resp_list.response_list().len(), 2);
        assert!(resp_list.remove(&r1));
        assert!(!resp_list.remove(&r1));
        assert_eq!(resp_list.response_list(), &[r2]);
    }

    #[test]
    fn prepare_full_create_and_mall_create_enforce_v1_2_boundaries() {
        let bo_26 = "a".repeat(api_constants::BUY_ORDER_LENGTH);
        let sess_61 = "b".repeat(api_constants::SESSION_ID_LENGTH);
        let card_19 = "4".repeat(api_constants::CARD_NUMBER_LENGTH);
        let exp_5 = "22/10";

        let (ep, req) =
            prepare_full_create(&bo_26, &sess_61, 10000.0, Some(123), &card_19, exp_5).unwrap();
        assert_eq!(ep, "rswebpaytransaction/api/webpay/v1.2/transactions");
        assert_eq!(req.card_number.len(), 19);
        assert_eq!(req.cvv, Some(123));

        // UTF-16 surrogate pair in buyOrder (25 + 2 = 27 > 26) and 20-char cardNumber (max 19 in v1.2)
        let bo_utf16_27 = format!("{}👍", "a".repeat(25));
        for (bo, sess, card, exp, expected_field) in [
            ("", "s", "4239", "22/10", "buyOrder"),
            (" \t\n\x1f", "s", "4239", "22/10", "buyOrder"),
            (bo_utf16_27.as_str(), "s", "4239", "22/10", "buyOrder"),
            ("bo", "", "4239", "22/10", "sessionId"),
            (
                "bo",
                &"s".repeat(api_constants::SESSION_ID_LENGTH + 1),
                "4239",
                "22/10",
                "sessionId",
            ),
            ("bo", "s", "", "22/10", "cardNumber"),
            (
                "bo",
                "s",
                &"4".repeat(api_constants::CARD_NUMBER_LENGTH + 1),
                "22/10",
                "cardNumber",
            ),
            ("bo", "s", "4239", " ", "cardExpirationDate"),
            ("bo", "s", "4239", "12/2028", "cardExpirationDate"),
        ] {
            let err = prepare_full_create(bo, sess, 100.0, None, card, exp).unwrap_err();
            assert!(err.is_validation());
            assert!(
                err.message().contains(expected_field),
                "expected '{expected_field}' in '{}'",
                err.message()
            );
        }

        // Mall create boundaries including empty details and invalid second child detail
        let empty = MallTransactionCreateDetails::build();
        assert!(
            prepare_mall_full_create("bo", "s", &card_19, exp_5, &empty, None)
                .unwrap_err()
                .is_validation()
        );

        let bad_second_cc = MallTransactionCreateDetails::build_with(100.0, "597055555574", "ok-1")
            .add(200.0, "1234567890123", "ok-2");
        assert!(
            prepare_mall_full_create("bo", "s", &card_19, exp_5, &bad_second_cc, Some(999))
                .unwrap_err()
                .message()
                .contains("details.commerceCode")
        );

        let bad_second_bo = MallTransactionCreateDetails::build_with(100.0, "597055555574", "ok-1")
            .add(200.0, "597055555575", bo_utf16_27);
        assert!(
            prepare_mall_full_create("bo", "s", &card_19, exp_5, &bad_second_bo, None)
                .unwrap_err()
                .message()
                .contains("details.buyOrder")
        );

        let bad_card_20 = "4".repeat(api_constants::CARD_NUMBER_LENGTH + 1);
        let ok_details = MallTransactionCreateDetails::build_with(100.0, "597055555574", "ok-1");
        assert!(
            prepare_mall_full_create("bo", "s", &bad_card_20, exp_5, &ok_details, None)
                .unwrap_err()
                .message()
                .contains("cardNumber")
        );
    }

    #[test]
    fn prepare_installments_and_commit_enforce_token_and_child_details() {
        let tok_64 = "t".repeat(api_constants::TOKEN_LENGTH);
        let tok_65 = "t".repeat(api_constants::TOKEN_LENGTH + 1);

        assert!(prepare_full_installments(&tok_64, 6).is_ok());
        assert!(prepare_full_installments("", 6)
            .unwrap_err()
            .is_validation());
        assert!(prepare_full_installments(&tok_65, 6)
            .unwrap_err()
            .is_validation());

        assert!(prepare_full_commit(&tok_64, Some(1), Some(0), Some(true)).is_ok());
        assert!(prepare_full_commit(&tok_65, None, None, None)
            .unwrap_err()
            .is_validation());

        // Mall installments: empty details, second detail commerceCode/buyOrder overflow
        assert!(prepare_mall_full_installments(
            &tok_64,
            &MallFullTransactionInstallmentsDetails::build()
        )
        .unwrap_err()
        .is_validation());
        let bad_inst_cc = MallFullTransactionInstallmentsDetails::build_with(
            "597055555574",
            "bo-1",
            3,
        )
        .add("1234567890123", "bo-2", 6);
        assert!(prepare_mall_full_installments(&tok_64, &bad_inst_cc)
            .unwrap_err()
            .message()
            .contains("details.commerceCode"));

        // Mall commit: empty details, second detail invalid
        assert!(
            prepare_mall_full_commit(&tok_64, &MallTransactionCommitDetails::build())
                .unwrap_err()
                .is_validation()
        );
        let bad_commit_bo =
            MallTransactionCommitDetails::build_without_installments("597055555574", "bo-1")
                .add_without_installments("597055555575", "x".repeat(27));
        assert!(prepare_mall_full_commit(&tok_64, &bad_commit_bo)
            .unwrap_err()
            .message()
            .contains("details.buyOrder"));
    }
}
