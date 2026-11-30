//! Constantes globales de endpoints, límites de validación y ambientes de integración (`cl.transbank.common`).
//!
//! Agrupa los prefijos REST de Transbank, nombres de cabeceras de autenticación,
//! límites máximos de longitud (medidos en unidades UTF-16 tal como en el SDK Java)
//! y credenciales públicas oficiales para pruebas en el ambiente de integración.

/// Rutas base de endpoints, nombres de cabeceras HTTP, longitudes máximas y timeout por defecto.
pub mod api_constants {
    /// Prefijo base para API Webpay Plus, Transacción Completa y Webpay Plus Mall (`v1.2`).
    pub const WEBPAY_ENDPOINT: &str = "rswebpaytransaction/api/webpay/v1.2";
    /// Prefijo base para Transacción Completa Estándar Marca (`v1.4` con soporte 3DS/COF/MIT).
    pub const WEBPAY_V1_4_ENDPOINT: &str = "rswebpaytransaction/api/webpay/v1.4";
    /// Prefijo base para Oneclick Mall (`v1.2`).
    pub const ONECLICK_ENDPOINT: &str = "rswebpaytransaction/api/oneclick/v1.2";
    /// Prefijo base para Patpass Comercio (`v1`).
    pub const PATPASS_COMERCIO_ENDPOINT: &str = "restpatpass/v1/services";

    /// Cabecera HTTP que identifica el código de comercio en Webpay / Oneclick / Transacción Completa.
    pub const HEADER_COMMERCE_CODE_NAME: &str = "Tbk-Api-Key-Id";
    /// Cabecera HTTP que transporta el secreto compartido del comercio en Webpay / Oneclick.
    pub const HEADER_API_KEY_NAME: &str = "Tbk-Api-Key-Secret";
    /// Cabecera HTTP del código de comercio en Patpass Comercio.
    pub const HEADER_PATPASS_COMMERCE_CODE_NAME: &str = "Commercecode";
    /// Cabecera HTTP de autorización en Patpass Comercio.
    pub const HEADER_PATPASS_API_KEY_NAME: &str = "Authorization";

    /// Longitud máxima permitida para `buy_order` (orden de compra padre o hija).
    pub const BUY_ORDER_LENGTH: usize = 26;
    /// Longitud máxima permitida para `session_id`.
    pub const SESSION_ID_LENGTH: usize = 61;
    /// Longitud máxima permitida para `return_url` y `response_url`.
    pub const RETURN_URL_LENGTH: usize = 256;
    /// Longitud máxima permitida para `authorization_code`.
    pub const AUTHORIZATION_CODE_LENGTH: usize = 6;
    /// Longitud máxima permitida para `card_expiration_date` (`YY/MM`).
    pub const CARD_EXPIRATION_DATE_LENGTH: usize = 5;
    /// Longitud máxima de número de tarjeta en Transacción Completa `v1.2`.
    pub const CARD_NUMBER_LENGTH: usize = 19;
    /// Longitud máxima de número de tarjeta en Transacción Completa Estándar Marca `v1.4`.
    pub const CARD_NUMBER_BRAND_STANDARD_LENGTH: usize = 20;
    /// Longitud máxima de `tbk_user` en Oneclick Mall.
    pub const TBK_USER_LENGTH: usize = 40;
    /// Longitud máxima de `username` en Oneclick Mall.
    pub const USER_NAME_LENGTH: usize = 40;
    /// Longitud máxima de `commerce_code`.
    pub const COMMERCE_CODE_LENGTH: usize = 12;
    /// Longitud máxima del `token` de transacción o inscripción.
    pub const TOKEN_LENGTH: usize = 64;
    /// Longitud máxima de `email` en Oneclick Mall.
    pub const EMAIL_LENGTH: usize = 100;
    /// Longitud máxima del código `cvv` / `cvc`.
    pub const CVV_LENGTH: usize = 4;
    /// Longitud máxima de `post_entry_mod` en Estándar Marca `v1.4`.
    pub const POST_ENTRY_MOD_LENGTH: usize = 3;
    /// Longitud máxima de `recur_pmnt_ind` en Estándar Marca `v1.4`.
    pub const RECUR_PMNT_LENGTH: usize = 1;
    /// Longitud máxima de identificador `tid` en Estándar Marca `v1.4`.
    pub const TID_LENGTH: usize = 20;
    /// Longitud máxima de indicador 3DS `eci` (`05`, `06`, `07`).
    pub const ECI_LENGTH: usize = 2;
    /// Longitud máxima de `authentication_value` (CAVV/AAV 3DS).
    pub const AUTHENTICATION_VALUE_LENGTH: usize = 28;
    /// Longitud máxima de `message_version` 3DS (ej. `"2.2.0"`).
    pub const MESSAGE_VERSION_LENGTH: usize = 8;
    /// Longitud máxima de `trans_status` 3DS (`Y`, `N`, `A`, `U`, etc.).
    pub const TRANS_STATUS_LENGTH: usize = 1;
    /// Longitud máxima de `ds_trans_id` (UUID 3DS Directory Server).
    pub const DS_TRANS_ID_LENGTH: usize = 36;
    /// Longitud máxima de `authentication_type` 3DS.
    pub const AUTHENTICATION_TYPE_LENGTH: usize = 1;

