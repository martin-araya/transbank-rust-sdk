//! Framing serial RS-232 (`<STX>DATOS<ETX><LRC>`), intercambio `<ACK>`/`<NAK>` y traits de transporte.
//!
//! Define las constantes de control (`STX = 0x02`, `ETX = 0x03`, `ACK = 0x06`, `NAK = 0x15`),
//! cálculo/validación de LRC (`ExcludeStx` vs `IncludeStx` para Autoservicio), velocidades [`TbkBaudRate`]
//! y el trait [`SerialTransport`] implementable para puertos reales (`pos-serial`) o mocks en memoria.

use super::error::PosError;
use super::responses::IntermediateMessage;
use super::tables::{autoservicio_response_message, response_message};
use std::time::Duration;

/// Byte indicador de inicio de trama (`0x02`).
pub const STX: u8 = 0x02;
/// Byte indicador de fin de datos (`0x03`).
pub const ETX: u8 = 0x03;
/// Byte de confirmación positiva (`0x06`).
pub const ACK: u8 = 0x06;
/// Byte de rechazo / solicitud de retransmisión (`0x15`).
pub const NAK: u8 = 0x15;
/// Separador de campos dentro del payload ASCII (`'|'`).
pub const FIELD_SEPARATOR: char = '|';

/// Tiempo de espera por defecto para recibir `<ACK>` luego de enviar un comando (`5s`).
pub const DEFAULT_ACK_TIMEOUT: Duration = Duration::from_secs(5);
/// Tiempo de espera por defecto para recibir la trama de respuesta completa del POS (`120s`).
pub const DEFAULT_RESPONSE_TIMEOUT: Duration = Duration::from_secs(120);
/// Número máximo de reintentos adicionales tras `<NAK>`, `InvalidLrc` o timeout de ACK (`2`).
pub const MAX_RETRIES: usize = 2;

/// Controla si el byte `<STX>` participa en el cálculo XOR del LRC.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Hash)]
pub enum LrcMode {
    /// Peticiones/respuestas de `POSIntegrado` y peticiones de `POSAutoservicio` (`XOR` sobre `DATOS + ETX`).
    #[default]
    ExcludeStx,
    /// Respuestas provenientes de `POSAutoservicio` (`XOR` sobre `STX + DATOS + ETX`).
    IncludeStx,
}

/// Tasas de baudios soportadas por terminales POS Transbank (`TbkBaudRate`, configuración `8N1`).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Hash)]
pub enum TbkBaudRate {
    Baud1200,
    Baud2400,
    Baud4800,
    Baud9600,
    Baud19200,
    Baud38400,
    Baud57600,
    #[default]
    Baud115200,
}

impl TbkBaudRate {
    /// Retorna la velocidad numérica en bits por segundo (bps).
    pub const fn as_u32(self) -> u32 {
        match self {
            Self::Baud1200 => 1_200,
            Self::Baud2400 => 2_400,
            Self::Baud4800 => 4_800,
            Self::Baud9600 => 9_600,
            Self::Baud19200 => 19_200,
            Self::Baud38400 => 38_400,
            Self::Baud57600 => 57_600,
            Self::Baud115200 => 115_200,
        }
    }
}

/// Calcula el LRC (*Longitudinal Redundancy Check*) mediante XOR byte a byte.
///
/// # Examples
/// ```rust
/// use transbank_rust_sdk::pos::{calculate_lrc, decode_frame, encode_frame};
///
/// let frame = encode_frame("0100");
/// assert_eq!(decode_frame(&frame).expect("frame válido"), "0100");
/// assert_eq!(calculate_lrc(b"0100\x03"), *frame.last().unwrap());
/// ```
pub fn calculate_lrc(bytes_with_etx: &[u8]) -> u8 {
    bytes_with_etx.iter().fold(0u8, |acc, &byte| acc ^ byte)
}

/// Codifica `payload` ASCII en `<STX>DATOS<ETX><LRC>` aplicando el [`LrcMode`] indicado.
pub fn encode_frame_with_mode(payload: &str, mode: LrcMode) -> Vec<u8> {
    let mut frame = Vec::with_capacity(payload.len() + 3);
    frame.push(STX);
    frame.extend_from_slice(payload.as_bytes());
    frame.push(ETX);
    let start = match mode {
        LrcMode::ExcludeStx => 1,
        LrcMode::IncludeStx => 0,
    };
    let lrc = calculate_lrc(&frame[start..]);
    frame.push(lrc);
    frame
}

/// Encodes an ASCII command payload into `<STX>DATOS<ETX><LRC>` excluding `<STX>` from LRC.
pub fn encode_frame(payload: &str) -> Vec<u8> {
    encode_frame_with_mode(payload, LrcMode::ExcludeStx)
}

