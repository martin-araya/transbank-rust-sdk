//! Estructuras tipadas, codificadores y parsers para comandos/respuestas **Host-to-Host WiFi** (`SPDH` y operacionales).

use super::error::H2hError;
use super::protocol::{H2hPacket, FIELD_SEPARATOR};
use super::tables::{h2h_command_response_message, h2h_display_message};
use serde::{Deserialize, Serialize};

fn non_empty(fields: &[&str], idx: usize) -> Option<String> {
    fields
        .get(idx)
        .map(|s| s.trim())
        .filter(|s| !s.is_empty())
        .map(ToString::to_string)
}

fn parse_u8_field(fields: &[&str], idx: usize) -> Option<u8> {
    non_empty(fields, idx).and_then(|s| s.parse().ok())
}

fn parse_u32_field(fields: &[&str], idx: usize) -> Option<u32> {
    non_empty(fields, idx).and_then(|s| s.parse().ok())
}

fn parse_u64_field(fields: &[&str], idx: usize) -> Option<u64> {
    non_empty(fields, idx).and_then(|s| s.parse().ok())
}

fn parse_header<'a>(
    raw: &'a str,
    expected_cmds: &[&str],
) -> Result<(Vec<&'a str>, String, u8), H2hError> {
    let fields: Vec<&str> = raw.split(FIELD_SEPARATOR).collect();
    if fields.len() < 2 {
        return Err(H2hError::MalformedFrame(format!(
            "Expected at least 2 fields in '{raw}'"
        )));
    }
    let cmd = fields[0].trim().to_string();
    if !expected_cmds.contains(&cmd.as_str()) {
        return Err(H2hError::UnexpectedCommand {
            expected: expected_cmds.join("/"),
            actual: cmd,
        });
    }
    let code = fields[1]
        .trim()
        .parse::<u8>()
        .map_err(|_| H2hError::MalformedFrame(format!("Invalid response code '{}'", fields[1])))?;
    Ok((fields, cmd, code))
}

pub(crate) fn validate_context_id(ctx: &str) -> Result<(), H2hError> {
    if ctx.len() != 16 || !ctx.bytes().all(|b| b.is_ascii_alphanumeric()) {
        return Err(H2hError::Validation(format!(
            "Context indicator '{ctx}' must be 16 alphanumeric characters (aaaammddhhmmssmm)"
        )));
    }
    Ok(())
}

pub(crate) fn validate_spdh_message(spdh: &str) -> Result<(), H2hError> {
    if spdh.is_empty() || spdh.len() > 2048 {
        return Err(H2hError::Validation(format!(
            "SPDH message length {} must be between 1 and 2048",
            spdh.len()
        )));
    }
    Ok(())
}

fn validate_max_len(value: &str, max_len: usize, field_name: &str) -> Result<(), H2hError> {
    if value.len() > max_len {
        return Err(H2hError::Validation(format!(
            "'{field_name}' length {} exceeds maximum {max_len}",
            value.len()
        )));
    }
    Ok(())
}

/// Request for `0100` (Card Read).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct H2hReadCardRequest {
    pub response_code: String,
    pub flag_1: String,
    pub flag_2: String,
    pub flag_3: String,
    pub amount: u64,
    pub country: String,
    pub card_type: String,
    pub extra: String,
    pub flag_4: String,
    pub flag_5: String,
}

impl H2hReadCardRequest {
    /// Creates a standard card read request (`0100|00|N|N|N|<amount>|CL|<card_type>||0|0|`).
    pub fn new(amount: u64, card_type: impl Into<String>) -> Self {
        Self {
            response_code: "00".to_string(),
            flag_1: "N".to_string(),
            flag_2: "N".to_string(),
            flag_3: "N".to_string(),
            amount,
            country: "CL".to_string(),
            card_type: card_type.into(),
            extra: String::new(),
            flag_4: "0".to_string(),
            flag_5: "0".to_string(),
        }
    }

    pub fn encode(&self) -> Result<String, H2hError> {
        if self.amount == 0 {
            return Err(H2hError::Validation(
                "'amount' must be greater than 0".to_string(),
            ));
        }
        Ok(format!(
            "0100|{}|{}|{}|{}|{}|{}|{}|{}|{}|{}|",
            self.response_code,
            self.flag_1,
            self.flag_2,
            self.flag_3,
            self.amount,
            self.country,
            self.card_type,
            self.extra,
            self.flag_4,
            self.flag_5
        ))
    }
}

