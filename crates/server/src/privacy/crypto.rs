use chacha20poly1305::{
    aead::{Aead, KeyInit, OsRng, rand_core::RngCore},
    ChaCha20Poly1305, Nonce,
};
use hkdf::Hkdf;
use sha2::Sha256;
use uuid::Uuid;

/// Derive a 32-byte conversation key from the master key and two user IDs.
/// The IDs are sorted so key(A,B) == key(B,A).
fn derive_key(master_key: &[u8], user_a: Uuid, user_b: Uuid) -> [u8; 32] {
    let mut ids = [user_a, user_b];
    ids.sort();
    let info = format!("dm:{}:{}", ids[0], ids[1]);
    let hkdf = Hkdf::<Sha256>::new(None, master_key);
    let mut key = [0u8; 32];
    hkdf.expand(info.as_bytes(), &mut key).expect("HKDF expand");
    key
}

/// Encrypt a plaintext message body. Returns `nonce_hex:ciphertext_hex`.
pub fn encrypt_message(master_key: &[u8], sender: Uuid, recipient: Uuid, body: &str) -> String {
    let key_bytes = derive_key(master_key, sender, recipient);
    let cipher = ChaCha20Poly1305::new_from_slice(&key_bytes).expect("valid key length");

    let mut nonce_bytes = [0u8; 12];
    OsRng.fill_bytes(&mut nonce_bytes);
    let nonce = Nonce::from(nonce_bytes);

    let ciphertext = cipher.encrypt(&nonce, body.as_bytes()).expect("encryption");
    format!("{}:{}", hex::encode(nonce_bytes), hex::encode(ciphertext))
}

/// Decrypt a stored `nonce_hex:ciphertext_hex` string.
pub fn decrypt_message(
    master_key: &[u8],
    sender: Uuid,
    recipient: Uuid,
    stored: &str,
) -> Option<String> {
    let (nonce_hex, ct_hex) = stored.split_once(':')?;
    let nonce_bytes = hex::decode(nonce_hex).ok()?;
    if nonce_bytes.len() != 12 {
        return None;
    }
    let ct = hex::decode(ct_hex).ok()?;

    let key_bytes = derive_key(master_key, sender, recipient);
    let cipher = ChaCha20Poly1305::new_from_slice(&key_bytes).ok()?;
    let nonce = Nonce::from_slice(&nonce_bytes);

    let plaintext = cipher.decrypt(nonce, ct.as_slice()).ok()?;
    String::from_utf8(plaintext).ok()
}
