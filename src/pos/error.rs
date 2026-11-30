//! Tipos de error para comunicación serial RS-232 con terminales POS Transbank.

use thiserror::Error;

/// Errores estructurados devueltos por [`crate::pos::POSIntegrado`] y [`crate::pos::POSAutoservicio`].
#[derive(Debug, Error, Clone, PartialEq, Eq)]
pub enum PosError {
    /// Se intentó enviar un comando sin puerto serial o transporte abierto.
    #[error("Serial port is not open")]
    PortNotOpen,
    /// Error de E/S del sistema operativo o driver serial (`pos-serial`).
    #[error("Serial port error: {0}")]
    Serial(String),
    /// Falla de validación local de argumentos (monto, ticket, código de comercio, `operation_id`).
    #[error("Validation error: {0}")]
    Validation(String),
    /// Se agotó el tiempo de espera (`ack_timeout` o `response_timeout`) esperando respuesta del POS.
    #[error("Timeout waiting for POS response")]
    Timeout,
    /// El terminal respondió `<NAK>` o falló el LRC superando el máximo de reintentos (`MAX_RETRIES = 2`).
    #[error("POS rejected command with NAK after maximum retries")]
    NakLimitExceeded,
    /// Trama recibida con byte `LRC` inválido respecto al XOR calculado.
    #[error("Invalid frame LRC: expected 0x{expected:02X}, got 0x{actual:02X}")]
    InvalidLrc { expected: u8, actual: u8 },
    /// Trama corrupta (falta `<STX>`, `<ETX>` o formato de respuesta inesperado).
    #[error("Malformed POS frame: {0}")]
    MalformedFrame(String),
}
