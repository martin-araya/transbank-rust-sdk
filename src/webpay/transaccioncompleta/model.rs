//! Modelos de detalle de confirmación para **Transacción Completa Mall** (`cl.transbank.webpay.transaccioncompleta.model`).

use serde::{Deserialize, Serialize};

/// Constructor/contenedor de detalles para confirmar comercios hijos en [`crate::MallFullTransaction::commit`].
///
/// # Examples
/// ```rust
/// use transbank_rust_sdk::webpay::transaccioncompleta::model::MallTransactionCommitDetails;
///
/// let details = MallTransactionCommitDetails::build_without_installments("597055555574", "child-1")
///     .add("597055555575", "child-2", Some(99), Some(1), false);
/// assert_eq!(details.details().len(), 2);
/// ```
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct MallTransactionCommitDetails {
    detail_list: Vec<MallCommitDetail>,
}

/// Payload individual de confirmación para una tienda hija (`MallTransactionCommitDetails.Detail`).
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub struct MallCommitDetail {
    /// Código de comercio de la tienda hija (máx. 12 UTF-16).
    pub commerce_code: String,
    /// Orden de compra de la tienda hija (máx. 26 UTF-16).
    pub buy_order: String,
    /// Identificador obtenido en `MallFullTransaction::installments` cuando paga en cuotas.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub id_query_installments: Option<i64>,
    /// Índice del período diferido elegido (`deferred_periods`), si aplica.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub deferred_period_index: Option<i8>,
    /// Indica si la cuota incluye período de gracia (`Option::None` lo omite del JSON).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub grace_period: Option<bool>,
}

impl MallTransactionCommitDetails {
    /// Crea un constructor vacío de detalles de confirmación Mall.
    pub fn build() -> Self {
        Self::default()
    }

    /// Crea un constructor inicializado especificando `grace_period` booleano.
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

    /// Crea un constructor inicializado con `grace_period` opcional (`None` para omitir del JSON cuando no hay cuotas).
    pub fn build_with_optional(
        commerce_code: impl Into<String>,
        buy_order: impl Into<String>,
        id_query_installments: Option<i64>,
        deferred_period_index: Option<i8>,
        grace_period: Option<bool>,
    ) -> Self {
        Self::build().add_optional(
            commerce_code,
            buy_order,
            id_query_installments,
            deferred_period_index,
            grace_period,
        )
    }

    /// Crea un constructor para una tienda hija sin consulta previa de cuotas.
    pub fn build_without_installments(
        commerce_code: impl Into<String>,
        buy_order: impl Into<String>,
    ) -> Self {
        Self::build().add_without_installments(commerce_code, buy_order)
    }

    /// Agrega un detalle hijo especificando `grace_period` booleano.
    pub fn add(
        self,
        commerce_code: impl Into<String>,
        buy_order: impl Into<String>,
        id_query_installments: Option<i64>,
        deferred_period_index: Option<i8>,
        grace_period: bool,
    ) -> Self {
        self.add_optional(
            commerce_code,
            buy_order,
            id_query_installments,
            deferred_period_index,
            Some(grace_period),
        )
    }

    /// Agrega un detalle hijo especificando `id_query_installments`, `deferred_period_index` y `grace_period` opcionales.
    pub fn add_optional(
        mut self,
        commerce_code: impl Into<String>,
        buy_order: impl Into<String>,
        id_query_installments: Option<i64>,
        deferred_period_index: Option<i8>,
        grace_period: Option<bool>,
    ) -> Self {
        self.detail_list.push(MallCommitDetail {
            commerce_code: commerce_code.into(),
            buy_order: buy_order.into(),
            id_query_installments,
            deferred_period_index,
            grace_period,
        });
        self
    }

    /// Agrega una tienda hija sin cuotas omitiendo los campos opcionales de cuotas.
    pub fn add_without_installments(
        self,
        commerce_code: impl Into<String>,
        buy_order: impl Into<String>,
    ) -> Self {
        self.add_optional(commerce_code, buy_order, None, None, None)
    }

    /// Elimina la primera coincidencia exacta (corregido según ADR-006).
    pub fn remove(
        &mut self,
        commerce_code: &str,
        buy_order: &str,
        id_query_installments: Option<i64>,
        deferred_period_index: Option<i8>,
        grace_period: bool,
    ) -> bool {
        self.remove_optional(
            commerce_code,
            buy_order,
            id_query_installments,
            deferred_period_index,
            Some(grace_period),
        )
    }

    /// Elimina la primera coincidencia exacta comparando `grace_period` opcional.
    pub fn remove_optional(
        &mut self,
        commerce_code: &str,
        buy_order: &str,
        id_query_installments: Option<i64>,
        deferred_period_index: Option<i8>,
        grace_period: Option<bool>,
    ) -> bool {
        let target = MallCommitDetail {
            commerce_code: commerce_code.to_string(),
            buy_order: buy_order.to_string(),
            id_query_installments,
            deferred_period_index,
            grace_period,
        };
        if let Some(pos) = self.detail_list.iter().position(|item| item == &target) {
            self.detail_list.remove(pos);
            true
        } else {
            false
        }
    }

    /// Retorna un slice inmutable con todos los detalles de confirmación acumulados.
    pub fn details(&self) -> &[MallCommitDetail] {
        &self.detail_list
    }
}
