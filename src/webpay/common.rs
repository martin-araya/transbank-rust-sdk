//! Opciones compartidas y payloads comunes de captura y reembolso Webpay (`cl.transbank.webpay.common`).

use crate::common::IntegrationType;
use crate::model::Options;
use serde::{Deserialize, Serialize};

/// Opciones de configuración para Webpay Plus, Oneclick Mall, Transacción Completa y Estándar Marca.
///
/// Envuelve a [`Options`] para distinguir las convenciones Webpay (`Tbk-Api-Key-Id` / `Tbk-Api-Key-Secret`
/// y hosts `webpay3g*.transbank.cl`) de Patpass Comercio.
///
/// # Examples
/// ```rust
/// use transbank_rust_sdk::{integration_api_keys, integration_commerce_codes, IntegrationType, WebpayOptions};
///
/// let opts = WebpayOptions::new(
///     integration_commerce_codes::WEBPAY_PLUS,
///     integration_api_keys::WEBPAY,
///     IntegrationType::Test,
/// );
/// assert_eq!(opts.as_options().commerce_code, "597055555532");
/// ```
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WebpayOptions(pub Options);

impl WebpayOptions {
    /// Crea credenciales Webpay usando el timeout por defecto (`600_000` ms).
    pub fn new(
        commerce_code: impl Into<String>,
        api_key: impl Into<String>,
        integration_type: IntegrationType,
    ) -> Self {
        Self(Options::new(commerce_code, api_key, integration_type))
    }

    /// Crea credenciales Webpay configurando un timeout HTTP específico en milisegundos.
    pub fn with_timeout(
        commerce_code: impl Into<String>,
        api_key: impl Into<String>,
        integration_type: IntegrationType,
        timeout_ms: u64,
    ) -> Self {
        Self(Options::with_timeout(
            commerce_code,
            api_key,
            integration_type,
            timeout_ms,
        ))
    }

    /// Retorna una referencia al [`Options`] interno.
    pub fn as_options(&self) -> &Options {
        &self.0
    }

    /// Sobrescribe la URL base (obligatorio en [`IntegrationType::Mock`]).
    pub fn with_base_url(mut self, base_url: impl Into<String>) -> Self {
        self.0 = self.0.with_base_url(base_url);
        self
    }
}

impl From<WebpayOptions> for Options {
    fn from(value: WebpayOptions) -> Self {
        value.0
    }
}

/// Payload JSON para capturar una transacción diferida normal en Webpay Plus o Transacción Completa.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub struct TransactionCaptureRequest {
    /// Orden de compra original de la transacción autorizada.
    pub buy_order: String,
    /// Código de autorización devuelto en `commit`.
    pub authorization_code: String,
    /// Monto a capturar (menor o igual al monto pre-autorizado).
    pub capture_amount: f64,
}

/// Payload JSON para reversar o anular una transacción normal en Webpay Plus o Transacción Completa.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub struct TransactionRefundRequest {
    /// Monto total o parcial a reversar/anular.
    pub amount: f64,
}

/// Payload JSON para capturar una tienda hija diferida en Webpay Plus Mall, Oneclick Mall o FullTransaction Mall.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub struct MallTransactionCaptureRequest {
    /// Código de comercio de la tienda hija diferida.
    pub commerce_code: String,
    /// Orden de compra de la tienda hija.
    pub buy_order: String,
    /// Código de autorización obtenido al autorizar/confirmar.
    pub authorization_code: String,
    /// Monto a capturar para la tienda hija.
    pub capture_amount: f64,
}

/// Payload JSON para reversar/anular una tienda hija en Webpay Plus Mall, FullTransaction Mall o Estándar Marca.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub struct MallTransactionRefundRequest {
    /// Orden de compra de la tienda hija.
    pub buy_order: String,
    /// Código de comercio de la tienda hija.
    pub commerce_code: String,
    /// Monto a reversar o anular.
    pub amount: f64,
}

