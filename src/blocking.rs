//! Clientes HTTP síncronos (*blocking*) habilitados mediante la feature de Cargo `blocking`.
//!
//! Ofrece paridad método-a-método con los clientes asíncronos de Webpay Plus, Oneclick Mall,
//! Patpass Comercio, Transacción Completa `v1.2` y Estándar Marca `v1.4` usando `reqwest::blocking`.
//!
//! # Examples
//! ```rust,no_run
//! use transbank_rust_sdk::blocking::WebpayPlusTransaction;
//! use transbank_rust_sdk::{integration_api_keys, integration_commerce_codes};
//!
//! fn ejemplo() -> Result<(), transbank_rust_sdk::WebpayError> {
//!     let tx = WebpayPlusTransaction::build_for_integration(
//!         integration_commerce_codes::WEBPAY_PLUS,
//!         integration_api_keys::WEBPAY,
//!     );
//!     let created = tx.create("bo-sync-1", "sess-1", 5_000.0, "https://mi-sitio.cl/ret")?;
//!     println!("token={:?}", created.token);
//!     Ok(())
//! }
//! ```

use crate::common::IntegrationType;
use crate::model::MallTransactionCreateDetails;
use crate::patpass::inscription::{prepare_start, prepare_status, PatpassStartInput};
use crate::patpass::model::PatpassOptions;
use crate::patpass::responses::{
    PatpassComercioInscriptionStartResponse, PatpassComercioTransactionStatusResponse,
};
use crate::util::api_resource::blocking::{execute_as, execute_no_content_as};
use crate::util::http::blocking::BlockingHttpClient;
use crate::util::http::RequestMethod;
use crate::webpay::common::WebpayOptions;
use crate::webpay::exception::{WebpayError, WebpayErrorKind};
use crate::webpay::oneclick::client::{
    prepare_authorize, prepare_capture as prepare_oneclick_capture, prepare_inscription_delete,
    prepare_inscription_finish, prepare_inscription_start, prepare_query_bin,
    prepare_refund as prepare_oneclick_refund, prepare_status as prepare_oneclick_status,
};
use crate::webpay::oneclick::model::MallTransactionCreateDetails as OneclickMallDetails;
use crate::webpay::oneclick::responses::{
    OneclickMallInscriptionFinishResponse, OneclickMallInscriptionStartResponse,
    OneclickMallQueryBinResponse, OneclickMallTransactionAuthorizeResponse,
    OneclickMallTransactionCaptureResponse, OneclickMallTransactionRefundResponse,
    OneclickMallTransactionStatusResponse,
};
use crate::webpay::transaccioncompleta::client::{
    prepare_full_commit, prepare_full_create, prepare_full_installments, prepare_mall_full_commit,
    prepare_mall_full_create, prepare_mall_full_installments,
};
use crate::webpay::transaccioncompleta::estandar_marca::client::{
    prepare_account_verify as prepare_v1_4_account_verify, prepare_commit as prepare_v1_4_commit,
    prepare_create as prepare_v1_4_create, prepare_installments as prepare_v1_4_installments,
    prepare_refund as prepare_v1_4_refund, prepare_token_endpoint as prepare_v1_4_token_endpoint,
};
use crate::webpay::transaccioncompleta::estandar_marca::model::{
    EstandarMarcaCommitDetails, EstandarMarcaCreateDetails,
};
use crate::webpay::transaccioncompleta::estandar_marca::requests::AccountVerifyRequest;
use crate::webpay::transaccioncompleta::estandar_marca::responses::{
    AccountVerifyResponse, EstandarMarcaCommitResponse, EstandarMarcaCreateResponse,
    EstandarMarcaInstallmentResponse, EstandarMarcaRefundResponse, EstandarMarcaStatusResponse,
};
use crate::webpay::transaccioncompleta::model::MallTransactionCommitDetails;
use crate::webpay::transaccioncompleta::responses::{
    FullTransactionCaptureResponse, FullTransactionCommitResponse, FullTransactionCreateResponse,
    FullTransactionInstallmentResponse, FullTransactionRefundResponse,
    FullTransactionStatusResponse, MallFullTransactionCaptureResponse,
    MallFullTransactionCommitResponse, MallFullTransactionCreateResponse,
    MallFullTransactionInstallmentResponse, MallFullTransactionInstallmentsDetails,
    MallFullTransactionInstallmentsResponse, MallFullTransactionRefundResponse,
    MallFullTransactionStatusResponse,
};
use crate::webpay::webpayplus::responses::{
    WebpayPlusMallTransactionCaptureResponse, WebpayPlusMallTransactionCommitResponse,
    WebpayPlusMallTransactionCreateResponse, WebpayPlusMallTransactionRefundResponse,
    WebpayPlusMallTransactionStatusResponse, WebpayPlusTransactionCaptureResponse,
    WebpayPlusTransactionCommitResponse, WebpayPlusTransactionCreateResponse,
    WebpayPlusTransactionRefundResponse, WebpayPlusTransactionStatusResponse,
};
use crate::webpay::webpayplus::transaction::{
    prepare_capture, prepare_create, prepare_mall_capture, prepare_mall_create,
    prepare_mall_refund, prepare_refund, prepare_token_endpoint,
};

