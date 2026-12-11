//! `bytes`: `N` bytes from hex, with or without `0x`, refusing any other length.

use crate::api::error::{err, Error, Result};

pub fn bytes<const N: usize>(s: &str, what: &str) -> Result<[u8; N]> {
    let v = hex::decode(s.strip_prefix("0x").unwrap_or(s)).map_err(|e| err(what, e))?;
    v.try_into()
        .map_err(|v: Vec<u8>| Error(format!("{what}: expected {N} bytes, got {}", v.len())))
}