#[cfg(test)]
mod tests {
    use super::{
        MallTransactionCaptureRequest, MallTransactionRefundRequest, TransactionCaptureRequest,
        TransactionRefundRequest, WebpayOptions,
    };
    use crate::common::{api_constants, IntegrationType};
    use crate::model::Options;

    #[test]
    fn webpay_options_builders_and_conversions_work() {
        let opts = WebpayOptions::new("597055555532", "secret-key", IntegrationType::Test);
        assert_eq!(opts.as_options().commerce_code, "597055555532");
        assert_eq!(opts.as_options().api_key, "secret-key");
        assert_eq!(opts.as_options().integration_type, IntegrationType::Test);
        assert_eq!(
            opts.as_options().timeout_ms,
            api_constants::REQUEST_TIMEOUT_MS
        );
        assert_eq!(opts.as_options().base_url, None);

        let with_timeout = WebpayOptions::with_timeout(
            "597055555541",
            "api-key",
            IntegrationType::ServerMock,
            2500,
        )
        .with_base_url("http://127.0.0.1:9000");
        assert_eq!(with_timeout.as_options().timeout_ms, 2500);
        assert_eq!(
            with_timeout.as_options().base_url.as_deref(),
            Some("http://127.0.0.1:9000")
        );

        let inner: Options = with_timeout.into();
        assert_eq!(inner.commerce_code, "597055555541");
        assert_eq!(inner.integration_type, IntegrationType::ServerMock);
    }

    #[test]
    fn shared_capture_and_refund_requests_roundtrip_snake_case_json() {
        let capture = TransactionCaptureRequest {
            buy_order: "bo-1".to_string(),
            authorization_code: "123456".to_string(),
            capture_amount: 1500.5,
        };
        let capture_json = serde_json::to_value(&capture).expect("serialize capture");
        assert_eq!(
            capture_json,
            serde_json::json!({
                "buy_order": "bo-1",
                "authorization_code": "123456",
                "capture_amount": 1500.5
            })
        );
        assert_eq!(
            serde_json::from_value::<TransactionCaptureRequest>(capture_json)
                .expect("deserialize capture"),
            capture
        );

        let refund = TransactionRefundRequest { amount: 250.0 };
        let refund_json = serde_json::to_value(&refund).expect("serialize refund");
        assert_eq!(refund_json, serde_json::json!({ "amount": 250.0 }));
        assert_eq!(
            serde_json::from_value::<TransactionRefundRequest>(refund_json)
                .expect("deserialize refund"),
            refund
        );

        let mall_capture = MallTransactionCaptureRequest {
            commerce_code: "597055555548".to_string(),
            buy_order: "child-bo".to_string(),
            authorization_code: "654321".to_string(),
            capture_amount: 999.0,
        };
        let mall_capture_json =
            serde_json::to_value(&mall_capture).expect("serialize mall capture");
        assert_eq!(
            mall_capture_json,
            serde_json::json!({
                "commerce_code": "597055555548",
                "buy_order": "child-bo",
                "authorization_code": "654321",
                "capture_amount": 999.0
            })
        );
        assert_eq!(
            serde_json::from_value::<MallTransactionCaptureRequest>(mall_capture_json)
                .expect("deserialize mall capture"),
            mall_capture
        );

        let mall_refund = MallTransactionRefundRequest {
            buy_order: "child-bo".to_string(),
            commerce_code: "597055555536".to_string(),
            amount: 500.0,
        };
        let mall_refund_json = serde_json::to_value(&mall_refund).expect("serialize mall refund");
        assert_eq!(
            mall_refund_json,
            serde_json::json!({
                "buy_order": "child-bo",
                "commerce_code": "597055555536",
                "amount": 500.0
            })
        );
        assert_eq!(
            serde_json::from_value::<MallTransactionRefundRequest>(mall_refund_json)
                .expect("deserialize mall refund"),
            mall_refund
        );
    }
}
