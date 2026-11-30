//! Webpay Plus transaction clients (`cl.transbank.webpay.webpayplus`).

use super::requests::{MallTransactionCreateRequest, TransactionCreateRequest};
use super::responses::{
    WebpayPlusMallTransactionCaptureResponse, WebpayPlusMallTransactionCommitResponse,
    WebpayPlusMallTransactionCreateResponse, WebpayPlusMallTransactionRefundResponse,
    WebpayPlusMallTransactionStatusResponse, WebpayPlusTransactionCaptureResponse,
    WebpayPlusTransactionCommitResponse, WebpayPlusTransactionCreateResponse,
    WebpayPlusTransactionRefundResponse, WebpayPlusTransactionStatusResponse,
};
use crate::common::{api_constants, IntegrationType};
use crate::model::MallTransactionCreateDetails;
use crate::util::api_resource::execute_as;
use crate::util::http::{HttpClient, RequestMethod};
use crate::validation::{has_elements, has_text_with_max_length};
use crate::webpay::common::{
    MallTransactionCaptureRequest, MallTransactionRefundRequest, TransactionCaptureRequest,
    TransactionRefundRequest, WebpayOptions,
};
use crate::webpay::exception::{WebpayError, WebpayErrorKind};

pub(crate) fn prepare_create(
    buy_order: &str,
    session_id: &str,
    amount: f64,
    return_url: &str,
) -> Result<(String, TransactionCreateRequest), WebpayError> {
    has_text_with_max_length(buy_order, api_constants::BUY_ORDER_LENGTH, "buyOrder")?;
    has_text_with_max_length(session_id, api_constants::SESSION_ID_LENGTH, "sessionId")?;
    has_text_with_max_length(return_url, api_constants::RETURN_URL_LENGTH, "returnUrl")?;

    let endpoint = format!("{}/transactions", api_constants::WEBPAY_ENDPOINT);
    let request = TransactionCreateRequest {
        buy_order: buy_order.to_string(),
        session_id: session_id.to_string(),
        amount,
        return_url: return_url.to_string(),
    };
    Ok((endpoint, request))
}

pub(crate) fn prepare_token_endpoint(token: &str, suffix: &str) -> Result<String, WebpayError> {
    has_text_with_max_length(
        token,
        api_constants::TOKEN_LENGTH,
        api_constants::TOKEN_TEXT,
    )?;
    Ok(format!(
        "{}/transactions/{token}{suffix}",
        api_constants::WEBPAY_ENDPOINT
    ))
}

pub(crate) fn prepare_refund(
    token: &str,
    amount: f64,
) -> Result<(String, TransactionRefundRequest), WebpayError> {
    let endpoint = prepare_token_endpoint(token, "/refunds")?;
    Ok((endpoint, TransactionRefundRequest { amount }))
}

pub(crate) fn prepare_capture(
    token: &str,
    buy_order: &str,
    authorization_code: &str,
    capture_amount: f64,
) -> Result<(String, TransactionCaptureRequest), WebpayError> {
    let endpoint = prepare_token_endpoint(token, "/capture")?;
    has_text_with_max_length(buy_order, api_constants::BUY_ORDER_LENGTH, "buyOrder")?;
    has_text_with_max_length(
        authorization_code,
        api_constants::AUTHORIZATION_CODE_LENGTH,
        "authorizationCode",
    )?;
    let request = TransactionCaptureRequest {
        buy_order: buy_order.to_string(),
        authorization_code: authorization_code.to_string(),
        capture_amount,
    };
    Ok((endpoint, request))
}

pub(crate) fn validate_mall_details(
    details: &MallTransactionCreateDetails,
) -> Result<(), WebpayError> {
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
    Ok(())
}

