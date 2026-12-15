//! Cryptography services for BIT Live
//!
//! Provides:
//! - ChaCha20-Poly1305 authenticated encryption
//! - Argon2id key derivation
//! - Ed25519 signing/verification
//! - X25519 key exchange
//! - Secure random generation
//! - Token generation

use std::sync::Arc;

use anyhow::Context;
use argon2::{
    Algorithm, Argon2, Params, Version,
    password_hash::{PasswordHash, PasswordHasher, PasswordVerifier, SaltString, rand_core::OsRng},
};
use chacha20poly1305::{
    ChaCha20Poly1305, Key, Nonce,
    aead::{Aead, AeadCore, KeyInit, OsRng as AeadOsRng},
};
use ed25519_dalek::{Signer, SigningKey, Verifier, VerifyingKey};
use rand::RngCore;
use secrecy::{ExposeSecret, SecretBox, SecretString};
// For SecretBox, we need to import ExposeSecret to use expose_secret() method
use sha2::{Digest, Sha256, Sha512};
use x25519_dalek::{PublicKey as X25519PublicKey, StaticSecret as X25519StaticSecret};
use zeroize::Zeroize;

use crate::config::CryptoConfig;
use crate::error::{Error, Result};
use serde::{Deserialize, Serialize};

/// Cryptography service
#[derive(Clone)]
pub struct CryptoService {
    config: Arc<CryptoConfig>,
    master_key: Arc<parking_lot::RwLock<Option<SecretBox<[u8; 32]>>>>,
}

impl CryptoService {
    /// Create new crypto service
    pub fn new(config: CryptoConfig) -> Result<Self> {
        let service = Self {
            config: Arc::new(config),
            master_key: Arc::new(parking_lot::RwLock::new(None)),
        };

        // Initialize master key if provided in config
        if let Some(key_b64) = &service.config.master_key {
            service.set_master_key_b64(key_b64)?;
        }

        Ok(service)
    }

    /// Set master key from base64
    pub fn set_master_key_b64(&self, key_b64: &str) -> Result<()> {
        let key_bytes = base64::decode(key_b64).context("Invalid base64 master key")?;
        if key_bytes.len() != 32 {
            return Err(Error::Crypto("Master key must be 32 bytes".to_string()));
        }
        let mut key_array = [0u8; 32];
        key_array.copy_from_slice(&key_bytes);
        *self.master_key.write() = Some(SecretBox::new(Box::new(key_array)));
        Ok(())
    }

    /// Generate and set new master key
    pub fn generate_master_key(&self) -> Result<String> {
        let mut key = [0u8; 32];
        rand::thread_rng().fill_bytes(&mut key);
        let key_b64 = base64::encode(key);
        self.set_master_key_b64(&key_b64)?;
        Ok(key_b64)
    }

    /// Get master key (read-only)
    pub fn master_key(&self) -> Option<SecretBox<[u8; 32]>> {
        self.master_key.read().clone()
    }

    /// Check if master key is set
    pub fn has_master_key(&self) -> bool {
        self.master_key.read().is_some()
    }

    // ========================================================================
    // Encryption / Decryption (ChaCha20-Poly1305)
    // ========================================================================

    /// Encrypt data with master key
    pub fn encrypt(&self, plaintext: &[u8]) -> Result<EncryptedData> {
        let key = self.get_encryption_key()?;
        let cipher = ChaCha20Poly1305::new(&key);
        let nonce = ChaCha20Poly1305::generate_nonce(&mut AeadOsRng);
        let ciphertext = cipher
            .encrypt(&nonce, plaintext)
            .map_err(|e| Error::Crypto(format!("Encryption failed: {e}")))?;
        Ok(EncryptedData {
            nonce: nonce.to_vec(),
            ciphertext,
        })
    }

    /// Decrypt data with master key
    pub fn decrypt(&self, data: &EncryptedData) -> Result<Vec<u8>> {
        let key = self.get_encryption_key()?;
        let cipher = ChaCha20Poly1305::new(&key);
        let nonce = Nonce::from_slice(&data.nonce);
        cipher
            .decrypt(nonce, data.ciphertext.as_ref())
            .map_err(|e| Error::Crypto(format!("Decryption failed: {e}")))
    }

    /// Encrypt string
    pub fn encrypt_string(&self, plaintext: &str) -> Result<EncryptedData> {
        self.encrypt(plaintext.as_bytes())
    }

