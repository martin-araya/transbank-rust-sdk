//! Estructuras de respuesta parseadas para **POS Autoservicio** (`cl.transbank.pos.responses.autoservicio`).

use super::error::PosError;
use super::responses::{
    non_empty, parse_header, parse_u32, parse_u64, parse_u8, split_voucher_lines,
};
use super::tables::autoservicio_response_message;
use serde::{Deserialize, Serialize};

/// Response returned by `POSAutoservicio::sale` (`0210`) and `last_sale` (`0260`).
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct AutoservicioSaleResponse {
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
    pub raw_voucher: Option<String>,
    pub printing_field: Vec<String>,
    pub shares_type: Option<u8>,
    pub shares_number: Option<u8>,
    pub shares_amount: Option<u64>,
    pub shares_type_comment: Option<String>,
}

/// Alias for `POSAutoservicio::last_sale` (`0260`).
pub type AutoservicioLastSaleResponse = AutoservicioSaleResponse;

fn parse_sale_fields(
    raw_payload: &str,
    fields: &[&str],
    function_code: u32,
    response_code: u8,
    voucher_idx: usize,
) -> AutoservicioSaleResponse {
    let raw_voucher = non_empty(fields, voucher_idx);
    let printing_field = split_voucher_lines(raw_voucher.as_deref());
    AutoservicioSaleResponse {
        raw_response: raw_payload.to_string(),
        function_code,
        response_code,
        response_message: autoservicio_response_message(response_code).to_string(),
        success: response_code == 0,
        commerce_code: parse_u64(fields, 2),
        terminal_id: non_empty(fields, 3),
        ticket: non_empty(fields, 4),
        authorization_code: non_empty(fields, 5),
        amount: parse_u64(fields, 6),
        last_4_digits: parse_u32(fields, 7),
        operation_number: parse_u32(fields, 8),
        card_type: non_empty(fields, 9),
        accounting_date: non_empty(fields, 10),
        account_number: non_empty(fields, 11),
        card_brand: non_empty(fields, 12),
        real_date: non_empty(fields, 13),
        real_time: non_empty(fields, 14),
        raw_voucher,
        printing_field,
        shares_type: parse_u8(fields, voucher_idx + 1),
        shares_number: parse_u8(fields, voucher_idx + 2),
        shares_amount: parse_u64(fields, voucher_idx + 3),
        shares_type_comment: non_empty(fields, voucher_idx + 4),
    }
}

impl AutoservicioSaleResponse {
    pub(crate) fn parse(raw_payload: &str) -> Result<Self, PosError> {
        let (fields, function_code, response_code) = parse_header(raw_payload)?;
        Ok(parse_sale_fields(
            raw_payload,
            &fields,
            function_code,
            response_code,
            15,
        ))
    }
}

/// Response returned by `POSAutoservicio::multi_code_sale` (`0271`).
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct AutoservicioMultiCodeSaleResponse {
    pub base: AutoservicioSaleResponse,
    pub commerce_provider_code: Option<u64>,
}

impl AutoservicioMultiCodeSaleResponse {
    pub(crate) fn parse(raw_payload: &str) -> Result<Self, PosError> {
        let (fields, function_code, response_code) = parse_header(raw_payload)?;
        let base = parse_sale_fields(raw_payload, &fields, function_code, response_code, 16);
        Ok(Self {
            base,
            commerce_provider_code: parse_u64(&fields, 15),
        })
    }
}

/// Response returned by `POSAutoservicio::close` (`0510`) and `load_keys` (`0810`).
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct AutoservicioCloseResponse {
    pub raw_response: String,
    pub function_code: u32,
    pub response_code: u8,
    pub response_message: String,
    pub success: bool,
    pub commerce_code: Option<u64>,
    pub terminal_id: Option<String>,
    pub raw_voucher: Option<String>,
    pub printing_field: Vec<String>,
}

/// Response returned by `POSAutoservicio::load_keys` (`0810`).
pub type AutoservicioLoadKeysResponse = AutoservicioCloseResponse;

impl AutoservicioCloseResponse {
    pub(crate) fn parse(raw_payload: &str) -> Result<Self, PosError> {
        let (fields, function_code, response_code) = parse_header(raw_payload)?;
        let raw_voucher = non_empty(&fields, 4);
        let printing_field = split_voucher_lines(raw_voucher.as_deref());
        Ok(Self {
            raw_response: raw_payload.to_string(),
            function_code,
            response_code,
            response_message: autoservicio_response_message(response_code).to_string(),
            success: response_code == 0,
            commerce_code: parse_u64(&fields, 2),
            terminal_id: non_empty(&fields, 3),
            raw_voucher,
            printing_field,
        })
    }
}

/// Response returned by `POSAutoservicio::initialization_response` (`1080`).
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct AutoservicioInitializationResponse {
    pub raw_response: String,
    pub function_code: u32,
    pub response_code: u8,
    pub response_message: String,
    pub success: bool,
    pub real_date: Option<String>,
    pub real_time: Option<String>,
}

impl AutoservicioInitializationResponse {
    pub(crate) fn parse(raw_payload: &str) -> Result<Self, PosError> {
        let (fields, function_code, response_code) = parse_header(raw_payload)?;
        Ok(Self {
            raw_response: raw_payload.to_string(),
            function_code,
            response_code,
            response_message: autoservicio_response_message(response_code).to_string(),
            success: response_code == 0 || response_code == 90,
            real_date: non_empty(&fields, 2),
            real_time: non_empty(&fields, 3),
        })
    }
}
