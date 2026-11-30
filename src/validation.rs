//! Utilidades de validación local equivalentes a `cl.transbank.util.ValidationUtil` (verificadas vía `rust-anything gate`).
//!
//! Todas las comprobaciones se ejecutan **antes** de realizar tráfico de red y reproducen las reglas
//! exactas de Java:
//! - Recorte de blancos de control únicamente para `c <= '\u{0020}'` (por lo que `\u{00A0}` NBSP no se recorta).
//! - Medición de longitud en **unidades de código UTF-16** (`encode_utf16().count()`), por lo que un emoji
//!   fuera del plano BMP como `👍` cuenta como 2 unidades.

use crate::TransbankError;

fn java_trim(value: &str) -> &str {
    value.trim_matches(|c: char| c <= '\u{0020}')
}

/// Retorna `true` cuando `value` queda vacío tras aplicar el recorte estilo Java (`c <= U+0020`).
///
/// # Examples
/// ```rust
/// use transbank_rust_sdk::validation::is_empty;
///
/// assert!(is_empty(" \t\r\n"));
/// assert!(!is_empty("\u{00a0}"));
/// ```
pub fn is_empty(value: &str) -> bool {
    java_trim(value).is_empty()
}

/// Valida que `value` contenga al menos un carácter visible (`!is_empty`).
///
/// # Errors
/// Retorna [`TransbankError::Validation`] con el mensaje `'<value_name>' can't be null or white space`.
pub fn has_text(value: &str, value_name: &str) -> Result<(), TransbankError> {
    if is_empty(value) {
        return Err(TransbankError::Validation(format!(
            "'{value_name}' can't be null or white space"
        )));
    }
    Ok(())
}

/// Valida que `value` no sea vacío y que su longitud UTF-16 no exceda `max_length`.
///
/// # Errors
/// Retorna [`TransbankError::Validation`] si `value` está vacío o supera `max_length` unidades UTF-16.
///
/// # Examples
/// ```rust
/// use transbank_rust_sdk::validation::has_text_with_max_length;
///
/// assert!(has_text_with_max_length("orden-1", 26, "buyOrder").is_ok());
/// assert!(has_text_with_max_length("👍", 1, "token").is_err());
/// assert!(has_text_with_max_length("👍", 2, "token").is_ok());
/// ```
pub fn has_text_with_max_length(
    value: &str,
    max_length: usize,
    value_name: &str,
) -> Result<(), TransbankError> {
    has_text(value, value_name)?;
    if value.encode_utf16().count() > max_length {
        return Err(TransbankError::Validation(format!(
            "'{value_name}' is too long, the maximum length is {max_length}"
        )));
    }
    Ok(())
}

/// Valida que `value` no sea vacío, no tenga caracteres `<= U+0020` al inicio o final y quepa en `max_length` UTF-16.
///
/// # Errors
/// Retorna [`TransbankError::Validation`] si está vacío, posee espacios borde o supera `max_length`.
pub fn has_text_trim_with_max_length(
    value: &str,
    max_length: usize,
    value_name: &str,
) -> Result<(), TransbankError> {
    has_text(value, value_name)?;
    if java_trim(value).len() < value.len() {
        return Err(TransbankError::Validation(format!(
            "'{value_name}' has spaces at the begining or the end"
        )));
    }
    if value.encode_utf16().count() > max_length {
        return Err(TransbankError::Validation(format!(
            "'{value_name}' is too long, the maximum length is {max_length}"
        )));
    }
    Ok(())
}

/// Valida que un slice contenga al menos un elemento.
///
/// # Errors
/// Retorna [`TransbankError::Validation`] con el mensaje `list '<value_name>' can't be null or empty`.
pub fn has_elements<T>(items: &[T], value_name: &str) -> Result<(), TransbankError> {
    if items.is_empty() {
        return Err(TransbankError::Validation(format!(
            "list '{value_name}' can't be null or empty"
        )));
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::{has_elements, has_text_trim_with_max_length, has_text_with_max_length, is_empty};

    #[test]
    fn validates_strings_and_slices() {
        assert!(is_empty(" \t\n"));
        assert!(!is_empty("\u{00a0}"));
        assert!(has_text_with_max_length("👍", 1, "token").is_err());
        assert!(has_text_with_max_length("👍", 2, "token").is_ok());
        assert!(has_text_trim_with_max_length(" abc ", 10, "token").is_err());
        assert!(has_elements::<i32>(&[], "details").is_err());
        assert!(has_elements(&[1], "details").is_ok());
    }
}
