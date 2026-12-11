//! `root`: the wallet root from its 32 bytes, refusing any other length. Both the keys
//! and the memos of an account derive from it.

use orbinum_keys::derive::WalletRoot;

use crate::api::error::{Error, Result};

pub fn root(bytes: &[u8]) -> Result<WalletRoot> {
    let b: [u8; 32] = bytes
        .try_into()
        .map_err(|_| Error("wallet root: expected 32 bytes".into()))?;
    Ok(WalletRoot::from_bytes(b))
}
