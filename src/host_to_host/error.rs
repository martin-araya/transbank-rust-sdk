//! Tipos de error estructurados para comunicación **Host-to-Host Pinpad WiFi**.

use crate::pos::PosError;
use std::io;
use thiserror::Error;

/// Errores estructurados devueltos por framing TCP/SPDH, TLS mutuo y operaciones cliente/servidor Host-to-Host.
#[derive(Debug, Error, Clone, PartialEq, Eq)]
pub enum H2hError {
    /// Error genérico de entrada/salida de socket.
    #[error("I/O error: {0}")]
    Io(String),
    /// Falla de validación local (ej. `context_id` distinto de 16 caracteres alfanuméricos o `spdh` vacío).
    #[error("Validation error: {0}")]
    Validation(String),
    /// Se agotó el tiempo de lectura esperando respuesta o `"0004ACK "` del Pinpad.
    #[error("Timeout waiting for Pinpad response or ACK")]
    Timeout,
    /// La conexión TCP o TLS fue cerrada por el peer remoto.
    #[error("TCP/TLS connection closed by peer")]
    Closed,
    /// Se esperaba `"0004ACK "` del peer y llegó otra trama.
    #[error("Expected ACK frame, got '{received}'")]
    AckExpected { received: String },
    /// Cabecera de longitud ASCII de 4 bytes inválida (no numérica).
    #[error("Invalid 4-byte ASCII length header: '{0}'")]
    InvalidLengthHeader(String),
    /// Trama Host-to-Host o carga útil SPDH/UTF-8 mal formada.
    #[error("Malformed Host-to-Host frame: {0}")]
    MalformedFrame(String),
    /// Comando recibido distinto al esperado para la operación actual.
    #[error("Unexpected command '{actual}', expected '{expected}'")]
    UnexpectedCommand { expected: String, actual: String },
    /// Error de configuración de certificados PEM o handshake Two-Way TLS (`host-to-host-tls`).
    #[error("TLS configuration or handshake error: {0}")]
    Tls(String),
}

impl From<io::Error> for H2hError {
    fn from(err: io::Error) -> Self {
        match err.kind() {
            io::ErrorKind::TimedOut | io::ErrorKind::WouldBlock => Self::Timeout,
            io::ErrorKind::UnexpectedEof
            | io::ErrorKind::ConnectionReset
            | io::ErrorKind::ConnectionAborted
            | io::ErrorKind::BrokenPipe => Self::Closed,
            _ => Self::Io(err.to_string()),
        }
    }
}

impl From<PosError> for H2hError {
    fn from(err: PosError) -> Self {
        match err {
            PosError::Timeout => Self::Timeout,
            PosError::PortNotOpen => Self::Closed,
            PosError::Validation(msg) => Self::Validation(msg),
            PosError::Serial(msg) => Self::Io(msg),
            PosError::NakLimitExceeded => Self::AckExpected {
                received: "NAK limit exceeded".to_string(),
            },
            PosError::InvalidLrc { expected, actual } => Self::MalformedFrame(format!(
                "Invalid frame LRC: expected 0x{expected:02X}, got 0x{actual:02X}"
            )),
            PosError::MalformedFrame(msg) => Self::MalformedFrame(msg),
        }
    }
}
