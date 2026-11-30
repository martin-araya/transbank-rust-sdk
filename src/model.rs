//! Modelos transversales compartidos entre productos Transbank (`cl.transbank.model`).
//!
//! Incluye la estructura base [`Options`], el detalle de tarjeta [`CardDetail`], la respuesta base
//! de reembolso [`BaseRefundResponse`] y el constructor de comercios hijos [`MallTransactionCreateDetails`].

use crate::common::{api_constants, IntegrationType};
use serde::{Deserialize, Serialize};

/// Opciones de configuración para clientes REST de Transbank (código de comercio, API key, ambiente y timeout).
///
/// Normalmente se envuelve mediante [`crate::WebpayOptions`] o [`crate::PatpassOptions`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Options {
    /// Código de comercio asignado por Transbank.
    pub commerce_code: String,
    /// Llave secreta (`Tbk-Api-Key-Secret` o `Authorization`).
    pub api_key: String,
    /// Ambiente destino (`Test`, `Live`, `Mock` o `ServerMock`).
    pub integration_type: IntegrationType,
    /// Tiempo máximo de espera HTTP en milisegundos (por defecto `600_000` ms).
    pub timeout_ms: u64,
    /// URL base explícita (obligatoria en [`IntegrationType::Mock`], opcional en otros ambientes).
    pub base_url: Option<String>,
}

impl Options {
    /// Crea opciones con el timeout por defecto del SDK (`600_000` ms).
    ///
    /// # Examples
    /// ```rust
    /// use transbank_rust_sdk::{IntegrationType, Options};
    ///
    /// let opts = Options::new("597055555532", "secret", IntegrationType::Test);
    /// assert_eq!(opts.timeout_ms, 600_000);
    /// ```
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

    /// Crea opciones especificando un timeout HTTP explícito en milisegundos.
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

    /// Sobrescribe la URL base resuelta desde `integration_type` (útil para servidores mock o proxies).
    pub fn with_base_url(mut self, base_url: impl Into<String>) -> Self {
        self.base_url = Some(base_url.into());
        self
    }

    /// Retorna `true` cuando tanto `commerce_code` como `api_key` están vacíos tras recortar `<= U+0020`.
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

/// Datos enmascarados de tarjeta devueltos por respuestas de confirmación, estado o autorización.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub struct CardDetail {
    /// Últimos 4 dígitos enmascarados o visibles de la tarjeta utilizada.
    pub card_number: Option<String>,
}

/// Campos comunes presentes en respuestas de reembolso / anulación (`REVERSED` o `NULLIFIED`).
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub struct BaseRefundResponse {
    /// Tipo de devolución ejecutada por Transbank (`REVERSED` o `NULLIFIED`).
    #[serde(rename = "type")]
    pub refund_type: Option<String>,
    /// Saldo remanente luego de una anulación parcial o total.
    #[serde(
        default,
        deserialize_with = "crate::util::json::deserialize_null_default"
    )]
    pub balance: f64,
    /// Código de autorización asociado a la anulación (`NULLIFIED`).
    pub authorization_code: Option<String>,
    /// Código de respuesta de autorización (`0` = aprobada).
    #[serde(
        default,
        deserialize_with = "crate::util::json::deserialize_null_default"
    )]
    pub response_code: i8,
    /// Fecha y hora ISO-8601 de la anulación.
    pub authorization_date: Option<String>,
    /// Monto anulado en la operación.
    #[serde(
        default,
        deserialize_with = "crate::util::json::deserialize_null_default"
    )]
    pub nullified_amount: f64,
    /// Saldo prepago cuando aplica a tarjetas prepago.
    pub prepaid_balance: Option<f64>,
}

/// Lista constructora de comercios hijos para Webpay Plus Mall y Transacción Completa Mall.
///
/// # Examples
/// ```rust
/// use transbank_rust_sdk::MallTransactionCreateDetails;
///
/// let mut details = MallTransactionCreateDetails::build_with(1_000.0, "597055555536", "child-1")
///     .add(2_500.0, "597055555537", "child-2");
/// assert_eq!(details.details().len(), 2);
/// assert!(details.remove(1_000.0, "597055555536", "child-1"));
/// assert_eq!(details.details().len(), 1);
/// ```
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct MallTransactionCreateDetails {
    detail_list: Vec<MallDetail>,
}

/// Ítem individual de comercio hijo dentro de [`MallTransactionCreateDetails`].
///
/// Nota (ADR-006): corrige el bug del SDK Java donde `Detail::equals` comparaba `commerceCode` contra `buyOrder`.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub struct MallDetail {
    /// Monto correspondiente a la tienda hija.
    pub amount: f64,
    /// Código de comercio hijo (máx. 12 unidades UTF-16).
    pub commerce_code: String,
    /// Orden de compra única de la tienda hija (máx. 26 unidades UTF-16).
    pub buy_order: String,
}

impl MallTransactionCreateDetails {
    /// Crea un constructor vacío de comercios hijos.
    pub fn build() -> Self {
        Self::default()
    }

    /// Crea un constructor inicializado con un primer comercio hijo.
    pub fn build_with(
        amount: f64,
        commerce_code: impl Into<String>,
        buy_order: impl Into<String>,
    ) -> Self {
        Self::build().add(amount, commerce_code, buy_order)
    }

    /// Agrega un nuevo comercio hijo al listado de detalles.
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

    /// Elimina la primera coincidencia exacta de comercio hijo (ADR-006: corrige la lista inmutable de Java).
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

    /// Retorna un slice inmutable con todos los detalles acumulados.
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
