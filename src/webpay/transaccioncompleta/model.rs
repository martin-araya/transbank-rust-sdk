//! Transacción Completa Mall commit details (`cl.transbank.webpay.transaccioncompleta.model`).

use serde::{Deserialize, Serialize};

/// Builder/container for committing multiple child transactions in `MallFullTransaction`.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct MallTransactionCommitDetails {
    detail_list: Vec<MallCommitDetail>,
}

/// Single child commerce commit payload (`MallTransactionCommitDetails.Detail` in Java).
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub struct MallCommitDetail {
    pub commerce_code: String,
    pub buy_order: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub id_query_installments: Option<i64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub deferred_period_index: Option<i8>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub grace_period: Option<bool>,
}

impl MallTransactionCommitDetails {
    pub fn build() -> Self {
        Self::default()
    }

    pub fn build_with(
        commerce_code: impl Into<String>,
        buy_order: impl Into<String>,
        id_query_installments: Option<i64>,
        deferred_period_index: Option<i8>,
        grace_period: bool,
    ) -> Self {
        Self::build().add(
            commerce_code,
            buy_order,
            id_query_installments,
            deferred_period_index,
            grace_period,
        )
    }

    pub fn add(
        mut self,
        commerce_code: impl Into<String>,
        buy_order: impl Into<String>,
        id_query_installments: Option<i64>,
        deferred_period_index: Option<i8>,
        grace_period: bool,
    ) -> Self {
        self.detail_list.push(MallCommitDetail {
            commerce_code: commerce_code.into(),
            buy_order: buy_order.into(),
            id_query_installments,
            deferred_period_index,
            grace_period: Some(grace_period),
        });
        self
    }

    /// Removes the first matching commit detail (fixed per ADR-006).
    pub fn remove(
        &mut self,
        commerce_code: &str,
        buy_order: &str,
        id_query_installments: Option<i64>,
        deferred_period_index: Option<i8>,
        grace_period: bool,
    ) -> bool {
        let target = MallCommitDetail {
            commerce_code: commerce_code.to_string(),
            buy_order: buy_order.to_string(),
            id_query_installments,
            deferred_period_index,
            grace_period: Some(grace_period),
        };
        if let Some(pos) = self.detail_list.iter().position(|item| item == &target) {
            self.detail_list.remove(pos);
            true
        } else {
            false
        }
    }

    pub fn details(&self) -> &[MallCommitDetail] {
        &self.detail_list
    }
}