/// Parsed `0110` card read response.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct H2hReadCardResponse {
    pub raw_response: String,
    pub response_code: u8,
    pub response_message: String,
    pub success: bool,
    pub context_id: Option<String>,
    pub entry_mode: Option<String>,
    pub last_4_digits: Option<String>,
    pub card_brand_name: Option<String>,
    pub card_brand_abbr: Option<String>,
    pub extra_flag: Option<String>,
}

impl H2hReadCardResponse {
    pub fn parse(raw: &str) -> Result<Self, H2hError> {
        let (fields, _, code) = parse_header(raw, &["0110"])?;
        Ok(Self {
            raw_response: raw.to_string(),
            response_code: code,
            response_message: h2h_command_response_message(code).to_string(),
            success: code == 0,
            context_id: non_empty(&fields, 2),
            entry_mode: non_empty(&fields, 3),
            last_4_digits: non_empty(&fields, 8),
            card_brand_name: non_empty(&fields, 10),
            card_brand_abbr: non_empty(&fields, 11),
            extra_flag: non_empty(&fields, 12),
        })
    }
}

/// Request for `0200` (Sale / Cancellation SPDH initiation).
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct H2hSaleRequest {
    pub amount: u64,
    pub cashback_or_tip: u64,
    pub field_3: String,
    pub field_4: String,
    pub field_5: String,
    pub context_id: String,
    pub response_code: String,
    pub commerce_code: String,
    pub terminal_id: String,
    pub field_10: String,
    pub field_11: String,
    pub field_12: String,
    pub field_13: String,
    pub trace_or_timestamp: String,
    pub field_15: String,
    pub ticket_or_ref: String,
    pub field_17: String,
    pub field_18: String,
    pub field_19: String,
    pub field_20: String,
    pub last_4_digits: String,
}

impl H2hSaleRequest {
    pub fn new(
        amount: u64,
        context_id: impl Into<String>,
        commerce_code: impl Into<String>,
        terminal_id: impl Into<String>,
        trace_or_timestamp: impl Into<String>,
        ticket_or_ref: impl Into<String>,
        last_4_digits: impl Into<String>,
    ) -> Self {
        Self {
            amount,
            cashback_or_tip: 0,
            field_4: "0".to_string(),
            field_5: "0".to_string(),
            context_id: context_id.into(),
            response_code: "00".to_string(),
            commerce_code: commerce_code.into(),
            terminal_id: terminal_id.into(),
            trace_or_timestamp: trace_or_timestamp.into(),
            ticket_or_ref: ticket_or_ref.into(),
            last_4_digits: last_4_digits.into(),
            ..Default::default()
        }
    }

    pub fn encode(&self) -> Result<String, H2hError> {
        if self.amount == 0 {
            return Err(H2hError::Validation(
                "'amount' must be greater than 0".to_string(),
            ));
        }
        validate_context_id(&self.context_id)?;
        Ok(format!(
            "0200|{}|{}|{}|{}|{}|{}|{}|{}|{}|{}|{}|{}|{}|{}|{}|{}|{}|{}|{}|{}|{}|",
            self.amount,
            self.cashback_or_tip,
            self.field_3,
            self.field_4,
            self.field_5,
            self.context_id,
            self.response_code,
            self.commerce_code,
            self.terminal_id,
            self.field_10,
            self.field_11,
            self.field_12,
            self.field_13,
            self.trace_or_timestamp,
            self.field_15,
            self.ticket_or_ref,
            self.field_17,
            self.field_18,
            self.field_19,
            self.field_20,
            self.last_4_digits
        ))
    }
}

/// Generic SPDH envelope response returned by `0210`, `0410`, and `0610`.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct H2hSpdhResponse {
    pub raw_response: String,
    pub command: String,
    pub response_code: u8,
    pub response_message: String,
    pub success: bool,
    pub context_id: Option<String>,
    pub message_length: Option<u32>,
    pub spdh_message: Option<String>,
}

impl H2hSpdhResponse {
    pub fn parse(raw: &str, expected_cmds: &[&str]) -> Result<Self, H2hError> {
        let (fields, cmd, code) = parse_header(raw, expected_cmds)?;
        Ok(Self {
            raw_response: raw.to_string(),
            command: cmd,
            response_code: code,
            response_message: h2h_command_response_message(code).to_string(),
            success: code == 0,
            context_id: non_empty(&fields, 2),
            message_length: parse_u32_field(&fields, 3),
            spdh_message: non_empty(&fields, 4),
        })
    }
}

