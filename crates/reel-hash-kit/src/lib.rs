//! Canonical JSON bytes and content hashes shared by REEL consumers.

use std::{collections::BTreeMap, fs, path::Path};

use anyhow::{Context, Result};
use serde::Serialize;
use serde_json::Value;
use sha2::{Digest, Sha256};

pub fn sha256_path(path: &Path) -> Result<String> {
    let bytes = fs::read(path).with_context(|| format!("failed to read {}", path.display()))?;
    Ok(sha256_bytes(&bytes))
}

pub fn sha256_bytes(bytes: &[u8]) -> String {
    Sha256::digest(bytes)
        .iter()
        .map(|byte| format!("{byte:02x}"))
        .collect()
}

pub fn canonical_json_bytes(value: &impl Serialize) -> Result<Vec<u8>> {
    let value = serde_json::to_value(value)?;
    serde_json::to_vec(&canonicalize(value)).map_err(Into::into)
}

pub fn canonical_sha256(value: &impl Serialize) -> Result<String> {
    Ok(sha256_bytes(&canonical_json_bytes(value)?))
}

fn canonicalize(value: Value) -> Value {
    match value {
        Value::Object(values) => {
            let sorted = values
                .into_iter()
                .map(|(key, value)| (key, canonicalize(value)))
                .collect::<BTreeMap<_, _>>();
            Value::Object(sorted.into_iter().collect())
        }
        Value::Array(values) => Value::Array(values.into_iter().map(canonicalize).collect()),
        other => other,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn canonical_json_sorts_nested_keys_and_keeps_array_order() {
        let value = serde_json::json!({"z": [{"y": 1, "x": 2}, 0], "a": true});
        let expected = br#"{"a":true,"z":[{"x":2,"y":1},0]}"#;
        assert_eq!(canonical_json_bytes(&value).unwrap(), expected);
        assert_eq!(canonical_sha256(&value).unwrap(), sha256_bytes(expected));
    }
}
