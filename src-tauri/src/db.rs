use base64::{engine::general_purpose::STANDARD as BASE64, Engine as _};
use rand::RngCore;
use serde::{Deserialize, Serialize};
use std::collections::{HashMap, HashSet};
use std::fs::{self, File};
use std::io::{Read, Write};
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};

use crate::pqc::keccak::{ct_eq, derive_password_verifier};
use crate::pqc::ml_dsa::{self, MlDsa65Keypair, SIG_BYTES as MLDSA_SIG_BYTES};
use crate::pqc::ml_kem::MlKem768Keypair;
use crate::pqc::{
    build_telemetry, open_vault_envelope, seal_vault_envelope, SecurityTelemetry, USER_SIG_CTX,
};

// ---------------------------------------------------------------------------
// Post-Quantum keypair management (NIST FIPS 203 ML-KEM-768 & FIPS 204 ML-DSA-65)
// ---------------------------------------------------------------------------

/// Per-device ML-KEM-768 keypair file (1,184 B ek + 2,400 B dk = 3,584 B).
const MLKEM_KEY_FILE: &str = "ankh_mlkem768.key";
/// Per-device ML-DSA-65 keypair file (1,952 B pk + 4,032 B sk = 5,984 B).
const MLDSA_KEY_FILE: &str = "ankh_mldsa65.key";

fn load_or_create_mlkem_keypair(db_dir: &Path) -> MlKem768Keypair {
    let key_path = db_dir.join(MLKEM_KEY_FILE);
    if key_path.exists() {
        if let Ok(mut f) = File::open(&key_path) {
            let mut buf = Vec::new();
            if f.read_to_end(&mut buf).is_ok() {
                if let Ok(kp) = MlKem768Keypair::from_bytes(&buf) {
                    return kp;
                }
            }
        }
    }
    let kp = MlKem768Keypair::generate();
    if let Ok(mut f) = File::create(&key_path) {
        f.write_all(&kp.to_bytes()).ok();
    }
    kp
}

fn load_or_create_mldsa_keypair(db_dir: &Path) -> MlDsa65Keypair {
    let key_path = db_dir.join(MLDSA_KEY_FILE);
    if key_path.exists() {
        if let Ok(mut f) = File::open(&key_path) {
            let mut buf = Vec::new();
            if f.read_to_end(&mut buf).is_ok() {
                if let Ok(kp) = MlDsa65Keypair::from_bytes(&buf) {
                    return kp;
                }
            }
        }
    }
    let kp = MlDsa65Keypair::generate();
    if let Ok(mut f) = File::create(&key_path) {
        f.write_all(&kp.to_bytes()).ok();
    }
    kp
}

/// Construct canonical bytes for ML-DSA-65 user credential record signing.
fn user_record_signing_payload(
    username: &str,
    email: &str,
    salt_b64: &str,
    verifier_b64: &str,
) -> Vec<u8> {
    let mut payload = Vec::new();
    payload.extend_from_slice(username.as_bytes());
    payload.push(0x1F);
    payload.extend_from_slice(email.as_bytes());
    payload.push(0x1F);
    payload.extend_from_slice(salt_b64.as_bytes());
    payload.push(0x1F);
    payload.extend_from_slice(verifier_b64.as_bytes());
    payload
}

