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

/// Client for Oneclick Mall card inscriptions (`Oneclick.MallInscription`).
#[derive(Debug, Clone)]
pub struct MallInscription {
    options: WebpayOptions,
    client: HttpClient,
}

impl MallInscription {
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

    pub async fn start(
        &self,
        username: &str,
        email: &str,
        response_url: &str,
    ) -> Result<OneclickMallInscriptionStartResponse, WebpayError> {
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

    pub async fn finish(
        &self,
        token: &str,
    ) -> Result<OneclickMallInscriptionFinishResponse, WebpayError> {
        has_text_with_max_length(
            token,
            api_constants::TOKEN_LENGTH,
            api_constants::TOKEN_TEXT,
        )?;
        let endpoint = format!("{}/inscriptions/{token}", api_constants::ONECLICK_ENDPOINT);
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

    pub async fn delete(&self, tbk_user: &str, username: &str) -> Result<bool, WebpayError> {
        has_text_trim_with_max_length(username, api_constants::USER_NAME_LENGTH, "username")?;
        has_text_with_max_length(tbk_user, api_constants::TBK_USER_LENGTH, "tbkUser")?;

        let endpoint = format!("{}/inscriptions", api_constants::ONECLICK_ENDPOINT);
        let request = InscriptionDeleteRequest {
            username: username.to_string(),
            tbk_user: tbk_user.to_string(),
        };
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

/// Client for Oneclick Mall transactions (`Oneclick.MallTransaction`).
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

    pub async fn authorize(
        &self,
        username: &str,
        tbk_user: &str,
        parent_buy_order: &str,
        details: &MallTransactionCreateDetails,
    ) -> Result<OneclickMallTransactionAuthorizeResponse, WebpayError> {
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

    pub async fn refund(
        &self,
        buy_order: &str,
        child_commerce_code: &str,
        child_buy_order: &str,
        amount: f64,
    ) -> Result<OneclickMallTransactionRefundResponse, WebpayError> {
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

    pub async fn status(
        &self,
        buy_order: &str,
    ) -> Result<OneclickMallTransactionStatusResponse, WebpayError> {
        has_text_with_max_length(buy_order, api_constants::BUY_ORDER_LENGTH, "buyOrder")?;
        let endpoint = format!(
            "{}/transactions/{buy_order}",
            api_constants::ONECLICK_ENDPOINT
        );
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

    pub async fn capture(
        &self,
        child_commerce_code: &str,
        child_buy_order: &str,
        authorization_code: &str,
        capture_amount: f64,
    ) -> Result<OneclickMallTransactionCaptureResponse, WebpayError> {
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

/// Client for Oneclick Mall BIN information (`Oneclick.MallBinInfo`).
#[derive(Debug, Clone)]
pub struct MallBinInfo {
    options: WebpayOptions,
    client: HttpClient,
}

impl MallBinInfo {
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

    pub async fn query_bin(
        &self,
        tbk_user: &str,
    ) -> Result<OneclickMallQueryBinResponse, WebpayError> {
        has_text_trim_with_max_length(tbk_user, api_constants::TBK_USER_LENGTH, "tbkUser")?;
        let endpoint = format!("{}/bin_info", api_constants::ONECLICK_ENDPOINT);
        let request = QueryBinRequest {
            tbk_user: tbk_user.to_string(),
        };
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
