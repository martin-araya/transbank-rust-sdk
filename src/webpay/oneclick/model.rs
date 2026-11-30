//! Modelos de detalle de transacción para **Oneclick Mall** (`cl.transbank.webpay.oneclick.model`).

use serde::{Deserialize, Serialize};

/// Lista constructora de comercios hijos para autorizar un cobro Oneclick Mall.
///
/// Soporta comercios con cuotas (`installments_number = Some(n)`) o sin cuotas
/// (`add_without_installments`, omitiendo `installments_number` en el JSON saliente).
///
/// # Examples
/// ```rust
/// use transbank_rust_sdk::webpay::oneclick::model::MallTransactionCreateDetails;
///
/// let details = MallTransactionCreateDetails::build_with(1_000.0, "597055555542", "child-1", 3)
///     .add_without_installments(2_000.0, "597055555543", "child-2");
/// assert_eq!(details.details().len(), 2);
/// ```
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct MallTransactionCreateDetails {
    details: Vec<OneclickDetail>,
}

/// Ítem individual de comercio hijo dentro de [`MallTransactionCreateDetails`].
///
/// Nota (ADR-006): corrige el bug del SDK Java donde `Detail::equals` comparaba `commerceCode` contra `buyOrder`.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub struct OneclickDetail {
    /// Monto del cobro para la tienda hija.
    pub amount: f64,
    /// Código de comercio hijo (máx. 12 unidades UTF-16).
    pub commerce_code: String,
    /// Orden de compra única de la tienda hija (máx. 26 unidades UTF-16).
    pub buy_order: String,
    /// Número opcional de cuotas (si es `None`, el campo se omite del JSON).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub installments_number: Option<i8>,
}

impl MallTransactionCreateDetails {
    /// Crea un constructor vacío de detalles Oneclick Mall.
    pub fn build() -> Self {
        Self::default()
    }

    /// Crea un constructor inicializado con una tienda hija y cantidad explícita de cuotas.
    pub fn build_with(
        amount: f64,
        commerce_code: impl Into<String>,
        buy_order: impl Into<String>,
        installments_number: i8,
    ) -> Self {
        Self::build().add(amount, commerce_code, buy_order, installments_number)
    }

    /// Crea un constructor inicializado con una tienda hija omitiendo `installments_number`.
    pub fn build_without_installments(
        amount: f64,
        commerce_code: impl Into<String>,
        buy_order: impl Into<String>,
    ) -> Self {
        Self::build().add_without_installments(amount, commerce_code, buy_order)
    }

    /// Crea un constructor inicializado con cuotas opcionales (`Option<i8>`).
    pub fn build_with_optional(
        amount: f64,
        commerce_code: impl Into<String>,
        buy_order: impl Into<String>,
        installments_number: Option<i8>,
    ) -> Self {
        Self::build().add_optional(amount, commerce_code, buy_order, installments_number)
    }

    /// Agrega una tienda hija con número de cuotas explícito.
    pub fn add(
        self,
        amount: f64,
        commerce_code: impl Into<String>,
        buy_order: impl Into<String>,
        installments_number: i8,
    ) -> Self {
        self.add_optional(amount, commerce_code, buy_order, Some(installments_number))
    }

    /// Agrega una tienda hija omitiendo `installments_number` en el payload JSON.
    pub fn add_without_installments(
        self,
        amount: f64,
        commerce_code: impl Into<String>,
        buy_order: impl Into<String>,
    ) -> Self {
        self.add_optional(amount, commerce_code, buy_order, None)
    }

    /// Agrega una tienda hija especificando `installments_number` como `Option<i8>`.
    pub fn add_optional(
        mut self,
        amount: f64,
        commerce_code: impl Into<String>,
        buy_order: impl Into<String>,
        installments_number: Option<i8>,
    ) -> Self {
        self.details.push(OneclickDetail {
            amount,
            commerce_code: commerce_code.into(),
            buy_order: buy_order.into(),
            installments_number,
        });
        self
    }

    /// Elimina la primera coincidencia exacta incluyendo el número de cuotas.
    pub fn remove(
        &mut self,
        amount: f64,
        commerce_code: &str,
        buy_order: &str,
        installments_number: i8,
    ) -> bool {
        self.remove_optional(amount, commerce_code, buy_order, Some(installments_number))
    }

    /// Elimina la primera coincidencia exacta comparando `installments_number` opcional.
    pub fn remove_optional(
        &mut self,
        amount: f64,
        commerce_code: &str,
        buy_order: &str,
        installments_number: Option<i8>,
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

    /// Retorna un slice inmutable con los detalles de tiendas agregadas.
    pub fn details(&self) -> &[OneclickDetail] {
        &self.details
    }
}