/// Validates and decodes `<STX>DATOS<ETX><LRC>` using the given [`LrcMode`].
pub fn decode_frame_with_mode(frame: &[u8], mode: LrcMode) -> Result<String, PosError> {
    if frame.len() < 3 {
        return Err(PosError::MalformedFrame("Frame too short".into()));
    }
    if frame[0] != STX {
        return Err(PosError::MalformedFrame(format!(
            "Expected STX (0x02), got 0x{:02X}",
            frame[0]
        )));
    }
    let etx_idx = frame.len() - 2;
    if frame[etx_idx] != ETX {
        return Err(PosError::MalformedFrame(format!(
            "Expected ETX (0x03), got 0x{:02X}",
            frame[etx_idx]
        )));
    }
    let start = match mode {
        LrcMode::ExcludeStx => 1,
        LrcMode::IncludeStx => 0,
    };
    let expected = calculate_lrc(&frame[start..=etx_idx]);
    let actual = frame[frame.len() - 1];
    if expected != actual {
        return Err(PosError::InvalidLrc { expected, actual });
    }
    Ok(String::from_utf8_lossy(&frame[1..etx_idx]).into_owned())
}

/// Validates and decodes `<STX>DATOS<ETX><LRC>` (excluding `<STX>` from LRC).
pub fn decode_frame(frame: &[u8]) -> Result<String, PosError> {
    decode_frame_with_mode(frame, LrcMode::ExcludeStx)
}

/// Byte-level RS-232 serial transport abstraction (`8N1`).
pub trait SerialTransport: Send {
    fn write_all(&mut self, data: &[u8]) -> Result<(), PosError>;
    fn read_byte(&mut self, timeout: Duration) -> Result<u8, PosError>;
    fn flush(&mut self) -> Result<(), PosError>;
    fn close(&mut self) -> Result<(), PosError>;
}

/// Sends a frame expecting `<ACK>` with up to `MAX_RETRIES` additional attempts on `<NAK>` or timeout.
pub(crate) fn write_with_ack_mode(
    transport: &mut dyn SerialTransport,
    payload: &str,
    ack_timeout: Duration,
    tx_lrc: LrcMode,
) -> Result<(), PosError> {
    let frame = encode_frame_with_mode(payload, tx_lrc);
    for attempt in 0..=MAX_RETRIES {
        transport.write_all(&frame)?;
        transport.flush()?;
        match transport.read_byte(ack_timeout) {
            Ok(ACK) => return Ok(()),
            Ok(NAK) if attempt < MAX_RETRIES => continue,
            Ok(NAK) => return Err(PosError::NakLimitExceeded),
            Ok(other) => {
                return Err(PosError::MalformedFrame(format!(
                    "Expected ACK/NAK after command, got 0x{other:02X}"
                )));
            }
            Err(PosError::Timeout) if attempt < MAX_RETRIES => continue,
            Err(err) => return Err(err),
        }
    }
    Err(PosError::NakLimitExceeded)
}

/// Sends a frame with `ExcludeStx` LRC expecting `<ACK>`.
pub(crate) fn write_with_ack(
    transport: &mut dyn SerialTransport,
    payload: &str,
    ack_timeout: Duration,
) -> Result<(), PosError> {
    write_with_ack_mode(transport, payload, ack_timeout, LrcMode::ExcludeStx)
}

fn read_single_raw_frame(
    transport: &mut dyn SerialTransport,
    response_timeout: Duration,
    rx_lrc: LrcMode,
) -> Result<String, PosError> {
    for attempt in 0..=MAX_RETRIES {
        let start = loop {
            let b = transport.read_byte(response_timeout)?;
            if b == STX {
                break b;
            }
        };
        let mut frame = vec![start];
        loop {
            let b = transport.read_byte(response_timeout)?;
            frame.push(b);
            if b == ETX {
                let lrc = transport.read_byte(response_timeout)?;
                frame.push(lrc);
                break;
            }
        }
        match decode_frame_with_mode(&frame, rx_lrc) {
            Ok(payload) => {
                transport.write_all(&[ACK])?;
                transport.flush()?;
                return Ok(payload);
            }
            Err(PosError::InvalidLrc { .. }) if attempt < MAX_RETRIES => {
                transport.write_all(&[NAK])?;
                transport.flush()?;
            }
            Err(err) => return Err(err),
        }
    }
    Err(PosError::NakLimitExceeded)
}

fn try_parse_intermediate_with(
    payload: &str,
    range_matches: fn(u8) -> bool,
    lookup: fn(u8) -> &'static str,
) -> Option<IntermediateMessage> {
    let mut parts = payload.split(FIELD_SEPARATOR);
    let func = parts.next()?.trim();
    let code = parts.next()?.trim().parse::<u8>().ok()?;
    if func == "0900" || range_matches(code) {
        Some(IntermediateMessage::from_static(code, lookup(code)))
    } else {
        None
    }
}

fn try_parse_intermediate(payload: &str) -> Option<IntermediateMessage> {
    try_parse_intermediate_with(payload, |c| (78..=82).contains(&c), response_message)
}

pub(crate) fn try_parse_autoservicio_intermediate(payload: &str) -> Option<IntermediateMessage> {
    try_parse_intermediate_with(
        payload,
        |c| (80..=89).contains(&c) || c == 93,
        autoservicio_response_message,
    )
}

