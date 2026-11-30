//! Modelos, constructores y constantes oficiales de tablas de **Estándar Marca (`Webpay v1.4`)**.
//!
//! Incluye los valores permitidos para `post_entry_mod`, `eci`, `trans_status`, `identify_initiated_trx`,
//! `pmnt_ind`, `recur_pmnt`, `authentication_type` e `installment_type`.

use serde::{Deserialize, Serialize};

/// Valores posibles para `post_entry_mod` según marca y tipo de operación (CIT vs MIT).
pub mod post_entry_mod {
    pub const VISA_SINGLE_OR_FIRST_CIT: &str = "010";
    pub const VISA_SINGLE_OR_FIRST_CIT_ALT: &str = "810";
    pub const VISA_FIRST_MIT: &str = "010";
    pub const VISA_SUBSEQUENT: &str = "100";
    pub const MASTERCARD_SINGLE_OR_FIRST_CIT: &str = "810";
    pub const MASTERCARD_MIT: &str = "100";
    pub const AMEX_SINGLE: &str = "010";
    pub const AMEX_SINGLE_ALT: &str = "810";
}

/// Valores `eci` (*Electronic Commerce Indicator*) por marca y resultado 3DS.
pub mod eci {
    pub const VISA_AMEX_AUTHENTICATED: &str = "05";
    pub const VISA_AMEX_ATTEMPT: &str = "06";
    pub const VISA_AMEX_UNAUTHENTICATED: &str = "07";
    pub const MASTERCARD_AUTHENTICATED: &str = "02";
    pub const MASTERCARD_ATTEMPT: &str = "01";
    pub const MASTERCARD_UNAUTHENTICATED: &str = "00";
}

/// Estados de autenticación 3DS permitidos en `trans_status`.
pub mod trans_status {
    pub const AUTHENTICATED: &str = "Y";
    pub const ATTEMPT: &str = "A";
    pub const NOT_AUTHENTICATED: &str = "N";
    pub const CHALLENGE_REQUIRED: &str = "C";
    pub const REJECTED: &str = "R";
    pub const DECOUPLED_CHALLENGE: &str = "D";
    pub const ERROR: &str = "U";
    pub const INFORMATIONAL: &str = "I";
}

/// Códigos numéricos para `identify_initiated_trx` (origen de iniciación CIT/MIT).
pub mod identify_initiated_trx {
    pub const SINGLE_SALE: i8 = 0;
    pub const FIRST_CIT: i8 = 1;
    pub const FIRST_CIT_MIT_RECURRENCE: i8 = 2;
    pub const SUBSEQUENT_CIT: i8 = 3;
    pub const RECURRING_MIT: i8 = 4;
}

/// Indicadores de modalidad de almacenamiento/recurrencia (`pmnt_ind`).
pub mod pmnt_ind {
    /// Pago *Credential on File* (COF).
    pub const COF: &str = "C";
    /// Pago recurrente / suscripción (MIT).
    pub const RECURRING: &str = "R";
}

/// Tipo de monto en pagos recurrentes (`recur_pmnt`, exclusivo de flujos MIT).
pub mod recur_pmnt {
    /// Monto fijo (`"F"`).
    pub const FIXED: &str = "F";
    /// Monto variable (`"V"`).
    pub const VARIABLE: &str = "V";
}

/// Indicadores de desafío 3DS (`authentication_type`).
pub mod authentication_type {
    pub const CHALLENGE: &str = "C";
}

/// Tipos de cuota devueltos en respuestas `installment_type` (`"CC"` comercio, `"CE"` emisor).
pub mod installment_type {
    pub const COMMERCE: &str = "CC";
    pub const ISSUER: &str = "CE";
}

