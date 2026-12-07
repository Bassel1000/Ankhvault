//! Post-Quantum Cryptography (PQC) Suite for Ankhvault.
//!
//! Completely replaces legacy AES-256-GCM and SHA-256 with:
//! - **ML-KEM-768 (NIST FIPS 203)** for quantum-resistant key encapsulation
//! - **ML-DSA-65 (NIST FIPS 204)** for quantum-resistant digital signatures & integrity
//! - **ChaCha20-Poly1305** (`ring::aead`) for authenticated payload encryption keyed by ML-KEM-768
//! - **SHAKE256 / SHA3-256 (NIST FIPS 202)** for password key derivation and key fingerprinting

pub mod keccak;
pub mod ml_dsa;
pub mod ml_kem;

use rand::RngCore;
use ring::aead::{Aad, LessSafeKey, Nonce, UnboundKey, CHACHA20_POLY1305};
use serde::{Deserialize, Serialize};

use keccak::sha3_256;
use ml_dsa::{MlDsa65Keypair, PK_BYTES as MLDSA_PK_BYTES, SIG_BYTES as MLDSA_SIG_BYTES};
use ml_kem::{MlKem768Keypair, CT_BYTES as MLKEM_CT_BYTES, EK_BYTES as MLKEM_EK_BYTES};

/// Magic header for Post-Quantum Ankhvault database envelopes: "AVPQ"
const VAULT_MAGIC: &[u8; 4] = b"AVPQ";
/// Vault envelope format version 2 (ML-KEM-768 + ML-DSA-65 + ChaCha20-Poly1305)
const VAULT_VERSION: u8 = 2;
/// Context string for ML-DSA-65 vault envelope signatures
const VAULT_SIG_CTX: &[u8] = b"ankhvault:vault-envelope:v2";
/// Context string for ML-DSA-65 user credential record signatures
pub const USER_SIG_CTX: &[u8] = b"ankhvault:user-record:v2";

/// Live cryptographic telemetry exposed to the Ankhvault UI.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SecurityTelemetry {
    pub protocol_version: String,
    pub nist_level: String,
    pub kem_algorithm: String,
    pub dsa_algorithm: String,
    pub aead_algorithm: String,
    pub kdf_algorithm: String,
    pub kem_public_key_bytes: usize,
    pub kem_ciphertext_bytes: usize,
    pub dsa_public_key_bytes: usize,
    pub dsa_signature_bytes: usize,
    pub kem_fingerprint: String,
    pub dsa_fingerprint: String,
    pub last_signature_verified: bool,
    pub legacy_aes_removed: bool,
    pub legacy_sha2_removed: bool,
}

fn short_fingerprint(bytes: &[u8]) -> String {
    let hash = sha3_256(bytes);
    hash[..8]
        .iter()
        .map(|b| format!("{:02X}", b))
        .collect::<Vec<_>>()
        .chunks(2)
        .map(|c| c.join(""))
        .collect::<Vec<_>>()
        .join(":")
}

/// Build live telemetry from the active ML-KEM-768 and ML-DSA-65 keypairs.
pub fn build_telemetry(
    kem: &MlKem768Keypair,
    dsa: &MlDsa65Keypair,
    last_signature_verified: bool,
) -> SecurityTelemetry {
    SecurityTelemetry {
        protocol_version: "Ankhvault PQC-v2".to_string(),
        nist_level: "NIST Level 3 (FIPS 203 & 204)".to_string(),
        kem_algorithm: "ML-KEM-768".to_string(),
        dsa_algorithm: "ML-DSA-65".to_string(),
        aead_algorithm: "ChaCha20-Poly1305".to_string(),
        kdf_algorithm: "SHAKE256-KDF (100k rounds)".to_string(),
        kem_public_key_bytes: MLKEM_EK_BYTES,
        kem_ciphertext_bytes: MLKEM_CT_BYTES,
        dsa_public_key_bytes: MLDSA_PK_BYTES,
        dsa_signature_bytes: MLDSA_SIG_BYTES,
        kem_fingerprint: short_fingerprint(&kem.ek),
        dsa_fingerprint: short_fingerprint(&dsa.pk),
        last_signature_verified,
        legacy_aes_removed: true,
        legacy_sha2_removed: true,
    }
}

