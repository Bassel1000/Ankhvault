import React from 'react';
import { Search, LogOut, RefreshCw, ShieldCheck, ChevronDown } from 'lucide-react';
import ankhvaultLogo from '../assets/ankhvault-logo.png';
import { SecurityTelemetry } from './VaultSecurityModal';

interface TopBarProps {
  currentUsername: string;
  searchQuery: string;
  setSearchQuery: (query: string) => void;
  onLogout: () => void;
  onOpenAccountModal: () => void;
  onOpenUpdateModal?: () => void;
  onOpenSecurityModal?: () => void;
  securityTelemetry?: SecurityTelemetry;
}

export const TopBar: React.FC<TopBarProps> = ({
  currentUsername,
  searchQuery,
  setSearchQuery,
  onLogout,
  onOpenAccountModal,
  onOpenUpdateModal,
  onOpenSecurityModal,
  securityTelemetry,
}) => {
  const initials = currentUsername.trim().slice(0, 2).toUpperCase();

  return (
    <header
      style={{
        position: 'relative',
        zIndex: 50,
        padding: '12px 26px',
        display: 'flex',
        justifyContent: 'space-between',
        alignItems: 'center',
        gap: '20px',
        background: 'rgba(8, 11, 18, 0.84)',
        backdropFilter: 'blur(22px)',
        WebkitBackdropFilter: 'blur(22px)',
        borderBottom: '1px solid var(--border-stroke)',
        boxShadow: '0 4px 24px rgba(0, 0, 0, 0.35)',
      }}
    >
      {/* Brand Emblem */}
      <div style={{ display: 'flex', alignItems: 'center', gap: '12px', flexShrink: 0 }}>
        <div
          style={{
            width: '40px',
            height: '40px',
            borderRadius: '11px',
            background: 'radial-gradient(circle at 30% 30%, rgba(226, 185, 84, 0.22), rgba(10, 14, 22, 0.9))',
            border: '1px solid var(--border-active)',
            display: 'flex',
            alignItems: 'center',
            justifyContent: 'center',
            boxShadow: '0 0 18px rgba(226, 185, 84, 0.2)',
          }}
        >
          <img
            src={ankhvaultLogo}
            alt="Ankhvault Logo"
            style={{ width: '28px', height: '28px', objectFit: 'contain' }}
          />
        </div>
        <div>
          <div style={{ display: 'flex', alignItems: 'center', gap: '8px' }}>
            <h1
              style={{
                fontFamily: 'var(--font-cinzel)',
                color: 'var(--accent-gold)',
                fontSize: '1.25rem',
                fontWeight: 700,
                letterSpacing: '0.09em',
                lineHeight: 1.1,
              }}
            >
              ANKHVAULT
            </h1>
            <span
              style={{
                fontSize: '0.62rem',
                fontFamily: 'var(--font-mono)',
                fontWeight: 600,
                color: 'var(--accent-gold)',
                background: 'var(--accent-gold-soft)',
                border: '1px solid var(--border-stroke)',
                padding: '1px 6px',
                borderRadius: '5px',
                letterSpacing: '0.05em',
              }}
            >
              DUAT STUDIO
            </span>
          </div>
          <p style={{ color: 'var(--text-muted)', fontSize: '0.72rem', fontWeight: 500, marginTop: '2px' }}>
            Post-Quantum Gaming Launcher &amp; Store
          </p>
        </div>
      </div>

      {/* Center Live Catalog Search */}
      <div style={{ position: 'relative', flex: '1 1 320px', maxWidth: '420px' }}>
        <Search
          size={16}
          style={{
            position: 'absolute',
            left: '14px',
            top: '50%',
            transform: 'translateY(-50%)',
            color: 'var(--text-muted)',
            pointerEvents: 'none',
          }}
        />
        <input
          type="text"
          className="input-vault"
          placeholder="Search titles, genres, or studios..."
          value={searchQuery}
          onChange={(e) => setSearchQuery(e.target.value)}
          style={{
            padding: '9px 16px 9px 40px',
            borderRadius: '999px',
            fontSize: '0.85rem',
          }}
        />
      </div>

      {/* Right Action Cluster */}
      <div style={{ display: 'flex', alignItems: 'center', gap: '10px', flexShrink: 0 }}>
        {/* Live Post-Quantum Vault Pill */}
        {onOpenSecurityModal && (
          <button
            type="button"
            onClick={onOpenSecurityModal}
            className="pqc-pill"
            title="Inspect Post-Quantum Vault Cryptography (ML-KEM-768 + ML-DSA-65)"
          >
            <span className="pqc-dot" />
            <ShieldCheck size={14} />
            <span>
              {securityTelemetry?.kem_algorithm || 'ML-KEM-768'} &middot;{' '}
              {securityTelemetry?.dsa_algorithm || 'ML-DSA-65'}
            </span>
          </button>
        )}

        {/* Updates */}
        {onOpenUpdateModal && (
          <button
            type="button"
            onClick={onOpenUpdateModal}
            className="btn-outline"
            style={{ padding: '7px 12px', fontSize: '0.8rem' }}
            title="Check for Launcher Updates"
          >
            <RefreshCw size={14} />
            Updates
          </button>
        )}

        {/* User Profile Pill */}
        <button
          type="button"
          onClick={onOpenAccountModal}
          className="glass-panel-interactive"
          style={{
            padding: '5px 12px 5px 6px',
            borderRadius: '999px',
            background: 'rgba(20, 27, 41, 0.8)',
            border: '1px solid var(--border-stroke)',
            display: 'flex',
            alignItems: 'center',
            gap: '9px',
            cursor: 'pointer',
            color: 'var(--text-primary)',
          }}
          title="Manage Account & Vault Profile"
        >
          <span
            style={{
              width: '28px',
              height: '28px',
              borderRadius: '50%',
              background: 'linear-gradient(135deg, #f0cc6e 0%, #b28722 100%)',
              color: '#07090e',
              fontWeight: 800,
              fontSize: '0.72rem',
              display: 'inline-flex',
              alignItems: 'center',
              justifyContent: 'center',
              letterSpacing: '0.03em',
            }}
          >
            {initials}
          </span>
          <span style={{ fontWeight: 600, fontSize: '0.86rem' }}>{currentUsername}</span>
          <ChevronDown size={14} color="var(--text-muted)" />
        </button>

        {/* Logout */}
        <button
          type="button"
          className="btn-ghost"
          onClick={onLogout}
          style={{
            padding: '8px 10px',
            border: '1px solid var(--border-subtle)',
            color: 'var(--text-secondary)',
          }}
          title="Lock Vault & Sign Out"
        >
          <LogOut size={16} />
        </button>
      </div>
    </header>
  );
};
