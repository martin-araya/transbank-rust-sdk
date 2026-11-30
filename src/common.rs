//! Constants and integration environment helpers (`cl.transbank.common`).

/// API endpoint paths, header names, field length limits, and default timeouts.
pub mod api_constants {
    pub const WEBPAY_ENDPOINT: &str = "rswebpaytransaction/api/webpay/v1.2";
    pub const ONECLICK_ENDPOINT: &str = "rswebpaytransaction/api/oneclick/v1.2";
    pub const PATPASS_COMERCIO_ENDPOINT: &str = "restpatpass/v1/services";

    pub const HEADER_COMMERCE_CODE_NAME: &str = "Tbk-Api-Key-Id";
    pub const HEADER_API_KEY_NAME: &str = "Tbk-Api-Key-Secret";
    pub const HEADER_PATPASS_COMMERCE_CODE_NAME: &str = "Commercecode";
    pub const HEADER_PATPASS_API_KEY_NAME: &str = "Authorization";

    pub const BUY_ORDER_LENGTH: usize = 26;
    pub const SESSION_ID_LENGTH: usize = 61;
    pub const RETURN_URL_LENGTH: usize = 255;
    pub const AUTHORIZATION_CODE_LENGTH: usize = 6;
    pub const CARD_EXPIRATION_DATE_LENGTH: usize = 5;
    pub const CARD_NUMBER_LENGTH: usize = 19;
    pub const TBK_USER_LENGTH: usize = 40;
    pub const USER_NAME_LENGTH: usize = 40;
    pub const COMMERCE_CODE_LENGTH: usize = 12;
    pub const TOKEN_LENGTH: usize = 64;
    pub const EMAIL_LENGTH: usize = 100;

    pub const TOKEN_TEXT: &str = "token";
    pub const BUY_ORDER_TEXT: &str = "buyOrder";
    pub const REQUEST_TIMEOUT_MS: u64 = 600_000;
}

/// Public API keys for Transbank integration environments.
pub mod integration_api_keys {
    pub const WEBPAY: &str = "579B532A7440BB0C9079DED94D31EA1615BACEB56610332264630D42D0A36B1C";
    pub const PATPASS_COMERCIO: &str = "cxxXQgGD9vrVe4M41FIt";
}

/// Public commerce codes for Transbank integration environments.
pub mod integration_commerce_codes {
    pub const WEBPAY_PLUS: &str = "597055555532";
    pub const WEBPAY_PLUS_MODAL: &str = "597055555584";
    pub const WEBPAY_PLUS_DEFERRED: &str = "597055555540";
    pub const WEBPAY_PLUS_MALL: &str = "597055555535";
    pub const WEBPAY_PLUS_MALL_CHILD1: &str = "597055555536";
    pub const WEBPAY_PLUS_MALL_CHILD2: &str = "597055555537";
    pub const WEBPAY_PLUS_MALL_DEFERRED: &str = "597055555581";
    pub const WEBPAY_PLUS_MALL_DEFERRED_CHILD1: &str = "597055555582";
    pub const WEBPAY_PLUS_MALL_DEFERRED_CHILD2: &str = "597055555583";
    pub const ONECLICK_MALL: &str = "597055555541";
    pub const ONECLICK_MALL_CHILD1: &str = "597055555542";
    pub const ONECLICK_MALL_CHILD2: &str = "597055555543";
    pub const ONECLICK_MALL_DEFERRED: &str = "597055555547";
    pub const ONECLICK_MALL_DEFERRED_CHILD1: &str = "597055555548";
    pub const ONECLICK_MALL_DEFERRED_CHILD2: &str = "597055555549";
    pub const TRANSACCION_COMPLETA: &str = "597055555530";
    pub const TRANSACCION_COMPLETA_SIN_CVV: &str = "597055555557";
    pub const TRANSACCION_COMPLETA_DEFERRED: &str = "597055555531";
    pub const TRANSACCION_COMPLETA_DEFERRED_SIN_CVV: &str = "597055555556";
    pub const TRANSACCION_COMPLETA_MALL: &str = "597055555573";
    pub const TRANSACCION_COMPLETA_MALL_CHILD1: &str = "597055555574";
    pub const TRANSACCION_COMPLETA_MALL_CHILD2: &str = "597055555575";
    pub const TRANSACCION_COMPLETA_MALL_SIN_CVV: &str = "597055555551";
    pub const TRANSACCION_COMPLETA_MALL_SIN_CVV_CHILD1: &str = "597055555552";
    pub const TRANSACCION_COMPLETA_MALL_SIN_CVV_CHILD2: &str = "597055555553";
    pub const TRANSACCION_COMPLETA_MALL_DEFERRED: &str = "597055555576";
    pub const TRANSACCION_COMPLETA_MALL_DEFERRED_CHILD1: &str = "597055555577";
    pub const TRANSACCION_COMPLETA_MALL_DEFERRED_CHILD2: &str = "597055555578";
    pub const TRANSACCION_COMPLETA_MALL_DEFERRED_SIN_CVV: &str = "597055555561";
    pub const TRANSACCION_COMPLETA_MALL_DEFERRED_SIN_CVV_CHILD1: &str = "597055555562";
    pub const TRANSACCION_COMPLETA_MALL_DEFERRED_SIN_CVV_CHILD2: &str = "597055555563";
    pub const PATPASS_COMERCIO: &str = "28299257";
    pub const PATPASS_BY_WEBPAY: &str = "597055555550";
}

/// Target Transbank environment.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum IntegrationType {
    Live,
    Test,
    Mock,
    ServerMock,
}

/// Resolves the base URL for Webpay products given an [`IntegrationType`].
pub fn get_webpay_integration_url(integration_type: IntegrationType) -> &'static str {
    match integration_type {
        IntegrationType::Live => "https://webpay3g.transbank.cl",
        IntegrationType::Mock => "",
        IntegrationType::Test => "https://webpay3gint.transbank.cl",
        IntegrationType::ServerMock => "http://localhost:8888",
    }
}

/// Resolves the base URL for Patpass Comercio given an [`IntegrationType`].
pub fn get_patpass_integration_url(integration_type: IntegrationType) -> &'static str {
    match integration_type {
        IntegrationType::Live => "https://www.pagoautomaticocontarjetas.cl",
        IntegrationType::Mock => "",
        IntegrationType::Test => "https://pagoautomaticocontarjetasint.transbank.cl",
        IntegrationType::ServerMock => "http://localhost:8888",
    }
}

#[cfg(test)]
mod tests {
    use super::{
        get_patpass_integration_url, get_webpay_integration_url, integration_commerce_codes,
        IntegrationType,
    };

    #[test]
    fn resolves_webpay_and_patpass_urls() {
        assert_eq!(
            get_webpay_integration_url(IntegrationType::Live),
            "https://webpay3g.transbank.cl"
        );
        assert_eq!(
            get_webpay_integration_url(IntegrationType::Test),
            "https://webpay3gint.transbank.cl"
        );
        assert_eq!(
            get_webpay_integration_url(IntegrationType::ServerMock),
            "http://localhost:8888"
        );
        assert_eq!(
            get_patpass_integration_url(IntegrationType::Live),
            "https://www.pagoautomaticocontarjetas.cl"
        );
        assert_eq!(
            get_patpass_integration_url(IntegrationType::Test),
            "https://pagoautomaticocontarjetasint.transbank.cl"
        );
        assert_eq!(integration_commerce_codes::WEBPAY_PLUS, "597055555532");
    }
}
