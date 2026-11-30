//! Estructuras de respuesta parseadas para los comandos seriales de **POS Integrado** (`cl.transbank.pos.responses`).

use super::error::PosError;
use super::protocol::FIELD_SEPARATOR;
use super::tables::response_message;
use serde::{Deserialize, Serialize};

/// Intermediate progress notification sent by POS (`78`..`82`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct IntermediateMessage {
    pub response_code: u8,
    pub message: String,
}

impl IntermediateMessage {
    pub(crate) fn from_static(response_code: u8, message: &'static str) -> Self {
        Self {
            response_code,
            message: message.to_string(),
        }
    }
}

pub(crate) fn non_empty(fields: &[&str], idx: usize) -> Option<String> {
    fields
        .get(idx)
        .map(|s| s.trim())
        .filter(|s| !s.is_empty())
        .map(ToString::to_string)
}

pub(crate) fn parse_u32(fields: &[&str], idx: usize) -> Option<u32> {
    non_empty(fields, idx).and_then(|s| s.parse().ok())
}

pub(crate) fn parse_u64(fields: &[&str], idx: usize) -> Option<u64> {
    non_empty(fields, idx).and_then(|s| s.parse().ok())
}

pub(crate) fn parse_u8(fields: &[&str], idx: usize) -> Option<u8> {
    non_empty(fields, idx).and_then(|s| s.parse().ok())
}

pub(crate) fn split_voucher_lines(raw: Option<&str>) -> Vec<String> {
    let Some(text) = raw.filter(|s| !s.is_empty()) else {
        return Vec::new();
    };
    if text.contains('\n') {
        return text
            .lines()
            .map(ToString::to_string)
            .filter(|line| !line.is_empty())
            .collect();
    }
    text.as_bytes()
        .chunks(40)
        .map(|chunk| String::from_utf8_lossy(chunk).into_owned())
        .collect()
}

pub(crate) fn parse_header(raw_payload: &str) -> Result<(Vec<&str>, u32, u8), PosError> {
    let fields: Vec<&str> = raw_payload.split(FIELD_SEPARATOR).collect();
    if fields.len() < 2 {
        return Err(PosError::MalformedFrame(format!(
            "Expected at least 2 fields, got '{}'",
            raw_payload
        )));
    }
    let function_code = parse_u32(&fields, 0).ok_or_else(|| {
        PosError::MalformedFrame(format!("Invalid function code '{}'", fields[0]))
    })?;
    let response_code = parse_u8(&fields, 1).ok_or_else(|| {
        PosError::MalformedFrame(format!("Invalid response code '{}'", fields[1]))
    })?;
    Ok((fields, function_code, response_code))
}

/// Response returned by `POSIntegrado::sale` (`0210`) and `last_sale` (`0260`).
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct PosSaleResponse {
    pub raw_response: String,
    pub function_code: u32,
    pub response_code: u8,
    pub response_message: String,
    pub success: bool,
    pub commerce_code: Option<u64>,
    pub terminal_id: Option<String>,
    pub ticket: Option<String>,
    pub authorization_code: Option<String>,
    pub amount: Option<u64>,
    pub shares_number: Option<u8>,
    pub shares_amount: Option<u64>,
    pub last_4_digits: Option<u32>,
    pub operation_number: Option<u32>,
    pub card_type: Option<String>,
    pub accounting_date: Option<String>,
    pub account_number: Option<String>,
    pub card_brand: Option<String>,
    pub real_date: Option<String>,
    pub real_time: Option<String>,
    pub employee_id: Option<u32>,
    pub tip: Option<u64>,
    pub raw_voucher: Option<String>,
    pub printing_field: Vec<String>,
}

/// Alias for `POSIntegrado::last_sale` (`0260`), sharing the sale response layout.
pub type PosLastSaleResponse = PosSaleResponse;

