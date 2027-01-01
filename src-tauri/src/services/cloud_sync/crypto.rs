use aes_gcm::aead::{Aead, KeyInit};
use aes_gcm::{Aes256Gcm, Key, Nonce};
use base64::engine::general_purpose::STANDARD as BASE64;
use base64::Engine;
use chrono::Utc;
use hmac::Hmac;
use pbkdf2::pbkdf2;
use rand::RngCore;
use sha2::{Digest, Sha256};

use crate::error::{AppError, AppResult};
use crate::models::sync::EncryptedSyncEnvelope;

const ENVELOPE_VERSION: u32 = 1;
const ENVELOPE_ALG: &str = "AES-256-GCM+PBKDF2-HMAC-SHA256";
const DEFAULT_KDF_ITERATIONS: u32 = 100_000;
const MIN_PASSPHRASE_LEN: usize = 8;

pub fn sha256_hex(bytes: &[u8]) -> String {
    let mut hasher = Sha256::new();
    hasher.update(bytes);
    let digest = hasher.finalize();
    digest.iter().map(|b| format!("{b:02x}")).collect()
}

fn derive_key(passphrase: &str, salt: &[u8], iterations: u32) -> AppResult<[u8; 32]> {
    if passphrase.len() < MIN_PASSPHRASE_LEN {
        return Err(AppError::Validation(format!(
            "Sync passphrase must be at least {MIN_PASSPHRASE_LEN} characters"
        )));
    }
    let mut key = [0u8; 32];
    pbkdf2::<Hmac<Sha256>>(passphrase.as_bytes(), salt, iterations, &mut key)
        .map_err(|e| AppError::Internal(format!("PBKDF2 key derivation failed: {e}")))?;
    Ok(key)
}

pub fn encrypt_bytes(plaintext: &[u8], passphrase: &str) -> AppResult<EncryptedSyncEnvelope> {
    let mut salt = [0u8; 16];
    let mut nonce_bytes = [0u8; 12];
    rand::thread_rng().fill_bytes(&mut salt);
    rand::thread_rng().fill_bytes(&mut nonce_bytes);

    let key_bytes = derive_key(passphrase, &salt, DEFAULT_KDF_ITERATIONS)?;
    let key = Key::<Aes256Gcm>::from_slice(&key_bytes);
    let cipher = Aes256Gcm::new(key);
    let nonce = Nonce::from_slice(&nonce_bytes);

    let ciphertext = cipher
        .encrypt(nonce, plaintext)
        .map_err(|_| AppError::Internal("AES-256-GCM encryption failed".into()))?;

    Ok(EncryptedSyncEnvelope {
        version: ENVELOPE_VERSION,
        algorithm: ENVELOPE_ALG.to_string(),
        kdf_iterations: DEFAULT_KDF_ITERATIONS,
        salt_b64: BASE64.encode(salt),
        nonce_b64: BASE64.encode(nonce_bytes),
        ciphertext_b64: BASE64.encode(ciphertext),
        payload_sha256: sha256_hex(plaintext),
        updated_at: Utc::now().to_rfc3339(),
    })
}

pub fn decrypt_bytes(envelope: &EncryptedSyncEnvelope, passphrase: &str) -> AppResult<Vec<u8>> {
    if envelope.version != ENVELOPE_VERSION {
        return Err(AppError::Validation(format!(
            "Unsupported encrypted sync envelope version {}",
            envelope.version
        )));
    }
    if envelope.kdf_iterations < 10_000 {
        return Err(AppError::Validation(
            "Encrypted sync envelope has unsafe KDF iteration count".into(),
        ));
    }

    let salt = BASE64
        .decode(&envelope.salt_b64)
        .map_err(|e| AppError::Validation(format!("Invalid salt encoding: {e}")))?;
    let nonce_bytes = BASE64
        .decode(&envelope.nonce_b64)
        .map_err(|e| AppError::Validation(format!("Invalid nonce encoding: {e}")))?;
    let ciphertext = BASE64
        .decode(&envelope.ciphertext_b64)
        .map_err(|e| AppError::Validation(format!("Invalid ciphertext encoding: {e}")))?;

    if nonce_bytes.len() != 12 {
        return Err(AppError::Validation(
            "Invalid AES-GCM nonce length (expected 12 bytes)".into(),
        ));
    }

    let key_bytes = derive_key(passphrase, &salt, envelope.kdf_iterations)?;
    let key = Key::<Aes256Gcm>::from_slice(&key_bytes);
    let cipher = Aes256Gcm::new(key);
    let nonce = Nonce::from_slice(&nonce_bytes);

    let plaintext = cipher.decrypt(nonce, ciphertext.as_ref()).map_err(|_| {
        AppError::Validation(
            "Unable to decrypt INK Sync payload (wrong passphrase or corrupted data)".into(),
        )
    })?;

    let actual_hash = sha256_hex(&plaintext);
    if actual_hash != envelope.payload_sha256 {
        return Err(AppError::Validation(
            "Decrypted payload SHA-256 checksum mismatch".into(),
        ));
    }

    Ok(plaintext)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn round_trips_aes_gcm_and_rejects_wrong_passphrase_or_tampering() {
        let secret_payload = br#"{"games":[{"title":"Hades"}],"notes":"Boss build"}"#;
        let envelope = encrypt_bytes(secret_payload, "liquora-super-secret").unwrap();
        assert_eq!(envelope.version, 1);
        assert_ne!(envelope.ciphertext_b64, BASE64.encode(secret_payload));

        let decrypted = decrypt_bytes(&envelope, "liquora-super-secret").unwrap();
        assert_eq!(decrypted, secret_payload);

        // Wrong passphrase must fail
        assert!(decrypt_bytes(&envelope, "wrong-passphrase").is_err());

        // Short passphrase rejected
        assert!(encrypt_bytes(secret_payload, "short").is_err());

        // Tampered ciphertext must fail authentication tag
        let mut tampered = envelope.clone();
        let mut raw_ct = BASE64.decode(&tampered.ciphertext_b64).unwrap();
        raw_ct[0] ^= 0xFF;
        tampered.ciphertext_b64 = BASE64.encode(raw_ct);
        assert!(decrypt_bytes(&tampered, "liquora-super-secret").is_err());
    }
}