/// Metadatos de autenticación **3D Secure** adjuntables a [`EstandarMarcaCreateDetail`] o [`crate::webpay::transaccioncompleta::estandar_marca::requests::AccountVerifyRequest`].
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct ThreeDsAuthData {
    /// Indicador ECI (`"05"`, `"06"`, `"07"`, `"02"`, `"01"`, `"00"`, máx. 2 UTF-16).
    pub eci: Option<String>,
    /// Valor criptográfico CAVV / AAV devuelto por el ACS (máx. 28 UTF-16).
    pub authentication_value: Option<String>,
    /// Versión del protocolo 3DS (ej. `"2.2.0"`, máx. 8 UTF-16).
    pub message_version: Option<String>,
    /// Estado de autenticación 3DS (`"Y"`, `"A"`, `"N"`, etc., máx. 1 UTF-16).
    pub trans_status: Option<String>,
    /// Identificador UUID del Directory Server (máx. 36 UTF-16).
    pub ds_trans_id: Option<String>,
    /// Indicador de tipo de autenticación / desafío (máx. 1 UTF-16).
    pub authentication_type: Option<String>,
}

/// Detalle de tienda individual para [`crate::FullTransactionEstandarMarca::create`] (`POST /v1.4/transactions`).
///
/// # Examples
/// ```rust
/// use transbank_rust_sdk::webpay::transaccioncompleta::estandar_marca::model::{
///     identify_initiated_trx, pmnt_ind, post_entry_mod, EstandarMarcaCreateDetail,
/// };
///
/// let detail = EstandarMarcaCreateDetail::new(10_000.0, "597055555530", "child-1", post_entry_mod::VISA_SINGLE_OR_FIRST_CIT)
///     .with_pmnt_ind(pmnt_ind::COF)
///     .with_identify_initiated_trx(identify_initiated_trx::FIRST_CIT);
/// assert_eq!(detail.pmnt_ind.as_deref(), Some("C"));
/// ```
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub struct EstandarMarcaCreateDetail {
    pub amount: f64,
    pub commerce_code: String,
    pub buy_order: String,
    pub post_entry_mod: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub pmnt_ind: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub recur_pmnt: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub tid: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub eci: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub authentication_value: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub message_version: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub trans_status: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub ds_trans_id: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub authentication_type: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(alias = "identity_initiated_trx")]
    pub identify_initiated_trx: Option<i8>,
}

impl EstandarMarcaCreateDetail {
    /// Crea un detalle mínimo con `amount`, `commerce_code`, `buy_order` y `post_entry_mod`.
    pub fn new(
        amount: f64,
        commerce_code: impl Into<String>,
        buy_order: impl Into<String>,
        post_entry_mod: impl Into<String>,
    ) -> Self {
        Self {
            amount,
            commerce_code: commerce_code.into(),
            buy_order: buy_order.into(),
            post_entry_mod: post_entry_mod.into(),
            ..Self::default()
        }
    }

    /// Rellena los campos 3DS (`eci`, `authentication_value`, `message_version`, `trans_status`, `ds_trans_id`, `authentication_type`).
    pub fn with_3ds(mut self, auth: ThreeDsAuthData) -> Self {
        self.eci = auth.eci;
        self.authentication_value = auth.authentication_value;
        self.message_version = auth.message_version;
        self.trans_status = auth.trans_status;
        self.ds_trans_id = auth.ds_trans_id;
        self.authentication_type = auth.authentication_type;
        self
    }

    /// Asigna `pmnt_ind` (`"C"` COF o `"R"` recurrente).
    pub fn with_pmnt_ind(mut self, pmnt_ind: impl Into<String>) -> Self {
        self.pmnt_ind = Some(pmnt_ind.into());
        self
    }

    /// Configura recurrencia MIT (`recur_pmnt` = `"F"` / `"V"`, `tid` opcional).
    pub fn with_mit_recurrence(
        mut self,
        recur_pmnt: impl Into<String>,
        tid: Option<String>,
    ) -> Self {
        self.recur_pmnt = Some(recur_pmnt.into());
        self.tid = tid;
        self
    }

    /// Asigna el `tid` de transacción inicial para cobros subsecuentes COF/MIT.
    pub fn with_tid(mut self, tid: impl Into<String>) -> Self {
        self.tid = Some(tid.into());
        self
    }

