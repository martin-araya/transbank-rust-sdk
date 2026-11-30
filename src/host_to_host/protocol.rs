//! Framing TCP/IP prefijado por longitud (`<LARGO_DATA><DATA>`), `"0004ACK "`, keep-alive `"0000"` y transportes.
//!
//! Cada mensaje se precede por 4 dígitos ASCII en base 10 (`0000`..`9999`), reconociendo `"0004ACK "`
//! como confirmación de recepción y `"0000"` como paquete *keep-alive* transparente.

use super::error::H2hError;
use crate::pos::protocol::{
    exchange_command, write_with_ack, SerialTransport, DEFAULT_ACK_TIMEOUT,
};
use crate::pos::PosError;
use std::io::{Read, Write};
use std::net::{Shutdown, TcpStream, ToSocketAddrs};
use std::time::Duration;

/// Carácter separador de campos en payloads Host-to-Host (`'|'`).
pub const FIELD_SEPARATOR: char = '|';
/// Carga útil del ACK TCP estándar (`"ACK "`).
pub const TCP_ACK_PAYLOAD: &str = "ACK ";
/// Trama TCP completa de confirmación (`b"0004ACK "`).
pub const TCP_ACK_FRAME: &[u8] = b"0004ACK ";
/// Trama TCP keep-alive sin datos (`b"0000"`).
pub const TCP_KEEPALIVE_FRAME: &[u8] = b"0000";
/// Largo máximo permitido por trama TCP (`9999` bytes).
pub const MAX_TCP_PAYLOAD_LEN: usize = 9999;
/// Timeout por defecto de lectura Host-to-Host (`125s`, superior a la espera típica del Pinpad).
pub const DEFAULT_H2H_READ_TIMEOUT: Duration = Duration::from_secs(125);

/// Modo de encapsulamiento en el cable para intercambios Host-to-Host.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Hash)]
pub enum H2hFrameMode {
    /// Framing TCP estándar Host-to-Host WiFi: longitud ASCII de 4 bytes + datos + `"0004ACK "`.
    #[default]
    LengthPrefixed,
    /// Framing serial/retail legado `<STX>...<ETX><LRC>` soportado en `0560`/`0570`.
    StxEtxLrc,
}

/// Paquete decodificado desde un stream TCP/mTLS Host-to-Host WiFi.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum H2hPacket {
    /// Keep-alive periódico de 4 bytes (`"0000"`).
    KeepAlive,
    /// Confirmación positiva de protocolo (`"0004ACK "`).
    Ack,
    /// Trama de comando o respuesta con su carga útil ASCII/UTF-8.
    Data(String),
}

/// Codifica `payload` en formato `<4 dígitos ASCII><payload>`.
///
/// # Examples
/// ```rust
/// use transbank_rust_sdk::host_to_host::{encode_tcp_frame, read_tcp_frame, H2hPacket};
///
/// let bytes = encode_tcp_frame("ECHO|").expect("trama válida");
/// assert_eq!(bytes, b"0005ECHO|");
/// let mut cursor = std::io::Cursor::new(bytes);
/// assert_eq!(read_tcp_frame(&mut cursor).unwrap(), H2hPacket::Data("ECHO|".into()));
/// ```
pub fn encode_tcp_frame(payload: &str) -> Result<Vec<u8>, H2hError> {
    if payload.len() > MAX_TCP_PAYLOAD_LEN {
        return Err(H2hError::Validation(format!(
            "TCP frame payload length {} exceeds maximum {}",
            payload.len(),
            MAX_TCP_PAYLOAD_LEN
        )));
    }
    let header = format!("{:04}", payload.len());
    let mut out = Vec::with_capacity(4 + payload.len());
    out.extend_from_slice(header.as_bytes());
    out.extend_from_slice(payload.as_bytes());
    Ok(out)
}

