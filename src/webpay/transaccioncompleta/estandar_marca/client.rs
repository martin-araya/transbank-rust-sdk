//! Client for Transacción Completa Estándar Marca (`Webpay v1.4`).

use super::model::{
    EstandarMarcaCommitDetails, EstandarMarcaCreateDetail, EstandarMarcaCreateDetails,
};
use super::requests::{
    AccountVerifyRequest, EstandarMarcaCommitRequest, EstandarMarcaCreateRequest,
    EstandarMarcaInstallmentsRequest,
};
use super::responses::{
    AccountVerifyResponse, EstandarMarcaCommitResponse, EstandarMarcaCreateResponse,
    EstandarMarcaInstallmentResponse, EstandarMarcaRefundResponse, EstandarMarcaStatusResponse,
};
use crate::common::{api_constants, IntegrationType};
use crate::util::api_resource::execute_as;
use crate::util::http::{HttpClient, RequestMethod};
use crate::validation::{has_elements, has_text_with_max_length};
use crate::webpay::common::{MallTransactionRefundRequest, WebpayOptions};
use crate::webpay::exception::{WebpayError, WebpayErrorKind};
use crate::TransbankError;

fn validate_optional_max_length(
    value: Option<&str>,
    max_length: usize,
    value_name: &str,
) -> Result<(), WebpayError> {
    if let Some(raw) = value {
        if raw.encode_utf16().count() > max_length {
            return Err(WebpayError::from(TransbankError::Validation(format!(
                "'{value_name}' is too long, the maximum length is {max_length}"
            ))));
        }
    }
    Ok(())
}

fn validate_string_max_only(
    value: &str,
    max_length: usize,
    value_name: &str,
) -> Result<(), WebpayError> {
    validate_optional_max_length(Some(value), max_length, value_name)
}

fn validate_3ds_lengths(
    eci: Option<&str>,
    authentication_value: Option<&str>,
    message_version: Option<&str>,
    trans_status: Option<&str>,
    ds_trans_id: Option<&str>,
    authentication_type: Option<&str>,
    prefix: &str,
) -> Result<(), WebpayError> {
    validate_optional_max_length(eci, api_constants::ECI_LENGTH, &format!("{prefix}eci"))?;
    validate_optional_max_length(
        authentication_value,
        api_constants::AUTHENTICATION_VALUE_LENGTH,
        &format!("{prefix}authentication_value"),
    )?;
    validate_optional_max_length(
        message_version,
        api_constants::MESSAGE_VERSION_LENGTH,
        &format!("{prefix}message_version"),
    )?;
    validate_optional_max_length(
        trans_status,
        api_constants::TRANS_STATUS_LENGTH,
        &format!("{prefix}trans_status"),
    )?;
    validate_optional_max_length(
        ds_trans_id,
        api_constants::DS_TRANS_ID_LENGTH,
        &format!("{prefix}ds_trans_id"),
    )?;
    validate_optional_max_length(
        authentication_type,
        api_constants::AUTHENTICATION_TYPE_LENGTH,
        &format!("{prefix}authentication_type"),
    )?;
    Ok(())
}

fn validate_create_detail(detail: &EstandarMarcaCreateDetail) -> Result<(), WebpayError> {
    has_text_with_max_length(
        &detail.commerce_code,
        api_constants::COMMERCE_CODE_LENGTH,
        "details.commerce_code",
    )?;
    has_text_with_max_length(
        &detail.buy_order,
        api_constants::BUY_ORDER_LENGTH,
        "details.buy_order",
    )?;
    has_text_with_max_length(
        &detail.post_entry_mod,
        api_constants::POST_ENTRY_MOD_LENGTH,
        "details.post_entry_mod",
    )?;
    validate_optional_max_length(
        detail.recur_pmnt.as_deref(),
        api_constants::RECUR_PMNT_LENGTH,
        "details.recur_pmnt",
    )?;
    validate_optional_max_length(
        detail.tid.as_deref(),
        api_constants::TID_LENGTH,
        "details.tid",
    )?;
    validate_3ds_lengths(
        detail.eci.as_deref(),
        detail.authentication_value.as_deref(),
        detail.message_version.as_deref(),
        detail.trans_status.as_deref(),
        detail.ds_trans_id.as_deref(),
        detail.authentication_type.as_deref(),
        "details.",
    )
}

