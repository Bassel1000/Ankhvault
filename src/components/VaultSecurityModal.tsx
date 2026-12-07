import React from 'react';
import { X, ShieldCheck, KeyRound, FileSignature, Cpu, CheckCircle2, Lock } from 'lucide-react';

export interface SecurityTelemetry {
  protocol_version: string;
  nist_level: string;
  kem_algorithm: string;
  dsa_algorithm: string;
  aead_algorithm: string;
  kdf_algorithm: string;
  kem_public_key_bytes: number;
  kem_ciphertext_bytes: number;
  dsa_public_key_bytes: number;
  dsa_signature_bytes: number;
  kem_fingerprint: string;
  dsa_fingerprint: string;
  last_signature_verified: boolean;
  legacy_aes_removed: boolean;
  legacy_sha2_removed: boolean;
}

export const DEFAULT_PQC_TELEMETRY: SecurityTelemetry = {
  protocol_version: 'Ankhvault PQC-v2',
  nist_level: 'NIST Level 3 (FIPS 203 & 204)',
  kem_algorithm: 'ML-KEM-768',
  dsa_algorithm: 'ML-DSA-65',
  aead_algorithm: 'ChaCha20-Poly1305',
  kdf_algorithm: 'SHAKE256-KDF (100k rounds)',
  kem_public_key_bytes: 1184,
  kem_ciphertext_bytes: 1088,
  dsa_public_key_bytes: 1952,
  dsa_signature_bytes: 3309,
  kem_fingerprint: '4F8A:2C91:E7B0:33D4',
  dsa_fingerprint: '9A12:7E05:C4F8:11B6',
  last_signature_verified: true,
  legacy_aes_removed: true,
  legacy_sha2_removed: true,
};

interface VaultSecurityModalProps {
  isOpen: boolean;
  onClose: () => void;
  telemetry: SecurityTelemetry;
}

