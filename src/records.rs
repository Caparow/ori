use base64::{Engine, engine::general_purpose::URL_SAFE_NO_PAD};
use caseless::Caseless;
use serde::{Serialize, de::DeserializeOwned};
use sha2::{Digest, Sha256};
use std::collections::HashMap;
use unicode_normalization::UnicodeNormalization;

/// A change with this generation announces a removed project.
pub(crate) const REMOVED_GENERATION: i64 = 0;

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct TaskRef {
    pub id: String,
    pub title: String,
}

pub(crate) fn fold(s: &str) -> String {
    s.nfd().default_case_fold().nfd().collect()
}

pub(crate) fn project_labels(projects: &[String]) -> HashMap<String, String> {
    fn suffixes(path: &str) -> impl Iterator<Item = &str> {
        path.rmatch_indices('/')
            .map(|(i, _)| &path[i + 1..])
            .filter(|s| !s.is_empty())
    }
    let mut counts = HashMap::<&str, usize>::new();
    for path in projects {
        for suffix in suffixes(path) {
            *counts.entry(suffix).or_default() += 1;
        }
    }
    projects
        .iter()
        .map(|path| {
            let label = suffixes(path).find(|s| counts[s] == 1).unwrap_or(path);
            (path.clone(), label.to_owned())
        })
        .collect()
}

pub(crate) fn hex(bytes: &[u8]) -> String {
    const DIGITS: &[u8; 16] = b"0123456789abcdef";
    let mut encoded = String::with_capacity(bytes.len() * 2);
    for &byte in bytes {
        encoded.push(DIGITS[usize::from(byte >> 4)] as char);
        encoded.push(DIGITS[usize::from(byte & 0x0f)] as char);
    }
    encoded
}

pub(crate) fn random_token() -> String {
    uuid::Uuid::new_v4().simple().to_string()
}

pub fn digest(data: &(impl AsRef<[u8]> + ?Sized)) -> String {
    hex(&Sha256::digest(data))
}

pub(crate) fn opaque_encode(value: &impl Serialize) -> anyhow::Result<String> {
    Ok(URL_SAFE_NO_PAD.encode(serde_json::to_vec(value)?))
}

pub(crate) fn opaque_decode<T: DeserializeOwned>(token: &str) -> anyhow::Result<T> {
    Ok(serde_json::from_slice(&URL_SAFE_NO_PAD.decode(token)?)?)
}

#[test]
fn hex_encodes_lowercase_byte_pairs() {
    for b in 0..=255 {
        assert_eq!(hex(&[b]), format!("{b:02x}"));
    }
    assert_eq!(hex(&[0x00, 0x0f, 0xa0, 0xff]), "000fa0ff");
}
