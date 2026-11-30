//! Core models shared across Transbank products (`cl.transbank.model`).

use crate::common::{api_constants, IntegrationType};
use serde::{Deserialize, Serialize};

/// Configuration options for a Transbank transaction or inscription client.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Options {
    pub commerce_code: String,
    pub api_key: String,
    pub integration_type: IntegrationType,
    pub timeout_ms: u64,
    pub base_url: Option<String>,
}

impl Options {
    /// Creates options with the default SDK timeout (`600_000` ms).
    pub fn new(
        commerce_code: impl Into<String>,
        api_key: impl Into<String>,
        integration_type: IntegrationType,
    ) -> Self {
        Self {
            commerce_code: commerce_code.into(),
            api_key: api_key.into(),
            integration_type,
            timeout_ms: api_constants::REQUEST_TIMEOUT_MS,
            base_url: None,
        }
    }

    /// Creates options with an explicit request timeout in milliseconds.
    pub fn with_timeout(
        commerce_code: impl Into<String>,
        api_key: impl Into<String>,
        integration_type: IntegrationType,
        timeout_ms: u64,
    ) -> Self {
        Self {
            commerce_code: commerce_code.into(),
            api_key: api_key.into(),
            integration_type,
            timeout_ms,
            base_url: None,
        }
    }

    /// Overrides the base URL resolved from `integration_type` (useful for mock servers on ephemeral ports).
    pub fn with_base_url(mut self, base_url: impl Into<String>) -> Self {
        self.base_url = Some(base_url.into());
        self
    }

    /// Returns `true` when both `commerce_code` and `api_key` are empty after trimming.
    pub fn is_empty(&self) -> bool {
        self.commerce_code
            .trim_matches(|c: char| c <= '\u{0020}')
            .is_empty()
            && self
                .api_key
                .trim_matches(|c: char| c <= '\u{0020}')
                .is_empty()
    }
}

/// Masked card details returned by commit/status/authorize responses.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub struct CardDetail {
    pub card_number: Option<String>,
}

/// Common fields shared by refund responses across Transbank products.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub struct BaseRefundResponse {
    #[serde(rename = "type")]
    pub refund_type: Option<String>,
    #[serde(default)]
    pub balance: f64,
    pub authorization_code: Option<String>,
    #[serde(default)]
    pub response_code: i8,
    pub authorization_date: Option<String>,
    #[serde(default)]
    pub nullified_amount: f64,
    pub prepaid_balance: Option<f64>,
}

/// Line-item details for creating a Webpay Plus Mall or FullTransaction Mall transaction.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct MallTransactionCreateDetails {
    detail_list: Vec<MallDetail>,
}

/// Single child commerce entry inside [`MallTransactionCreateDetails`].
///
/// Note (ADR-006): fixes the Java bug where `Detail::equals` compared `commerceCode` against `buyOrder`.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub struct MallDetail {
    pub amount: f64,
    pub commerce_code: String,
    pub buy_order: String,
}

impl MallTransactionCreateDetails {
    /// Creates an empty builder.
    pub fn build() -> Self {
        Self::default()
    }

    /// Creates a builder seeded with an initial detail entry.
    pub fn build_with(
        amount: f64,
        commerce_code: impl Into<String>,
        buy_order: impl Into<String>,
    ) -> Self {
        Self::build().add(amount, commerce_code, buy_order)
    }

    /// Appends a child commerce detail entry.
    pub fn add(
        mut self,
        amount: f64,
        commerce_code: impl Into<String>,
        buy_order: impl Into<String>,
    ) -> Self {
        self.detail_list.push(MallDetail {
            amount,
            commerce_code: commerce_code.into(),
            buy_order: buy_order.into(),
        });
        self
    }

    /// Removes the first matching detail entry (ADR-006: fixed from Java's unmodifiable-list bug).
    pub fn remove(&mut self, amount: f64, commerce_code: &str, buy_order: &str) -> bool {
        let target = MallDetail {
            amount,
            commerce_code: commerce_code.to_string(),
            buy_order: buy_order.to_string(),
        };
        if let Some(pos) = self.detail_list.iter().position(|item| item == &target) {
            self.detail_list.remove(pos);
            true
        } else {
            false
        }
    }

    /// Returns an immutable slice of all detail entries.
    pub fn details(&self) -> &[MallDetail] {
        &self.detail_list
    }
}

#[cfg(test)]
mod tests {
    use super::{BaseRefundResponse, CardDetail, MallTransactionCreateDetails, Options};
    use crate::common::IntegrationType;

    #[test]
    fn mall_details_add_and_remove_work_correctly() {
        let mut details = MallTransactionCreateDetails::build_with(
            1000.0,
            "597055555536",
            "order-1",
        )
        .add(2500.0, "597055555537", "order-2");
        assert_eq!(details.details().len(), 2);
        assert!(details.remove(1000.0, "597055555536", "order-1"));
        assert!(!details.remove(1000.0, "597055555536", "order-1"));
        assert_eq!(details.details().len(), 1);
        assert_eq!(details.details()[0].commerce_code, "597055555537");
    }

    #[test]
    fn options_and_serde_models_roundtrip() {
        let empty = Options::new("  ", "", IntegrationType::Test);
        assert!(empty.is_empty());

        let refund: BaseRefundResponse = serde_json::from_str(
            r#"{"type":"REVERSED","balance":0.0,"response_code":0,"prepaid_balance":120.5}"#,
        )
        .expect("refund JSON should deserialize");
        assert_eq!(refund.refund_type.as_deref(), Some("REVERSED"));
        assert_eq!(refund.prepaid_balance, Some(120.5));

        let card: CardDetail = serde_json::from_str(r#"{"card_number":"6623"}"#)
            .expect("card JSON should deserialize");
        assert_eq!(card.card_number.as_deref(), Some("6623"));
    }
}