    /// Decrypt to string
    pub fn decrypt_string(&self, data: &EncryptedData) -> Result<String> {
        let bytes = self.decrypt(data)?;
        String::from_utf8(bytes).map_err(|e| Error::Crypto(format!("Invalid UTF-8: {e}")))
    }

    /// Get encryption key (derived from master key)
    fn get_encryption_key(&self) -> Result<Key> {
        let master = self.master_key.read();
        let master_key = master
            .as_ref()
            .ok_or_else(|| Error::Crypto("Master key not set".to_string()))?;
        Ok(*Key::from_slice(master_key.expose_secret()))
    }

    // ========================================================================
    // Key Derivation (Argon2id)
    // ========================================================================

    /// Derive key from password using Argon2id
    pub fn derive_key(&self, password: &str, salt: &[u8]) -> Result<[u8; 32]> {
        let params = Params::new(
            self.config.argon2_memory_kib,
            self.config.argon2_time_cost,
            self.config.argon2_parallelism,
            Some(32),
        )
        .context("Invalid Argon2 parameters")?;

        let argon2 = Argon2::new(Algorithm::Argon2id, Version::V0x13, params);
        let mut key = [0u8; 32];
        argon2
            .hash_password_into(password.as_bytes(), salt, &mut key)
            .context("Key derivation failed")?;
        Ok(key)
    }

    /// Generate random salt
    pub fn generate_salt(&self) -> Vec<u8> {
        let mut salt = vec![0u8; self.config.salt_length];
        rand::thread_rng().fill_bytes(&mut salt);
        salt
    }

    /// Hash password for storage (Argon2id)
    pub fn hash_password(&self, password: &str) -> Result<String> {
        let salt = SaltString::generate(&mut OsRng);
        let params = Params::new(
            self.config.argon2_memory_kib,
            self.config.argon2_time_cost,
            self.config.argon2_parallelism,
            Some(32),
        )
        .context("Invalid Argon2 parameters")?;

        let argon2 = Argon2::new(Algorithm::Argon2id, Version::V0x13, params);
        let hash = argon2
            .hash_password(password.as_bytes(), &salt)
            .context("Password hashing failed")?;
        Ok(hash.to_string())
    }

    /// Verify password against hash
    pub fn verify_password(&self, password: &str, hash: &str) -> Result<bool> {
        let parsed_hash = PasswordHash::new(hash).context("Invalid password hash format")?;
        let params = Params::new(
            self.config.argon2_memory_kib,
            self.config.argon2_time_cost,
            self.config.argon2_parallelism,
            Some(32),
        )
        .context("Invalid Argon2 parameters")?;

        let argon2 = Argon2::new(Algorithm::Argon2id, Version::V0x13, params);
        Ok(argon2
            .verify_password(password.as_bytes(), &parsed_hash)
            .is_ok())
    }

    // ========================================================================
    // Digital Signatures (Ed25519)
    // ========================================================================

    /// Generate Ed25519 keypair
    pub fn generate_ed25519_keypair(&self) -> Result<Ed25519Keypair> {
        let mut csprng = OsRng;
        let signing_key = SigningKey::generate(&mut csprng);
        let verifying_key = signing_key.verifying_key();
        Ok(Ed25519Keypair {
            signing_key: SecretBox::new(Box::new(signing_key.to_bytes())),
            verifying_key: verifying_key.to_bytes(),
        })
    }

    /// Sign data with Ed25519
    pub fn sign_ed25519(&self, data: &[u8], signing_key: &[u8; 32]) -> Result<Vec<u8>> {
        let key = SigningKey::from_bytes(signing_key);
        let signature = key.sign(data);
        Ok(signature.to_bytes().to_vec())
    }

    /// Verify Ed25519 signature
    pub fn verify_ed25519(
        &self,
        data: &[u8],
        signature: &[u8],
        verifying_key: &[u8; 32],
    ) -> Result<bool> {
        let key = VerifyingKey::from_bytes(verifying_key)
            .map_err(|e| Error::Crypto(format!("Invalid verifying key: {e}")))?;
        let sig = ed25519_dalek::Signature::from_slice(signature)
            .map_err(|e| Error::Crypto(format!("Invalid signature: {e}")))?;
        Ok(key.verify(data, &sig).is_ok())
    }

    // ========================================================================
    // Key Exchange (X25519)
    // ========================================================================

