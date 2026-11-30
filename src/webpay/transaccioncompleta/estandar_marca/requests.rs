//! Payloads JSON de petición para **Transacción Completa Estándar Marca (`Webpay v1.4`)**.

use super::model::{EstandarMarcaCommitDetail, EstandarMarcaCreateDetail, ThreeDsAuthData};
use serde::{Deserialize, Serialize};

/// Payload para crear una transacción en `v1.4` (`POST /rswebpaytransaction/api/webpay/v1.4/transactions`).
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub struct EstandarMarcaCreateRequest {
    pub buy_order: String,
    pub session_id: String,
    pub card_number: String,
    pub card_expiration_date: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub cvv: Option<i16>,
    pub details: Vec<EstandarMarcaCreateDetail>,
}

/// Payload para consultar cuotas en `v1.4` (`POST /rswebpaytransaction/api/webpay/v1.4/transactions/{token}/installments`).
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub struct EstandarMarcaInstallmentsRequest {
    pub commerce_code: String,
    pub buy_order: String,
    pub installments_number: i8,
}

/// Payload para confirmar tiendas en `v1.4` (`PUT /rswebpaytransaction/api/webpay/v1.4/transactions/{token}`).
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub struct EstandarMarcaCommitRequest {
    pub details: Vec<EstandarMarcaCommitDetail>,
}

/// Datos de tarjeta para verificación `$0` (`POST /rswebpaytransaction/api/webpay/v1.4/account-verify`).
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub struct AccountVerifyCardDetail {
    pub card_number: String,
    pub card_expiration_date: String,
    pub cvv: String,
}

/// Payload para verificar tarjeta/cuenta (`POST /rswebpaytransaction/api/webpay/v1.4/account-verify`).
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub struct AccountVerifyRequest {
    pub card_detail: AccountVerifyCardDetail,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub eci: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub authentication_value: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub trans_status: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub message_version: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub ds_trans_id: Option<String>,
    pub commerce_code: String,
}

impl AccountVerifyRequest {
    /// Crea una solicitud mínima de verificación con `commerce_code` y `card_number` obligatorios.
    pub fn new(commerce_code: impl Into<String>, card_number: impl Into<String>) -> Self {
        Self {
            commerce_code: commerce_code.into(),
            card_detail: AccountVerifyCardDetail {
                card_number: card_number.into(),
                card_expiration_date: String::new(),
                cvv: String::new(),
            },
            ..Self::default()
        }
    }

    /// Asigna fecha de expiración (`YY/MM`, máx. 5 UTF-16).
    pub fn with_expiration_date(mut self, card_expiration_date: impl Into<String>) -> Self {
        self.card_detail.card_expiration_date = card_expiration_date.into();
        self
    }

    /// Asigna código de seguridad `cvv` (máx. 4 UTF-16).
    pub fn with_cvv(mut self, cvv: impl Into<String>) -> Self {
        self.card_detail.cvv = cvv.into();
        self
    }

    /// Adjunta datos de autenticación 3DS (`eci`, `authentication_value`, `message_version`, `trans_status`, `ds_trans_id`).
    pub fn with_3ds(mut self, auth: ThreeDsAuthData) -> Self {
        self.eci = auth.eci;
        self.authentication_value = auth.authentication_value;
        self.message_version = auth.message_version;
        self.trans_status = auth.trans_status;
        self.ds_trans_id = auth.ds_trans_id;
        self
    }
}