pub(crate) fn prepare_token_endpoint(token: &str, suffix: &str) -> Result<String, WebpayError> {
    has_text_with_max_length(
        token,
        api_constants::TOKEN_LENGTH,
        api_constants::TOKEN_TEXT,
    )?;
    Ok(format!(
        "{}/transactions/{token}{suffix}",
        api_constants::WEBPAY_V1_4_ENDPOINT
    ))
}

pub(crate) fn prepare_create(
    buy_order: &str,
    session_id: &str,
    card_number: &str,
    card_expiration_date: &str,
    cvv: Option<i16>,
    details: &EstandarMarcaCreateDetails,
) -> Result<(String, EstandarMarcaCreateRequest), WebpayError> {
    has_text_with_max_length(buy_order, api_constants::BUY_ORDER_LENGTH, "buy_order")?;
    has_text_with_max_length(session_id, api_constants::SESSION_ID_LENGTH, "session_id")?;
    has_text_with_max_length(
        card_number,
        api_constants::CARD_NUMBER_BRAND_STANDARD_LENGTH,
        "card_number",
    )?;
    has_text_with_max_length(
        card_expiration_date,
        api_constants::CARD_EXPIRATION_DATE_LENGTH,
        "card_expiration_date",
    )?;
    has_elements(details.details(), "details")?;
    for detail in details.details() {
        validate_create_detail(detail)?;
    }

    let endpoint = format!("{}/transactions", api_constants::WEBPAY_V1_4_ENDPOINT);
    let request = EstandarMarcaCreateRequest {
        buy_order: buy_order.to_string(),
        session_id: session_id.to_string(),
        card_number: card_number.to_string(),
        card_expiration_date: card_expiration_date.to_string(),
        cvv,
        details: details.details().to_vec(),
    };
    Ok((endpoint, request))
}

pub(crate) fn prepare_installments(
    token: &str,
    commerce_code: &str,
    buy_order: &str,
    installments_number: i8,
) -> Result<(String, EstandarMarcaInstallmentsRequest), WebpayError> {
    let endpoint = prepare_token_endpoint(token, "/installments")?;
    has_text_with_max_length(
        commerce_code,
        api_constants::COMMERCE_CODE_LENGTH,
        "commerce_code",
    )?;
    has_text_with_max_length(buy_order, api_constants::BUY_ORDER_LENGTH, "buy_order")?;
    Ok((
        endpoint,
        EstandarMarcaInstallmentsRequest {
            commerce_code: commerce_code.to_string(),
            buy_order: buy_order.to_string(),
            installments_number,
        },
    ))
}

pub(crate) fn prepare_commit(
    token: &str,
    details: &EstandarMarcaCommitDetails,
) -> Result<(String, EstandarMarcaCommitRequest), WebpayError> {
    let endpoint = prepare_token_endpoint(token, "")?;
    has_elements(details.details(), "details")?;
    for detail in details.details() {
        has_text_with_max_length(
            &detail.commerce_code,
            api_constants::COMMERCE_CODE_LENGTH,
            "details.commerce_code",
        )?;
        has_text_with_max_length(
            &detail.buy_order,
            api_constants::BUY_ORDER_LENGTH,
            "details.buy_order",
        )?;
    }
    Ok((
        endpoint,
        EstandarMarcaCommitRequest {
            details: details.details().to_vec(),
        },
    ))
}

pub(crate) fn prepare_refund(
    token: &str,
    buy_order: &str,
    commerce_code: &str,
    amount: f64,
) -> Result<(String, MallTransactionRefundRequest), WebpayError> {
    let endpoint = prepare_token_endpoint(token, "/refunds")?;
    has_text_with_max_length(
        commerce_code,
        api_constants::COMMERCE_CODE_LENGTH,
        "commerce_code",
    )?;
    has_text_with_max_length(buy_order, api_constants::BUY_ORDER_LENGTH, "buy_order")?;
    Ok((
        endpoint,
        MallTransactionRefundRequest {
            buy_order: buy_order.to_string(),
            commerce_code: commerce_code.to_string(),
            amount,
        },
    ))
}