    /// Generate X25519 keypair
    pub fn generate_x25519_keypair(&self) -> Result<X25519Keypair> {
        let mut csprng = OsRng;
        let static_secret = X25519StaticSecret::random_from_rng(&mut csprng);
        let public_key = X25519PublicKey::from(&static_secret);
        Ok(X25519Keypair {
            static_secret: SecretBox::new(Box::new(static_secret.to_bytes())),
            public_key: public_key.to_bytes(),
        })
    }

    /// Perform X25519 key exchange
    pub fn x25519_exchange(
        &self,
        our_secret: &[u8; 32],
        their_public: &[u8; 32],
    ) -> Result<[u8; 32]> {
        let secret = X25519StaticSecret::from(*our_secret);
        let public = X25519PublicKey::from(*their_public);
        let shared = secret.diffie_hellman(&public);
        Ok(shared.to_bytes())
    }

    // ========================================================================
    // Secure Random & Tokens
    // ========================================================================

    /// Generate secure random bytes
    pub fn random_bytes(&self, len: usize) -> Vec<u8> {
        let mut bytes = vec![0u8; len];
        rand::thread_rng().fill_bytes(&mut bytes);
        bytes
    }

    /// Generate secure random token (base64url encoded)
    pub fn generate_token(&self, len: Option<usize>) -> String {
        let len = len.unwrap_or(self.config.token_length);
        let bytes = self.random_bytes(len);
        base64::engine::general_purpose::URL_SAFE_NO_PAD.encode(bytes)
    }

    /// Generate API key
    pub fn generate_api_key(&self, prefix: &str) -> String {
        let token = self.generate_token(Some(24));
        format!("{}_{}", prefix, token)
    }

    // ========================================================================
    // Hashing
    // ========================================================================

    /// SHA-256 hash
    pub fn sha256(&self, data: &[u8]) -> [u8; 32] {
        let mut hasher = Sha256::new();
        hasher.update(data);
        hasher.finalize().into()
    }

    /// SHA-512 hash
    pub fn sha512(&self, data: &[u8]) -> [u8; 64] {
        let mut hasher = Sha512::new();
        hasher.update(data);
        hasher.finalize().into()
    }

    /// HMAC-SHA256
    pub fn hmac_sha256(&self, key: &[u8], data: &[u8]) -> [u8; 32] {
        use hmac::Hmac;
        use hmac::Mac;
        type HmacSha256 = Hmac<Sha256>;
        let mut mac = HmacSha256::new_from_slice(key).expect("HMAC key invalid");
        mac.update(data);
        mac.finalize().into_bytes().into()
    }

    // ========================================================================
    // Encrypted Storage Helpers
    // ========================================================================

    /// Encrypt and store a value
    pub fn store_encrypted(&self, key: &str, value: &str) -> Result<StoredSecret> {
        let encrypted = self.encrypt_string(value)?;
        Ok(StoredSecret {
            key: key.to_string(),
            nonce: encrypted.nonce,
            ciphertext: encrypted.ciphertext,
            created_at: chrono::Utc::now(),
        })
    }

    /// Retrieve and decrypt a value
    pub fn retrieve_decrypted(&self, stored: &StoredSecret) -> Result<String> {
        let encrypted = EncryptedData {
            nonce: stored.nonce.clone(),
            ciphertext: stored.ciphertext.clone(),
        };
        self.decrypt_string(&encrypted)
    }
}

/// Encrypted data container
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EncryptedData {
    pub nonce: Vec<u8>,
    pub ciphertext: Vec<u8>,
}

/// Stored secret with metadata
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct StoredSecret {
    pub key: String,
    pub nonce: Vec<u8>,
    pub ciphertext: Vec<u8>,
    pub created_at: chrono::DateTime<chrono::Utc>,
}

/// Ed25519 keypair
#[derive(Debug, Clone)]
pub struct Ed25519Keypair {
    pub signing_key: SecretBox<[u8; 32]>,
    pub verifying_key: [u8; 32],
}

impl Ed25519Keypair {
    /// Get verifying key as base64
    pub fn verifying_key_b64(&self) -> String {
        base64::encode(self.verifying_key)
    }

    /// Get signing key as base64 (careful!)
    pub fn signing_key_b64(&self) -> String {
        base64::encode(self.signing_key.expose_secret())
    }
}

/// X25519 keypair
#[derive(Debug, Clone)]
pub struct X25519Keypair {
    pub static_secret: SecretBox<[u8; 32]>,
    pub public_key: [u8; 32],
}

impl X25519Keypair {
    /// Get public key as base64
    pub fn public_key_b64(&self) -> String {
        base64::encode(self.public_key)
    }