/// Reads a single Host-to-Host TCP packet (`0000`, `0004ACK `, or `NNNN<DATA>`).
pub fn read_tcp_frame<R: Read + ?Sized>(reader: &mut R) -> Result<H2hPacket, H2hError> {
    let mut hdr = [0u8; 4];
    read_exact_or_timeout(reader, &mut hdr)?;

    let hdr_str = std::str::from_utf8(&hdr)
        .map_err(|_| H2hError::InvalidLengthHeader(format!("{hdr:02X?}")))?;
    if !hdr_str.bytes().all(|b| b.is_ascii_digit()) {
        return Err(H2hError::InvalidLengthHeader(hdr_str.to_string()));
    }
    let len: usize = hdr_str
        .parse()
        .map_err(|_| H2hError::InvalidLengthHeader(hdr_str.to_string()))?;

    if len == 0 {
        return Ok(H2hPacket::KeepAlive);
    }

    let mut body = vec![0u8; len];
    read_exact_or_timeout(reader, &mut body)?;
    let data = String::from_utf8(body)
        .map_err(|e| H2hError::MalformedFrame(format!("Non-UTF8 TCP payload: {e}")))?;

    if data == TCP_ACK_PAYLOAD || data == "ACK" {
        Ok(H2hPacket::Ack)
    } else {
        Ok(H2hPacket::Data(data))
    }
}

fn read_exact_or_timeout<R: Read + ?Sized>(reader: &mut R, buf: &mut [u8]) -> Result<(), H2hError> {
    let mut offset = 0;
    while offset < buf.len() {
        match reader.read(&mut buf[offset..]) {
            Ok(0) => return Err(H2hError::Closed),
            Ok(n) => offset += n,
            Err(err) => return Err(H2hError::from(err)),
        }
    }
    Ok(())
}

/// Bidirectional stream abstraction for Host-to-Host WiFi (`TcpStream`, mTLS stream, or mock).
pub trait H2hTransport: Read + Write + Send {
    fn set_read_timeout(&mut self, timeout: Option<Duration>) -> Result<(), H2hError>;
    fn close(&mut self) -> Result<(), H2hError>;
}

/// Plain TCP transport wrapping [`std::net::TcpStream`].
#[derive(Debug)]
pub struct TcpH2hTransport {
    stream: TcpStream,
}

impl TcpH2hTransport {
    pub fn connect(addr: impl ToSocketAddrs) -> Result<Self, H2hError> {
        let stream = TcpStream::connect(addr)?;
        stream.set_nodelay(true)?;
        Ok(Self { stream })
    }

    pub fn from_stream(stream: TcpStream) -> Result<Self, H2hError> {
        stream.set_nodelay(true)?;
        Ok(Self { stream })
    }

    pub fn into_inner(self) -> TcpStream {
        self.stream
    }
}

impl Read for TcpH2hTransport {
    fn read(&mut self, buf: &mut [u8]) -> std::io::Result<usize> {
        self.stream.read(buf)
    }
}

impl Write for TcpH2hTransport {
    fn write(&mut self, buf: &[u8]) -> std::io::Result<usize> {
        self.stream.write(buf)
    }

    fn flush(&mut self) -> std::io::Result<()> {
        self.stream.flush()
    }
}

impl H2hTransport for TcpH2hTransport {
    fn set_read_timeout(&mut self, timeout: Option<Duration>) -> Result<(), H2hError> {
        self.stream.set_read_timeout(timeout)?;
        Ok(())
    }

    fn close(&mut self) -> Result<(), H2hError> {
        self.stream.shutdown(Shutdown::Both)?;
        Ok(())
    }
}

struct SerialAdapter<'a, T: ?Sized>(&'a mut T);

impl<T: H2hTransport + ?Sized> SerialTransport for SerialAdapter<'_, T> {
    fn write_all(&mut self, data: &[u8]) -> Result<(), PosError> {
        self.0
            .write_all(data)
            .map_err(|e| PosError::Serial(e.to_string()))
    }

    fn read_byte(&mut self, timeout: Duration) -> Result<u8, PosError> {
        self.0
            .set_read_timeout(Some(timeout))
            .map_err(|e| PosError::Serial(e.to_string()))?;
        let mut byte = [0u8; 1];
        match self.0.read_exact(&mut byte) {
            Ok(()) => Ok(byte[0]),
            Err(err) => match H2hError::from(err) {
                H2hError::Timeout => Err(PosError::Timeout),
                other => Err(PosError::Serial(other.to_string())),
            },
        }
    }

    fn flush(&mut self) -> Result<(), PosError> {
        self.0.flush().map_err(|e| PosError::Serial(e.to_string()))
    }

    fn close(&mut self) -> Result<(), PosError> {
        self.0.close().map_err(|e| PosError::Serial(e.to_string()))
    }
}