pub(crate) fn prepare_account_verify(
    request: &AccountVerifyRequest,
) -> Result<String, WebpayError> {
    has_text_with_max_length(
        &request.commerce_code,
        api_constants::COMMERCE_CODE_LENGTH,
        "commerce_code",
    )?;
    has_text_with_max_length(
        &request.card_detail.card_number,
        api_constants::CARD_NUMBER_BRAND_STANDARD_LENGTH,
        "card_detail.card_number",
    )?;
    validate_string_max_only(
        &request.card_detail.card_expiration_date,
        api_constants::CARD_EXPIRATION_DATE_LENGTH,
        "card_detail.card_expiration_date",
    )?;
    validate_string_max_only(
        &request.card_detail.cvv,
        api_constants::CVV_LENGTH,
        "card_detail.cvv",
    )?;
    validate_3ds_lengths(
        request.eci.as_deref(),
        request.authentication_value.as_deref(),
        request.message_version.as_deref(),
        request.trans_status.as_deref(),
        request.ds_trans_id.as_deref(),
        None,
        "",
    )?;
    Ok(format!(
        "{}/account-verify",
        api_constants::WEBPAY_V1_4_ENDPOINT
    ))
}

/// Async client for Transacción Completa Estándar Marca (`Webpay API v1.4`).
/// Cliente asíncrono para **Transacción Completa Estándar Marca (`Webpay API v1.4`)**.
///
/// Soporta pagos con 3D Secure (3DS), credenciales almacenadas (**COF**), cobros iniciados por el comercio (**MIT**),
/// comercios Mall mixtos, consulta de cuotas/estado/reembolsos y verificación de tarjeta (`account_verify`).
///
/// # Examples
/// ```rust,no_run
/// # async fn ejemplo() -> Result<(), transbank_rust_sdk::WebpayError> {
/// use transbank_rust_sdk::webpay::transaccioncompleta::estandar_marca::model::{
///     post_entry_mod, EstandarMarcaCommitDetails, EstandarMarcaCreateDetail,
///     EstandarMarcaCreateDetails,
/// };
/// use transbank_rust_sdk::{
///     integration_api_keys, integration_commerce_codes, FullTransactionEstandarMarca,
/// };
///
/// let client = FullTransactionEstandarMarca::build_for_integration(
///     integration_commerce_codes::TRANSACCION_COMPLETA,
///     integration_api_keys::WEBPAY,
/// );
/// let detail = EstandarMarcaCreateDetail::new(
///     10_000.0,
///     integration_commerce_codes::TRANSACCION_COMPLETA,
///     "child-em-1",
///     post_entry_mod::VISA_SINGLE_OR_FIRST_CIT,
/// );
/// let created = client
///     .create(
///         "parent-em-1",
///         "sess-em-1",
///         "4239000000000000",
///         "25/12",
///         Some(123),
///         &EstandarMarcaCreateDetails::build_with(detail),
///     )
///     .await?;
/// let token = created.token.as_deref().unwrap_or_default();
/// let committed = client
///     .commit(
///         token,
///         &EstandarMarcaCommitDetails::build_with(
///             integration_commerce_codes::TRANSACCION_COMPLETA,
///             "child-em-1",
///             None,
///         ),
///     )
///     .await?;
/// println!("details={:?}", committed.details);
/// # Ok(())
/// # }
/// ```
#[derive(Debug, Clone)]
pub struct FullTransactionEstandarMarca {
    options: WebpayOptions,
    client: HttpClient,
}

impl FullTransactionEstandarMarca {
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

