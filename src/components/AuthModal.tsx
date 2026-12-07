import React, { useState } from 'react';
import { Lock, User, Mail, ShieldAlert, ShieldCheck } from 'lucide-react';
import ankhvaultLogo from '../assets/ankhvault-logo.png';

interface AuthModalProps {
  isOpen: boolean;
  onLoginSuccess: (username: string) => void;
  onAuthenticate: (username: string, password: string) => Promise<boolean>;
  onRegister: (username: string, email: string, password: string) => Promise<boolean>;
}

export const AuthModal: React.FC<AuthModalProps> = ({
  isOpen,
  onLoginSuccess,
  onAuthenticate,
  onRegister,
}) => {
  const [isRegisterMode, setIsRegisterMode] = useState(false);
  const [username, setUsername] = useState('');
  const [email, setEmail] = useState('');
  const [password, setPassword] = useState('');
  const [errorMsg, setErrorMsg] = useState('');
  const [loading, setLoading] = useState(false);

  if (!isOpen) return null;

  const handleSubmit = async (e: React.FormEvent) => {
    e.preventDefault();
    if (!username.trim() || !password.trim()) {
      setErrorMsg('Please fill in all required fields');
      return;
    }

    setErrorMsg('');
    setLoading(true);

    try {
      if (isRegisterMode) {
        if (!email.trim()) {
          setErrorMsg('Please enter your email address');
          setLoading(false);
          return;
        }
        const success = await onRegister(username.trim(), email.trim(), password);
        if (success) {
          onLoginSuccess(username.trim());
        } else {
          setErrorMsg('Username already exists or registration failed');
        }
      } else {
        const success = await onAuthenticate(username.trim(), password);
        if (success) {
          onLoginSuccess(username.trim());
        } else {
          setErrorMsg('Invalid username or password');
        }
      }
    } catch (err: any) {
      setErrorMsg(err?.toString() || 'Authentication error');
    } finally {
      setLoading(false);
    }
  };

  return (
    <div className="modal-backdrop">
      <div
        className="glass-panel animate-fade-in"
        style={{
          width: '100%',
          maxWidth: '440px',
          padding: '38px 36px 32px 36px',
          border: '1px solid var(--border-active)',
          boxShadow:
            'inset 0 1px 0 rgba(255, 255, 255, 0.08), 0 24px 64px rgba(0, 0, 0, 0.72), 0 0 48px rgba(226, 185, 84, 0.12)',
        }}
      >
        {/* Brand Emblem */}
        <div style={{ textAlign: 'center', marginBottom: '26px' }}>
          <div
            style={{
              width: '72px',
              height: '72px',
              borderRadius: '20px',
              background: 'radial-gradient(circle at 30% 25%, rgba(226, 185, 84, 0.25), rgba(10, 14, 24, 0.92))',
              border: '1px solid var(--border-active)',
              display: 'flex',
              alignItems: 'center',
              justifyContent: 'center',
              margin: '0 auto 16px auto',
              boxShadow: '0 0 28px rgba(226, 185, 84, 0.25)',
            }}
          >
            <img
              src={ankhvaultLogo}
              alt="Ankhvault Logo"
              style={{ width: '48px', height: '48px', objectFit: 'contain' }}
            />
          </div>

          <h2
            style={{
              fontFamily: 'var(--font-cinzel)',
              color: 'var(--accent-gold)',
              fontSize: '1.55rem',
              fontWeight: 700,
              letterSpacing: '0.06em',
            }}
          >
            {isRegisterMode ? 'CREATE VAULT KEY' : 'ANKHVAULT ACCESS'}
          </h2>
          <p style={{ color: 'var(--text-secondary)', fontSize: '0.82rem', marginTop: '5px' }}>
            Post-Quantum Encrypted Gaming Gateway &bull; Duat Studio
          </p>
        </div>

        <form onSubmit={handleSubmit} style={{ display: 'flex', flexDirection: 'column', gap: '16px' }}>
          <div>
            <label style={{ display: 'block', color: 'var(--text-secondary)', fontSize: '0.78rem', fontWeight: 600, marginBottom: '6px' }}>
              Username
            </label>
            <div style={{ position: 'relative' }}>
              <User size={15} style={{ position: 'absolute', left: '13px', top: '50%', transform: 'translateY(-50%)', color: 'var(--text-muted)' }} />
              <input
                type="text"
                className="input-vault"
                placeholder="Enter username"
                value={username}
                onChange={(e) => setUsername(e.target.value)}
                style={{ paddingLeft: '38px' }}
              />
            </div>
          </div>

          {isRegisterMode && (
            <div>
              <label style={{ display: 'block', color: 'var(--text-secondary)', fontSize: '0.78rem', fontWeight: 600, marginBottom: '6px' }}>
                Email Address
              </label>
              <div style={{ position: 'relative' }}>
                <Mail size={15} style={{ position: 'absolute', left: '13px', top: '50%', transform: 'translateY(-50%)', color: 'var(--text-muted)' }} />
                <input
                  type="email"
                  className="input-vault"
                  placeholder="Enter email"
                  value={email}
                  onChange={(e) => setEmail(e.target.value)}
                  style={{ paddingLeft: '38px' }}
                />
              </div>
            </div>
          )}

          <div>
            <label style={{ display: 'block', color: 'var(--text-secondary)', fontSize: '0.78rem', fontWeight: 600, marginBottom: '6px' }}>
              Password
            </label>
            <div style={{ position: 'relative' }}>
              <Lock size={15} style={{ position: 'absolute', left: '13px', top: '50%', transform: 'translateY(-50%)', color: 'var(--text-muted)' }} />
              <input
                type="password"
                className="input-vault"
                placeholder="Enter password"
                value={password}
                onChange={(e) => setPassword(e.target.value)}
                style={{ paddingLeft: '38px' }}
              />
            </div>
          </div>

          {errorMsg && (
            <div
              style={{
                display: 'flex',
                alignItems: 'center',
                gap: '8px',
                padding: '10px 12px',
                borderRadius: '10px',
                background: 'var(--accent-danger-soft)',
                border: '1px solid rgba(239, 68, 68, 0.35)',
                color: '#fca5a5',
                fontSize: '0.82rem',
              }}
            >
              <ShieldAlert size={16} style={{ flexShrink: 0 }} />
              <span>{errorMsg}</span>
            </div>
          )}

          <button
            className="btn-gold"
            type="submit"
            disabled={loading}
            style={{ width: '100%', padding: '12px', marginTop: '6px', fontSize: '0.94rem' }}
          >
            {loading ? 'Verifying Vault...' : isRegisterMode ? 'Forge Vault Account' : 'Unlock Ankhvault'}
          </button>
        </form>

        <div style={{ textAlign: 'center', marginTop: '18px', fontSize: '0.82rem', color: 'var(--text-muted)' }}>
          {isRegisterMode ? 'Already have a vault account?' : "Don't have a vault account?"}{' '}
          <button
            type="button"
            onClick={() => {
              setIsRegisterMode(!isRegisterMode);
              setErrorMsg('');
            }}
            style={{
              background: 'none',
              border: 'none',
              color: 'var(--accent-gold)',
              fontWeight: 700,
              cursor: 'pointer',
              textDecoration: 'underline',
            }}
          >
            {isRegisterMode ? 'Sign In' : 'Register Now'}
          </button>
        </div>

        {/* Post-Quantum Security Footer Badge */}
        <div
          style={{
            marginTop: '22px',
            paddingTop: '16px',
            borderTop: '1px solid var(--border-subtle)',
            display: 'flex',
            alignItems: 'center',
            justifyContent: 'center',
            gap: '8px',
            fontSize: '0.72rem',
            fontFamily: 'var(--font-mono)',
            color: '#7ee8d6',
          }}
        >
          <ShieldCheck size={14} color="var(--accent-emerald)" />
          <span>NIST FIPS 203 ML-KEM-768 &middot; FIPS 204 ML-DSA-65</span>
        </div>
      </div>
    </div>
  );
};
