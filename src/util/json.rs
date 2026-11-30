//! Ayudas de serialización y deserialización JSON (`cl.transbank.util.JsonUtilImpl`).
//!
//! Incluye funciones tolerantes a campos `null` o ausentes en respuestas de la API Transbank
//! (`deserialize_null_default`, `deserialize_optional_string_or_number`, `deserialize_bool_or_string_default`),
//! además de los wrappers públicos [`json_encode`], [`json_decode`] y [`json_decode_to_list`].

use crate::TransbankError;
use serde::de::DeserializeOwned;
use serde::{Deserialize, Deserializer, Serialize};

/// Deserializes `null` or missing JSON fields into `T::default()`.
pub(crate) fn deserialize_null_default<'de, D, T>(deserializer: D) -> Result<T, D::Error>
where
    T: Default + Deserialize<'de>,
    D: Deserializer<'de>,
{
    Ok(Option::<T>::deserialize(deserializer)?.unwrap_or_default())
}

/// Deserializes an optional JSON string, integer, float, or `null` into `Option<String>`.
pub(crate) fn deserialize_optional_string_or_number<'de, D>(
    deserializer: D,
) -> Result<Option<String>, D::Error>
where
    D: Deserializer<'de>,
{
    struct StringOrNumber(String);

    struct StringOrNumberVisitor;

    impl serde::de::Visitor<'_> for StringOrNumberVisitor {
        type Value = StringOrNumber;

        fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
            formatter.write_str("a string or number")
        }

        fn visit_str<E: serde::de::Error>(self, value: &str) -> Result<Self::Value, E> {
            Ok(StringOrNumber(value.to_string()))
        }

        fn visit_string<E: serde::de::Error>(self, value: String) -> Result<Self::Value, E> {
            Ok(StringOrNumber(value))
        }

        fn visit_i64<E: serde::de::Error>(self, value: i64) -> Result<Self::Value, E> {
            Ok(StringOrNumber(value.to_string()))
        }

        fn visit_u64<E: serde::de::Error>(self, value: u64) -> Result<Self::Value, E> {
            Ok(StringOrNumber(value.to_string()))
        }

        fn visit_f64<E: serde::de::Error>(self, value: f64) -> Result<Self::Value, E> {
            Ok(StringOrNumber(value.to_string()))
        }
    }

    impl<'de> Deserialize<'de> for StringOrNumber {
        fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
            deserializer.deserialize_any(StringOrNumberVisitor)
        }
    }

    Ok(Option::<StringOrNumber>::deserialize(deserializer)?.map(|item| item.0))
}

/// Deserializes a JSON boolean, string (`"true"`/`"false"`/`"1"`/`"0"`), or `null`/missing into `bool`.
pub(crate) fn deserialize_bool_or_string_default<'de, D>(deserializer: D) -> Result<bool, D::Error>
where
    D: Deserializer<'de>,
{
    struct BoolOrString(bool);

    struct BoolOrStringVisitor;

    impl serde::de::Visitor<'_> for BoolOrStringVisitor {
        type Value = BoolOrString;

        fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
            formatter.write_str("a boolean or boolean string")
        }

        fn visit_bool<E: serde::de::Error>(self, value: bool) -> Result<Self::Value, E> {
            Ok(BoolOrString(value))
        }

        fn visit_str<E: serde::de::Error>(self, value: &str) -> Result<Self::Value, E> {
            match value.trim().to_ascii_lowercase().as_str() {
                "true" | "1" => Ok(BoolOrString(true)),
                "false" | "0" | "" => Ok(BoolOrString(false)),
                other => Err(E::custom(format!("invalid boolean string: {other}"))),
            }
        }
    }

    impl<'de> Deserialize<'de> for BoolOrString {
        fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
            deserializer.deserialize_any(BoolOrStringVisitor)
        }
    }

    Ok(Option::<BoolOrString>::deserialize(deserializer)?.is_some_and(|item| item.0))
}

/// Encodes a serializable value to a JSON string.
pub fn json_encode<T: Serialize + ?Sized>(value: &T) -> Result<String, TransbankError> {
    serde_json::to_string(value).map_err(|err| TransbankError::Serialization(err.to_string()))
}

/// Decodes a JSON string into the requested target type `T`.
pub fn json_decode<T: DeserializeOwned>(json: &str) -> Result<T, TransbankError> {
    serde_json::from_str(json).map_err(|err| TransbankError::Serialization(err.to_string()))
}

/// Decodes a JSON array string into `Vec<T>`.
pub fn json_decode_to_list<T: DeserializeOwned>(json: &str) -> Result<Vec<T>, TransbankError> {
    json_decode::<Vec<T>>(json)
}