/// Encodes `0500`, `0520`, or `0700` SPDH validation requests.
pub fn encode_spdh_validation(
    command: &str,
    context_id: &str,
    spdh_message: &str,
) -> Result<String, H2hError> {
    validate_context_id(context_id)?;
    validate_spdh_message(spdh_message)?;
    Ok(format!(
        "{command}|{context_id}|{:04}|{spdh_message}|",
        spdh_message.len()
    ))
}

/// Request for `0560` (Extended transaction validation with merchant address fields).
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct H2hExtendedValidationRequest {
    pub context_id: String,
    pub spdh_message: String,
    pub commerce_name: String,
    pub commerce_address: String,
    pub commerce_commune: String,
}

impl H2hExtendedValidationRequest {
    pub fn encode(&self) -> Result<String, H2hError> {
        validate_context_id(&self.context_id)?;
        validate_spdh_message(&self.spdh_message)?;
        validate_max_len(&self.commerce_name, 40, "commerce_name")?;
        validate_max_len(&self.commerce_address, 40, "commerce_address")?;
        validate_max_len(&self.commerce_commune, 40, "commerce_commune")?;
        Ok(format!(
            "0560|{}|{:04}|{}|{}|{}|{}|",
            self.context_id,
            self.spdh_message.len(),
            self.spdh_message,
            self.commerce_name,
            self.commerce_address,
            self.commerce_commune
        ))
    }
}

/// Reward/promotion metadata (`Transacción premiada`) parsed from `0510`/`0530`/`0570`/`0710`.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct H2hPromotionDetails {
    pub rewarded_transaction: Option<String>,
    pub promotion_type: Option<String>,
    pub promotion_code: Option<String>,
    pub promotion_name: Option<String>,
    pub reward_gloss: Option<String>,
    pub reward_text: Option<String>,
}

/// Installment configuration & selection flags parsed from `0510`/`0530`/`0570`/`0710`.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct H2hInstallmentConfig {
    pub allow_installments: Option<u8>,
    pub grace_flag: Option<u8>,
    pub c2c_flag: Option<u8>,
    pub c3c_flag: Option<u8>,
    pub n_installments_flag: Option<u8>,
    pub max_installments: Option<u8>,
    pub menu_type: Option<String>,
    pub with_grace_indicator: Option<u8>,
    pub installment_type: Option<u8>,
    pub applied_rate: Option<String>,
    pub installment_gloss: Option<String>,
    pub installment_gloss_pinpad: Option<String>,
    pub promotion_gloss: Option<String>,
    pub promotion_id: Option<String>,
    pub print_rate_flag: Option<u8>,
}

/// Deferred tier tuple (`periodo`, `tasa`, `cuota`).
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct H2hDeferredTier {
    pub period: Option<String>,
    pub rate: Option<String>,
    pub amount: Option<String>,
}

/// Full 64-field validation response parsed for `0510`, `0530`, and `0710`.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct H2hValidationResponse {
    pub raw_response: String,
    pub command: String,
    pub response_code: u8,
    pub response_message: String,
    pub success: bool,
    pub context_id: Option<String>,
    pub commerce_code: Option<String>,
    pub terminal_id: Option<String>,
    pub ticket: Option<String>,
    pub employee: Option<String>,
    pub authorization_code: Option<String>,
    pub amount: Option<u64>,
    pub cashback_amount: Option<u64>,
    pub installments_count: Option<u8>,
    pub installment_amount: Option<u64>,
    pub last_4_digits: Option<String>,
    pub operation_number: Option<String>,
    pub card_type_label: Option<String>,
    pub accounting_date: Option<String>,
    pub account_number: Option<String>,
    pub card_brand_abbr: Option<String>,
    pub transaction_date: Option<String>,
    pub transaction_time: Option<String>,
    pub printing_field: Option<String>,
    pub promotion: H2hPromotionDetails,
    pub installment_config: H2hInstallmentConfig,
    pub deferred_period: Option<String>,
    pub deferred_tiers: [H2hDeferredTier; 3],
    pub original_sequence_number: Option<String>,
    pub transbank_response_code: Option<String>,
    pub transbank_response_gloss: Option<String>,
    pub pin_transaction_flag: Option<String>,
    pub cardholder_name: Option<String>,
    pub voucher_type_flag: Option<u8>,
    pub installment_mode_flag: Option<String>,
    pub savings_gloss: Option<String>,
    pub sequence_number: Option<String>,
    pub is_terminal_message: bool,
    pub message_length: Option<u32>,
    pub spdh_message: Option<String>,
}