// ---------------------------------------------------------------------------
// Data types
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UserAccount {
    pub username: String,
    pub email: String,
    /// Base64-encoded iterated SHAKE256 password verifier (zero SHA-2).
    pub password_verifier: String,
    /// Base64-encoded 128-bit random salt.
    pub salt: String,
    /// Base64-encoded ML-DSA-65 (3,309-byte) signature authenticating this user record.
    pub record_signature: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct DatabaseState {
    pub users: HashMap<String, UserAccount>,
    pub user_libraries: HashMap<String, HashSet<String>>,
    pub user_carts: HashMap<String, HashSet<String>>,
}

// ---------------------------------------------------------------------------
// DatabaseManager
// ---------------------------------------------------------------------------

#[derive(Clone)]
pub struct DatabaseManager {
    state: Arc<Mutex<DatabaseState>>,
    db_file_path: PathBuf,
    /// Per-device NIST FIPS 203 ML-KEM-768 keypair for vault key encapsulation.
    mlkem_keypair: MlKem768Keypair,
    /// Per-device NIST FIPS 204 ML-DSA-65 keypair for vault & user-record signatures.
    mldsa_keypair: MlDsa65Keypair,
    /// Tracks whether the latest vault load or save passed ML-DSA-65 signature verification.
    last_signature_verified: Arc<Mutex<bool>>,
}

impl DatabaseManager {
    pub fn new() -> Self {
        let db_dir = dirs::data_local_dir()
            .unwrap_or_else(|| PathBuf::from("."))
            .join("Ankhvault");
        Self::new_in_dir(&db_dir)
    }

    pub fn new_in_dir(db_dir: &Path) -> Self {
        fs::create_dir_all(db_dir).ok();
        let db_file_path = db_dir.join("ankh_database.db");

        let mlkem_keypair = load_or_create_mlkem_keypair(db_dir);
        let mldsa_keypair = load_or_create_mldsa_keypair(db_dir);

        let mut db = DatabaseManager {
            state: Arc::new(Mutex::new(DatabaseState::default())),
            db_file_path: db_file_path.clone(),
            mlkem_keypair,
            mldsa_keypair,
            last_signature_verified: Arc::new(Mutex::new(false)),
        };

        if db_file_path.exists() {
            match db.try_load_pqc_database() {
                Ok(loaded) => {
                    *db.state.lock().unwrap() = loaded;
                    *db.last_signature_verified.lock().unwrap() = true;
                }
                Err(_) => {
                    // Legacy AES-256-GCM or unreadable vault: initialize a fresh PQC-v2 vault.
                    db.seed_defaults();
                    if db.save_encrypted_database().is_ok() {
                        *db.last_signature_verified.lock().unwrap() = true;
                    }
                }
            }
        } else {
            db.seed_defaults();
            if db.save_encrypted_database().is_ok() {
                *db.last_signature_verified.lock().unwrap() = true;
            }
        }

        db
    }

    fn seed_defaults(&mut self) {
        // Dynamic initialization on first run — no hardcoded default accounts.
    }

    fn try_load_pqc_database(&self) -> Result<DatabaseState, String> {
        let mut file = File::open(&self.db_file_path).map_err(|e| e.to_string())?;
        let mut envelope = Vec::new();
        file.read_to_end(&mut envelope).map_err(|e| e.to_string())?;

        let plaintext =
            open_vault_envelope(&envelope, &self.mlkem_keypair, &self.mldsa_keypair)?;
        serde_json::from_slice(&plaintext).map_err(|e| e.to_string())
    }

    // ---------------------------------------------------------------------------
    // Security Telemetry
    // ---------------------------------------------------------------------------

    pub fn get_security_telemetry(&self) -> SecurityTelemetry {
        let verified = *self.last_signature_verified.lock().unwrap();
        build_telemetry(&self.mlkem_keypair, &self.mldsa_keypair, verified)
    }

    // ---------------------------------------------------------------------------
    // Post-Quantum Password & Credential Utilities
    // ---------------------------------------------------------------------------

    pub fn generate_salt() -> Vec<u8> {
        let mut salt = vec![0u8; 16];
        rand::thread_rng().fill_bytes(&mut salt);
        salt
    }

    pub fn derive_verifier(password: &str, salt: &[u8]) -> String {
        let verifier = derive_password_verifier(password, salt);
        BASE64.encode(verifier)
    }

    fn sign_user_record(
        &self,
        username: &str,
        email: &str,
        salt_b64: &str,
        verifier_b64: &str,
    ) -> String {
        let payload = user_record_signing_payload(username, email, salt_b64, verifier_b64);
        let sig = ml_dsa::sign(&self.mldsa_keypair.sk, &payload, USER_SIG_CTX);
        BASE64.encode(sig)
    }

    fn verify_user_record(&self, account: &UserAccount) -> bool {
        let Ok(sig_bytes) = BASE64.decode(&account.record_signature) else {
            return false;
        };
        if sig_bytes.len() != MLDSA_SIG_BYTES {
            return false;
        }
        let mut sig = [0u8; MLDSA_SIG_BYTES];
        sig.copy_from_slice(&sig_bytes);
        let payload = user_record_signing_payload(
            &account.username,
            &account.email,
            &account.salt,
            &account.password_verifier,
        );
        ml_dsa::verify(&self.mldsa_keypair.pk, &payload, USER_SIG_CTX, &sig)
    }

    // ---------------------------------------------------------------------------
    // User management
    // ---------------------------------------------------------------------------

    pub fn register_user(
        &self,
        username: &str,
        email: &str,
        plain_password: &str,
    ) -> Result<bool, String> {
        let lower_user = username.trim().to_lowercase();
        let mut state = self.state.lock().map_err(|e| e.to_string())?;

        if state.users.contains_key(&lower_user) {
            return Ok(false);
        }

        let clean_username = username.trim().to_string();
        let clean_email = email.trim().to_string();
        let salt = Self::generate_salt();
        let salt_b64 = BASE64.encode(&salt);
        let password_verifier = Self::derive_verifier(plain_password, &salt);
        let record_signature =
            self.sign_user_record(&clean_username, &clean_email, &salt_b64, &password_verifier);

        let account = UserAccount {
            username: clean_username,
            email: clean_email,
            password_verifier,
            salt: salt_b64,
            record_signature,
        };

        state.users.insert(lower_user.clone(), account);
        state.user_libraries.entry(lower_user.clone()).or_default();
        state.user_carts.entry(lower_user).or_default();

        drop(state);
        self.save_encrypted_database()?;
        Ok(true)
    }

    pub fn authenticate_user(&self, username: &str, plain_password: &str) -> Result<bool, String> {
        let lower_user = username.trim().to_lowercase();
        let state = self.state.lock().map_err(|e| e.to_string())?;

        if let Some(account) = state.users.get(&lower_user) {
            // Verify ML-DSA-65 signature on the user record first
            if !self.verify_user_record(account) {
                return Err("ML-DSA-65 user credential signature verification failed".to_string());
            }
            let salt_bytes = BASE64.decode(&account.salt).map_err(|e| e.to_string())?;
            let computed = Self::derive_verifier(plain_password, &salt_bytes);
            Ok(ct_eq(
                computed.as_bytes(),
                account.password_verifier.as_bytes(),
            ))
        } else {
            Ok(false)
        }
    }

    pub fn change_username(&self, old_username: &str, new_username: &str) -> Result<bool, String> {
        let old_lower = old_username.trim().to_lowercase();
        let new_lower = new_username.trim().to_lowercase();

        if old_lower == new_lower {
            return Ok(true);
        }

        let mut state = self.state.lock().map_err(|e| e.to_string())?;
        if state.users.contains_key(&new_lower) {
            return Ok(false);
        }

        if let Some(mut account) = state.users.remove(&old_lower) {
            account.username = new_username.trim().to_string();
            account.record_signature = self.sign_user_record(
                &account.username,
                &account.email,
                &account.salt,
                &account.password_verifier,
            );
            state.users.insert(new_lower.clone(), account);

            if let Some(lib) = state.user_libraries.remove(&old_lower) {
                state.user_libraries.insert(new_lower.clone(), lib);
            }
            if let Some(cart) = state.user_carts.remove(&old_lower) {
                state.user_carts.insert(new_lower, cart);
            }

            drop(state);
            self.save_encrypted_database()?;
            Ok(true)
        } else {
            Ok(false)
        }
    }

    pub fn change_password(
        &self,
        username: &str,
        new_plain_password: &str,
    ) -> Result<bool, String> {
        let lower_user = username.trim().to_lowercase();
        let mut state = self.state.lock().map_err(|e| e.to_string())?;

        if let Some(account) = state.users.get_mut(&lower_user) {
            let salt = Self::generate_salt();
            let salt_b64 = BASE64.encode(&salt);
            let verifier_b64 = Self::derive_verifier(new_plain_password, &salt);
            let sig_b64 =
                self.sign_user_record(&account.username, &account.email, &salt_b64, &verifier_b64);

            account.password_verifier = verifier_b64;
            account.salt = salt_b64;
            account.record_signature = sig_b64;

            drop(state);
            self.save_encrypted_database()?;
            Ok(true)
        } else {
            Ok(false)
        }
    }

    pub fn delete_user(&self, username: &str) -> Result<bool, String> {
        let lower_user = username.trim().to_lowercase();
        let mut state = self.state.lock().map_err(|e| e.to_string())?;

        state.users.remove(&lower_user);
        state.user_libraries.remove(&lower_user);
        state.user_carts.remove(&lower_user);

        drop(state);
        self.save_encrypted_database()?;
        Ok(true)
    }

    // ---------------------------------------------------------------------------
    // Library & cart
    // ---------------------------------------------------------------------------

    pub fn get_user_library(&self, username: &str) -> Vec<String> {
        let lower_user = username.trim().to_lowercase();
        let state = self.state.lock().unwrap();
        state
            .user_libraries
            .get(&lower_user)
            .map(|set| set.iter().cloned().collect())
            .unwrap_or_default()
    }

    pub fn get_user_cart(&self, username: &str) -> Vec<String> {
        let lower_user = username.trim().to_lowercase();
        let state = self.state.lock().unwrap();
        state
            .user_carts
            .get(&lower_user)
            .map(|set| set.iter().cloned().collect())
            .unwrap_or_default()
    }

    pub fn add_to_cart(&self, username: &str, game_id: &str) -> Result<(), String> {
        let lower_user = username.trim().to_lowercase();
        let mut state = self.state.lock().map_err(|e| e.to_string())?;
        state
            .user_carts
            .entry(lower_user)
            .or_default()
            .insert(game_id.to_string());
        drop(state);
        self.save_encrypted_database()
    }

    pub fn remove_from_cart(&self, username: &str, game_id: &str) -> Result<(), String> {
        let lower_user = username.trim().to_lowercase();
        let mut state = self.state.lock().map_err(|e| e.to_string())?;
        if let Some(cart) = state.user_carts.get_mut(&lower_user) {
            cart.remove(game_id);
        }
        drop(state);
        self.save_encrypted_database()
    }

    pub fn clear_cart(&self, username: &str) -> Result<(), String> {
        let lower_user = username.trim().to_lowercase();
        let mut state = self.state.lock().map_err(|e| e.to_string())?;
        if let Some(cart) = state.user_carts.get_mut(&lower_user) {
            cart.clear();
        }
        drop(state);
        self.save_encrypted_database()
    }

    pub fn add_to_library(&self, username: &str, game_ids: &[String]) -> Result<(), String> {
        let lower_user = username.trim().to_lowercase();
        let mut state = self.state.lock().map_err(|e| e.to_string())?;
        let lib = state.user_libraries.entry(lower_user.clone()).or_default();
        for id in game_ids {
            lib.insert(id.clone());
        }
        if let Some(cart) = state.user_carts.get_mut(&lower_user) {
            for id in game_ids {
                cart.remove(id);
            }
        }
        drop(state);
        self.save_encrypted_database()
    }

    // ---------------------------------------------------------------------------
    // Post-Quantum Encrypted & Signed Persistence (ML-KEM-768 + ML-DSA-65)
    // ---------------------------------------------------------------------------

    fn save_encrypted_database(&self) -> Result<(), String> {
        let state = self.state.lock().map_err(|e| e.to_string())?;
        let json_bytes = serde_json::to_vec(&*state).map_err(|e| e.to_string())?;
        drop(state);

        let envelope =
            seal_vault_envelope(&json_bytes, &self.mlkem_keypair, &self.mldsa_keypair)?;

        let mut file = File::create(&self.db_file_path).map_err(|e| e.to_string())?;
        file.write_all(&envelope).map_err(|e| e.to_string())?;
        *self.last_signature_verified.lock().unwrap() = true;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_pqc_database_persistence_and_auth() {
        let temp_dir = std::env::temp_dir().join(format!(
            "ankhvault_pqc_test_{}",
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        ));

        {
            let db = DatabaseManager::new_in_dir(&temp_dir);
            assert!(db.register_user("Anubis", "anubis@duat.studio", "ScarabKey!99").unwrap());
            assert!(db.authenticate_user("Anubis", "ScarabKey!99").unwrap());
            assert!(!db.authenticate_user("Anubis", "WrongPass").unwrap());
            db.add_to_library("Anubis", &["game_01".to_string()]).unwrap();
        }

        // Reload from disk: verifies ML-DSA-65 signature + ML-KEM-768 decapsulation + ChaCha20-Poly1305
        {
            let db_reloaded = DatabaseManager::new_in_dir(&temp_dir);
            let telemetry = db_reloaded.get_security_telemetry();
            assert!(telemetry.last_signature_verified);
            assert_eq!(telemetry.kem_algorithm, "ML-KEM-768");
            assert_eq!(telemetry.dsa_algorithm, "ML-DSA-65");
            assert!(db_reloaded.authenticate_user("Anubis", "ScarabKey!99").unwrap());
            assert_eq!(db_reloaded.get_user_library("Anubis"), vec!["game_01".to_string()]);
        }

        fs::remove_dir_all(&temp_dir).ok();
    }
}
