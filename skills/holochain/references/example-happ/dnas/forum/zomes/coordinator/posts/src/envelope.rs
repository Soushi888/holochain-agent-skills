//! The envelope pattern: encrypt content of any size with a fresh one-use key inside the zome,
//! then wrap only that 32-byte key with a long-lived key that never leaves lair.
//!
//! Lair refuses any request over 8 KiB, so `x_salsa20_poly1305_encrypt` cannot take the content
//! itself. It can take the one-use key.
use chacha20poly1305::{
    aead::{Aead, KeyInit},
    XChaCha20Poly1305, XNonce,
};
use hdk::prelude::*;

const KEY_LEN: u32 = 32;
const NONCE_LEN: u32 = 24;

/// What you store or send: the content sealed under a one-use key, and that key wrapped by lair.
#[derive(Serialize, Deserialize, Debug, Clone, PartialEq)]
pub struct Envelope {
    pub wrapped_key: XSalsa20Poly1305EncryptedData,
    #[serde(with = "serde_bytes")]
    pub nonce: Vec<u8>,
    #[serde(with = "serde_bytes")]
    pub ciphertext: Vec<u8>,
}

#[derive(Serialize, Deserialize, Debug)]
pub struct SealInput {
    pub key_ref: XSalsa20Poly1305KeyRef,
    #[serde(with = "serde_bytes")]
    pub plaintext: Vec<u8>,
}

#[derive(Serialize, Deserialize, Debug)]
pub struct OpenInput {
    pub key_ref: XSalsa20Poly1305KeyRef,
    pub envelope: Envelope,
}

fn guest_error(message: &str) -> WasmError {
    wasm_error!(WasmErrorInner::Guest(message.to_string()))
}

/// Creates the long-lived key in lair and returns the reference to it. The key bytes stay in lair.
#[hdk_extern]
pub fn create_envelope_key(_: ()) -> ExternResult<XSalsa20Poly1305KeyRef> {
    x_salsa20_poly1305_shared_secret_create_random(None)
}

#[hdk_extern]
pub fn seal_envelope(input: SealInput) -> ExternResult<Envelope> {
    // The one-use key and the nonce come from the host, so the zome needs no `getrandom` backend.
    let one_use_key = random_bytes(KEY_LEN)?.into_vec();
    let nonce = random_bytes(NONCE_LEN)?.into_vec();

    let cipher = XChaCha20Poly1305::new_from_slice(&one_use_key)
        .map_err(|_| guest_error("one-use key has the wrong length"))?;
    let xnonce = XNonce::try_from(nonce.as_slice())
        .map_err(|_| guest_error("nonce has the wrong length"))?;
    let ciphertext = cipher
        .encrypt(&xnonce, input.plaintext.as_slice())
        .map_err(|_| guest_error("encryption failed"))?;

    // 32 bytes, far under the 8 KiB frame limit, whatever the size of the content.
    let wrapped_key = x_salsa20_poly1305_encrypt(input.key_ref, one_use_key.into())?;

    Ok(Envelope {
        wrapped_key,
        nonce,
        ciphertext,
    })
}

#[hdk_extern]
pub fn open_envelope(input: OpenInput) -> ExternResult<Vec<u8>> {
    let Envelope {
        wrapped_key,
        nonce,
        ciphertext,
    } = input.envelope;

    // `None` means the wrapping key did not open it, or an oversized request was swallowed.
    let one_use_key = x_salsa20_poly1305_decrypt(input.key_ref, wrapped_key)?
        .ok_or_else(|| guest_error("the wrapped key did not open"))?;

    let cipher = XChaCha20Poly1305::new_from_slice(one_use_key.as_ref())
        .map_err(|_| guest_error("one-use key has the wrong length"))?;
    let xnonce = XNonce::try_from(nonce.as_slice())
        .map_err(|_| guest_error("nonce has the wrong length"))?;
    cipher
        .decrypt(&xnonce, ciphertext.as_slice())
        .map_err(|_| guest_error("the ciphertext did not authenticate"))
}
