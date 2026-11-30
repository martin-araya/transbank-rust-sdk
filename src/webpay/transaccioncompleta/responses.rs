//! Payloads JSON de respuesta para **Transacción Completa `v1.2`** (`cl.transbank.webpay.transaccioncompleta.responses`).

use super::requests::MallFullTransactionInstallmentsRequest;
use crate::model::CardDetail;
use crate::util::json::{deserialize_null_default, deserialize_optional_string_or_number};
use serde::{Deserialize, Serialize};

/// Respuesta al crear una transacción en [`crate::FullTransaction::create`] o `create_without_cvv`.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub struct FullTransactionCreateResponse {
    /// Token único de la transacción creada (64 caracteres).
    pub token: Option<String>,
}

/// Respuesta de consulta de cuotas en [`crate::FullTransaction::installments`].
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub struct FullTransactionInstallmentResponse {
    /// Valor calculado por cuota.
    #[serde(default, deserialize_with = "deserialize_null_default")]
    pub installments_amount: f64,
    /// Identificador de consulta que debe pasarse a `commit` para aplicar cuotas/diferido.
    pub id_query_installments: Option<i64>,
    /// Lista de períodos diferidos disponibles para la tarjeta/cuotas.
    #[serde(default, deserialize_with = "deserialize_null_default")]
    pub deferred_periods: Vec<DeferredPeriod>,
}

/// Opción de período diferido dentro de [`FullTransactionInstallmentResponse`].
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub struct DeferredPeriod {
    /// Monto de cuota para el período diferido.
    #[serde(default, deserialize_with = "deserialize_null_default")]
    pub amount: f64,
    /// Número de meses o índice de diferido (`period`).
    #[serde(default, deserialize_with = "deserialize_null_default")]
    pub period: i8,
}

/// Respuesta de estado o confirmación (`status` / `commit`) en Transacción Completa Normal/Diferida.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub struct FullTransactionStatusResponse {
    pub vci: Option<String>,
    #[serde(default, deserialize_with = "deserialize_null_default")]
    pub amount: f64,
    pub status: Option<String>,
    pub buy_order: Option<String>,
    pub session_id: Option<String>,
    pub card_number: Option<String>,
    pub accounting_date: Option<String>,
    pub transaction_date: Option<String>,
    pub authorization_code: Option<String>,
    pub payment_type_code: Option<String>,
    #[serde(default, deserialize_with = "deserialize_null_default")]
    pub response_code: i8,
    #[serde(default, deserialize_with = "deserialize_null_default")]
    pub installments_number: i8,
    /// Monto de cuota (acepta alias camelCase `installmentsAmount`).
    #[serde(
        default,
        deserialize_with = "deserialize_null_default",
        alias = "installmentsAmount"
    )]
    pub installments_amount: f64,
    /// Saldo remanente deserializado de string o número JSON (`balance_as_f64()`).
    #[serde(default, deserialize_with = "deserialize_optional_string_or_number")]
    pub balance: Option<String>,
    pub prepaid_balance: Option<f64>,
    pub card_detail: Option<CardDetail>,
}

impl FullTransactionStatusResponse {
    /// Convierte [`Self::balance`] a `Option<f64>` cuando está presente y es numérico válido.
    pub fn balance_as_f64(&self) -> Option<f64> {
        self.balance.as_deref().and_then(|value| value.parse().ok())
    }
}

/// Respuesta devuelta por [`crate::FullTransaction::commit`].
pub type FullTransactionCommitResponse = FullTransactionStatusResponse;

/// Respuesta devuelta por [`crate::FullTransaction::refund`].
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub struct FullTransactionRefundResponse {
    #[serde(rename = "type")]
    pub refund_type: Option<String>,
    pub authorization_code: Option<String>,
    pub authorization_date: Option<String>,
    #[serde(default, deserialize_with = "deserialize_null_default")]
    pub nullified_amount: f64,
    #[serde(default, deserialize_with = "deserialize_null_default")]
    pub balance: f64,
    #[serde(default, deserialize_with = "deserialize_null_default")]
    pub response_code: i8,
    pub prepaid_balance: Option<f64>,
}

/// Respuesta devuelta por [`crate::FullTransaction::capture`].
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub struct FullTransactionCaptureResponse {
    pub authorization_code: Option<String>,
    pub authorization_date: Option<String>,
    #[serde(default, deserialize_with = "deserialize_null_default")]
    pub captured_amount: f64,
    #[serde(default, deserialize_with = "deserialize_null_default")]
    pub response_code: i8,
}

/// Respuesta devuelta por [`crate::MallFullTransaction::create`].
pub type MallFullTransactionCreateResponse = FullTransactionCreateResponse;

/// Respuesta devuelta por [`crate::MallFullTransaction::capture`].
pub type MallFullTransactionCaptureResponse = FullTransactionCaptureResponse;

/// Respuesta devuelta por [`crate::MallFullTransaction::refund`].
pub type MallFullTransactionRefundResponse = FullTransactionRefundResponse;

/// Respuesta unitaria de cuotas para una tienda hija en [`crate::MallFullTransaction::installments`].
pub type MallFullTransactionInstallmentResponse = FullTransactionInstallmentResponse;

/// Contenedor de respuestas por tienda hija devuelto por [`crate::MallFullTransaction::installments`].
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct MallFullTransactionInstallmentsResponse {
    response_list: Vec<MallFullTransactionInstallmentResponse>,
}

