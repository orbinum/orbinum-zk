# Changelog

All notable changes to orbinum-zk: the crates and the `@orbinum/prover` package, which
share one version (`[workspace.package]` in `Cargo.toml`).

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.0.0/), and this
project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html). Until 1.0, a
minor version may break: any change to an AIR, its parameters, a primitive or a memo
format changes what the node accepts. Such changes are marked **breaking**.

## [Unreleased]

### Changed

- `orbinum-keys`: `x25519-dalek` 3, on `curve25519-dalek` 5, which `cargo deny` does not
  match to RUSTSEC-2026-0620; and `sha3` 0.12, with SHAKE256 from the `shake` crate. Keys,
  X-Wing ciphertexts and addresses are unchanged: the vectors pass as they are.
- `orbinum-zk-memo`: SHAKE256 from the `shake` crate. Memos are unchanged.
- The dependency tree has one `sha3`, `digest` and `rand_core` each.

## [0.1.0] - 2026-12-11

### Added

- `orbinum-zk-primitives`: width-24 Poseidon1 over KoalaBear with 48-byte digests, notes,
  nullifiers, the depth-20 pool tree, view keys and call accounts.
- `orbinum-keys`: key derivation from the wallet root, X-Wing
  (`draft-connolly-cfrg-xwing-kem-11`), `orbpq1` addresses and bundles.
- `orbinum-zk-memo`: hash-ratchet channels, tagged memos and X-Wing handshakes with the
  sender's recovery block.
- `orbinum-zk-air`: the unshield, unshield-call and transfer (2/4/8) AIRs, their pinned
  128-bit parameters, `prove`, `verify` and the `Verifier`s.
- `orbinum-zk-wasm`: the `@orbinum/prover` package, published to npm with provenance.
- Test vectors in `vectors/`, the documentation in `docs/`, CI and the release workflow.

[Unreleased]: https://github.com/orbinum/orbinum-zk/compare/v0.1.0...HEAD
[0.1.0]: https://github.com/orbinum/orbinum-zk/releases/tag/v0.1.0
