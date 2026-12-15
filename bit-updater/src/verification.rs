//! Signature Verification

use anyhow::{Context, Result};
use minisign::{PublicKey, Signature, verify};
use std::path::Path;
use tracing::debug;

/// Signature verifier using minisign
pub struct SignatureVerifier {
    public_key: Option<PublicKey>,
    public_key_pem: Option<String>,
}

impl SignatureVerifier {
    /// Create new signature verifier
    pub fn new(public_key_pem: Option<String>) -> Result<Self> {
        let public_key = if let Some(pem) = &public_key_pem {
            Some(PublicKey::from_pem(pem).context("Invalid public key PEM")?)
        } else {
            None
        };

        Ok(Self {
            public_key,
            public_key_pem,
        })
    }

    /// Set public key from PEM
    pub fn set_public_key(&mut self, pem: &str) -> Result<()> {
        self.public_key = Some(PublicKey::from_pem(pem).context("Invalid public key PEM")?);
        self.public_key_pem = Some(pem.to_string());
        Ok(())
    }

    /// Verify release signature
    pub async fn verify(&self, release: &crate::github::Release, signature: &str) -> Result<bool> {
        let public_key = self
            .public_key
            .as_ref()
            .ok_or_else(|| anyhow::anyhow!("No public key configured"))?;

        // Create data to verify (version + asset names)
        let mut data = Vec::new();
        data.extend_from_slice(release.version.to_string().as_bytes());
        for asset in &release.assets {
            data.extend_from_slice(asset.name.as_bytes());
        }

        let sig = Signature::from_base64(signature).context("Invalid signature format")?;

        Ok(verify(public_key, &data, &sig).is_ok())
    }

    /// Verify file signature
    pub async fn verify_file(&self, file_path: &Path, signature_b64: &str) -> Result<bool> {
        let public_key = self
            .public_key
            .as_ref()
            .ok_or_else(|| anyhow::anyhow!("No public key configured"))?;

        let file_data = tokio::fs::read(file_path)
            .await
            .context("Failed to read file")?;
        let sig = Signature::from_base64(signature_b64).context("Invalid signature format")?;

        Ok(verify(public_key, &file_data, &sig).is_ok())
    }

    /// Verify detached signature file
    pub async fn verify_detached(&self, file_path: &Path, sig_path: &Path) -> Result<bool> {
        let public_key = self
            .public_key
            .as_ref()
            .ok_or_else(|| anyhow::anyhow!("No public key configured"))?;

        let file_data = tokio::fs::read(file_path)
            .await
            .context("Failed to read file")?;
        let sig_data = tokio::fs::read(sig_path)
            .await
            .context("Failed to read signature")?;
        let sig = Signature::from_bytes(&sig_data).context("Invalid signature format")?;

        Ok(verify(public_key, &file_data, &sig).is_ok())
    }

    /// Check if verifier is configured
    pub fn is_configured(&self) -> bool {
        self.public_key.is_some()
    }
}

/// Generate key pair for signing (for development)
pub fn generate_keypair() -> Result<(String, String)> {
    use minisign::{KeyPair, SecretKey};

    let keypair = KeyPair::generate()?;
    let public_key_pem = keypair.public_key().to_pem()?;
    let secret_key_pem = keypair.secret_key().to_pem()?;

    Ok((public_key_pem, secret_key_pem))
}

/// Sign data with secret key
pub fn sign_data(secret_key_pem: &str, data: &[u8]) -> Result<String> {
    let secret_key = SecretKey::from_pem(secret_key_pem).context("Invalid secret key")?;
    let signature = secret_key.sign(data);
    Ok(signature.to_base64())
}

/// Sign file
pub async fn sign_file(secret_key_pem: &str, file_path: &Path) -> Result<String> {
    let file_data = tokio::fs::read(file_path)
        .await
        .context("Failed to read file")?;
    sign_data(secret_key_pem, &file_data)
}

/// Sign file and write detached signature
pub async fn sign_file_detached(
    secret_key_pem: &str,
    file_path: &Path,
    sig_path: &Path,
) -> Result<()> {
    let signature = sign_file(secret_key_pem, file_path).await?;
    tokio::fs::write(sig_path, signature.as_bytes())
        .await
        .context("Failed to write signature")?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_keypair_generation() {
        let (pub_key, sec_key) = generate_keypair().unwrap();
        assert!(!pub_key.is_empty());
        assert!(!sec_key.is_empty());
        assert!(pub_key.contains("PUBLIC KEY"));
        assert!(sec_key.contains("SECRET KEY"));
    }

    #[test]
    fn test_sign_verify() {
        let (pub_key, sec_key) = generate_keypair().unwrap();
        let data = b"test data";

        let signature = sign_data(&sec_key, data).unwrap();

        let verifier = SignatureVerifier::new(Some(pub_key)).unwrap();
        let result = verifier.verify_raw(data, &signature).unwrap();
        assert!(result);
    }
}

impl SignatureVerifier {
    /// Verify raw data and signature (for testing)
    pub fn verify_raw(&self, data: &[u8], signature_b64: &str) -> Result<bool> {
        let public_key = self
            .public_key
            .as_ref()
            .ok_or_else(|| anyhow::anyhow!("No public key configured"))?;
        let sig = Signature::from_base64(signature_b64).context("Invalid signature format")?;
        Ok(verify(public_key, data, &sig).is_ok())
    }
}