    /// Crea una transacción Estándar Marca `v1.4` (`POST /rswebpaytransaction/api/webpay/v1.4/transactions`).
    ///
    /// # Parámetros y límites
    /// - `buy_order`: orden de compra padre (máx. 26 UTF-16).
    /// - `session_id`: sesión del comercio (máx. 61 UTF-16).
    /// - `card_number`: número de tarjeta (máx. **20** UTF-16 en `v1.4`).
    /// - `card_expiration_date`: formato `YY/MM` (máx. 5 UTF-16).
    /// - `cvv`: opcional (`Some` o `None` según modalidad).
    /// - `details`: lista no vacía de [`super::model::EstandarMarcaCreateDetail`] (valida campos de comercio, `post_entry_mod`, COF/MIT y 3DS en cada tienda).
    ///
    /// # Errors
    /// Retorna [`WebpayError`] con [`WebpayErrorKind::TransactionCreate`].
    pub async fn create(
        &self,
        buy_order: &str,
        session_id: &str,
        card_number: &str,
        card_expiration_date: &str,
        cvv: Option<i16>,
        details: &EstandarMarcaCreateDetails,
    ) -> Result<EstandarMarcaCreateResponse, WebpayError> {
        let (endpoint, request) = prepare_create(
            buy_order,
            session_id,
            card_number,
            card_expiration_date,
            cvv,
            details,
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

    /// Consulta cuotas de una tienda hija en `v1.4` (`POST /rswebpaytransaction/api/webpay/v1.4/transactions/{token}/installments`).
    ///
    /// # Parámetros y límites
    /// - `token`: token de transacción (máx. 64 UTF-16).
    /// - `commerce_code`: código de comercio consultado (máx. 12 UTF-16).
    /// - `buy_order`: orden de compra hija (máx. 26 UTF-16).
    /// - `installments_number`: cantidad de cuotas.
    ///
    /// # Errors
    /// Retorna [`WebpayError`] con [`WebpayErrorKind::TransactionInstallment`].
    pub async fn installments(
        &self,
        token: &str,
        commerce_code: &str,
        buy_order: &str,
        installments_number: i8,
    ) -> Result<EstandarMarcaInstallmentResponse, WebpayError> {
        let (endpoint, request) =
            prepare_installments(token, commerce_code, buy_order, installments_number)?;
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

    /// Confirma y autoriza una o más tiendas en `v1.4` (`PUT /rswebpaytransaction/api/webpay/v1.4/transactions/{token}`).
    ///
    /// # Errors
    /// Retorna [`WebpayError`] con [`WebpayErrorKind::TransactionCommit`].
    pub async fn commit(
        &self,
        token: &str,
        details: &EstandarMarcaCommitDetails,
    ) -> Result<EstandarMarcaCommitResponse, WebpayError> {
        let (endpoint, request) = prepare_commit(token, details)?;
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

    /// Consulta el estado de la transacción en `v1.4` (`GET /rswebpaytransaction/api/webpay/v1.4/transactions/{token}`).
    ///
    /// # Errors
    /// Retorna [`WebpayError`] con [`WebpayErrorKind::TransactionStatus`].
    pub async fn status(&self, token: &str) -> Result<EstandarMarcaStatusResponse, WebpayError> {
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

    /// Reversa o anula el monto de una tienda en `v1.4` (`POST /rswebpaytransaction/api/webpay/v1.4/transactions/{token}/refunds`).
    ///
    /// # Errors
    /// Retorna [`WebpayError`] con [`WebpayErrorKind::TransactionRefund`].
    pub async fn refund(
        &self,
        token: &str,
        buy_order: &str,
        commerce_code: &str,
        amount: f64,
    ) -> Result<EstandarMarcaRefundResponse, WebpayError> {
        let (endpoint, request) = prepare_refund(token, buy_order, commerce_code, amount)?;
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

    /// Verifica la validez de una tarjeta/cuenta con cargo `$0` (`POST /rswebpaytransaction/api/webpay/v1.4/account-verify`).
    ///
    /// Valida `commerce_code` (máx. 12), `card_number` (máx. 20), campos opcionales `card_expiration_date` (`<= 5`),
    /// `cvv` (`<= 4`) y metadatos 3DS opcionales cuando están presentes.
    ///
    /// # Errors
    /// Retorna [`WebpayError`] con [`WebpayErrorKind::AccountVerify`].
    pub async fn account_verify(
        &self,
        request: &AccountVerifyRequest,
    ) -> Result<AccountVerifyResponse, WebpayError> {
        let endpoint = prepare_account_verify(request)?;
        execute_as(
            &self.client,
            &endpoint,
            RequestMethod::Post,
            Some(request),
            &self.options,
            WebpayErrorKind::AccountVerify,
        )
        .await
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::webpay::transaccioncompleta::estandar_marca::model::{
        authentication_type, eci, identify_initiated_trx, installment_type, pmnt_ind,
        post_entry_mod, recur_pmnt, trans_status, ThreeDsAuthData,
    };

    fn sample_detail() -> EstandarMarcaCreateDetail {
        EstandarMarcaCreateDetail::new(
            1500.0,
            "597038367138",
            "child-bo-1",
            post_entry_mod::VISA_SINGLE_OR_FIRST_CIT,
        )
    }

    #[test]
    fn model_containers_helpers_constants_and_aliases_work() {
        let d1 = sample_detail()
            .with_tid("TID-123")
            .with_pmnt_ind(pmnt_ind::COF)
            .with_identify_initiated_trx(identify_initiated_trx::FIRST_CIT);
        let d2 = EstandarMarcaCreateDetail::new(
            2500.0,
            "597038367139",
            "child-bo-2",
            post_entry_mod::MASTERCARD_MIT,
        )
        .with_mit_recurrence(recur_pmnt::VARIABLE, Some("TID-MIT".into()));

        let mut list = EstandarMarcaCreateDetails::build_with(d1.clone()).add(d2.clone());
        assert_eq!(list.details().len(), 2);
        assert!(list.remove(&d1));
        assert!(!list.remove(&d1));
        assert_eq!(list.details(), &[d2]);

        let mut commits = EstandarMarcaCommitDetails::build_with("597038367138", "bo-1", Some(9))
            .add("597038367139", "bo-2", None);
        assert!(commits.remove("597038367138", "bo-1", Some(9)));
        assert!(!commits.remove("597038367138", "bo-1", Some(9)));
        assert_eq!(commits.details().len(), 1);
        assert_eq!(commits.details()[0].buy_order, "bo-2");

        // Alias `identity_initiated_trx` deserializes into `identify_initiated_trx`
        let parsed: EstandarMarcaCreateDetail = serde_json::from_str(
            r#"{"amount":100,"commerce_code":"597038367138","buy_order":"bo","post_entry_mod":"010","identity_initiated_trx":4}"#,
        )
        .expect("alias deserialize");
        assert_eq!(
            parsed.identify_initiated_trx,
            Some(identify_initiated_trx::RECURRING_MIT)
        );

        assert_eq!(eci::VISA_AMEX_AUTHENTICATED, "05");
        assert_eq!(trans_status::CHALLENGE_REQUIRED, "C");
        assert_eq!(authentication_type::CHALLENGE, "C");
        assert_eq!(installment_type::ISSUER, "CE");
    }

    #[test]
    fn prepare_create_and_detail_enforce_all_utf16_and_3ds_boundaries() {
        let bo_26 = "a".repeat(api_constants::BUY_ORDER_LENGTH);
        let sess_61 = "b".repeat(api_constants::SESSION_ID_LENGTH);
        let card_20 = "4".repeat(api_constants::CARD_NUMBER_BRAND_STANDARD_LENGTH);
        let exp_5 = "28/04";

        let ok_detail = EstandarMarcaCreateDetail::new(
            4500.0,
            "1".repeat(api_constants::COMMERCE_CODE_LENGTH),
            &bo_26,
            "010",
        )
        .with_mit_recurrence("F", Some("t".repeat(api_constants::TID_LENGTH)))
        .with_3ds(ThreeDsAuthData {
            eci: Some("05".into()),
            authentication_value: Some("x".repeat(api_constants::AUTHENTICATION_VALUE_LENGTH)),
            message_version: Some("v".repeat(api_constants::MESSAGE_VERSION_LENGTH)),
            trans_status: Some("Y".into()),
            ds_trans_id: Some("d".repeat(api_constants::DS_TRANS_ID_LENGTH)),
            authentication_type: Some("C".into()),
        });
        let valid_details = EstandarMarcaCreateDetails::build_with(ok_detail);
        assert!(prepare_create(&bo_26, &sess_61, &card_20, exp_5, None, &valid_details).is_ok());

        // UTF-16 surrogate pair in buy_order (25 + 2 = 27 > 26)
        let bo_utf16_27 = format!("{}👍", "a".repeat(25));
        for (bo, sess, card, exp, field) in [
            ("", "s", "1234", "28/04", "buy_order"),
            (" \t\n", "s", "1234", "28/04", "buy_order"),
            (bo_utf16_27.as_str(), "s", "1234", "28/04", "buy_order"),
            ("bo", "", "1234", "28/04", "session_id"),
            (
                "bo",
                &"s".repeat(api_constants::SESSION_ID_LENGTH + 1),
                "1234",
                "28/04",
                "session_id",
            ),
            ("bo", "s", "", "28/04", "card_number"),
            (
                "bo",
                "s",
                &"4".repeat(api_constants::CARD_NUMBER_BRAND_STANDARD_LENGTH + 1),
                "28/04",
                "card_number",
            ),
            ("bo", "s", "1234", " ", "card_expiration_date"),
            ("bo", "s", "1234", "12/2028", "card_expiration_date"),
        ] {
            let err = prepare_create(bo, sess, card, exp, None, &valid_details).unwrap_err();
            assert!(err.is_validation());
            assert!(
                err.message().contains(field),
                "expected '{field}' in '{}'",
                err.message()
            );
        }

        // Empty details rejected
        assert!(prepare_create(
            "bo",
            "s",
            "1234",
            "28/04",
            None,
            &EstandarMarcaCreateDetails::build()
        )
        .unwrap_err()
        .is_validation());

        // Second invalid detail inside create (each detail field & 3DS field boundary)
        let mut bad_details: Vec<(&str, EstandarMarcaCreateDetail)> = vec![
            (
                "details.commerce_code",
                EstandarMarcaCreateDetail::new(100.0, "1234567890123", "bo", "010"),
            ),
            (
                "details.buy_order",
                EstandarMarcaCreateDetail::new(100.0, "597038367138", "b".repeat(27), "010"),
            ),
            (
                "details.post_entry_mod",
                EstandarMarcaCreateDetail::new(100.0, "597038367138", "bo", "0100"),
            ),
            (
                "details.recur_pmnt",
                sample_detail().with_mit_recurrence("FF", None),
            ),
            (
                "details.tid",
                sample_detail().with_tid("t".repeat(api_constants::TID_LENGTH + 1)),
            ),
            (
                "details.eci",
                sample_detail().with_3ds(ThreeDsAuthData {
                    eci: Some("055".into()),
                    ..Default::default()
                }),
            ),
            (
                "details.authentication_value",
                sample_detail().with_3ds(ThreeDsAuthData {
                    authentication_value: Some(
                        "x".repeat(api_constants::AUTHENTICATION_VALUE_LENGTH + 1),
                    ),
                    ..Default::default()
                }),
            ),
            (
                "details.message_version",
                sample_detail().with_3ds(ThreeDsAuthData {
                    message_version: Some("v".repeat(api_constants::MESSAGE_VERSION_LENGTH + 1)),
                    ..Default::default()
                }),
            ),
            (
                "details.trans_status",
                sample_detail().with_3ds(ThreeDsAuthData {
                    trans_status: Some("YY".into()),
                    ..Default::default()
                }),
            ),
            (
                "details.ds_trans_id",
                sample_detail().with_3ds(ThreeDsAuthData {
                    ds_trans_id: Some("d".repeat(api_constants::DS_TRANS_ID_LENGTH + 1)),
                    ..Default::default()
                }),
            ),
            (
                "details.authentication_type",
                sample_detail().with_3ds(ThreeDsAuthData {
                    authentication_type: Some("CC".into()),
                    ..Default::default()
                }),
            ),
        ];

        for (expected_field, bad_second) in bad_details.drain(..) {
            let list = EstandarMarcaCreateDetails::build_with(sample_detail()).add(bad_second);
            let err = prepare_create("bo", "s", "1234", "28/04", None, &list).unwrap_err();
            assert!(err.is_validation());
            assert!(
                err.message().contains(expected_field),
                "expected '{expected_field}' in '{}'",
                err.message()
            );
        }
    }

    #[test]
    fn prepare_installments_commit_refund_and_account_verify_boundaries() {
        let tok_64 = "a".repeat(api_constants::TOKEN_LENGTH);
        let tok_65 = "a".repeat(api_constants::TOKEN_LENGTH + 1);
        let cc_12 = "597038367138";
        let bo_26 = "b".repeat(api_constants::BUY_ORDER_LENGTH);

        // Token endpoints
        assert_eq!(
            prepare_token_endpoint(&tok_64, "").unwrap(),
            format!("rswebpaytransaction/api/webpay/v1.4/transactions/{tok_64}")
        );
        assert!(prepare_token_endpoint("", "").unwrap_err().is_validation());
        assert!(prepare_token_endpoint(&tok_65, "")
            .unwrap_err()
            .is_validation());

        // Installments
        assert!(prepare_installments(&tok_64, cc_12, &bo_26, 6).is_ok());
        assert!(prepare_installments(&tok_65, cc_12, "bo", 6)
            .unwrap_err()
            .is_validation());
        assert!(prepare_installments(&tok_64, "1234567890123", "bo", 6)
            .unwrap_err()
            .is_validation());
        assert!(prepare_installments(&tok_64, cc_12, &"b".repeat(27), 6)
            .unwrap_err()
            .is_validation());

        // Commit (empty and second detail invalid)
        assert!(
            prepare_commit(&tok_64, &EstandarMarcaCommitDetails::build())
                .unwrap_err()
                .is_validation()
        );
        let bad_commit_cc = EstandarMarcaCommitDetails::build_with(cc_12, "ok", Some(1)).add(
            "1234567890123",
            "bo",
            None,
        );
        assert!(prepare_commit(&tok_64, &bad_commit_cc)
            .unwrap_err()
            .message()
            .contains("details.commerce_code"));
        let bad_commit_bo = EstandarMarcaCommitDetails::build_with(cc_12, "ok", None).add(
            cc_12,
            "b".repeat(27),
            None,
        );
        assert!(prepare_commit(&tok_64, &bad_commit_bo)
            .unwrap_err()
            .message()
            .contains("details.buy_order"));

        // Refund
        assert!(prepare_refund(&tok_64, &bo_26, cc_12, 500.0).is_ok());
        assert!(prepare_refund(&tok_64, &bo_26, "1234567890123", 500.0)
            .unwrap_err()
            .message()
            .contains("commerce_code"));
        assert!(prepare_refund(&tok_64, &"b".repeat(27), cc_12, 500.0)
            .unwrap_err()
            .message()
            .contains("buy_order"));

        // Account verify: empty expiration & cvv are explicitly allowed; max lengths enforced
        let ok_empty_opt =
            AccountVerifyRequest::new(cc_12, "4".repeat(20)).with_3ds(ThreeDsAuthData {
                eci: Some("05".into()),
                authentication_value: Some("a".repeat(28)),
                message_version: Some("2.2.0".into()),
                trans_status: Some("Y".into()),
                ds_trans_id: Some("d".repeat(36)),
                authentication_type: None,
            });
        assert_eq!(
            prepare_account_verify(&ok_empty_opt).unwrap(),
            "rswebpaytransaction/api/webpay/v1.4/account-verify"
        );

        let ok_with_cvv = ok_empty_opt
            .clone()
            .with_expiration_date("28/04")
            .with_cvv("1234");
        assert!(prepare_account_verify(&ok_with_cvv).is_ok());

        for (expected_field, req) in [
            (
                "commerce_code",
                AccountVerifyRequest::new("1234567890123", "445596"),
            ),
            (
                "card_detail.card_number",
                AccountVerifyRequest::new(cc_12, "4".repeat(21)),
            ),
            (
                "card_detail.card_expiration_date",
                AccountVerifyRequest::new(cc_12, "445596").with_expiration_date("12/2028"),
            ),
            (
                "card_detail.cvv",
                AccountVerifyRequest::new(cc_12, "445596").with_cvv("12345"),
            ),
            (
                "eci",
                AccountVerifyRequest::new(cc_12, "445596").with_3ds(ThreeDsAuthData {
                    eci: Some("055".into()),
                    ..Default::default()
                }),
            ),
            (
                "ds_trans_id",
                AccountVerifyRequest::new(cc_12, "445596").with_3ds(ThreeDsAuthData {
                    ds_trans_id: Some("d".repeat(37)),
                    ..Default::default()
                }),
            ),
        ] {
            let err = prepare_account_verify(&req).unwrap_err();
            assert!(err.is_validation());
            assert!(
                err.message().contains(expected_field),
                "expected '{expected_field}' in '{}'",
                err.message()
            );
        }
    }
}
