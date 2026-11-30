//! Oneclick Mall transaction detail models (`cl.transbank.webpay.oneclick.model`).

use serde::{Deserialize, Serialize};

/// Line-item details for authorizing a Oneclick Mall transaction.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct MallTransactionCreateDetails {
    details: Vec<OneclickDetail>,
}

/// Single child commerce detail inside Oneclick [`MallTransactionCreateDetails`].
///
/// Note (ADR-006): fixes the Java bug where `Detail::equals` compared `commerceCode` against `buyOrder`.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub struct OneclickDetail {
    pub amount: f64,
    pub commerce_code: String,
    pub buy_order: String,
    pub installments_number: i8,
}

impl MallTransactionCreateDetails {
    pub fn build() -> Self {
        Self::default()
    }

    pub fn build_with(
        amount: f64,
        commerce_code: impl Into<String>,
        buy_order: impl Into<String>,
        installments_number: i8,
    ) -> Self {
        Self::build().add(amount, commerce_code, buy_order, installments_number)
    }

    pub fn add(
        mut self,
        amount: f64,
        commerce_code: impl Into<String>,
        buy_order: impl Into<String>,
        installments_number: i8,
    ) -> Self {
        self.details.push(OneclickDetail {
            amount,
            commerce_code: commerce_code.into(),
            buy_order: buy_order.into(),
            installments_number,
        });
        self
    }

    pub fn remove(
        &mut self,
        amount: f64,
        commerce_code: &str,
        buy_order: &str,
        installments_number: i8,
    ) -> bool {
        let target = OneclickDetail {
            amount,
            commerce_code: commerce_code.to_string(),
            buy_order: buy_order.to_string(),
            installments_number,
        };
        if let Some(pos) = self.details.iter().position(|item| item == &target) {
            self.details.remove(pos);
            true
        } else {
            false
        }
    }

    pub fn details(&self) -> &[OneclickDetail] {
        &self.details
    }
}
