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
use crate::webpay::common::{
    MallTransactionCaptureRequest, MallTransactionRefundRequest, TransactionCaptureRequest,
    TransactionRefundRequest, WebpayOptions,
};
use crate::webpay::exception::{WebpayError, WebpayErrorKind};

/// Client for standard and deferred Transacción Completa flows (`FullTransaction`).
#[derive(Debug, Clone)]
pub struct FullTransaction {
    options: WebpayOptions,
    client: HttpClient,
}

impl FullTransaction {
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
        cvv: i16,
        card_number: &str,
        card_expiration_date: &str,
    ) -> Result<FullTransactionCreateResponse, WebpayError> {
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

    pub async fn installments(
        &self,
        token: &str,
        installments_number: i8,
    ) -> Result<FullTransactionInstallmentResponse, WebpayError> {
        has_text_with_max_length(
            token,
            api_constants::TOKEN_LENGTH,
            api_constants::TOKEN_TEXT,
        )?;
        let endpoint = format!(
            "{}/transactions/{token}/installments",
            api_constants::WEBPAY_ENDPOINT
        );
        let request = TransactionInstallmentsRequest {
            installments_number,
        };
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

    pub async fn commit(
        &self,
        token: &str,
        id_query_installments: Option<i64>,
        deferred_period_index: Option<i8>,
        grace_period: Option<bool>,
    ) -> Result<FullTransactionCommitResponse, WebpayError> {
        has_text_with_max_length(
            token,
            api_constants::TOKEN_LENGTH,
            api_constants::TOKEN_TEXT,
        )?;
        let endpoint = format!("{}/transactions/{token}", api_constants::WEBPAY_ENDPOINT);
        let request = TransactionCommitRequest {
            id_query_installments,
            deferred_period_index,
            grace_period,
        };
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

    pub async fn status(&self, token: &str) -> Result<FullTransactionStatusResponse, WebpayError> {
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
    ) -> Result<FullTransactionRefundResponse, WebpayError> {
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
    ) -> Result<FullTransactionCaptureResponse, WebpayError> {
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

/// Client for Mall and Mall Deferred Transacción Completa flows (`MallFullTransaction`).
#[derive(Debug, Clone)]
pub struct MallFullTransaction {
    options: WebpayOptions,
    client: HttpClient,
}

impl MallFullTransaction {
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
        card_number: &str,
        card_expiration_date: &str,
        details: &MallTransactionCreateDetails,
        cvv: Option<i16>,
    ) -> Result<MallFullTransactionCreateResponse, WebpayError> {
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
        let request = MallFullTransactionCreateRequest {
            buy_order: buy_order.to_string(),
            session_id: session_id.to_string(),
            card_number: card_number.to_string(),
            card_expiration_date: card_expiration_date.to_string(),
            details: details.details().to_vec(),
            cvv,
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

    pub async fn installments(
        &self,
        token: &str,
        details: &MallFullTransactionInstallmentsDetails,
    ) -> Result<MallFullTransactionInstallmentsResponse, WebpayError> {
        has_text_with_max_length(
            token,
            api_constants::TOKEN_LENGTH,
            api_constants::TOKEN_TEXT,
        )?;
        let endpoint = format!(
            "{}/transactions/{token}/installments",
            api_constants::WEBPAY_ENDPOINT
        );
        let mut response = MallFullTransactionInstallmentsResponse::build();
        for detail in details.details() {
            let request = MallFullTransactionInstallmentsRequest {
                commerce_code: detail.commerce_code.clone(),
                buy_order: detail.buy_order.clone(),
                installments_number: detail.installments_number,
            };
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

    pub async fn commit(
        &self,
        token: &str,
        details: &MallTransactionCommitDetails,
    ) -> Result<MallFullTransactionCommitResponse, WebpayError> {
        has_text_with_max_length(
            token,
            api_constants::TOKEN_LENGTH,
            api_constants::TOKEN_TEXT,
        )?;
        let endpoint = format!("{}/transactions/{token}", api_constants::WEBPAY_ENDPOINT);
        let request = MallFullTransactionCommitRequest {
            details: details.details().to_vec(),
        };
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

    pub async fn status(
        &self,
        token: &str,
    ) -> Result<MallFullTransactionStatusResponse, WebpayError> {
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
    ) -> Result<MallFullTransactionRefundResponse, WebpayError> {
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
        has_text_with_max_length(
            buy_order,
            api_constants::BUY_ORDER_LENGTH,
            api_constants::BUY_ORDER_TEXT,
        )?;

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
        token: &str,
        commerce_code: &str,
        buy_order: &str,
        authorization_code: &str,
        capture_amount: f64,
    ) -> Result<MallFullTransactionCaptureResponse, WebpayError> {
        has_text_with_max_length(
            token,
            api_constants::TOKEN_LENGTH,
            api_constants::TOKEN_TEXT,
        )?;
        has_text_with_max_length(
            commerce_code,
            api_constants::COMMERCE_CODE_LENGTH,
            "commerceCode",
        )?;
        has_text_with_max_length(
            buy_order,
            api_constants::BUY_ORDER_LENGTH,
            api_constants::BUY_ORDER_TEXT,
        )?;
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
            commerce_code: commerce_code.to_string(),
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