pub(crate) fn prepare_mall_create(
    buy_order: &str,
    session_id: &str,
    return_url: &str,
    details: &MallTransactionCreateDetails,
) -> Result<(String, MallTransactionCreateRequest), WebpayError> {
    has_text_with_max_length(buy_order, api_constants::BUY_ORDER_LENGTH, "buyOrder")?;
    has_text_with_max_length(session_id, api_constants::SESSION_ID_LENGTH, "sessionId")?;
    has_text_with_max_length(return_url, api_constants::RETURN_URL_LENGTH, "returnUrl")?;
    validate_mall_details(details)?;

    let endpoint = format!("{}/transactions", api_constants::WEBPAY_ENDPOINT);
    let request = MallTransactionCreateRequest {
        buy_order: buy_order.to_string(),
        session_id: session_id.to_string(),
        return_url: return_url.to_string(),
        details: details.details().to_vec(),
    };
    Ok((endpoint, request))
}

pub(crate) fn prepare_mall_refund(
    token: &str,
    buy_order: &str,
    child_commerce_code: &str,
    amount: f64,
    buy_order_name: &str,
) -> Result<(String, MallTransactionRefundRequest), WebpayError> {
    let endpoint = prepare_token_endpoint(token, "/refunds")?;
    has_text_with_max_length(
        child_commerce_code,
        api_constants::COMMERCE_CODE_LENGTH,
        "childCommerceCode",
    )?;
    has_text_with_max_length(buy_order, api_constants::BUY_ORDER_LENGTH, buy_order_name)?;
    let request = MallTransactionRefundRequest {
        buy_order: buy_order.to_string(),
        commerce_code: child_commerce_code.to_string(),
        amount,
    };
    Ok((endpoint, request))
}

pub(crate) fn prepare_mall_capture(
    token: &str,
    commerce_code: &str,
    commerce_code_name: &str,
    buy_order: &str,
    buy_order_name: &str,
    authorization_code: &str,
    capture_amount: f64,
) -> Result<(String, MallTransactionCaptureRequest), WebpayError> {
    let endpoint = prepare_token_endpoint(token, "/capture")?;
    has_text_with_max_length(
        commerce_code,
        api_constants::COMMERCE_CODE_LENGTH,
        commerce_code_name,
    )?;
    has_text_with_max_length(buy_order, api_constants::BUY_ORDER_LENGTH, buy_order_name)?;
    has_text_with_max_length(
        authorization_code,
        api_constants::AUTHORIZATION_CODE_LENGTH,
        "authorizationCode",
    )?;
    let request = MallTransactionCaptureRequest {
        commerce_code: commerce_code.to_string(),
        buy_order: buy_order.to_string(),
        authorization_code: authorization_code.to_string(),
        capture_amount,
    };
    Ok((endpoint, request))
}

/// Cliente asíncrono para transacciones **Webpay Plus Normal y Captura Diferida** (`WebpayPlus.Transaction`).
///
/// Opera sobre los endpoints REST `rswebpaytransaction/api/webpay/v1.2/transactions` autenticados
/// con `Tbk-Api-Key-Id` y `Tbk-Api-Key-Secret`.
///
/// # Examples
/// ```rust,no_run
/// # async fn ejemplo() -> Result<(), transbank_rust_sdk::WebpayError> {
/// use transbank_rust_sdk::{
///     integration_api_keys, integration_commerce_codes, WebpayPlusTransaction,
/// };
///
/// let tx = WebpayPlusTransaction::build_for_integration(
///     integration_commerce_codes::WEBPAY_PLUS,
///     integration_api_keys::WEBPAY,
/// );
/// let created = tx
///     .create("orden-100", "sesion-100", 15_990.0, "https://mi-comercio.cl/retorno")
///     .await?;
/// let token = created.token.as_deref().unwrap_or_default();
/// let committed = tx.commit(token).await?;
/// assert_eq!(committed.response_code, 0);
/// # Ok(())
/// # }
/// ```
#[derive(Debug, Clone)]
pub struct Transaction {
    options: WebpayOptions,
    client: HttpClient,
}

