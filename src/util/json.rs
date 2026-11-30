//! JSON serialization and deserialization helpers (`cl.transbank.util.JsonUtilImpl`).

use crate::TransbankError;
use serde::de::DeserializeOwned;
use serde::Serialize;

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