    /// Asigna `identify_initiated_trx` (`0..=4`, acepta alias `identity_initiated_trx`).
    pub fn with_identify_initiated_trx(mut self, code: i8) -> Self {
        self.identify_initiated_trx = Some(code);
        self
    }
}

/// Constructor/contenedor de ítems [`EstandarMarcaCreateDetail`].
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct EstandarMarcaCreateDetails {
    detail_list: Vec<EstandarMarcaCreateDetail>,
}

impl EstandarMarcaCreateDetails {
    /// Crea un contenedor vacío de detalles para `create`.
    pub fn build() -> Self {
        Self::default()
    }

    /// Crea un contenedor inicializado con un primer detalle.
    pub fn build_with(detail: EstandarMarcaCreateDetail) -> Self {
        Self::build().add(detail)
    }

    /// Agrega un detalle de tienda al listado.
    #[expect(
        clippy::should_implement_trait,
        reason = "Builder method mirroring Transbank collection containers"
    )]
    pub fn add(mut self, detail: EstandarMarcaCreateDetail) -> Self {
        self.detail_list.push(detail);
        self
    }

    /// Elimina la primera coincidencia exacta de detalle.
    pub fn remove(&mut self, detail: &EstandarMarcaCreateDetail) -> bool {
        if let Some(pos) = self.detail_list.iter().position(|item| item == detail) {
            self.detail_list.remove(pos);
            true
        } else {
            false
        }
    }

    /// Retorna un slice inmutable con todos los detalles agregados.
    pub fn details(&self) -> &[EstandarMarcaCreateDetail] {
        &self.detail_list
    }
}

/// Ítem de confirmación hijo dentro de [`crate::FullTransactionEstandarMarca::commit`] (`PUT /v1.4/transactions/{token}`).
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub struct EstandarMarcaCommitDetail {
    pub commerce_code: String,
    pub buy_order: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub id_query_installments: Option<i64>,
}

/// Constructor/contenedor de ítems [`EstandarMarcaCommitDetail`] para `commit` en `v1.4`.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct EstandarMarcaCommitDetails {
    detail_list: Vec<EstandarMarcaCommitDetail>,
}

impl EstandarMarcaCommitDetails {
    /// Crea un constructor vacío de detalles de confirmación `v1.4`.
    pub fn build() -> Self {
        Self::default()
    }

    /// Crea un constructor inicializado con una tienda hija y `id_query_installments` opcional.
    pub fn build_with(
        commerce_code: impl Into<String>,
        buy_order: impl Into<String>,
        id_query_installments: Option<i64>,
    ) -> Self {
        Self::build().add(commerce_code, buy_order, id_query_installments)
    }

    /// Agrega una tienda hija para confirmar (`id_query_installments = None` omite el campo en JSON).
    pub fn add(
        mut self,
        commerce_code: impl Into<String>,
        buy_order: impl Into<String>,
        id_query_installments: Option<i64>,
    ) -> Self {
        self.detail_list.push(EstandarMarcaCommitDetail {
            commerce_code: commerce_code.into(),
            buy_order: buy_order.into(),
            id_query_installments,
        });
        self
    }

    /// Elimina la primera coincidencia exacta de confirmación.
    pub fn remove(
        &mut self,
        commerce_code: &str,
        buy_order: &str,
        id_query_installments: Option<i64>,
    ) -> bool {
        let target = EstandarMarcaCommitDetail {
            commerce_code: commerce_code.to_string(),
            buy_order: buy_order.to_string(),
            id_query_installments,
        };
        if let Some(pos) = self.detail_list.iter().position(|item| item == &target) {
            self.detail_list.remove(pos);
            true
        } else {
            false
        }
    }

    /// Retorna un slice inmutable con las tiendas agregadas.
    pub fn details(&self) -> &[EstandarMarcaCommitDetail] {
        &self.detail_list
    }
}
