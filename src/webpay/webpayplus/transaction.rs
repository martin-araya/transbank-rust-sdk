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

/// Client for standard and deferred Webpay Plus transactions (`WebpayPlus.Transaction`).
#[derive(Debug, Clone)]
pub struct Transaction {
    options: WebpayOptions,
    client: HttpClient,
}

impl Transaction {
    pub fn new(options: WebpayOptions) -> Self {
        Self {
            options,
            client: HttpClient::new(),
        }
    }

    pub fn with_client(options: WebpayOptions, client: HttpClient) -> Self {
        Self { options, client }
    }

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

    pub fn options(&self) -> &WebpayOptions {
        &self.options
    }

    pub async fn create(
        &self,
        buy_order: &str,
        session_id: &str,
        amount: f64,
        return_url: &str,
    ) -> Result<WebpayPlusTransactionCreateResponse, WebpayError> {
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

    pub async fn commit(
        &self,
        token: &str,
    ) -> Result<WebpayPlusTransactionCommitResponse, WebpayError> {
        has_text_with_max_length(
            token,
            api_constants::TOKEN_LENGTH,
            api_constants::TOKEN_TEXT,
        )?;
        let endpoint = format!("{}/transactions/{token}", api_constants::WEBPAY_ENDPOINT);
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

    pub async fn status(
        &self,
        token: &str,
    ) -> Result<WebpayPlusTransactionStatusResponse, WebpayError> {
        has_text_with_max_length(
            token,
            api_constants::TOKEN_LENGTH,
            api_constants::TOKEN_TEXT,
        )?;
        let endpoint = format!("{}/transactions/{token}", api_constants::WEBPAY_ENDPOINT);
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

    pub async fn refund(
        &self,
        token: &str,
        amount: f64,
    ) -> Result<WebpayPlusTransactionRefundResponse, WebpayError> {
        has_text_with_max_length(
            token,
            api_constants::TOKEN_LENGTH,
            api_constants::TOKEN_TEXT,
        )?;
        let endpoint = format!(
            "{}/transactions/{token}/refunds",
            api_constants::WEBPAY_ENDPOINT
        );
        let request = TransactionRefundRequest { amount };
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

    pub async fn capture(
        &self,
        token: &str,
        buy_order: &str,
        authorization_code: &str,
        capture_amount: f64,
    ) -> Result<WebpayPlusTransactionCaptureResponse, WebpayError> {
        has_text_with_max_length(
            token,
            api_constants::TOKEN_LENGTH,
            api_constants::TOKEN_TEXT,
        )?;
        has_text_with_max_length(buy_order, api_constants::BUY_ORDER_LENGTH, "buyOrder")?;
        has_text_with_max_length(
            authorization_code,
            api_constants::AUTHORIZATION_CODE_LENGTH,
            "authorizationCode",
        )?;

        let endpoint = format!(
            "{}/transactions/{token}/capture",
            api_constants::WEBPAY_ENDPOINT
        );
        let request = TransactionCaptureRequest {
            buy_order: buy_order.to_string(),
            authorization_code: authorization_code.to_string(),
            capture_amount,
        };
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

/// Client for Webpay Plus Mall and Mall Deferred transactions (`WebpayPlus.MallTransaction`).
#[derive(Debug, Clone)]
pub struct MallTransaction {
    options: WebpayOptions,
    client: HttpClient,
}

impl MallTransaction {
    pub fn new(options: WebpayOptions) -> Self {
        Self {
            options,
            client: HttpClient::new(),
        }
    }

    pub fn with_client(options: WebpayOptions, client: HttpClient) -> Self {
        Self { options, client }
    }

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

    pub fn options(&self) -> &WebpayOptions {
        &self.options
    }

    pub async fn create(
        &self,
        buy_order: &str,
        session_id: &str,
        return_url: &str,
        details: &MallTransactionCreateDetails,
    ) -> Result<WebpayPlusMallTransactionCreateResponse, WebpayError> {
        has_text_with_max_length(buy_order, api_constants::BUY_ORDER_LENGTH, "buyOrder")?;
        has_text_with_max_length(session_id, api_constants::SESSION_ID_LENGTH, "sessionId")?;
        has_text_with_max_length(return_url, api_constants::RETURN_URL_LENGTH, "returnUrl")?;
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

        let endpoint = format!("{}/transactions", api_constants::WEBPAY_ENDPOINT);
        let request = MallTransactionCreateRequest {
            buy_order: buy_order.to_string(),
            session_id: session_id.to_string(),
            return_url: return_url.to_string(),
            details: details.details().to_vec(),
        };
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

    pub async fn commit(
        &self,
        token: &str,
    ) -> Result<WebpayPlusMallTransactionCommitResponse, WebpayError> {
        has_text_with_max_length(
            token,
            api_constants::TOKEN_LENGTH,
            api_constants::TOKEN_TEXT,
        )?;
        let endpoint = format!("{}/transactions/{token}", api_constants::WEBPAY_ENDPOINT);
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

    pub async fn status(
        &self,
        token: &str,
    ) -> Result<WebpayPlusMallTransactionStatusResponse, WebpayError> {
        has_text_with_max_length(
            token,
            api_constants::TOKEN_LENGTH,
            api_constants::TOKEN_TEXT,
        )?;
        let endpoint = format!("{}/transactions/{token}", api_constants::WEBPAY_ENDPOINT);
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

    pub async fn refund(
        &self,
        token: &str,
        buy_order: &str,
        child_commerce_code: &str,
        amount: f64,
    ) -> Result<WebpayPlusMallTransactionRefundResponse, WebpayError> {
        has_text_with_max_length(
            token,
            api_constants::TOKEN_LENGTH,
            api_constants::TOKEN_TEXT,
        )?;
        has_text_with_max_length(
            child_commerce_code,
            api_constants::COMMERCE_CODE_LENGTH,
            "childCommerceCode",
        )?;
        has_text_with_max_length(buy_order, api_constants::BUY_ORDER_LENGTH, "buyOrder")?;

        let endpoint = format!(
            "{}/transactions/{token}/refunds",
            api_constants::WEBPAY_ENDPOINT
        );
        let request = MallTransactionRefundRequest {
            buy_order: buy_order.to_string(),
            commerce_code: child_commerce_code.to_string(),
            amount,
        };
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

    pub async fn capture(
        &self,
        child_commerce_code: &str,
        token: &str,
        buy_order: &str,
        authorization_code: &str,
        capture_amount: f64,
    ) -> Result<WebpayPlusMallTransactionCaptureResponse, WebpayError> {
        has_text_with_max_length(
            token,
            api_constants::TOKEN_LENGTH,
            api_constants::TOKEN_TEXT,
        )?;
        has_text_with_max_length(
            child_commerce_code,
            api_constants::COMMERCE_CODE_LENGTH,
            "childCommerceCode",
        )?;
        has_text_with_max_length(buy_order, api_constants::BUY_ORDER_LENGTH, "buyOrder")?;
        has_text_with_max_length(
            authorization_code,
            api_constants::AUTHORIZATION_CODE_LENGTH,
            "authorizationCode",
        )?;

        let endpoint = format!(
            "{}/transactions/{token}/capture",
            api_constants::WEBPAY_ENDPOINT
        );
        let request = MallTransactionCaptureRequest {
            commerce_code: child_commerce_code.to_string(),
            buy_order: buy_order.to_string(),
            authorization_code: authorization_code.to_string(),
            capture_amount,
        };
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