fn parse_validation_fields(
    raw: &str,
    fields: &[&str],
    cmd: String,
    code: u8,
) -> H2hValidationResponse {
    H2hValidationResponse {
        raw_response: raw.to_string(),
        command: cmd,
        response_code: code,
        response_message: h2h_command_response_message(code).to_string(),
        success: code == 0,
        context_id: non_empty(fields, 2),
        commerce_code: non_empty(fields, 3),
        terminal_id: non_empty(fields, 4),
        ticket: non_empty(fields, 5),
        employee: non_empty(fields, 6),
        authorization_code: non_empty(fields, 7),
        amount: parse_u64_field(fields, 8),
        cashback_amount: parse_u64_field(fields, 9),
        installments_count: parse_u8_field(fields, 10),
        installment_amount: parse_u64_field(fields, 11),
        last_4_digits: non_empty(fields, 12),
        operation_number: non_empty(fields, 13),
        card_type_label: non_empty(fields, 14),
        accounting_date: non_empty(fields, 15),
        account_number: non_empty(fields, 16),
        card_brand_abbr: non_empty(fields, 17),
        transaction_date: non_empty(fields, 18),
        transaction_time: non_empty(fields, 19),
        printing_field: non_empty(fields, 20),
        promotion: H2hPromotionDetails {
            rewarded_transaction: non_empty(fields, 21),
            promotion_type: non_empty(fields, 22),
            promotion_code: non_empty(fields, 23),
            promotion_name: non_empty(fields, 24),
            reward_gloss: non_empty(fields, 25),
            reward_text: non_empty(fields, 26),
        },
        installment_config: H2hInstallmentConfig {
            allow_installments: parse_u8_field(fields, 27),
            grace_flag: parse_u8_field(fields, 28),
            c2c_flag: parse_u8_field(fields, 29),
            c3c_flag: parse_u8_field(fields, 30),
            n_installments_flag: parse_u8_field(fields, 31),
            max_installments: parse_u8_field(fields, 32),
            menu_type: non_empty(fields, 33),
            with_grace_indicator: parse_u8_field(fields, 34),
            installment_type: parse_u8_field(fields, 35),
            applied_rate: non_empty(fields, 36),
            installment_gloss: non_empty(fields, 37),
            installment_gloss_pinpad: non_empty(fields, 38),
            promotion_gloss: non_empty(fields, 39),
            promotion_id: non_empty(fields, 40),
            print_rate_flag: parse_u8_field(fields, 41),
        },
        deferred_period: non_empty(fields, 42),
        deferred_tiers: [
            H2hDeferredTier {
                period: non_empty(fields, 43),
                rate: non_empty(fields, 44),
                amount: non_empty(fields, 45),
            },
            H2hDeferredTier {
                period: non_empty(fields, 46),
                rate: non_empty(fields, 47),
                amount: non_empty(fields, 48),
            },
            H2hDeferredTier {
                period: non_empty(fields, 49),
                rate: non_empty(fields, 50),
                amount: non_empty(fields, 51),
            },
        ],
        original_sequence_number: non_empty(fields, 52),
        transbank_response_code: non_empty(fields, 53),
        transbank_response_gloss: non_empty(fields, 54),
        pin_transaction_flag: non_empty(fields, 55),
        cardholder_name: non_empty(fields, 56),
        voucher_type_flag: parse_u8_field(fields, 57),
        installment_mode_flag: non_empty(fields, 58),
        savings_gloss: non_empty(fields, 59),
        sequence_number: non_empty(fields, 60),
        is_terminal_message: non_empty(fields, 61).as_deref() == Some("Y"),
        message_length: parse_u32_field(fields, 62),
        spdh_message: non_empty(fields, 63),
    }
}

impl H2hValidationResponse {
    pub fn parse(raw: &str, expected_cmds: &[&str]) -> Result<Self, H2hError> {
        let (fields, cmd, code) = parse_header(raw, expected_cmds)?;
        Ok(parse_validation_fields(raw, &fields, cmd, code))
    }
}