macro_rules! define_blocking_client {
    ($name:ident, $opts:ty, $doc:literal) => {
        #[doc = $doc]
        #[derive(Debug, Clone)]
        pub struct $name {
            options: $opts,
            client: BlockingHttpClient,
        }

        impl $name {
            /// Crea un cliente síncrono reutilizando el pool HTTP bloqueante por defecto.
            pub fn new(options: $opts) -> Self {
                Self {
                    options,
                    client: BlockingHttpClient::new(),
                }
            }

            /// Crea un cliente síncrono inyectando un [`BlockingHttpClient`] personalizado.
            pub fn with_client(options: $opts, client: BlockingHttpClient) -> Self {
                Self { options, client }
            }

            /// Construye un cliente síncrono para el ambiente de integración (`IntegrationType::Test`).
            pub fn build_for_integration(
                commerce_code: impl Into<String>,
                api_key: impl Into<String>,
            ) -> Self {
                Self::new(<$opts>::new(commerce_code, api_key, IntegrationType::Test))
            }

            /// Construye un cliente síncrono para el ambiente productivo (`IntegrationType::Live`).
            pub fn build_for_production(
                commerce_code: impl Into<String>,
                api_key: impl Into<String>,
            ) -> Self {
                Self::new(<$opts>::new(commerce_code, api_key, IntegrationType::Live))
            }

            /// Retorna las opciones configuradas para este cliente síncrono.
            pub fn options(&self) -> &$opts {
                &self.options
            }
        }
    };
}

define_blocking_client!(
    PatpassInscription,
    PatpassOptions,
    "Cliente síncrono para inscripciones **Patpass Comercio** (`start`, `start_full`, `status`)."
);
define_blocking_client!(
    WebpayPlusTransaction,
    WebpayOptions,
    "Cliente síncrono para transacciones **Webpay Plus Normal y Diferida** (`create`, `commit`, `status`, `refund`, `capture`)."
);
define_blocking_client!(
    WebpayPlusMallTransaction,
    WebpayOptions,
    "Cliente síncrono para transacciones **Webpay Plus Mall y Mall Diferido** (`create`, `commit`, `status`, `refund`, `capture`)."
);
define_blocking_client!(
    OneclickMallInscription,
    WebpayOptions,
    "Cliente síncrono para inscripciones **Oneclick Mall** (`start`, `finish`, `delete`)."
);
define_blocking_client!(
    OneclickMallTransaction,
    WebpayOptions,
    "Cliente síncrono para transacciones **Oneclick Mall y Mall Diferido** (`authorize`, `status`, `refund`, `capture`)."
);
define_blocking_client!(
    OneclickMallBinInfo,
    WebpayOptions,
    "Cliente síncrono para consultas BIN **Oneclick Mall** (`query_bin`)."
);
define_blocking_client!(
    FullTransaction,
    WebpayOptions,
    "Cliente síncrono para **Transacción Completa Normal, Sin CVV y Diferida (`v1.2`)**."
);
define_blocking_client!(
    MallFullTransaction,
    WebpayOptions,
    "Cliente síncrono para **Transacción Completa Mall y Mall Diferido (`v1.2`)**."
);
define_blocking_client!(
    FullTransactionEstandarMarca,
    WebpayOptions,
    "Cliente síncrono para **Transacción Completa Estándar Marca (`Webpay v1.4`)**."
);

impl PatpassInscription {
    /// Inicia una inscripción Patpass Comercio de forma síncrona (`POST restpatpass/v1/services/patInscription`).
    /// Equivalente bloqueante de [`crate::PatpassInscription::start`].
    pub fn start(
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
    }