export const VaultSecurityModal: React.FC<VaultSecurityModalProps> = ({
  isOpen,
  onClose,
  telemetry,
}) => {
  if (!isOpen) return null;

  return (
    <div className="modal-backdrop" onClick={onClose}>
      <div
        className="glass-panel animate-fade-in"
        onClick={(e) => e.stopPropagation()}
        style={{
          width: '100%',
          maxWidth: '620px',
          padding: '32px',
          position: 'relative',
          border: '1px solid var(--border-active)',
        }}
      >
        <button
          onClick={onClose}
          className="btn-ghost"
          style={{ position: 'absolute', right: '18px', top: '18px', padding: '6px' }}
          aria-label="Close security modal"
        >
          <X size={20} />
        </button>

        {/* Header */}
        <div style={{ display: 'flex', alignItems: 'center', gap: '14px', marginBottom: '22px' }}>
          <div
            style={{
              width: '48px',
              height: '48px',
              borderRadius: '14px',
              background: 'linear-gradient(135deg, rgba(16, 185, 129, 0.2) 0%, rgba(26, 178, 192, 0.2) 100%)',
              border: '1px solid rgba(26, 178, 192, 0.45)',
              display: 'flex',
              alignItems: 'center',
              justifyContent: 'center',
              color: '#7ee8d6',
              flexShrink: 0,
            }}
          >
            <ShieldCheck size={26} />
          </div>
          <div>
            <div style={{ display: 'flex', alignItems: 'center', gap: '10px' }}>
              <h2
                style={{
                  fontFamily: 'var(--font-cinzel)',
                  color: 'var(--accent-gold)',
                  fontSize: '1.35rem',
                  fontWeight: 700,
                  letterSpacing: '0.04em',
                }}
              >
                POST-QUANTUM VAULT SECURITY
              </h2>
            </div>
            <p style={{ color: 'var(--text-secondary)', fontSize: '0.82rem', marginTop: '2px' }}>
              {telemetry.protocol_version} &bull; {telemetry.nist_level}
            </p>
          </div>
        </div>

        {/* Status Banner */}
        <div
          style={{
            display: 'flex',
            alignItems: 'center',
            justifyContent: 'space-between',
            padding: '12px 16px',
            borderRadius: '12px',
            background: 'rgba(16, 185, 129, 0.1)',
            border: '1px solid rgba(16, 185, 129, 0.35)',
            marginBottom: '20px',
          }}
        >
          <div style={{ display: 'flex', alignItems: 'center', gap: '10px' }}>
            <span className="pqc-dot" />
            <span style={{ color: '#a7f3d0', fontWeight: 600, fontSize: '0.86rem' }}>
              {telemetry.last_signature_verified
                ? 'ML-DSA-65 Vault Envelope & Identity Signatures Verified'
                : 'Post-Quantum Vault Active'}
            </span>
          </div>
          <span
            style={{
              fontFamily: 'var(--font-mono)',
              fontSize: '0.72rem',
              color: '#6ee7b7',
              fontWeight: 600,
              letterSpacing: '0.04em',
            }}
          >
            QUANTUM-SAFE
          </span>
        </div>

        {/* Two-Column Algorithm Cards */}
        <div style={{ display: 'grid', gridTemplateColumns: '1fr 1fr', gap: '14px', marginBottom: '16px' }}>
          {/* ML-KEM-768 Card */}
          <div
            style={{
              padding: '18px',
              borderRadius: '14px',
              background: 'rgba(8, 12, 20, 0.72)',
              border: '1px solid var(--border-stroke)',
            }}
          >
            <div style={{ display: 'flex', alignItems: 'center', gap: '8px', marginBottom: '10px' }}>
              <KeyRound size={16} color="var(--accent-gold)" />
              <span style={{ color: 'var(--accent-gold)', fontWeight: 700, fontSize: '0.9rem' }}>
                {telemetry.kem_algorithm}
              </span>
              <span
                style={{
                  marginLeft: 'auto',
                  fontSize: '0.68rem',
                  fontFamily: 'var(--font-mono)',
                  color: 'var(--text-muted)',
                }}
              >
                FIPS 203
              </span>
            </div>
            <p style={{ color: 'var(--text-secondary)', fontSize: '0.78rem', lineHeight: 1.45, marginBottom: '12px' }}>
              Module-Lattice Key Encapsulation generates a fresh quantum-resistant 256-bit secret on every vault write.
            </p>
            <div style={{ display: 'flex', flexDirection: 'column', gap: '6px', fontSize: '0.74rem', fontFamily: 'var(--font-mono)' }}>
              <div style={{ display: 'flex', justifyContent: 'space-between', color: 'var(--text-muted)' }}>
                <span>Public Key:</span>
                <span style={{ color: 'var(--text-primary)' }}>{telemetry.kem_public_key_bytes.toLocaleString()} B</span>
              </div>
              <div style={{ display: 'flex', justifyContent: 'space-between', color: 'var(--text-muted)' }}>
                <span>Ciphertext:</span>
                <span style={{ color: 'var(--text-primary)' }}>{telemetry.kem_ciphertext_bytes.toLocaleString()} B</span>
              </div>
              <div style={{ display: 'flex', justifyContent: 'space-between', color: 'var(--text-muted)' }}>
                <span>SHA3-256 ID:</span>
                <span style={{ color: 'var(--accent-turquoise)' }}>{telemetry.kem_fingerprint}</span>
              </div>
            </div>
          </div>

          {/* ML-DSA-65 Card */}
          <div
            style={{
              padding: '18px',
              borderRadius: '14px',
              background: 'rgba(8, 12, 20, 0.72)',
              border: '1px solid var(--border-stroke)',
            }}
          >
            <div style={{ display: 'flex', alignItems: 'center', gap: '8px', marginBottom: '10px' }}>
              <FileSignature size={16} color="var(--accent-turquoise)" />
              <span style={{ color: 'var(--accent-turquoise)', fontWeight: 700, fontSize: '0.9rem' }}>
                {telemetry.dsa_algorithm}
              </span>
              <span
                style={{
                  marginLeft: 'auto',
                  fontSize: '0.68rem',
                  fontFamily: 'var(--font-mono)',
                  color: 'var(--text-muted)',
                }}
              >
                FIPS 204
              </span>
            </div>
            <p style={{ color: 'var(--text-secondary)', fontSize: '0.78rem', lineHeight: 1.45, marginBottom: '12px' }}>
              Module-Lattice Digital Signatures authenticate both the encrypted vault envelope and every user credential record.
            </p>
            <div style={{ display: 'flex', flexDirection: 'column', gap: '6px', fontSize: '0.74rem', fontFamily: 'var(--font-mono)' }}>
              <div style={{ display: 'flex', justifyContent: 'space-between', color: 'var(--text-muted)' }}>
                <span>Public Key:</span>
                <span style={{ color: 'var(--text-primary)' }}>{telemetry.dsa_public_key_bytes.toLocaleString()} B</span>
              </div>
              <div style={{ display: 'flex', justifyContent: 'space-between', color: 'var(--text-muted)' }}>
                <span>Signature:</span>
                <span style={{ color: 'var(--text-primary)' }}>{telemetry.dsa_signature_bytes.toLocaleString()} B</span>
              </div>
              <div style={{ display: 'flex', justifyContent: 'space-between', color: 'var(--text-muted)' }}>
                <span>SHA3-256 ID:</span>
                <span style={{ color: 'var(--accent-gold)' }}>{telemetry.dsa_fingerprint}</span>
              </div>
            </div>
          </div>
        </div>

        {/* Supporting Primitives & Legacy Retirement */}
        <div
          style={{
            padding: '16px 18px',
            borderRadius: '14px',
            background: 'rgba(13, 18, 28, 0.7)',
            border: '1px solid var(--border-subtle)',
            display: 'flex',
            flexDirection: 'column',
            gap: '10px',
          }}
        >
          <div style={{ display: 'flex', justifyContent: 'space-between', alignItems: 'center', fontSize: '0.8rem' }}>
            <span style={{ display: 'flex', alignItems: 'center', gap: '8px', color: 'var(--text-secondary)' }}>
              <Lock size={14} color="var(--accent-gold)" />
              Payload Authenticated Encryption
            </span>
            <span style={{ fontFamily: 'var(--font-mono)', color: 'var(--text-primary)', fontWeight: 600 }}>
              {telemetry.aead_algorithm}
            </span>
          </div>
          <div style={{ display: 'flex', justifyContent: 'space-between', alignItems: 'center', fontSize: '0.8rem' }}>
            <span style={{ display: 'flex', alignItems: 'center', gap: '8px', color: 'var(--text-secondary)' }}>
              <Cpu size={14} color="var(--accent-turquoise)" />
              Credential Key Derivation
            </span>
            <span style={{ fontFamily: 'var(--font-mono)', color: 'var(--text-primary)', fontWeight: 600 }}>
              {telemetry.kdf_algorithm}
            </span>
          </div>
          <div
            style={{
              display: 'flex',
              gap: '16px',
              paddingTop: '10px',
              borderTop: '1px solid var(--border-subtle)',
              fontSize: '0.76rem',
              color: '#a7f3d0',
            }}
          >
            <span style={{ display: 'inline-flex', alignItems: 'center', gap: '6px' }}>
              <CheckCircle2 size={14} color="var(--accent-emerald)" />
              Legacy AES-256-GCM Removed
            </span>
            <span style={{ display: 'inline-flex', alignItems: 'center', gap: '6px' }}>
              <CheckCircle2 size={14} color="var(--accent-emerald)" />
              Legacy SHA-256 Removed
            </span>
          </div>
        </div>
      </div>
    </div>
  );
};