/// Extended 72-field validation response parsed for `0570` (`0560` reply).
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct H2hExtendedValidationResponse {
    pub base: H2hValidationResponse,
    pub tip_amount: Option<u64>,
    pub rejection_voucher: Option<String>,
    pub pel_voucher: Option<String>,
    pub emv_label: Option<String>,
    pub emv_rid: Option<String>,
    pub pinpad_model: Option<String>,
    pub pinpad_version: Option<String>,
    pub prepaid_balance: Option<String>,
}

impl H2hExtendedValidationResponse {
    pub fn parse(raw: &str) -> Result<Self, H2hError> {
        let (fields, cmd, code) = parse_header(raw, &["0570"])?;
        let base = parse_validation_fields(raw, &fields, cmd, code);
        Ok(Self {
            base,
            tip_amount: parse_u64_field(&fields, 64),
            rejection_voucher: non_empty(&fields, 65),
            pel_voucher: non_empty(&fields, 66),
            emv_label: non_empty(&fields, 67),
            emv_rid: non_empty(&fields, 68),
            pinpad_model: non_empty(&fields, 69),
            pinpad_version: non_empty(&fields, 70),
            prepaid_balance: non_empty(&fields, 71),
        })
    }
}

/// Encodes `1100` predefined message display command (`0000..=0026`, timeout `00..=09`).
pub fn encode_display_message(message_code: &str, timeout_secs: u8) -> Result<String, H2hError> {
    let trimmed = message_code.trim();
    if trimmed.len() != 4 || h2h_display_message(trimmed).is_none() {
        return Err(H2hError::Validation(format!(
            "Unsupported display message code '{message_code}'"
        )));
    }
    if timeout_secs > 9 {
        return Err(H2hError::Validation(format!(
            "Display timeout {timeout_secs} must be between 0 and 9"
        )));
    }
    Ok(format!("1100|{trimmed}|{:02}|", timeout_secs))
}

/// Parsed `1110` display message response.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct H2hDisplayMessageResponse {
    pub raw_response: String,
    pub response_code: u8,
    pub response_message: String,
    pub success: bool,
}

impl H2hDisplayMessageResponse {
    pub fn parse(raw: &str) -> Result<Self, H2hError> {
        let (_, _, code) = parse_header(raw, &["1110"])?;
        Ok(Self {
            raw_response: raw.to_string(),
            response_code: code,
            response_message: h2h_command_response_message(code).to_string(),
            success: code == 0,
        })
    }
}

/// Parsed `ECHO` response (`ECHO|<code 2>|<serial 15>|<data 20>|`).
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct H2hEchoResponse {
    pub raw_response: String,
    pub return_code: u8,
    pub success: bool,
    pub serial_number: Option<String>,
    pub app_data: Option<String>,
}

impl H2hEchoResponse {
    pub fn parse(raw: &str) -> Result<Self, H2hError> {
        let (fields, _, code) = parse_header(raw, &["ECHO"])?;
        Ok(Self {
            raw_response: raw.to_string(),
            return_code: code,
            success: code == 0,
            serial_number: non_empty(&fields, 2),
            app_data: non_empty(&fields, 3),
        })
    }
}

/// Parsed `ISES` / `FSES` session response.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct H2hSessionResponse {
    pub raw_response: String,
    pub command: String,
    pub return_code: u8,
    pub success: bool,
    pub battery_percent: Option<u8>,
}

impl H2hSessionResponse {
    pub fn parse(raw: &str, expected_cmd: &str) -> Result<Self, H2hError> {
        let (fields, cmd, code) = parse_header(raw, &[expected_cmd])?;
        Ok(Self {
            raw_response: raw.to_string(),
            command: cmd,
            return_code: code,
            success: code == 0,
            battery_percent: if expected_cmd == "ISES" {
                parse_u8_field(&fields, 2)
            } else {
                None
            },
        })
    }
}

/// Parsed `VOUC` / `REST` acknowledgement response (`CMD|<code 2>|`).
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct H2hSimpleResponse {
    pub raw_response: String,
    pub command: String,
    pub return_code: u8,
    pub success: bool,
}

impl H2hSimpleResponse {
    pub fn parse(raw: &str, expected_cmd: &str) -> Result<Self, H2hError> {
        let (_, cmd, code) = parse_header(raw, &[expected_cmd])?;
        Ok(Self {
            raw_response: raw.to_string(),
            command: cmd,
            return_code: code,
            success: code == 0,
        })
    }
}