    /// Inicia una inscripción Patpass Comercio con los 15 parámetros completos de forma síncrona.
    /// Equivalente bloqueante de [`crate::PatpassInscription::start_full`].
    #[allow(clippy::too_many_arguments)]
    pub fn start_full(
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
    }

    /// Consulta y finaliza el estado de una inscripción Patpass de forma síncrona (`POST restpatpass/v1/services/status`).
    /// Equivalente bloqueante de [`crate::PatpassInscription::status`].
    pub fn status(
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
    }
}

impl WebpayPlusTransaction {
    /// Crea una transacción Webpay Plus de forma síncrona (`POST /rswebpaytransaction/api/webpay/v1.2/transactions`).
    /// Equivalente bloqueante de [`crate::WebpayPlusTransaction::create`].
    pub fn create(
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
    }

    /// Confirma una transacción Webpay Plus de forma síncrona (`PUT /rswebpaytransaction/api/webpay/v1.2/transactions/{token}`).
    /// Equivalente bloqueante de [`crate::WebpayPlusTransaction::commit`].
    pub fn commit(&self, token: &str) -> Result<WebpayPlusTransactionCommitResponse, WebpayError> {
        let endpoint = prepare_token_endpoint(token, "")?;
        execute_as(
            &self.client,
            &endpoint,
            RequestMethod::Put,
            Option::<&()>::None,
            &self.options,
            WebpayErrorKind::TransactionCommit,
        )
    }

    /// Consulta el estado de una transacción Webpay Plus de forma síncrona (`GET /rswebpaytransaction/api/webpay/v1.2/transactions/{token}`).
    /// Equivalente bloqueante de [`crate::WebpayPlusTransaction::status`].
    pub fn status(&self, token: &str) -> Result<WebpayPlusTransactionStatusResponse, WebpayError> {
        let endpoint = prepare_token_endpoint(token, "")?;
        execute_as(
            &self.client,
            &endpoint,
            RequestMethod::Get,
            Option::<&()>::None,
            &self.options,
            WebpayErrorKind::TransactionStatus,
        )
    }

    /// Reversa o anula una transacción Webpay Plus de forma síncrona (`POST /rswebpaytransaction/api/webpay/v1.2/transactions/{token}/refunds`).
    /// Equivalente bloqueante de [`crate::WebpayPlusTransaction::refund`].
    pub fn refund(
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
    }

    /// Captura una transacción Webpay Plus diferida de forma síncrona (`PUT /rswebpaytransaction/api/webpay/v1.2/transactions/{token}/capture`).
    /// Equivalente bloqueante de [`crate::WebpayPlusTransaction::capture`].
    pub fn capture(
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
    }
}

impl WebpayPlusMallTransaction {
    /// Crea una transacción Webpay Plus Mall de forma síncrona (`POST /rswebpaytransaction/api/webpay/v1.2/transactions`).
    /// Equivalente bloqueante de [`crate::WebpayPlusMallTransaction::create`].
    pub fn create(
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
    }

    /// Confirma una transacción Webpay Plus Mall de forma síncrona (`PUT /rswebpaytransaction/api/webpay/v1.2/transactions/{token}`).
    /// Equivalente bloqueante de [`crate::WebpayPlusMallTransaction::commit`].
    pub fn commit(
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
    }

    /// Consulta el estado de una transacción Webpay Plus Mall de forma síncrona (`GET /rswebpaytransaction/api/webpay/v1.2/transactions/{token}`).
    /// Equivalente bloqueante de [`crate::WebpayPlusMallTransaction::status`].
    pub fn status(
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
    }

    /// Reversa o anula un cobro hijo Webpay Plus Mall de forma síncrona (`POST /rswebpaytransaction/api/webpay/v1.2/transactions/{token}/refunds`).
    /// Equivalente bloqueante de [`crate::WebpayPlusMallTransaction::refund`].
    pub fn refund(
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
    }

    /// Captura un cobro hijo Webpay Plus Mall Diferido de forma síncrona (`PUT /rswebpaytransaction/api/webpay/v1.2/transactions/{token}/capture`).
    /// Equivalente bloqueante de [`crate::WebpayPlusMallTransaction::capture`].
    pub fn capture(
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
    }
}

impl OneclickMallInscription {
    /// Inicia una inscripción Oneclick Mall de forma síncrona (`POST /rswebpaytransaction/api/oneclick/v1.2/inscriptions`).
    /// Equivalente bloqueante de [`crate::OneclickMallInscription::start`].
    pub fn start(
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
    }

