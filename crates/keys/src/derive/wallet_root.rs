//! `WalletRoot`: the root orbinum-wallet keeps encrypted in its keystore, and what it
//! derives.
//!
//! `spending_key`: a digest, 12 field elements, each from 8 bytes reduced mod p, a
//! bias below 2^-32.
//!
//! `kem_key`: the account's X-Wing decapsulation key.
//!
//! `encapsulation_seed`: randomness for the sender's `counter`-th encapsulation
//! to `recipient`. Deterministic, so the sender can rebuild its outgoing channels
//! from the mnemonic. Binding the recipient key means a repeated counter never
//! reuses an ephemeral key across recipients, which would link handshakes.
//!
//! `self_channel_seed`: the seed of the account's own memo channel (shields,
//! change), so the wallet finds its own notes from the mnemonic alone.
//!
//! `outgoing_secret`: the secret of the account's `index`-th handshake, from which
//! the sender later recognises it and recovers the channel it opened. The memo's
//! recovery key also binds the handshake's X-Wing ciphertext, so an index repeated for
//! another recipient reuses no key; only the outgoing tag repeats, linking the two.
//!
//! `bound_blinding`: the blinding of the account's `index`-th bound output, the note
//! the chain mints for an action (private staking's shares, an exit's ORB). The chain
//! stores no memo for it, so the wallet recognises it from the mnemonic alone: its
//! `hidden = C(owner, bound_blinding(i))` for the next indexes. Reduced as
//! `spending_key` is.
//!
//! `view_key`: `C(tag(VIEW), spending_key)`, the key a watch-only wallet holds. It
//! derives the account's call accounts (`orbinum_zk_primitives::call`), indexed by
//! the bound output each private call reserves so a restore finds them in the same
//! window, and it cannot spend: the call AIR derives it from the spending key.

use orbinum_zk_primitives::{call, Digest, Hasher, DIGEST_ELEMS, F};
use p3_field::PrimeCharacteristicRing;
use sha3::digest::{ExtendableOutput, Update, XofReader};
use sha3::Shake256;
use zeroize::{Zeroize, ZeroizeOnDrop};

use super::labels;
use crate::xwing;

const MODULUS: u64 = 0x7f00_0001;
const _: () = assert!(MODULUS == (1 << 31) - (1 << 24) + 1);

#[derive(Clone, Zeroize, ZeroizeOnDrop)]
pub struct WalletRoot([u8; 32]);

impl WalletRoot {
    pub fn from_bytes(root: [u8; 32]) -> Self {
        Self(root)
    }

    fn sub(&self, label: &[u8], parts: &[&[u8]], out: &mut [u8]) {
        let mut xof = Shake256::default();
        xof.update(&[label.len() as u8]);
        xof.update(label);
        xof.update(&self.0);
        for p in parts {
            xof.update(p);
        }
        xof.finalize_xof().read(out);
    }

    fn field_digest(&self, label: &[u8], parts: &[&[u8]]) -> Digest {
        let mut buf = [0u8; 8 * DIGEST_ELEMS];
        self.sub(label, parts, &mut buf);
        let digest = core::array::from_fn(|i| {
            let w = u64::from_le_bytes(buf[8 * i..8 * i + 8].try_into().unwrap());
            F::from_u32((w % MODULUS) as u32)
        });
        buf.zeroize();
        digest
    }

    pub fn spending_key(&self, account: u32) -> Digest {
        self.field_digest(labels::SPEND, &[&account.to_le_bytes()])
    }

    pub fn bound_blinding(&self, account: u32, index: u64) -> Digest {
        self.field_digest(
            labels::BOUND_OUTPUT,
            &[&account.to_le_bytes(), &index.to_le_bytes()],
        )
    }

    pub fn view_key(&self, account: u32) -> Digest {
        call::view_key(&Hasher::new(), &self.spending_key(account))
    }

    pub fn kem_key(&self, account: u32) -> xwing::SecretKey {
        let mut seed = [0u8; 32];
        self.sub(labels::KEM, &[&account.to_le_bytes()], &mut seed);
        let sk = xwing::SecretKey::from_seed(seed);
        seed.zeroize();
        sk
    }

    pub fn self_channel_seed(&self, account: u32) -> [u8; 32] {
        let mut out = [0u8; 32];
        self.sub(labels::SELF_CHANNEL, &[&account.to_le_bytes()], &mut out);
        out
    }

    pub fn outgoing_secret(&self, account: u32, index: u64) -> [u8; 32] {
        let mut out = [0u8; 32];
        self.sub(
            labels::OUTGOING,
            &[&account.to_le_bytes(), &index.to_le_bytes()],
            &mut out,
        );
        out
    }

    pub fn encapsulation_seed(
        &self,
        account: u32,
        counter: u64,
        recipient: &xwing::PublicKey1216,
    ) -> [u8; xwing::ENCAPSULATION_SEED_BYTES] {
        let mut out = [0u8; xwing::ENCAPSULATION_SEED_BYTES];
        self.sub(
            labels::ENCAPSULATION,
            &[
                &account.to_le_bytes(),
                &counter.to_le_bytes(),
                recipient.as_bytes(),
            ],
            &mut out,
        );
        out
    }
}