/// Seal plaintext into an ML-KEM-768 + ChaCha20-Poly1305 + ML-DSA-65 vault envelope.
///
/// Binary layout:
/// `[4B magic "AVPQ"][1B version=2][1088B ML-KEM-768 ct][12B nonce][4B ct_len][ct_len B AEAD ciphertext][3309B ML-DSA-65 sig]`
pub fn seal_vault_envelope(
    plaintext: &[u8],
    kem_kp: &MlKem768Keypair,
    dsa_kp: &MlDsa65Keypair,
) -> Result<Vec<u8>, String> {
    // 1. Fresh ML-KEM-768 encapsulation -> 1088-byte KEM ciphertext + 32-byte shared secret
    let (kem_ct, shared_secret) = ml_kem::encaps(&kem_kp.ek);

    // 2. Authenticated symmetric encryption with ChaCha20-Poly1305 keyed by ML-KEM shared secret
    let unbound = UnboundKey::new(&CHACHA20_POLY1305, &shared_secret)
        .map_err(|_| "Failed to initialize ChaCha20-Poly1305 key".to_string())?;
    let key = LessSafeKey::new(unbound);

    let mut nonce_bytes = [0u8; 12];
    rand::thread_rng().fill_bytes(&mut nonce_bytes);
    let nonce = Nonce::assume_unique_for_key(nonce_bytes);

    let mut in_out = plaintext.to_vec();
    key.seal_in_place_append_tag(nonce, Aad::from(VAULT_MAGIC.as_slice()), &mut in_out)
        .map_err(|_| "ChaCha20-Poly1305 seal failed".to_string())?;

    // 3. Assemble unsigned body
    let ct_len = in_out.len() as u32;
    let mut envelope =
        Vec::with_capacity(4 + 1 + MLKEM_CT_BYTES + 12 + 4 + in_out.len() + MLDSA_SIG_BYTES);
    envelope.extend_from_slice(VAULT_MAGIC);
    envelope.push(VAULT_VERSION);
    envelope.extend_from_slice(&kem_ct);
    envelope.extend_from_slice(&nonce_bytes);
    envelope.extend_from_slice(&ct_len.to_le_bytes());
    envelope.extend_from_slice(&in_out);

    // 4. Sign the entire envelope body with ML-DSA-65
    let signature = ml_dsa::sign(&dsa_kp.sk, &envelope, VAULT_SIG_CTX);
    envelope.extend_from_slice(&signature);

    Ok(envelope)
}

/// Verify ML-DSA-65 signature, decapsulate ML-KEM-768 key, and decrypt ChaCha20-Poly1305 payload.
pub fn open_vault_envelope(
    envelope: &[u8],
    kem_kp: &MlKem768Keypair,
    dsa_kp: &MlDsa65Keypair,
) -> Result<Vec<u8>, String> {
    let min_len = 4 + 1 + MLKEM_CT_BYTES + 12 + 4 + 16 + MLDSA_SIG_BYTES;
    if envelope.len() < min_len {
        return Err("Vault envelope too small or not in PQC-v2 format".to_string());
    }
    if &envelope[0..4] != VAULT_MAGIC || envelope[4] != VAULT_VERSION {
        return Err("Unrecognized vault header or legacy format".to_string());
    }

    let body_end = envelope.len() - MLDSA_SIG_BYTES;
    let body = &envelope[..body_end];
    let mut sig = [0u8; MLDSA_SIG_BYTES];
    sig.copy_from_slice(&envelope[body_end..]);

    // 1. Verify ML-DSA-65 signature BEFORE decapsulating or decrypting
    if !ml_dsa::verify(&dsa_kp.pk, body, VAULT_SIG_CTX, &sig) {
        return Err("ML-DSA-65 vault signature verification failed (tampered file)".to_string());
    }

    // 2. Extract ML-KEM-768 ciphertext, nonce, and AEAD ciphertext
    let mut off = 5;
    let mut kem_ct = [0u8; MLKEM_CT_BYTES];
    kem_ct.copy_from_slice(&body[off..off + MLKEM_CT_BYTES]);
    off += MLKEM_CT_BYTES;

    let mut nonce_bytes = [0u8; 12];
    nonce_bytes.copy_from_slice(&body[off..off + 12]);
    off += 12;

    let ct_len = u32::from_le_bytes(body[off..off + 4].try_into().unwrap()) as usize;
    off += 4;

    if body.len() != off + ct_len {
        return Err("Corrupt vault ciphertext length".to_string());
    }

    // 3. Decapsulate ML-KEM-768 shared secret
    let shared_secret = ml_kem::decaps(&kem_kp.dk, &kem_ct);

    // 4. Decrypt ChaCha20-Poly1305 payload
    let unbound = UnboundKey::new(&CHACHA20_POLY1305, &shared_secret)
        .map_err(|_| "Failed to initialize ChaCha20-Poly1305 key".to_string())?;
    let key = LessSafeKey::new(unbound);
    let nonce = Nonce::assume_unique_for_key(nonce_bytes);

    let mut in_out = body[off..].to_vec();
    let plaintext = key
        .open_in_place(nonce, Aad::from(VAULT_MAGIC.as_slice()), &mut in_out)
        .map_err(|_| "ChaCha20-Poly1305 decryption failed".to_string())?;

    Ok(plaintext.to_vec())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_vault_envelope_roundtrip_and_tamper_rejection() {
        let kem = MlKem768Keypair::generate();
        let dsa = MlDsa65Keypair::generate();
        let payload = br#"{"users":{"pharaoh":{"email":"pharaoh@duat.studio"}}}"#;

        let sealed = seal_vault_envelope(payload, &kem, &dsa).expect("seal must succeed");
        let opened = open_vault_envelope(&sealed, &kem, &dsa).expect("open must succeed");
        assert_eq!(opened, payload);

        // Tamper with a byte in the ML-KEM ciphertext -> ML-DSA-65 must reject immediately
        let mut tampered = sealed.clone();
        tampered[20] ^= 0xFF;
        assert!(open_vault_envelope(&tampered, &kem, &dsa).is_err());
    }
}
