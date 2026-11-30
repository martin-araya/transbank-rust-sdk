//! Patpass Comercio response and detail models (`cl.transbank.patpass.responses`).

use serde::{Deserialize, Serialize};

/// Response returned when starting a Patpass Comercio inscription.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub struct PatpassComercioInscriptionStartResponse {
    pub token: Option<String>,
    pub url: Option<String>,
}

/// Response returned when checking a Patpass Comercio transaction/inscription status.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct PatpassComercioTransactionStatusResponse {
    #[serde(default)]
    pub authorized: bool,
    #[serde(rename = "voucherUrl")]
    pub voucher_url: Option<String>,
}

/// Builder/container for Patpass transaction creation details.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct PatpassTransactionCreateDetails {
    detail_list: Vec<PatpassDetail>,
}

/// Single Patpass inscription/transaction detail entry.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub struct PatpassDetail {
    pub service_id: String,
    pub card_holder_id: String,
    pub card_holder_name: String,
    pub card_holder_last_name1: String,
    pub card_holder_last_name2: String,
    pub card_holder_mail: String,
    pub cellphone_number: String,
    pub expiration_date: String,
    pub commerce_mail: String,
    pub uf_flag: bool,
}

impl PatpassTransactionCreateDetails {
    pub fn build() -> Self {
        Self::default()
    }

    #[allow(clippy::too_many_arguments)]
    pub fn add(
        mut self,
        service_id: impl Into<String>,
        card_holder_id: impl Into<String>,
        card_holder_name: impl Into<String>,
        card_holder_last_name1: impl Into<String>,
        card_holder_last_name2: impl Into<String>,
        card_holder_mail: impl Into<String>,
        cellphone_number: impl Into<String>,
        expiration_date: impl Into<String>,
        commerce_mail: impl Into<String>,
        uf_flag: bool,
    ) -> Self {
        self.detail_list.push(PatpassDetail {
            service_id: service_id.into(),
            card_holder_id: card_holder_id.into(),
            card_holder_name: card_holder_name.into(),
            card_holder_last_name1: card_holder_last_name1.into(),
            card_holder_last_name2: card_holder_last_name2.into(),
            card_holder_mail: card_holder_mail.into(),
            cellphone_number: cellphone_number.into(),
            expiration_date: expiration_date.into(),
            commerce_mail: commerce_mail.into(),
            uf_flag,
        });
        self
    }

    pub fn details(&self) -> &[PatpassDetail] {
        &self.detail_list
    }
}