    /// Finaliza una inscripción Oneclick Mall de forma síncrona (`PUT /rswebpaytransaction/api/oneclick/v1.2/inscriptions/{token}`).
    /// Equivalente bloqueante de [`crate::OneclickMallInscription::finish`].
    pub fn finish(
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
    }

    /// Elimina una inscripción Oneclick Mall de forma síncrona (`DELETE /rswebpaytransaction/api/oneclick/v1.2/inscriptions`).
    /// Equivalente bloqueante de [`crate::OneclickMallInscription::delete`].
    pub fn delete(&self, tbk_user: &str, username: &str) -> Result<bool, WebpayError> {
        let (endpoint, request) = prepare_inscription_delete(tbk_user, username)?;
        execute_no_content_as(
            &self.client,
            &endpoint,
            RequestMethod::Delete,
            Some(&request),
            &self.options,
            WebpayErrorKind::InscriptionDelete,
        )?;
        Ok(true)
    }
}

impl OneclickMallTransaction {
    /// Autoriza un cobro Oneclick Mall de forma síncrona (`POST /rswebpaytransaction/api/oneclick/v1.2/transactions`).
    /// Equivalente bloqueante de [`crate::OneclickMallTransaction::authorize`].
    pub fn authorize(
        &self,
        username: &str,
        tbk_user: &str,
        parent_buy_order: &str,
        details: &OneclickMallDetails,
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
    }

    /// Reversa o anula un cobro hijo Oneclick de forma síncrona (`POST /rswebpaytransaction/api/oneclick/v1.2/transactions/{buy_order}/refunds`).
    /// Equivalente bloqueante de [`crate::OneclickMallTransaction::refund`].
    pub fn refund(
        &self,
        buy_order: &str,
        child_commerce_code: &str,
        child_buy_order: &str,
        amount: f64,
    ) -> Result<OneclickMallTransactionRefundResponse, WebpayError> {
        let (endpoint, request) =
            prepare_oneclick_refund(buy_order, child_commerce_code, child_buy_order, amount)?;
        execute_as(
            &self.client,
            &endpoint,
            RequestMethod::Post,
            Some(&request),
            &self.options,
            WebpayErrorKind::TransactionRefund,
        )
    }

    /// Consulta el estado de una transacción Oneclick Mall de forma síncrona (`GET /rswebpaytransaction/api/oneclick/v1.2/transactions/{buy_order}`).
    /// Equivalente bloqueante de [`crate::OneclickMallTransaction::status`].
    pub fn status(
        &self,
        buy_order: &str,
    ) -> Result<OneclickMallTransactionStatusResponse, WebpayError> {
        let endpoint = prepare_oneclick_status(buy_order)?;
        execute_as(
            &self.client,
            &endpoint,
            RequestMethod::Get,
            Option::<&()>::None,
            &self.options,
            WebpayErrorKind::TransactionStatus,
        )
    }

    /// Captura un cobro hijo Oneclick Diferido de forma síncrona (`PUT /rswebpaytransaction/api/oneclick/v1.2/transactions/capture`).
    /// Equivalente bloqueante de [`crate::OneclickMallTransaction::capture`].
    pub fn capture(
        &self,
        child_commerce_code: &str,
        child_buy_order: &str,
        authorization_code: &str,
        capture_amount: f64,
    ) -> Result<OneclickMallTransactionCaptureResponse, WebpayError> {
        let (endpoint, request) = prepare_oneclick_capture(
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
    }
}

impl OneclickMallBinInfo {
    /// Consulta información BIN de una tarjeta inscrita de forma síncrona (`POST /rswebpaytransaction/api/oneclick/v1.2/bin_info`).
    /// Equivalente bloqueante de [`crate::OneclickMallBinInfo::query_bin`].
    pub fn query_bin(&self, tbk_user: &str) -> Result<OneclickMallQueryBinResponse, WebpayError> {
        let (endpoint, request) = prepare_query_bin(tbk_user)?;
        execute_as(
            &self.client,
            &endpoint,
            RequestMethod::Post,
            Some(&request),
            &self.options,
            WebpayErrorKind::QueryBin,
        )
    }
}

impl FullTransaction {
    fn send_create(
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
    }

    /// Crea una transacción Completa `v1.2` con CVV de forma síncrona (`POST /rswebpaytransaction/api/webpay/v1.2/transactions`).
    /// Equivalente bloqueante de [`crate::FullTransaction::create`].
    pub fn create(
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
    }