/// Sends a command and waits for ACK + response + sends ACK according to `mode`.
pub(crate) fn exchange_h2h_command<T: H2hTransport + ?Sized>(
    transport: &mut T,
    payload: &str,
    mode: H2hFrameMode,
    read_timeout: Duration,
) -> Result<String, H2hError> {
    match mode {
        H2hFrameMode::LengthPrefixed => exchange_tcp_command(transport, payload, read_timeout),
        H2hFrameMode::StxEtxLrc => {
            let mut adapter = SerialAdapter(transport);
            exchange_command(
                &mut adapter,
                payload,
                DEFAULT_ACK_TIMEOUT,
                read_timeout,
                None,
            )
            .map_err(H2hError::from)
        }
    }
}

fn exchange_tcp_command<T: H2hTransport + ?Sized>(
    transport: &mut T,
    payload: &str,
    read_timeout: Duration,
) -> Result<String, H2hError> {
    transport.set_read_timeout(Some(read_timeout))?;
    let frame = encode_tcp_frame(payload)?;
    transport.write_all(&frame)?;
    transport.flush()?;

    // Wait for `0004ACK ` (replying `0000` to any keep-alive on the wire).
    loop {
        match read_tcp_frame(transport)? {
            H2hPacket::KeepAlive => {
                transport.write_all(TCP_KEEPALIVE_FRAME)?;
                transport.flush()?;
            }
            H2hPacket::Ack => break,
            H2hPacket::Data(other) => {
                return Err(H2hError::AckExpected { received: other });
            }
        }
    }

    // Wait for `DATA` response, then acknowledge with `0004ACK `.
    loop {
        match read_tcp_frame(transport)? {
            H2hPacket::KeepAlive => {
                transport.write_all(TCP_KEEPALIVE_FRAME)?;
                transport.flush()?;
            }
            H2hPacket::Ack => {
                return Err(H2hError::MalformedFrame(
                    "Unexpected duplicate ACK instead of response payload".into(),
                ));
            }
            H2hPacket::Data(response) => {
                transport.write_all(TCP_ACK_FRAME)?;
                transport.flush()?;
                return Ok(response);
            }
        }
    }
}

/// Sends a TCP response (from Caja to Pinpad) and waits for peer `0004ACK `.
pub(crate) fn send_tcp_response_with_ack<T: H2hTransport + ?Sized>(
    transport: &mut T,
    payload: &str,
    read_timeout: Duration,
) -> Result<(), H2hError> {
    transport.set_read_timeout(Some(read_timeout))?;
    let frame = encode_tcp_frame(payload)?;
    transport.write_all(&frame)?;
    transport.flush()?;

    loop {
        match read_tcp_frame(transport)? {
            H2hPacket::KeepAlive => {
                transport.write_all(TCP_KEEPALIVE_FRAME)?;
                transport.flush()?;
            }
            H2hPacket::Ack => return Ok(()),
            H2hPacket::Data(other) => {
                return Err(H2hError::AckExpected { received: other });
            }
        }
    }
}

/// Helper used by server/tests to send a legacy STX/ETX/LRC frame and expect ACK.
#[allow(dead_code)]
pub(crate) fn write_stx_with_ack<T: H2hTransport + ?Sized>(
    transport: &mut T,
    payload: &str,
    ack_timeout: Duration,
) -> Result<(), H2hError> {
    let mut adapter = SerialAdapter(transport);
    write_with_ack(&mut adapter, payload, ack_timeout).map_err(H2hError::from)
}
