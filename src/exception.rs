//! Root exception / error types (`cl.transbank.exception`).

use thiserror::Error;

/// General error returned when a Transbank SDK operation fails.
#[derive(Debug, Error, Clone, PartialEq, Eq)]
pub enum TransbankError {
    #[error("{message}")]
    Api { code: i32, message: String },

    #[error("Validation error: {0}")]
    Validation(String),

    #[error("Serialization error: {0}")]
    Serialization(String),

    #[error("Transport error: {0}")]
    Transport(String),
}

impl TransbankError {
    /// Creates a new API/domain error without a specific HTTP status code (`-1` in Java).
    pub fn with_message(message: impl Into<String>) -> Self {
        Self::Api {
            code: -1,
            message: message.into(),
        }
    }

    /// Creates a new API/domain error with an explicit error or HTTP status code.
    pub fn with_code(code: i32, message: impl Into<String>) -> Self {
        Self::Api {
            code,
            message: message.into(),
        }
    }

    /// Returns the numeric code (`-1` when none was provided, matching `TransbankException.getCode()`).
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