    /// Crea una transacción Completa `v1.2` omitiendo `cvv` (para comercios Sin CVV) de forma síncrona.
    /// Equivalente bloqueante de [`crate::FullTransaction::create_without_cvv`].
    pub fn create_without_cvv(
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
    }

    /// Consulta cuotas y períodos diferidos de forma síncrona (`POST /rswebpaytransaction/api/webpay/v1.2/transactions/{token}/installments`).
    /// Equivalente bloqueante de [`crate::FullTransaction::installments`].
    pub fn installments(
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
    }

    /// Confirma la transacción Completa `v1.2` de forma síncrona (`PUT /rswebpaytransaction/api/webpay/v1.2/transactions/{token}`).
    /// Equivalente bloqueante de [`crate::FullTransaction::commit`].
    pub fn commit(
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
    }

    /// Consulta el estado de la transacción Completa `v1.2` de forma síncrona (`GET /rswebpaytransaction/api/webpay/v1.2/transactions/{token}`).
    /// Equivalente bloqueante de [`crate::FullTransaction::status`].
    pub fn status(&self, token: &str) -> Result<FullTransactionStatusResponse, WebpayError> {
        let endpoint = prepare_token_endpoint(token, "")?;
        execute_as(
            &self.client,
            &endpoint,
            RequestMethod::Get,
            Option::<&()>::None,
            &self.options,
            WebpayErrorKind::TransactionStatus,
        )
    }

    /// Reversa o anula una transacción Completa `v1.2` de forma síncrona (`POST /rswebpaytransaction/api/webpay/v1.2/transactions/{token}/refunds`).
    /// Equivalente bloqueante de [`crate::FullTransaction::refund`].
    pub fn refund(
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
    }

    /// Captura una transacción Completa `v1.2` diferida de forma síncrona (`PUT /rswebpaytransaction/api/webpay/v1.2/transactions/{token}/capture`).
    /// Equivalente bloqueante de [`crate::FullTransaction::capture`].
    pub fn capture(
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
    }
}

impl MallFullTransaction {
    /// Crea una transacción Completa Mall `v1.2` de forma síncrona (`POST /rswebpaytransaction/api/webpay/v1.2/transactions`).
    /// Equivalente bloqueante de [`crate::MallFullTransaction::create`].
    pub fn create(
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
    }

    /// Consulta cuotas por cada tienda hija de forma síncrona (`POST /rswebpaytransaction/api/webpay/v1.2/transactions/{token}/installments`).
    /// Equivalente bloqueante de [`crate::MallFullTransaction::installments`].
    pub fn installments(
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
            )?;
            response = response.add(item);
        }
        Ok(response)
    }

    /// Confirma tiendas hijas Mall `v1.2` de forma síncrona (`PUT /rswebpaytransaction/api/webpay/v1.2/transactions/{token}`).
    /// Equivalente bloqueante de [`crate::MallFullTransaction::commit`].
    pub fn commit(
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
    }

    /// Consulta el estado de la transacción Completa Mall `v1.2` de forma síncrona (`GET /rswebpaytransaction/api/webpay/v1.2/transactions/{token}`).
    /// Equivalente bloqueante de [`crate::MallFullTransaction::status`].
    pub fn status(&self, token: &str) -> Result<MallFullTransactionStatusResponse, WebpayError> {
        let endpoint = prepare_token_endpoint(token, "")?;
        execute_as(
            &self.client,
            &endpoint,
            RequestMethod::Get,
            Option::<&()>::None,
            &self.options,
            WebpayErrorKind::TransactionStatus,
        )
    }

    /// Reversa o anula un cobro hijo Mall `v1.2` de forma síncrona (`POST /rswebpaytransaction/api/webpay/v1.2/transactions/{token}/refunds`).
    /// Equivalente bloqueante de [`crate::MallFullTransaction::refund`].
    pub fn refund(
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
            crate::api_constants::BUY_ORDER_TEXT,
        )?;
        execute_as(
            &self.client,
            &endpoint,
            RequestMethod::Post,
            Some(&request),
            &self.options,
            WebpayErrorKind::TransactionRefund,
        )
    }

    /// Captura el monto de una tienda hija Mall `v1.2` diferida de forma síncrona (`PUT /rswebpaytransaction/api/webpay/v1.2/transactions/{token}/capture`).
    /// Equivalente bloqueante de [`crate::MallFullTransaction::capture`].
    pub fn capture(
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
            crate::api_constants::BUY_ORDER_TEXT,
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
    }
}