impl PosSaleResponse {
    pub(crate) fn parse(raw_payload: &str) -> Result<Self, PosError> {
        let (fields, function_code, response_code) = parse_header(raw_payload)?;
        let raw_voucher = non_empty(&fields, 19);
        let printing_field = split_voucher_lines(raw_voucher.as_deref());
        Ok(Self {
            raw_response: raw_payload.to_string(),
            function_code,
            response_code,
            response_message: response_message(response_code).to_string(),
            success: response_code == 0,
            commerce_code: parse_u64(&fields, 2),
            terminal_id: non_empty(&fields, 3),
            ticket: non_empty(&fields, 4),
            authorization_code: non_empty(&fields, 5),
            amount: parse_u64(&fields, 6),
            shares_number: parse_u8(&fields, 7),
            shares_amount: parse_u64(&fields, 8),
            last_4_digits: parse_u32(&fields, 9),
            operation_number: parse_u32(&fields, 10),
            card_type: non_empty(&fields, 11),
            accounting_date: non_empty(&fields, 12),
            account_number: non_empty(&fields, 13),
            card_brand: non_empty(&fields, 14),
            real_date: non_empty(&fields, 15),
            real_time: non_empty(&fields, 16),
            employee_id: parse_u32(&fields, 17),
            tip: parse_u64(&fields, 18),
            raw_voucher,
            printing_field,
        })
    }
}

/// Response returned by `POSIntegrado::multi_code_sale` (`0271`) and `multi_code_last_sale` (`0260`).
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct PosMultiCodeSaleResponse {
    pub base: PosSaleResponse,
    pub change: Option<u64>,
    pub commerce_provider_code: Option<u64>,
}

/// Alias for `POSIntegrado::multi_code_last_sale`.
pub type PosMultiCodeLastSaleResponse = PosMultiCodeSaleResponse;

impl PosMultiCodeSaleResponse {
    pub(crate) fn parse(raw_payload: &str) -> Result<Self, PosError> {
        let base = PosSaleResponse::parse(raw_payload)?;
        let fields: Vec<&str> = raw_payload.split(FIELD_SEPARATOR).collect();
        Ok(Self {
            base,
            change: parse_u64(&fields, 20),
            commerce_provider_code: parse_u64(&fields, 21),
        })
    }
}

/// Response returned by `POSIntegrado::refund` (`1210`).
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct PosRefundResponse {
    pub raw_response: String,
    pub function_code: u32,
    pub response_code: u8,
    pub response_message: String,
    pub success: bool,
    pub commerce_code: Option<u64>,
    pub terminal_id: Option<String>,
    pub authorization_code: Option<String>,
    pub operation_id: Option<u32>,
}

impl PosRefundResponse {
    pub(crate) fn parse(raw_payload: &str) -> Result<Self, PosError> {
        let (fields, function_code, response_code) = parse_header(raw_payload)?;
        Ok(Self {
            raw_response: raw_payload.to_string(),
            function_code,
            response_code,
            response_message: response_message(response_code).to_string(),
            success: response_code == 0,
            commerce_code: parse_u64(&fields, 2),
            terminal_id: non_empty(&fields, 3),
            authorization_code: non_empty(&fields, 4),
            operation_id: parse_u32(&fields, 5),
        })
    }
}

/// Response returned by `POSIntegrado::close` (`0510`) and `load_keys` (`0810`).
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct PosCloseResponse {
    pub raw_response: String,
    pub function_code: u32,
    pub response_code: u8,
    pub response_message: String,
    pub success: bool,
    pub commerce_code: Option<u64>,
    pub terminal_id: Option<String>,
    pub tx_count: Option<u32>,
    pub tx_total: Option<u64>,
}

/// Response returned by `POSIntegrado::load_keys` (`0810`).
pub type PosLoadKeysResponse = PosCloseResponse;

impl PosCloseResponse {
    pub(crate) fn parse(raw_payload: &str) -> Result<Self, PosError> {
        let (fields, function_code, response_code) = parse_header(raw_payload)?;
        Ok(Self {
            raw_response: raw_payload.to_string(),
            function_code,
            response_code,
            response_message: response_message(response_code).to_string(),
            success: response_code == 0,
            commerce_code: parse_u64(&fields, 2),
            terminal_id: non_empty(&fields, 3),
            tx_count: parse_u32(&fields, 4),
            tx_total: parse_u64(&fields, 5),
        })
    }
}

