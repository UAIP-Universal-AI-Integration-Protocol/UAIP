//! X.509 Certificate Management
//!
//! This module handles X.509 certificates for device authentication.

use chrono::{DateTime, Utc};
use ring::{digest, signature};
use std::collections::HashSet;
use uaip_core::error::{Result, UaipError};
use x509_parser::prelude::*;

/// Certificate information extracted from X.509
#[derive(Debug, Clone)]
pub struct CertificateInfo {
    /// Subject common name (CN)
    pub common_name: String,
    /// Subject organization (O)
    pub organization: Option<String>,
    /// Serial number
    pub serial_number: String,
    /// Issuer common name
    pub issuer_cn: String,
    /// Not valid before
    pub not_before: DateTime<Utc>,
    /// Not valid after
    pub not_after: DateTime<Utc>,
    /// Public key (PEM format)
    pub public_key: Vec<u8>,
    /// Public key algorithm OID
    pub public_key_algorithm: String,
    /// Public key curve OID (for EC keys)
    pub public_key_curve: Option<String>,
    /// Fingerprint (SHA-256)
    pub fingerprint: String,
}

/// Certificate validator
pub struct CertificateValidator {
    /// Trusted CA certificates (fingerprints)
    trusted_cas: HashSet<String>,
    /// Revoked certificate serial numbers
    revoked_serials: HashSet<String>,
}

impl CertificateValidator {
    /// Create a new certificate validator
    pub fn new() -> Self {
        Self {
            trusted_cas: HashSet::new(),
            revoked_serials: HashSet::new(),
        }
    }

    /// Add a trusted CA certificate fingerprint
    pub fn add_trusted_ca(&mut self, fingerprint: String) {
        self.trusted_cas.insert(fingerprint);
    }

    /// Revoke a certificate by serial number
    pub fn revoke_certificate(&mut self, serial: String) {
        self.revoked_serials.insert(serial);
    }

    /// Parse a PEM-encoded certificate
    pub fn parse_certificate(&self, pem_data: &str) -> Result<CertificateInfo> {
        // Parse PEM and decode DER bytes
        let pem_data = pem_data.trim();
        let (_, pem) = x509_parser::pem::parse_x509_pem(pem_data.as_bytes()).map_err(|e| {
            UaipError::CertificateError(format!("Failed to parse PEM certificate: {}", e))
        })?;
        let cert_data = pem.contents;

        // Parse the X.509 certificate
        let (_, cert) = X509Certificate::from_der(&cert_data).map_err(|e| {
            UaipError::CertificateError(format!("Failed to parse certificate: {}", e))
        })?;

        // Extract subject CN
        let common_name = cert
            .subject()
            .iter_common_name()
            .next()
            .and_then(|cn| cn.as_str().ok())
            .ok_or_else(|| UaipError::CertificateError("No common name found".to_string()))?
            .to_string();

        // Extract organization
        let organization = cert
            .subject()
            .iter_organization()
            .next()
            .and_then(|o| o.as_str().ok())
            .map(String::from);

        // Extract issuer CN
        let issuer_cn = cert
            .issuer()
            .iter_common_name()
            .next()
            .and_then(|cn| cn.as_str().ok())
            .unwrap_or("Unknown")
            .to_string();

        // Get validity period
        let not_before = cert.validity().not_before.timestamp();
        let not_after = cert.validity().not_after.timestamp();

        // Extract serial number
        let serial_number = cert.serial.to_str_radix(16).to_uppercase();

        // Extract key material + metadata used by challenge verification
        let public_key = cert.public_key().subject_public_key.data.to_vec();
        let public_key_algorithm = cert.public_key().algorithm.algorithm.to_id_string();
        let public_key_curve = cert
            .public_key()
            .algorithm
            .parameters
            .as_ref()
            .and_then(|params| params.as_oid().ok().map(|oid| oid.to_id_string()));

        // SHA-256 certificate fingerprint
        let fingerprint = format!(
            "SHA256:{}",
            Self::to_hex(digest::digest(&digest::SHA256, &cert_data).as_ref())
        );

        let not_before = DateTime::from_timestamp(not_before, 0).ok_or_else(|| {
            UaipError::CertificateError("Invalid not_before timestamp in certificate".to_string())
        })?;
        let not_after = DateTime::from_timestamp(not_after, 0).ok_or_else(|| {
            UaipError::CertificateError("Invalid not_after timestamp in certificate".to_string())
        })?;

        Ok(CertificateInfo {
            common_name,
            organization,
            serial_number,
            issuer_cn,
            not_before,
            not_after,
            public_key,
            public_key_algorithm,
            public_key_curve,
            fingerprint,
        })
    }

    /// Validate a certificate
    pub fn validate(&self, cert_info: &CertificateInfo) -> Result<()> {
        let now = Utc::now();

        // Check if certificate is revoked
        if self.revoked_serials.contains(&cert_info.serial_number) {
            return Err(UaipError::CertificateError(
                "Certificate has been revoked".to_string(),
            ));
        }

        // Check validity period
        if now < cert_info.not_before {
            return Err(UaipError::CertificateError(
                "Certificate not yet valid".to_string(),
            ));
        }

        if now > cert_info.not_after {
            return Err(UaipError::CertificateError(
                "Certificate has expired".to_string(),
            ));
        }

        // In production, verify certificate chain against trusted CAs
        // For now, we'll accept all non-revoked, non-expired certificates

        Ok(())
    }