    /// Nombre de parámetro estándar para errores de `token`.
    pub const TOKEN_TEXT: &str = "token";
    /// Nombre de parámetro estándar para errores de `buyOrder`.
    pub const BUY_ORDER_TEXT: &str = "buyOrder";
    /// Timeout HTTP por defecto en milisegundos (`600_000` ms = 10 minutos).
    pub const REQUEST_TIMEOUT_MS: u64 = 600_000;
}

/// Llaves API públicas oficiales del ambiente de integración Transbank.
pub mod integration_api_keys {
    /// API key pública compartida para Webpay Plus, Oneclick y Transacción Completa en integración.
    pub const WEBPAY: &str = "579B532A7440BB0C9079DED94D31EA1615BACEB56610332264630D42D0A36B1C";
    /// API key pública de Patpass Comercio en integración.
    pub const PATPASS_COMERCIO: &str = "cxxXQgGD9vrVe4M41FIt";
}

/// Códigos de comercio públicos oficiales del ambiente de integración Transbank.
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

/// Ambiente destino de ejecución para las peticiones REST de Transbank.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum IntegrationType {
    /// Ambiente productivo (`https://webpay3g.transbank.cl`).
    Live,
    /// Ambiente de integración / certificación (`https://webpay3gint.transbank.cl`).
    Test,
    /// Ambiente sin host por defecto; requiere `Options::with_base_url`.
    Mock,
    /// Servidor local de pruebas (por defecto `http://localhost:8888`, sobrescribible con `with_base_url`).
    ServerMock,
}

/// Resuelve el host base de Webpay / Oneclick / Transacción Completa según [`IntegrationType`].
///
/// # Examples
/// ```rust
/// use transbank_rust_sdk::{get_webpay_integration_url, IntegrationType};
///
/// assert_eq!(get_webpay_integration_url(IntegrationType::Test), "https://webpay3gint.transbank.cl");
/// assert_eq!(get_webpay_integration_url(IntegrationType::Live), "https://webpay3g.transbank.cl");
/// ```
pub fn get_webpay_integration_url(integration_type: IntegrationType) -> &'static str {
    match integration_type {
        IntegrationType::Live => "https://webpay3g.transbank.cl",
        IntegrationType::Mock => "",
        IntegrationType::Test => "https://webpay3gint.transbank.cl",
        IntegrationType::ServerMock => "http://localhost:8888",
    }
}

/// Resuelve el host base de Patpass Comercio según [`IntegrationType`].
///
/// # Examples
/// ```rust
/// use transbank_rust_sdk::{get_patpass_integration_url, IntegrationType};
///
/// assert_eq!(
///     get_patpass_integration_url(IntegrationType::Test),
///     "https://pagoautomaticocontarjetasint.transbank.cl"
/// );
/// ```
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