impl MallFullTransactionInstallmentsResponse {
    /// Crea un contenedor vacío de respuestas de cuotas.
    pub fn build() -> Self {
        Self::default()
    }

    /// Crea un contenedor inicializado con una primera respuesta de cuotas.
    pub fn build_with(response: MallFullTransactionInstallmentResponse) -> Self {
        Self::build().add(response)
    }

    /// Construye el contenedor a partir de un `Vec` existente.
    pub fn from_vec(responses: Vec<MallFullTransactionInstallmentResponse>) -> Self {
        Self {
            response_list: responses,
        }
    }

    /// Agrega una respuesta de cuotas de tienda hija.
    #[expect(
        clippy::should_implement_trait,
        reason = "Builder method mirroring Java API"
    )]
    pub fn add(mut self, response: MallFullTransactionInstallmentResponse) -> Self {
        self.response_list.push(response);
        self
    }

    /// Elimina la primera respuesta equivalente encontrada.
    pub fn remove(&mut self, response: &MallFullTransactionInstallmentResponse) -> bool {
        if let Some(pos) = self.response_list.iter().position(|item| item == response) {
            self.response_list.remove(pos);
            true
        } else {
            false
        }
    }

    /// Retorna un slice inmutable con todas las respuestas de cuotas obtenidas.
    pub fn response_list(&self) -> &[MallFullTransactionInstallmentResponse] {
        &self.response_list
    }
}

/// Constructor/contenedor de solicitudes de consulta de cuotas para [`crate::MallFullTransaction::installments`].
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct MallFullTransactionInstallmentsDetails {
    detail_list: Vec<MallFullTransactionInstallmentsRequest>,
}

impl MallFullTransactionInstallmentsDetails {
    /// Crea un constructor vacío de solicitudes de cuotas Mall.
    pub fn build() -> Self {
        Self::default()
    }

    /// Crea un constructor inicializado con una tienda hija y su número de cuotas.
    pub fn build_with(
        commerce_code: impl Into<String>,
        buy_order: impl Into<String>,
        installments_number: i8,
    ) -> Self {
        Self::build().add(commerce_code, buy_order, installments_number)
    }

    /// Agrega una consulta de cuotas para una tienda hija (`commerce_code`, `buy_order`, `installments_number`).
    pub fn add(
        mut self,
        commerce_code: impl Into<String>,
        buy_order: impl Into<String>,
        installments_number: i8,
    ) -> Self {
        self.detail_list
            .push(MallFullTransactionInstallmentsRequest {
                commerce_code: commerce_code.into(),
                buy_order: buy_order.into(),
                installments_number,
            });
        self
    }

    /// Elimina la primera coincidencia exacta de solicitud de cuotas.
    pub fn remove(
        &mut self,
        commerce_code: &str,
        buy_order: &str,
        installments_number: i8,
    ) -> bool {
        let target = MallFullTransactionInstallmentsRequest {
            commerce_code: commerce_code.to_string(),
            buy_order: buy_order.to_string(),
            installments_number,
        };
        if let Some(pos) = self.detail_list.iter().position(|item| item == &target) {
            self.detail_list.remove(pos);
            true
        } else {
            false
        }
    }

    /// Retorna un slice inmutable con las consultas de cuotas agregadas.
    pub fn details(&self) -> &[MallFullTransactionInstallmentsRequest] {
        &self.detail_list
    }
}

/// Respuesta de estado o confirmación (`status` / `commit`) en Transacción Completa Mall `v1.2`.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub struct MallFullTransactionStatusResponse {
    pub buy_order: Option<String>,
    pub session_id: Option<String>,
    pub card_number: Option<String>,
    pub expiration_date: Option<String>,
    pub accounting_date: Option<String>,
    pub transaction_date: Option<String>,
    /// Estado o resultado por cada comercio hijo.
    #[serde(default, deserialize_with = "deserialize_null_default")]
    pub details: Vec<MallFullStatusDetail>,
    pub prepaid_balance: Option<f64>,
    pub card_detail: Option<CardDetail>,
}

/// Resultado individual de una tienda hija dentro de [`MallFullTransactionStatusResponse`].
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub struct MallFullStatusDetail {
    pub authorization_code: Option<String>,
    pub payment_type_code: Option<String>,
    /// Código de respuesta de autorización (acepta alias camelCase `responseCode`).
    #[serde(
        default,
        deserialize_with = "deserialize_null_default",
        alias = "responseCode"
    )]
    pub response_code: i8,
    /// Monto por cuota (acepta alias camelCase `installmentsAmount`).
    #[serde(
        default,
        deserialize_with = "deserialize_null_default",
        alias = "installmentsAmount"
    )]
    pub installments_amount: f64,
    #[serde(default, deserialize_with = "deserialize_null_default")]
    pub installments_number: i8,
    #[serde(default, deserialize_with = "deserialize_null_default")]
    pub amount: f64,
    pub commerce_code: Option<String>,
    pub buy_order: Option<String>,
    pub status: Option<String>,
    #[serde(default, deserialize_with = "deserialize_null_default")]
    pub balance: f64,
}

/// Respuesta devuelta por [`crate::MallFullTransaction::commit`].
pub type MallFullTransactionCommitResponse = MallFullTransactionStatusResponse;