/// Response returned by `POSIntegrado::totals` (`0710`).
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct PosTotalsResponse {
    pub raw_response: String,
    pub function_code: u32,
    pub response_code: u8,
    pub response_message: String,
    pub success: bool,
    pub tx_count: u32,
    pub tx_total: u64,
}

impl PosTotalsResponse {
    pub(crate) fn parse(raw_payload: &str) -> Result<Self, PosError> {
        let (fields, function_code, response_code) = parse_header(raw_payload)?;
        Ok(Self {
            raw_response: raw_payload.to_string(),
            function_code,
            response_code,
            response_message: response_message(response_code).to_string(),
            success: response_code == 0,
            tx_count: parse_u32(&fields, 2).unwrap_or(0),
            tx_total: parse_u64(&fields, 3).unwrap_or(0),
        })
    }
}

/// Single sales record returned by `POSIntegrado::details` (`0261`).
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct PosDetailResponse {
    pub raw_response: String,
    pub function_code: u32,
    pub response_code: u8,
    pub response_message: String,
    pub success: bool,
    pub commerce_code: Option<u64>,
    pub terminal_id: Option<String>,
    pub ticket: Option<String>,
    pub authorization_code: Option<String>,
    pub amount: Option<u64>,
    pub last_4_digits: Option<u32>,
    pub operation_number: Option<u32>,
    pub card_type: Option<String>,
    pub accounting_date: Option<String>,
    pub account_number: Option<String>,
    pub card_brand: Option<String>,
    pub real_date: Option<String>,
    pub real_time: Option<String>,
    pub employee_id: Option<u32>,
    pub tip: Option<u64>,
    pub shares_amount: Option<u64>,
    pub shares_number: Option<u8>,
}

impl PosDetailResponse {
    pub(crate) fn parse(raw_payload: &str) -> Result<Self, PosError> {
        let (fields, function_code, response_code) = parse_header(raw_payload)?;
        Ok(Self {
            raw_response: raw_payload.to_string(),
            function_code,
            response_code,
            response_message: response_message(response_code).to_string(),
            success: response_code == 0,
            commerce_code: parse_u64(&fields, 2),
            terminal_id: non_empty(&fields, 3),
            ticket: non_empty(&fields, 4),
            authorization_code: non_empty(&fields, 5),
            amount: parse_u64(&fields, 6),
            last_4_digits: parse_u32(&fields, 7),
            operation_number: parse_u32(&fields, 8),
            card_type: non_empty(&fields, 9),
            accounting_date: non_empty(&fields, 10),
            account_number: non_empty(&fields, 11),
            card_brand: non_empty(&fields, 12),
            real_date: non_empty(&fields, 13),
            real_time: non_empty(&fields, 14),
            employee_id: parse_u32(&fields, 15),
            tip: parse_u64(&fields, 16),
            shares_amount: parse_u64(&fields, 17),
            shares_number: parse_u8(&fields, 18),
        })
    }

    pub(crate) fn is_terminal_marker(&self) -> bool {
        !self.success || self.authorization_code.is_none()
    }
}

/// Single multicode sales record returned by `POSIntegrado::multi_code_details` (`0291`).
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct PosMultiCodeDetailResponse {
    pub base: PosDetailResponse,
    pub change: Option<u64>,
    pub commerce_provider_code: Option<u64>,
}

impl PosMultiCodeDetailResponse {
    pub(crate) fn parse(raw_payload: &str) -> Result<Self, PosError> {
        let base = PosDetailResponse::parse(raw_payload)?;
        let fields: Vec<&str> = raw_payload.split(FIELD_SEPARATOR).collect();
        Ok(Self {
            base,
            change: parse_u64(&fields, 19),
            commerce_provider_code: parse_u64(&fields, 20),
        })
    }
}