    /// Verify certificate challenge (for device authentication)
    pub fn verify_challenge(
        &self,
        cert_info: &CertificateInfo,
        challenge: &[u8],
        signature_bytes: &[u8],
    ) -> Result<bool> {
        self.validate(cert_info)?;

        if challenge.is_empty() {
            return Err(UaipError::InvalidParameter(
                "Challenge cannot be empty".to_string(),
            ));
        }

        if signature_bytes.is_empty() {
            return Err(UaipError::InvalidParameter(
                "Signature cannot be empty".to_string(),
            ));
        }

        let verification_result = match cert_info.public_key_algorithm.as_str() {
            // Ed25519
            "1.3.101.112" => {
                signature::UnparsedPublicKey::new(&signature::ED25519, &cert_info.public_key)
                    .verify(challenge, signature_bytes)
            }
            // EC public key (support P-256)
            "1.2.840.10045.2.1" => match cert_info.public_key_curve.as_deref() {
                Some("1.2.840.10045.3.1.7") => signature::UnparsedPublicKey::new(
                    &signature::ECDSA_P256_SHA256_ASN1,
                    &cert_info.public_key,
                )
                .verify(challenge, signature_bytes),
                Some(curve) => {
                    return Err(UaipError::CertificateError(format!(
                        "Unsupported EC curve: {}",
                        curve
                    )))
                }
                None => {
                    return Err(UaipError::CertificateError(
                        "Missing EC curve parameters".to_string(),
                    ))
                }
            },
            // RSA
            "1.2.840.113549.1.1.1" => signature::UnparsedPublicKey::new(
                &signature::RSA_PKCS1_2048_8192_SHA256,
                &cert_info.public_key,
            )
            .verify(challenge, signature_bytes),
            other => {
                return Err(UaipError::CertificateError(format!(
                    "Unsupported public key algorithm: {}",
                    other
                )))
            }
        };

        Ok(verification_result.is_ok())
    }

    fn to_hex(bytes: &[u8]) -> String {
        let mut out = String::with_capacity(bytes.len() * 2);
        for b in bytes {
            out.push_str(&format!("{:02X}", b));
        }
        out
    }
}

impl Default for CertificateValidator {
    fn default() -> Self {
        Self::new()
    }
}

/// Challenge-response data for device authentication
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct ChallengeRequest {
    /// Device ID
    pub device_id: String,
    /// Certificate (PEM format)
    pub certificate: String,
}

/// Challenge response
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct ChallengeResponse {
    /// Challenge nonce
    pub challenge: String,
    /// Expiry timestamp
    pub expires_at: DateTime<Utc>,
}

impl ChallengeResponse {
    /// Create a new challenge
    pub fn new(challenge: String, ttl_seconds: i64) -> Self {
        Self {
            challenge,
            expires_at: Utc::now() + chrono::Duration::seconds(ttl_seconds),
        }
    }

    /// Check if challenge has expired
    pub fn is_expired(&self) -> bool {
        Utc::now() > self.expires_at
    }
}

/// Challenge verification request
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct ChallengeVerification {
    /// Device ID
    pub device_id: String,
    /// Challenge nonce
    pub challenge: String,
    /// Signature (base64 encoded)
    pub signature: String,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_certificate_validator_creation() {
        let validator = CertificateValidator::new();
        assert_eq!(validator.trusted_cas.len(), 0);
        assert_eq!(validator.revoked_serials.len(), 0);
    }

    #[test]
    fn test_add_trusted_ca() {
        let mut validator = CertificateValidator::new();
        validator.add_trusted_ca("SHA256:ABCD1234".to_string());
        assert!(validator.trusted_cas.contains("SHA256:ABCD1234"));
    }

    #[test]
    fn test_revoke_certificate() {
        let mut validator = CertificateValidator::new();
        validator.revoke_certificate("123456".to_string());
        assert!(validator.revoked_serials.contains("123456"));
    }

    #[test]
    fn test_challenge_response_creation() {
        let challenge = ChallengeResponse::new("random_challenge_123".to_string(), 300);
        assert_eq!(challenge.challenge, "random_challenge_123");
        assert!(!challenge.is_expired());
    }

    #[test]
    fn test_challenge_expiry() {
        let challenge = ChallengeResponse::new("test".to_string(), -10);
        assert!(challenge.is_expired());
    }

    #[test]
    fn test_verify_challenge_empty_values() {
        let validator = CertificateValidator::new();
        let cert = CertificateInfo {
            common_name: "test-device".to_string(),
            organization: None,
            serial_number: "1".to_string(),
            issuer_cn: "test-ca".to_string(),
            not_before: Utc::now() - chrono::Duration::minutes(1),
            not_after: Utc::now() + chrono::Duration::minutes(1),
            public_key: vec![0u8; 32],
            public_key_algorithm: "1.3.101.112".to_string(),
            public_key_curve: None,
            fingerprint: "SHA256:ABCD".to_string(),
        };

        assert!(validator.verify_challenge(&cert, &[], &[1, 2, 3]).is_err());
        assert!(validator.verify_challenge(&cert, b"nonce", &[]).is_err());
    }

    // Note: Full X.509 parsing tests would require actual certificate files
    // In production, add integration tests with real certificates
}