    /// Get static secret as base64 (careful!)
    pub fn static_secret_b64(&self) -> String {
        base64::encode(self.static_secret.expose_secret())
    }
}

/// Password hashing parameters for storage
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PasswordHashParams {
    pub algorithm: String,
    pub version: u32,
    pub memory_kib: u32,
    pub time_cost: u32,
    pub parallelism: u32,
    pub salt: String,
    pub hash: String,
}

impl Default for PasswordHashParams {
    fn default() -> Self {
        Self {
            algorithm: "argon2id".to_string(),
            version: 0x13,
            memory_kib: 65536,
            time_cost: 3,
            parallelism: 4,
            salt: String::new(),
            hash: String::new(),
        }
    }
}

/// Secure string that zeroizes on drop
#[derive(Clone)]
pub struct SecureString(SecretString);

impl SecureString {
    pub fn new(s: String) -> Self {
        Self(SecretString::new(s))
    }

    pub fn expose(&self) -> &str {
        self.0.expose_secret()
    }

    pub fn as_bytes(&self) -> &[u8] {
        self.0.expose_secret().as_bytes()
    }
}

impl Drop for SecureString {
    fn drop(&mut self) {
        // SecretString handles zeroization
    }
}

impl std::fmt::Debug for SecureString {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("SecureString(***REDACTED***)")
    }
}

impl std::fmt::Display for SecureString {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("***REDACTED***")
    }
}

impl PartialEq for SecureString {
    fn eq(&self, other: &Self) -> bool {
        self.0.expose_secret() == other.0.expose_secret()
    }
}

impl Eq for SecureString {}

impl From<String> for SecureString {
    fn from(s: String) -> Self {
        Self::new(s)
    }
}

impl From<&str> for SecureString {
    fn from(s: &str) -> Self {
        Self::new(s.to_string())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::config::CryptoConfig;

    #[test]
    fn test_encrypt_decrypt() {
        let config = CryptoConfig::default();
        let crypto = CryptoService::new(config).unwrap();
        crypto.generate_master_key().unwrap();

        let plaintext = "Hello, World! 🦀";
        let encrypted = crypto.encrypt_string(plaintext).unwrap();
        let decrypted = crypto.decrypt_string(&encrypted).unwrap();
        assert_eq!(plaintext, decrypted);
    }

    #[test]
    fn test_password_hash_verify() {
        let config = CryptoConfig::default();
        let crypto = CryptoService::new(config).unwrap();

        let password = "my_secure_password_123";
        let hash = crypto.hash_password(password).unwrap();
        assert!(crypto.verify_password(password, &hash).unwrap());
        assert!(!crypto.verify_password("wrong", &hash).unwrap());
    }

    #[test]
    fn test_ed25519_sign_verify() {
        let config = CryptoConfig::default();
        let crypto = CryptoService::new(config).unwrap();

        let keypair = crypto.generate_ed25519_keypair().unwrap();
        let data = b"test message";
        let signature = crypto
            .sign_ed25519(data, &keypair.signing_key.expose_secret())
            .unwrap();
        assert!(
            crypto
                .verify_ed25519(data, &signature, &keypair.verifying_key)
                .unwrap()
        );
    }

    #[test]
    fn test_x25519_exchange() {
        let config = CryptoConfig::default();
        let crypto = CryptoService::new(config).unwrap();

        let alice = crypto.generate_x25519_keypair().unwrap();
        let bob = crypto.generate_x25519_keypair().unwrap();

        let alice_shared = crypto
            .x25519_exchange(&alice.static_secret.expose_secret(), &bob.public_key)
            .unwrap();
        let bob_shared = crypto
            .x25519_exchange(&bob.static_secret.expose_secret(), &alice.public_key)
            .unwrap();
        assert_eq!(alice_shared, bob_shared);
    }

    #[test]
    fn test_token_generation() {
        let config = CryptoConfig::default();
        let crypto = CryptoService::new(config).unwrap();

        let token1 = crypto.generate_token(None);
        let token2 = crypto.generate_token(None);
        assert_ne!(token1, token2);
        assert!(!token1.is_empty());
    }

    #[test]
    fn test_api_key_generation() {
        let config = CryptoConfig::default();
        let crypto = CryptoService::new(config).unwrap();

        let key = crypto.generate_api_key("bit");
        assert!(key.starts_with("bit_"));
        assert_eq!(key.split('_').count(), 2);
    }
}
