//! Tipos raíz de error transversal (`cl.transbank.exception`).

use thiserror::Error;

/// Error base retornado por fallas de API, validación local, serialización o transporte en el SDK.
#[derive(Debug, Error, Clone, PartialEq, Eq)]
pub enum TransbankError {
    /// Respuesta de error HTTP / dominio proveniente de los servidores de Transbank.
    #[error("{message}")]
    Api { code: i32, message: String },

    /// Falla de validación previa en memoria antes de enviar una petición HTTP.
    #[error("Validation error: {0}")]
    Validation(String),

    /// Error de serialización o deserialización JSON (incluye respuestas inesperadamente vacías).
    #[error("Serialization error: {0}")]
    Serialization(String),

    /// Error de red, TLS, timeout o lectura de respuesta HTTP.
    #[error("Transport error: {0}")]
    Transport(String),
}

impl TransbankError {
    /// Crea un error de API/dominio sin código HTTP específico (`-1` por convención Java).
    pub fn with_message(message: impl Into<String>) -> Self {
        Self::Api {
            code: -1,
            message: message.into(),
        }
    }

    /// Crea un error de API/dominio con código explícito (típicamente código HTTP como `422` o `500`).
    pub fn with_code(code: i32, message: impl Into<String>) -> Self {
        Self::Api {
            code,
            message: message.into(),
        }
    }

    /// Retorna el código numérico del error (`-1` para errores locales o sin código HTTP).
    ///
    /// # Examples
    /// ```rust
    /// use transbank_rust_sdk::TransbankError;
    ///
    /// assert_eq!(TransbankError::with_message("local").code(), -1);
    /// assert_eq!(TransbankError::with_code(422, "Invalid token").code(), 422);
    /// ```
    pub fn code(&self) -> i32 {
        match self {
            Self::Api { code, .. } => *code,
            Self::Validation(_) | Self::Serialization(_) | Self::Transport(_) => -1,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::TransbankError;

    #[test]
    fn preserves_default_and_explicit_codes() {
        let plain = TransbankError::with_message("boom");
        assert_eq!(plain.code(), -1);
        assert_eq!(plain.to_string(), "boom");

        let http = TransbankError::with_code(422, "Invalid token");
        assert_eq!(http.code(), 422);
        assert_eq!(http.to_string(), "Invalid token");
    }
}