impl FullTransactionEstandarMarca {
    /// Crea una transacción Estándar Marca `v1.4` de forma síncrona (`POST /rswebpaytransaction/api/webpay/v1.4/transactions`).
    /// Equivalente bloqueante de [`crate::FullTransactionEstandarMarca::create`].
    pub fn create(
        &self,
        buy_order: &str,
        session_id: &str,
        card_number: &str,
        card_expiration_date: &str,
        cvv: Option<i16>,
        details: &EstandarMarcaCreateDetails,
    ) -> Result<EstandarMarcaCreateResponse, WebpayError> {
        let (endpoint, request) = prepare_v1_4_create(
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
    }

    /// Consulta cuotas en Estándar Marca `v1.4` de forma síncrona (`POST /rswebpaytransaction/api/webpay/v1.4/transactions/{token}/installments`).
    /// Equivalente bloqueante de [`crate::FullTransactionEstandarMarca::installments`].
    pub fn installments(
        &self,
        token: &str,
        commerce_code: &str,
        buy_order: &str,
        installments_number: i8,
    ) -> Result<EstandarMarcaInstallmentResponse, WebpayError> {
        let (endpoint, request) =
            prepare_v1_4_installments(token, commerce_code, buy_order, installments_number)?;
        execute_as(
            &self.client,
            &endpoint,
            RequestMethod::Post,
            Some(&request),
            &self.options,
            WebpayErrorKind::TransactionInstallment,
        )
    }

    /// Confirma tiendas en Estándar Marca `v1.4` de forma síncrona (`PUT /rswebpaytransaction/api/webpay/v1.4/transactions/{token}`).
    /// Equivalente bloqueante de [`crate::FullTransactionEstandarMarca::commit`].
    pub fn commit(
        &self,
        token: &str,
        details: &EstandarMarcaCommitDetails,
    ) -> Result<EstandarMarcaCommitResponse, WebpayError> {
        let (endpoint, request) = prepare_v1_4_commit(token, details)?;
        execute_as(
            &self.client,
            &endpoint,
            RequestMethod::Put,
            Some(&request),
            &self.options,
            WebpayErrorKind::TransactionCommit,
        )
    }

    /// Consulta estado en Estándar Marca `v1.4` de forma síncrona (`GET /rswebpaytransaction/api/webpay/v1.4/transactions/{token}`).
    /// Equivalente bloqueante de [`crate::FullTransactionEstandarMarca::status`].
    pub fn status(&self, token: &str) -> Result<EstandarMarcaStatusResponse, WebpayError> {
        let endpoint = prepare_v1_4_token_endpoint(token, "")?;
        execute_as(
            &self.client,
            &endpoint,
            RequestMethod::Get,
            Option::<&()>::None,
            &self.options,
            WebpayErrorKind::TransactionStatus,
        )
    }

    /// Reversa o anula un cobro en Estándar Marca `v1.4` de forma síncrona (`POST /rswebpaytransaction/api/webpay/v1.4/transactions/{token}/refunds`).
    /// Equivalente bloqueante de [`crate::FullTransactionEstandarMarca::refund`].
    pub fn refund(
        &self,
        token: &str,
        buy_order: &str,
        commerce_code: &str,
        amount: f64,
    ) -> Result<EstandarMarcaRefundResponse, WebpayError> {
        let (endpoint, request) = prepare_v1_4_refund(token, buy_order, commerce_code, amount)?;
        execute_as(
            &self.client,
            &endpoint,
            RequestMethod::Post,
            Some(&request),
            &self.options,
            WebpayErrorKind::TransactionRefund,
        )
    }

    /// Verifica una tarjeta/cuenta `$0` en Estándar Marca `v1.4` de forma síncrona (`POST /rswebpaytransaction/api/webpay/v1.4/account-verify`).
    /// Equivalente bloqueante de [`crate::FullTransactionEstandarMarca::account_verify`].
    pub fn account_verify(
        &self,
        request: &AccountVerifyRequest,
    ) -> Result<AccountVerifyResponse, WebpayError> {
        let endpoint = prepare_v1_4_account_verify(request)?;
        execute_as(
            &self.client,
            &endpoint,
            RequestMethod::Post,
            Some(request),
            &self.options,
            WebpayErrorKind::AccountVerify,
        )
    }
}
