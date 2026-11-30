//! String and input validation helpers verified against Java via `rust-anything gate`.

use crate::TransbankError;

fn java_trim(value: &str) -> &str {
    value.trim_matches(|c: char| c <= '\u{0020}')
}

/// Returns `true` when `value` is empty after Java-style trimming (`<= U+0020`).
pub fn is_empty(value: &str) -> bool {
    java_trim(value).is_empty()
}

/// Checks that `value` is non-empty after Java-style trimming.
pub fn has_text(value: &str, value_name: &str) -> Result<(), TransbankError> {
    if is_empty(value) {
        return Err(TransbankError::Validation(format!(
            "'{value_name}' can't be null or white space"
        )));
    }
    Ok(())
}

/// Checks that `value` is non-empty and its UTF-16 length does not exceed `max_length`.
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

/// Checks that `value` is non-empty, has no leading/trailing `<= U+0020` chars, and fits `max_length`.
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

/// Checks that a slice is non-empty.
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