/// Request for `VOUC` (Register-initiated voucher print on Pinpad).
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct H2hVoucherPrintRequest {
    pub timeout_ms: u32,
    pub gloss_1: String,
    pub gloss_2: String,
    pub voucher: String,
}

impl H2hVoucherPrintRequest {
    pub fn encode(&self) -> Result<String, H2hError> {
        if self.timeout_ms > 99_999 {
            return Err(H2hError::Validation(format!(
                "VOUC timeout_ms {} exceeds 99999",
                self.timeout_ms
            )));
        }
        validate_max_len(&self.gloss_1, 16, "gloss_1")?;
        validate_max_len(&self.gloss_2, 16, "gloss_2")?;
        validate_max_len(&self.voucher, 4000, "voucher")?;
        Ok(format!(
            "VOUC|{:05}|{}|{}|{}|",
            self.timeout_ms, self.gloss_1, self.gloss_2, self.voucher
        ))
    }
}

/// Inbound request initiated by the Pinpad toward the POS register ("Pinpad -> Caja").
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PinpadInboundRequest {
    /// `CONN|<serial>|<data>|`
    Conn {
        serial_number: String,
        app_data: String,
    },
    /// `REIM|`
    Reim,
    /// `LKEY|`
    Lkey,
    /// `0000`
    KeepAlive,
    /// `CLSB|`
    Clsb,
}

impl PinpadInboundRequest {
    pub fn parse_packet(packet: H2hPacket) -> Result<Self, H2hError> {
        match packet {
            H2hPacket::KeepAlive => Ok(Self::KeepAlive),
            H2hPacket::Ack => Err(H2hError::MalformedFrame(
                "Unexpected standalone ACK while waiting for Pinpad request".into(),
            )),
            H2hPacket::Data(raw) => Self::parse_data(&raw),
        }
    }

    pub fn parse_data(raw: &str) -> Result<Self, H2hError> {
        if raw == "0000" {
            return Ok(Self::KeepAlive);
        }
        let fields: Vec<&str> = raw.split(FIELD_SEPARATOR).collect();
        let cmd = fields.first().map(|s| s.trim()).unwrap_or("");
        match cmd {
            "CONN" => Ok(Self::Conn {
                serial_number: non_empty(&fields, 1)
                    .ok_or_else(|| H2hError::MalformedFrame("CONN missing serial_number".into()))?,
                app_data: non_empty(&fields, 2)
                    .ok_or_else(|| H2hError::MalformedFrame("CONN missing app data".into()))?,
            }),
            "REIM" => Ok(Self::Reim),
            "LKEY" => Ok(Self::Lkey),
            "CLSB" => Ok(Self::Clsb),
            other => Err(H2hError::UnexpectedCommand {
                expected: "CONN/REIM/LKEY/CLSB/0000".into(),
                actual: other.to_string(),
            }),
        }
    }
}

/// Reply sent from the register in response to Pinpad `CONN`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ConnResponse {
    pub return_code: u8,
    pub lines_count: u8,
    pub gloss: String,
}

impl ConnResponse {
    pub fn ok(lines_count: u8, gloss: impl Into<String>) -> Self {
        Self {
            return_code: 0,
            lines_count,
            gloss: gloss.into(),
        }
    }

    pub fn encode(&self) -> Result<String, H2hError> {
        if self.lines_count > 99 {
            return Err(H2hError::Validation(
                "'lines_count' cannot exceed 99".into(),
            ));
        }
        validate_max_len(&self.gloss, 16, "gloss")?;
        Ok(format!(
            "CONN|{:02}|{:02}|{}|",
            self.return_code, self.lines_count, self.gloss
        ))
    }
}

/// Reply sent from the register in response to Pinpad `REIM`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ReimResponse {
    pub return_code: u8,
    pub timeout_ms: u32,
    pub gloss_1: String,
    pub gloss_2: String,
    pub voucher: String,
}

impl ReimResponse {
    pub fn encode(&self) -> Result<String, H2hError> {
        if self.timeout_ms > 99_999 {
            return Err(H2hError::Validation("'timeout_ms' exceeds 99999".into()));
        }
        validate_max_len(&self.gloss_1, 16, "gloss_1")?;
        validate_max_len(&self.gloss_2, 16, "gloss_2")?;
        validate_max_len(&self.voucher, 4000, "voucher")?;
        Ok(format!(
            "REIM|{:02}|{:05}|{}|{}|{}|",
            self.return_code, self.timeout_ms, self.gloss_1, self.gloss_2, self.voucher
        ))
    }
}
