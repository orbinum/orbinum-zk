# Keys and addresses

Crate: `orbinum-keys` (`no_std` + `alloc`). It covers:
- every private key of an account, derived from one wallet root;
- X-Wing, the KEM behind memos;
- `orbpq1` addresses.

## Derivation from the wallet root

orbinum-wallet keeps one 32-byte root, encrypted in its keystore (`WalletRoot`). Every
key comes from it through hashes only:

```text
sub(label, root, parts) = SHAKE256(len(label) ‖ label ‖ root ‖ parts…)
```

- The label carries a one-byte length prefix and the parts have fixed widths, so no two
  inputs share an encoding.
- No curve and no signature is on the path, so breaking one account key does not reveal
  the root.
- Keys are indexed by `account: u32`, and some also by an `index: u64`.

| Key | Label | Use |
|---|---|---|
| `spending_key(account)` | `orbinum/v1/spend` | Owns notes. A digest whose 12 elements are each 8 bytes reduced mod p (bias < 2^-32). |
| `kem_key(account)` | `orbinum/v1/kem` | The account's X-Wing decapsulation key |
| `encapsulation_seed(account, counter, recipient)` | `orbinum/v1/encapsulation` | Randomness of the sender's `counter`-th encapsulation to `recipient`. It is deterministic, so a restore rebuilds outgoing channels. Binding the recipient means a repeated counter never reuses an ephemeral key across recipients. |
| `self_channel_seed(account)` | `orbinum/v1/self-channel` | The account's own memo channel, used for shields and change |
| `outgoing_secret(account, index)` | `orbinum/v1/outgoing` | Lets the sender recognise its `index`-th handshake and recover it |
| `bound_blinding(account, index)` | `orbinum/v1/bound-output` | Blinding of the notes the chain mints for an action (staking shares, an exit's ORB). They have no memo, and the wallet finds them as `C(owner, bound_blinding(i))`. |
| `view_key(account)` | (`C(tag(VIEW), sk)`) | Held by watch-only wallets. It derives call accounts and cannot spend. |

## X-Wing

The KEM is implemented exactly as `draft-connolly-cfrg-xwing-kem-11`: ML-KEM-768 and X25519
combined with SHA3-256. It is secure if either part is.

```text
expand(sk)  = SHAKE256(sk, 96 bytes) → d ‖ z ‖ sk_X
pk          = pk_M (1184) ‖ pk_X (32)                  1216 bytes
ct          = ct_M (1088) ‖ ct_X (32)                  1120 bytes
ss          = SHA3-256(ss_M ‖ ss_X ‖ ct_X ‖ pk_X ‖ "\./" "/^\")
```

- `PublicKey1216::from_bytes` refuses an encapsulation key whose ML-KEM part fails the
  FIPS 203 §7.2 check (`InvalidPublicKey`). Encapsulation only accepts a key that was
  checked this way.
- The ML-KEM seed and the intermediate shared secrets are zeroized after use.
- The implementation is checked against the three test vectors of the draft
  (Appendix C).

## `orbpq1` addresses

An address commits to a bundle, the recipient's owner and X-Wing key:

```text
bundle  = version (1) ‖ owner (48) ‖ X-Wing public key (1216)    1265 bytes
hash    = SHA3-256(len(label) ‖ label ‖ bundle)                  label "orbinum/v1/address"
address = bech32m("orbpq", version ‖ hash)                       65 characters
```

The address carries only the hash. The bundle travels separately: in a payment request, a
contact book or the on-chain registry.

- A sender always checks the bundle against the address (`Address::matches`). That way no
  registry, indexer or relay can swap the key.
- `Address::decode` accepts only the address's canonical text and refuses anything else
  with an `AddressError`:

| Error | Cause |
|---|---|
| `Encoding` | not bech32m |
| `WrongPrefix` | another human-readable prefix |
| `UnknownVersion` | a version other than 1 |
| `WrongLength` | the wrong length |
| `NonCanonical` | padding bits set or an extra padding character (case is ignored) |
| `NonCanonicalOwner` | an owner that is not a canonical digest |
| `InvalidKemKey` | an X-Wing key that fails FIPS 203 §7.2 |
