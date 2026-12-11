//! The end-to-end tests of `orbinum-keys`: whole flows across layers.
//!
//! ```text
//! xwing_draft11     the X-Wing draft-11 vectors still hold
//! address_vectors   `vectors/address.json` still holds: every implementation's addresses
//! bound_vectors     `vectors/bound.json` still holds: the notes minted for actions
//! handshake         a handshake between two wallets, from their roots
//! round_trip        root → account → bundle → address → text → verify
//! support           fixtures (`../support`)
//! ```

#[path = "../support/mod.rs"]
mod support;

mod address_vectors;
mod bound_vectors;
mod handshake;
mod round_trip;
mod xwing_draft11;