impl Transaction {
    /// Crea un cliente reutilizando el pool de conexiones global de [`HttpClient::new`].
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

    /// Retorna las opciones Webpay configuradas para este cliente.
    pub fn options(&self) -> &WebpayOptions {
        &self.options
    }

    /// Crea e inicializa una transacción Webpay Plus (`POST /rswebpaytransaction/api/webpay/v1.2/transactions`).
    ///
    /// Devuelve el `token` y la `url` del formulario Webpay al cual debe redirigirse al tarjetahabiente
    /// mediante un POST con el campo `token_ws`.
    ///
    /// # Parámetros y límites
    /// - `buy_order`: orden de compra única (no vacía, máx. 26 unidades UTF-16).
    /// - `session_id`: identificador de sesión (no vacío, máx. 61 unidades UTF-16).
    /// - `amount`: monto de la transacción.
    /// - `return_url`: URL de retorno post-formulario (no vacía, máx. 256 unidades UTF-16).
    ///
    /// # Errors
    /// Retorna [`WebpayError`] con [`WebpayErrorKind::TransactionCreate`] si falla la validación local,
    /// el transporte TLS/timeout o la API responde un código HTTP distinto de `2xx`.
    ///
    /// # Examples
    /// ```rust,no_run
    /// # async fn ejemplo() -> Result<(), transbank_rust_sdk::WebpayError> {
    /// use transbank_rust_sdk::{integration_api_keys, integration_commerce_codes, WebpayPlusTransaction};
    ///
    /// let tx = WebpayPlusTransaction::build_for_integration(
    ///     integration_commerce_codes::WEBPAY_PLUS,
    ///     integration_api_keys::WEBPAY,
    /// );
    /// let res = tx.create("bo-1", "sess-1", 10_000.0, "https://mi-sitio.cl/retorno").await?;
    /// println!("token={:?}, url={:?}", res.token, res.url);
    /// # Ok(())
    /// # }
    /// ```
    pub async fn create(
        &self,
        buy_order: &str,
        session_id: &str,
        amount: f64,
        return_url: &str,
    ) -> Result<WebpayPlusTransactionCreateResponse, WebpayError> {
        let (endpoint, request) = prepare_create(buy_order, session_id, amount, return_url)?;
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

    /// Confirma una transacción Webpay Plus (`PUT /rswebpaytransaction/api/webpay/v1.2/transactions/{token}`).
    ///
    /// Debe ejecutarse cuando el usuario retorna al `return_url` con el parámetro `token_ws`.
    /// Una confirmación exitosa (`response_code == 0`) consolida la autorización (`AUTHORIZED`).
    ///
    /// # Parámetros y límites
    /// - `token`: token recibido desde Webpay (no vacío, máx. 64 unidades UTF-16).
    ///
    /// # Errors
    /// Retorna [`WebpayError`] con [`WebpayErrorKind::TransactionCommit`] ante error de validación o API.
    pub async fn commit(
        &self,
        token: &str,
    ) -> Result<WebpayPlusTransactionCommitResponse, WebpayError> {
        let endpoint = prepare_token_endpoint(token, "")?;
        execute_as(
            &self.client,
            &endpoint,
            RequestMethod::Put,
            Option::<&()>::None,
            &self.options,
            WebpayErrorKind::TransactionCommit,
        )
        .await
    }

    /// Consulta el estado actual de una transacción (`GET /rswebpaytransaction/api/webpay/v1.2/transactions/{token}`).
    ///
    /// Permite verificar resultado, cuotas y saldo remanente hasta 7 días después de creada.
    ///
    /// # Parámetros y límites
    /// - `token`: token de la transacción (no vacío, máx. 64 unidades UTF-16).
    ///
    /// # Errors
    /// Retorna [`WebpayError`] con [`WebpayErrorKind::TransactionStatus`] ante error de validación o API.
    pub async fn status(
        &self,
        token: &str,
    ) -> Result<WebpayPlusTransactionStatusResponse, WebpayError> {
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

    /// Reversa o anula total o parcialmente una transacción (`POST /rswebpaytransaction/api/webpay/v1.2/transactions/{token}/refunds`).
    ///
    /// Según el plazo transcurrido y el monto, Transbank devuelve `type = "REVERSED"` o `type = "NULLIFIED"`.
    ///
    /// # Parámetros y límites
    /// - `token`: token de la transacción (no vacío, máx. 64 unidades UTF-16).
    /// - `amount`: monto a reversar o anular.
    ///
    /// # Errors
    /// Retorna [`WebpayError`] con [`WebpayErrorKind::TransactionRefund`] ante error de validación o API.
    pub async fn refund(
        &self,
        token: &str,
        amount: f64,
    ) -> Result<WebpayPlusTransactionRefundResponse, WebpayError> {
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
    /// Solo aplica a códigos de comercio habilitados para **Captura Diferida** (ej. [`crate::integration_commerce_codes::WEBPAY_PLUS_DEFERRED`]).
    ///
    /// # Parámetros y límites
    /// - `token`: token de la transacción (máx. 64 unidades UTF-16).
    /// - `buy_order`: orden de compra original (máx. 26 unidades UTF-16).
    /// - `authorization_code`: código de autorización obtenido en `commit` (máx. 6 unidades UTF-16).
    /// - `capture_amount`: monto definitivo a capturar.
    ///
    /// # Errors
    /// Retorna [`WebpayError`] con [`WebpayErrorKind::TransactionCapture`] ante error de validación o API.
    pub async fn capture(
        &self,
        token: &str,
        buy_order: &str,
        authorization_code: &str,
        capture_amount: f64,
    ) -> Result<WebpayPlusTransactionCaptureResponse, WebpayError> {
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

/// Cliente asíncrono para transacciones **Webpay Plus Mall y Mall Diferido** (`WebpayPlus.MallTransaction`).
///
/// Permite cobrar en una sola sesión de pago múltiples comercios hijos usando [`MallTransactionCreateDetails`].
///
/// # Examples
/// ```rust,no_run
/// # async fn ejemplo() -> Result<(), transbank_rust_sdk::WebpayError> {
/// use transbank_rust_sdk::{
///     integration_api_keys, integration_commerce_codes, MallTransactionCreateDetails,
///     WebpayPlusMallTransaction,
/// };
///
/// let mall = WebpayPlusMallTransaction::build_for_integration(
///     integration_commerce_codes::WEBPAY_PLUS_MALL,
///     integration_api_keys::WEBPAY,
/// );
/// let details = MallTransactionCreateDetails::build_with(
///     1_000.0,
///     integration_commerce_codes::WEBPAY_PLUS_MALL_CHILD1,
///     "child-order-1",
/// );
/// let created = mall
///     .create("parent-order-1", "sess-mall", "https://mi-mall.cl/retorno", &details)
///     .await?;
/// # Ok(())
/// # }
/// ```
#[derive(Debug, Clone)]
pub struct MallTransaction {
    options: WebpayOptions,
    client: HttpClient,
}

impl MallTransaction {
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

    /// Construye un cliente Mall apuntando al ambiente de integración (`IntegrationType::Test`).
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

    /// Construye un cliente Mall apuntando al ambiente productivo (`IntegrationType::Live`).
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

    /// Retorna las opciones Webpay configuradas para este cliente Mall.
    pub fn options(&self) -> &WebpayOptions {
        &self.options
    }

    /// Crea una transacción Webpay Plus Mall (`POST /rswebpaytransaction/api/webpay/v1.2/transactions`).
    ///
    /// # Parámetros y límites
    /// - `buy_order`: orden de compra padre (no vacía, máx. 26 unidades UTF-16).
    /// - `session_id`: sesión del comercio padre (no vacía, máx. 61 unidades UTF-16).
    /// - `return_url`: URL de retorno post-pago (no vacía, máx. 256 unidades UTF-16).
    /// - `details`: lista no vacía de comercios hijos (`commerce_code` máx. 12, `buy_order` máx. 26).
    ///
    /// # Errors
    /// Retorna [`WebpayError`] con [`WebpayErrorKind::TransactionCreate`].
    pub async fn create(
        &self,
        buy_order: &str,
        session_id: &str,
        return_url: &str,
        details: &MallTransactionCreateDetails,
    ) -> Result<WebpayPlusMallTransactionCreateResponse, WebpayError> {
        let (endpoint, request) = prepare_mall_create(buy_order, session_id, return_url, details)?;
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

    /// Confirma una transacción Webpay Plus Mall (`PUT /rswebpaytransaction/api/webpay/v1.2/transactions/{token}`).
    ///
    /// Cada elemento de `details` en la respuesta informa el `response_code` y estado individual por tienda hija.
    ///
    /// # Errors
    /// Retorna [`WebpayError`] con [`WebpayErrorKind::TransactionCommit`].
    pub async fn commit(
        &self,
        token: &str,
    ) -> Result<WebpayPlusMallTransactionCommitResponse, WebpayError> {
        let endpoint = prepare_token_endpoint(token, "")?;
        execute_as(
            &self.client,
            &endpoint,
            RequestMethod::Put,
            Option::<&()>::None,
            &self.options,
            WebpayErrorKind::TransactionCommit,
        )
        .await
    }

    /// Consulta el estado de una transacción Webpay Plus Mall (`GET /rswebpaytransaction/api/webpay/v1.2/transactions/{token}`).
    ///
    /// # Errors
    /// Retorna [`WebpayError`] con [`WebpayErrorKind::TransactionStatus`].
    pub async fn status(
        &self,
        token: &str,
    ) -> Result<WebpayPlusMallTransactionStatusResponse, WebpayError> {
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

    /// Reversa o anula el cobro de una tienda hija específica (`POST /rswebpaytransaction/api/webpay/v1.2/transactions/{token}/refunds`).
    ///
    /// # Parámetros y límites
    /// - `token`: token padre (máx. 64 unidades UTF-16).
    /// - `buy_order`: orden de compra de la tienda hija (máx. 26 unidades UTF-16).
    /// - `child_commerce_code`: código de comercio de la tienda hija (máx. 12 unidades UTF-16).
    /// - `amount`: monto a reversar o anular.
    ///
    /// # Errors
    /// Retorna [`WebpayError`] con [`WebpayErrorKind::TransactionRefund`].
    pub async fn refund(
        &self,
        token: &str,
        buy_order: &str,
        child_commerce_code: &str,
        amount: f64,
    ) -> Result<WebpayPlusMallTransactionRefundResponse, WebpayError> {
        let (endpoint, request) =
            prepare_mall_refund(token, buy_order, child_commerce_code, amount, "buyOrder")?;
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

    /// Captura el monto de una tienda hija en modalidad Mall Diferido (`PUT /rswebpaytransaction/api/webpay/v1.2/transactions/{token}/capture`).
    ///
    /// Nótese que el primer argumento es `child_commerce_code` seguido de `token`, manteniendo la firma exacta del SDK Java.
    ///
    /// # Parámetros y límites
    /// - `child_commerce_code`: código de comercio hijo diferido (máx. 12 unidades UTF-16).
    /// - `token`: token padre de la transacción (máx. 64 unidades UTF-16).
    /// - `buy_order`: orden de compra de la tienda hija (máx. 26 unidades UTF-16).
    /// - `authorization_code`: código de autorización obtenido en `commit` (máx. 6 unidades UTF-16).
    /// - `capture_amount`: monto a capturar para esa tienda hija.
    ///
    /// # Errors
    /// Retorna [`WebpayError`] con [`WebpayErrorKind::TransactionCapture`].
    pub async fn capture(
        &self,
        child_commerce_code: &str,
        token: &str,
        buy_order: &str,
        authorization_code: &str,
        capture_amount: f64,
    ) -> Result<WebpayPlusMallTransactionCaptureResponse, WebpayError> {
        let (endpoint, request) = prepare_mall_capture(
            token,
            child_commerce_code,
            "childCommerceCode",
            buy_order,
            "buyOrder",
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

    fn url_of_len(len: usize) -> String {
        let prefix = "https://example.com/";
        format!("{prefix}{}", "a".repeat(len - prefix.len()))
    }

    #[test]
    fn prepare_create_enforces_exact_ascii_and_utf16_boundaries() {
        let bo_26 = "a".repeat(api_constants::BUY_ORDER_LENGTH);
        let sess_61 = "b".repeat(api_constants::SESSION_ID_LENGTH);
        let url_256 = url_of_len(api_constants::RETURN_URL_LENGTH);

        let (endpoint, req) = prepare_create(&bo_26, &sess_61, 1500.5, &url_256).unwrap();
        assert_eq!(endpoint, "rswebpaytransaction/api/webpay/v1.2/transactions");
        assert_eq!(req.buy_order, bo_26);
        assert_eq!(req.session_id, sess_61);
        assert_eq!(req.amount, 1500.5);
        assert_eq!(req.return_url, url_256);

        // Surrogate pair 👍 counts as 2 UTF-16 code units (Java String.length parity)
        let utf16_26 = format!("{}👍", "a".repeat(24));
        assert!(prepare_create(&utf16_26, "s", 10.0, "https://a.cl").is_ok());

        let utf16_27 = format!("{}👍", "a".repeat(25));
        for (bo, sess, url, expected_field) in [
            ("", "s", "https://a.cl", "buyOrder"),
            (" \t\n\x1f", "s", "https://a.cl", "buyOrder"),
            (utf16_27.as_str(), "s", "https://a.cl", "buyOrder"),
            ("bo", "", "https://a.cl", "sessionId"),
            (
                "bo",
                &"s".repeat(api_constants::SESSION_ID_LENGTH + 1),
                "https://a.cl",
                "sessionId",
            ),
            ("bo", "s", "  ", "returnUrl"),
            (
                "bo",
                "s",
                &url_of_len(api_constants::RETURN_URL_LENGTH + 1),
                "returnUrl",
            ),
        ] {
            let err = prepare_create(bo, sess, 100.0, url).unwrap_err();
            assert!(err.is_validation());
            assert!(
                err.message().contains(expected_field),
                "expected {expected_field} in '{}'",
                err.message()
            );
        }
    }

    #[test]
    fn prepare_token_endpoint_refund_and_capture_boundaries() {
        let tok_64 = "t".repeat(api_constants::TOKEN_LENGTH);
        assert_eq!(
            prepare_token_endpoint(&tok_64, "").unwrap(),
            format!("rswebpaytransaction/api/webpay/v1.2/transactions/{tok_64}")
        );
        assert_eq!(
            prepare_token_endpoint(&tok_64, "/capture").unwrap(),
            format!("rswebpaytransaction/api/webpay/v1.2/transactions/{tok_64}/capture")
        );

        let tok_65 = "t".repeat(api_constants::TOKEN_LENGTH + 1);
        assert!(prepare_token_endpoint("", "").unwrap_err().is_validation());
        assert!(prepare_token_endpoint("\r\n ", "/refunds")
            .unwrap_err()
            .is_validation());
        assert!(prepare_token_endpoint(&tok_65, "")
            .unwrap_err()
            .is_validation());

        let (ref_ep, ref_req) = prepare_refund(&tok_64, 250.25).unwrap();
        assert_eq!(
            ref_ep,
            format!("rswebpaytransaction/api/webpay/v1.2/transactions/{tok_64}/refunds")
        );
        assert_eq!(ref_req.amount, 250.25);
        assert!(prepare_refund("", 10.0).unwrap_err().is_validation());

        let bo_26 = "b".repeat(api_constants::BUY_ORDER_LENGTH);
        let auth_6 = "A12345";
        let (cap_ep, cap_req) = prepare_capture(&tok_64, &bo_26, auth_6, 999.0).unwrap();
        assert!(cap_ep.ends_with("/capture"));
        assert_eq!(cap_req.authorization_code, auth_6);

        assert!(prepare_capture(&tok_65, &bo_26, auth_6, 1.0)
            .unwrap_err()
            .is_validation());
        assert!(prepare_capture(&tok_64, &"b".repeat(27), auth_6, 1.0)
            .unwrap_err()
            .is_validation());
        assert!(prepare_capture(&tok_64, &bo_26, "", 1.0)
            .unwrap_err()
            .is_validation());
        assert!(prepare_capture(&tok_64, &bo_26, "1234567", 1.0)
            .unwrap_err()
            .is_validation());
    }

    #[test]
    fn mall_prepare_helpers_validate_every_detail_and_boundary() {
        let tok_64 = "m".repeat(api_constants::TOKEN_LENGTH);
        let cc_12 = "597055555536";
        let bo_26 = "c".repeat(api_constants::BUY_ORDER_LENGTH);

        assert!(prepare_mall_create(
            "bo",
            "s",
            "https://a.cl",
            &MallTransactionCreateDetails::build()
        )
        .unwrap_err()
        .is_validation());

        let second_bad_cc = MallTransactionCreateDetails::build_with(100.0, cc_12, "ok-1").add(
            200.0,
            "1234567890123",
            "ok-2",
        );
        let err = prepare_mall_create("bo", "s", "https://a.cl", &second_bad_cc).unwrap_err();
        assert!(err.message().contains("details.commerceCode"));

        let second_bad_bo = MallTransactionCreateDetails::build_with(100.0, cc_12, "ok-1").add(
            200.0,
            cc_12,
            "x".repeat(27),
        );
        let err = prepare_mall_create("bo", "s", "https://a.cl", &second_bad_bo).unwrap_err();
        assert!(err.message().contains("details.buyOrder"));

        let valid = MallTransactionCreateDetails::build_with(100.0, cc_12, &bo_26).add(
            250.5,
            "597055555537",
            "child-2",
        );
        let (_, req) = prepare_mall_create("parent-bo", "sess", "https://a.cl", &valid).unwrap();
        assert_eq!(req.details.len(), 2);

        // Mall refund boundaries
        let (_, m_ref) = prepare_mall_refund(&tok_64, &bo_26, cc_12, 50.0, "buyOrder").unwrap();
        assert_eq!(m_ref.commerce_code, cc_12);
        assert!(
            prepare_mall_refund(&tok_64, &bo_26, "1234567890123", 50.0, "buyOrder")
                .unwrap_err()
                .message()
                .contains("childCommerceCode")
        );
        assert!(
            prepare_mall_refund(&tok_64, &"b".repeat(27), cc_12, 50.0, "buyOrder")
                .unwrap_err()
                .message()
                .contains("buyOrder")
        );

        // Mall capture boundaries
        let (_, m_cap) = prepare_mall_capture(
            &tok_64,
            cc_12,
            "childCommerceCode",
            &bo_26,
            "buyOrder",
            "123456",
            75.0,
        )
        .unwrap();
        assert_eq!(m_cap.capture_amount, 75.0);
        assert!(prepare_mall_capture(
            &tok_64,
            "1234567890123",
            "childCommerceCode",
            &bo_26,
            "buyOrder",
            "123456",
            75.0,
        )
        .unwrap_err()
        .message()
        .contains("childCommerceCode"));
        assert!(prepare_mall_capture(
            &tok_64,
            cc_12,
            "childCommerceCode",
            &bo_26,
            "buyOrder",
            "1234567",
            75.0,
        )
        .unwrap_err()
        .message()
        .contains("authorizationCode"));
    }
}