/// Sends a command using configurable LRC modes and intermediate message matcher.
#[expect(
    clippy::too_many_arguments,
    reason = "Internal protocol primitive shared between POSIntegrado and POSAutoservicio"
)]
pub(crate) fn exchange_command_with_config(
    transport: &mut dyn SerialTransport,
    payload: &str,
    ack_timeout: Duration,
    response_timeout: Duration,
    tx_lrc: LrcMode,
    rx_lrc: LrcMode,
    mut status_callback: Option<&mut dyn FnMut(IntermediateMessage)>,
    intermediate_parser: fn(&str) -> Option<IntermediateMessage>,
) -> Result<String, PosError> {
    write_with_ack_mode(transport, payload, ack_timeout, tx_lrc)?;
    loop {
        let raw = read_single_raw_frame(transport, response_timeout, rx_lrc)?;
        if let Some(ref mut cb) = status_callback {
            if let Some(intermediate) = intermediate_parser(&raw) {
                cb(intermediate);
                continue;
            }
        }
        return Ok(raw);
    }
}

/// Sends a command, performs `<ACK>`/`<NAK>` handshakes, dispatches intermediate `78..82` messages,
/// and returns the final decoded payload string.
pub(crate) fn exchange_command(
    transport: &mut dyn SerialTransport,
    payload: &str,
    ack_timeout: Duration,
    response_timeout: Duration,
    status_callback: Option<&mut dyn FnMut(IntermediateMessage)>,
) -> Result<String, PosError> {
    exchange_command_with_config(
        transport,
        payload,
        ack_timeout,
        response_timeout,
        LrcMode::ExcludeStx,
        LrcMode::ExcludeStx,
        status_callback,
        try_parse_intermediate,
    )
}

/// Streams multiple POS response frames (`0261` / `0291`) after `details` / `multi_code_details`.
pub(crate) fn read_next_stream_frame(
    transport: &mut dyn SerialTransport,
    response_timeout: Duration,
) -> Result<Option<String>, PosError> {
    match read_single_raw_frame(transport, response_timeout, LrcMode::ExcludeStx) {
        Ok(frame) => Ok(Some(frame)),
        Err(PosError::Timeout) => Ok(None),
        Err(err) => Err(err),
    }
}

/// Lists available OS serial port names when the `pos-serial` feature is enabled.
#[cfg(feature = "pos-serial")]
pub fn list_ports() -> Result<Vec<String>, PosError> {
    let ports = serialport::available_ports().map_err(|err| PosError::Serial(err.to_string()))?;
    Ok(ports.into_iter().map(|info| info.port_name).collect())
}

/// Native OS serial port transport powered by `serialport` (`8N1`).
#[cfg(feature = "pos-serial")]
pub struct SerialPortTransport {
    port: Option<Box<dyn serialport::SerialPort>>,
}

#[cfg(feature = "pos-serial")]
impl std::fmt::Debug for SerialPortTransport {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("SerialPortTransport")
            .field("is_open", &self.port.is_some())
            .finish()
    }
}

#[cfg(feature = "pos-serial")]
impl SerialPortTransport {
    /// Opens an `8N1` serial port at `port_name` with the requested `baud_rate`.
    pub fn open(port_name: &str, baud_rate: TbkBaudRate) -> Result<Self, PosError> {
        let port = serialport::new(port_name, baud_rate.as_u32())
            .data_bits(serialport::DataBits::Eight)
            .parity(serialport::Parity::None)
            .stop_bits(serialport::StopBits::One)
            .timeout(DEFAULT_ACK_TIMEOUT)
            .open()
            .map_err(|err| PosError::Serial(err.to_string()))?;
        Ok(Self { port: Some(port) })
    }
}

#[cfg(feature = "pos-serial")]
impl SerialTransport for SerialPortTransport {
    fn write_all(&mut self, data: &[u8]) -> Result<(), PosError> {
        use std::io::Write;
        let port = self.port.as_mut().ok_or(PosError::PortNotOpen)?;
        port.write_all(data)
            .map_err(|err| PosError::Serial(err.to_string()))
    }

    fn read_byte(&mut self, timeout: Duration) -> Result<u8, PosError> {
        use std::io::Read;
        let port = self.port.as_mut().ok_or(PosError::PortNotOpen)?;
        port.set_timeout(timeout)
            .map_err(|err| PosError::Serial(err.to_string()))?;
        let mut buf = [0u8; 1];
        match port.read_exact(&mut buf) {
            Ok(()) => Ok(buf[0]),
            Err(err) if err.kind() == std::io::ErrorKind::TimedOut => Err(PosError::Timeout),
            Err(err) => Err(PosError::Serial(err.to_string())),
        }
    }

    fn flush(&mut self) -> Result<(), PosError> {
        use std::io::Write;
        let port = self.port.as_mut().ok_or(PosError::PortNotOpen)?;
        port.flush()
            .map_err(|err| PosError::Serial(err.to_string()))
    }

    fn close(&mut self) -> Result<(), PosError> {
        self.port = None;
        Ok(())
    }
}
