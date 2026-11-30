//! Transacción Completa response payloads (`cl.transbank.webpay.transaccioncompleta.responses`).

use super::requests::MallFullTransactionInstallmentsRequest;
use crate::model::CardDetail;
use serde::{Deserialize, Serialize};

/// Response returned by `FullTransaction.create`.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub struct FullTransactionCreateResponse {
    pub token: Option<String>,
}

/// Response returned by `FullTransaction.installments`.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub struct FullTransactionInstallmentResponse {
    #[serde(default)]
    pub installments_amount: f64,
    pub id_query_installments: Option<i64>,
    #[serde(default)]
    pub deferred_periods: Vec<DeferredPeriod>,
}

/// Deferred period option inside [`FullTransactionInstallmentResponse`].
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub struct DeferredPeriod {
    #[serde(default)]
    pub amount: f64,
    #[serde(default)]
    pub period: i8,
}

/// Response returned by `FullTransaction.status`.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub struct FullTransactionStatusResponse {
    pub vci: Option<String>,
    #[serde(default)]
    pub amount: f64,
    pub status: Option<String>,
    pub buy_order: Option<String>,
    pub session_id: Option<String>,
    pub card_number: Option<String>,
    pub accounting_date: Option<String>,
    pub transaction_date: Option<String>,
    pub authorization_code: Option<String>,
    pub payment_type_code: Option<String>,
    #[serde(default)]
    pub response_code: i8,
    #[serde(default)]
    pub installments_number: i8,
    #[serde(default)]
    pub installments_amount: f64,
    pub balance: Option<String>,
    pub prepaid_balance: Option<f64>,
    pub card_detail: Option<CardDetail>,
}

/// Response returned by `FullTransaction.commit`.
pub type FullTransactionCommitResponse = FullTransactionStatusResponse;

/// Response returned by `FullTransaction.refund`.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub struct FullTransactionRefundResponse {
    #[serde(rename = "type")]
    pub refund_type: Option<String>,
    pub authorization_code: Option<String>,
    pub authorization_date: Option<String>,
    #[serde(default)]
    pub nullified_amount: f64,
    #[serde(default)]
    pub balance: f64,
    #[serde(default)]
    pub response_code: i8,
    pub prepaid_balance: Option<f64>,
}

/// Response returned by `FullTransaction.capture`.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub struct FullTransactionCaptureResponse {
    pub authorization_code: Option<String>,
    pub authorization_date: Option<String>,
    #[serde(default)]
    pub captured_amount: f64,
    #[serde(default)]
    pub response_code: i8,
}

/// Response returned by `MallFullTransaction.create`.
pub type MallFullTransactionCreateResponse = FullTransactionCreateResponse;

/// Response returned by `MallFullTransaction.capture`.
pub type MallFullTransactionCaptureResponse = FullTransactionCaptureResponse;

/// Response returned by `MallFullTransaction.refund`.
pub type MallFullTransactionRefundResponse = FullTransactionRefundResponse;

/// Single child installment query response inside `MallFullTransaction.installments`.
pub type MallFullTransactionInstallmentResponse = FullTransactionInstallmentResponse;

/// Container for `MallFullTransaction.installments` responses.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct MallFullTransactionInstallmentsResponse {
    response_list: Vec<MallFullTransactionInstallmentResponse>,
}

impl MallFullTransactionInstallmentsResponse {
    pub fn build() -> Self {
        Self::default()
    }

    pub fn build_with(response: MallFullTransactionInstallmentResponse) -> Self {
        Self::build().add(response)
    }

    pub fn from_vec(responses: Vec<MallFullTransactionInstallmentResponse>) -> Self {
        Self {
            response_list: responses,
        }
    }

    #[expect(
        clippy::should_implement_trait,
        reason = "Builder method mirroring Java API"
    )]
    pub fn add(mut self, response: MallFullTransactionInstallmentResponse) -> Self {
        self.response_list.push(response);
        self
    }

    pub fn remove(&mut self, response: &MallFullTransactionInstallmentResponse) -> bool {
        if let Some(pos) = self.response_list.iter().position(|item| item == response) {
            self.response_list.remove(pos);
            true
        } else {
            false
        }
    }

    pub fn response_list(&self) -> &[MallFullTransactionInstallmentResponse] {
        &self.response_list
    }
}

/// Builder/container for `MallFullTransaction.installments` details.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct MallFullTransactionInstallmentsDetails {
    detail_list: Vec<MallFullTransactionInstallmentsRequest>,
}

impl MallFullTransactionInstallmentsDetails {
    pub fn build() -> Self {
        Self::default()
    }

    pub fn build_with(
        commerce_code: impl Into<String>,
        buy_order: impl Into<String>,
        installments_number: i8,
    ) -> Self {
        Self::build().add(commerce_code, buy_order, installments_number)
    }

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

    pub fn details(&self) -> &[MallFullTransactionInstallmentsRequest] {
        &self.detail_list
    }
}

/// Response returned by `MallFullTransaction.status`.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub struct MallFullTransactionStatusResponse {
    pub buy_order: Option<String>,
    pub session_id: Option<String>,
    pub card_number: Option<String>,
    pub expiration_date: Option<String>,
    pub accounting_date: Option<String>,
    pub transaction_date: Option<String>,
    #[serde(default)]
    pub details: Vec<MallFullStatusDetail>,
    pub prepaid_balance: Option<f64>,
    pub card_detail: Option<CardDetail>,
}

/// Child commerce status inside [`MallFullTransactionStatusResponse`].
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub struct MallFullStatusDetail {
    pub authorization_code: Option<String>,
    pub payment_type_code: Option<String>,
    #[serde(default)]
    pub response_code: i8,
    #[serde(default)]
    pub installments_amount: f64,
    #[serde(default)]
    pub installments_number: i8,
    #[serde(default)]
    pub amount: f64,
    pub commerce_code: Option<String>,
    pub buy_order: Option<String>,
    pub status: Option<String>,
    #[serde(default)]
    pub balance: f64,
}

/// Response returned by `MallFullTransaction.commit`.
pub type MallFullTransactionCommitResponse = MallFullTransactionStatusResponse;
