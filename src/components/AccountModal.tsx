import React, { useState } from 'react';
import { X, User, KeyRound, Trash2, ShieldAlert, CheckCircle2, Loader2, Edit3, ShieldCheck } from 'lucide-react';
import ankhvaultLogo from '../assets/ankhvault-logo.png';

interface AccountModalProps {
  isOpen: boolean;
  onClose: () => void;
  currentUsername: string;
  onChangeUsername: (newUsername: string) => Promise<{ success: boolean; message: string }>;
  onChangePassword: (newPassword: string) => Promise<{ success: boolean; message: string }>;
  onDeleteAccount: () => Promise<void>;
}

export const AccountModal: React.FC<AccountModalProps> = ({
  isOpen,
  onClose,
  currentUsername,
  onChangeUsername,
  onChangePassword,
  onDeleteAccount,
}) => {
  const [activeTab, setActiveTab] = useState<'profile' | 'password' | 'danger'>('profile');
  const [newUsername, setNewUsername] = useState(currentUsername);
  const [newPassword, setNewPassword] = useState('');
  const [confirmPassword, setConfirmPassword] = useState('');

  const [loading, setLoading] = useState(false);
  const [msg, setMsg] = useState<{ text: string; type: 'error' | 'success' } | null>(null);
  const [showConfirmDelete, setShowConfirmDelete] = useState(false);

  if (!isOpen) return null;

  const handleUpdateUsername = async (e: React.FormEvent) => {
    e.preventDefault();
    if (!newUsername.trim() || newUsername.trim() === currentUsername) {
      setMsg({ text: 'Please enter a new username', type: 'error' });
      return;
    }

    setLoading(true);
    setMsg(null);

    try {
      const res = await onChangeUsername(newUsername.trim());
      if (res.success) {
        setMsg({ text: 'Username updated and re-signed with ML-DSA-65!', type: 'success' });
      } else {
        setMsg({ text: res.message || 'Username already taken', type: 'error' });
      }
    } catch (err: any) {
      setMsg({ text: err?.toString() || 'Error updating username', type: 'error' });
    } finally {
      setLoading(false);
    }
  };

  const handleUpdatePassword = async (e: React.FormEvent) => {
    e.preventDefault();
    if (!newPassword || newPassword.length < 4) {
      setMsg({ text: 'Password must be at least 4 characters', type: 'error' });
      return;
    }
    if (newPassword !== confirmPassword) {
      setMsg({ text: 'Passwords do not match', type: 'error' });
      return;
    }

    setLoading(true);
    setMsg(null);

    try {
      const res = await onChangePassword(newPassword);
      if (res.success) {
        setMsg({ text: 'Password updated & re-sealed with ML-KEM-768!', type: 'success' });
        setNewPassword('');
        setConfirmPassword('');
      } else {
        setMsg({ text: res.message || 'Failed to update password', type: 'error' });
      }
    } catch (err: any) {
      setMsg({ text: err?.toString() || 'Error changing password', type: 'error' });
    } finally {
      setLoading(false);
    }
  };

  const handleDelete = async () => {
    setLoading(true);
    try {
      await onDeleteAccount();
      onClose();
    } catch {
      setMsg({ text: 'Failed to delete account', type: 'error' });
      setLoading(false);
    }
  };

  return (
    <div className="modal-backdrop" onClick={onClose}>
      <div
        className="glass-panel animate-fade-in"
        onClick={(e) => e.stopPropagation()}
        style={{
          width: '100%',
          maxWidth: '500px',
          padding: '32px',
          position: 'relative',
          border: '1px solid var(--border-active)',
        }}
      >
        <button
          type="button"
          onClick={onClose}
          className="btn-ghost"
          style={{ position: 'absolute', right: '18px', top: '18px', padding: '6px' }}
        >
          <X size={20} />
        </button>

        {/* Modal Header */}
        <div style={{ display: 'flex', alignItems: 'center', gap: '14px', marginBottom: '22px' }}>
          <div
            style={{
              width: '48px',
              height: '48px',
              borderRadius: '14px',
              background: 'var(--accent-gold-soft)',
              border: '1px solid var(--border-active)',
              display: 'flex',
              alignItems: 'center',
              justifyContent: 'center',
            }}
          >
            <img src={ankhvaultLogo} alt="Ankhvault Logo" style={{ width: '32px', height: '32px', objectFit: 'contain' }} />
          </div>
          <div>
            <h2 style={{ fontFamily: 'var(--font-cinzel)', color: 'var(--accent-gold)', fontSize: '1.35rem', fontWeight: 700 }}>
              ACCOUNT MANAGEMENT
            </h2>
            <p style={{ color: 'var(--text-muted)', fontSize: '0.8rem' }}>
              Vault Identity &amp; Cloud Sync Settings
            </p>
          </div>
        </div>

        {/* Settings Tab Selector */}
        <div style={{ display: 'flex', gap: '8px', marginBottom: '22px', borderBottom: '1px solid var(--border-subtle)', paddingBottom: '14px' }}>
          <button
            type="button"
            className={`filter-pill ${activeTab === 'profile' ? 'active' : ''}`}
            onClick={() => {
              setActiveTab('profile');
              setMsg(null);
            }}
            style={{ display: 'inline-flex', alignItems: 'center', gap: '6px' }}
          >
            <User size={14} />
            Profile
          </button>

          <button
            type="button"
            className={`filter-pill ${activeTab === 'password' ? 'active' : ''}`}
            onClick={() => {
              setActiveTab('password');
              setMsg(null);
            }}
            style={{ display: 'inline-flex', alignItems: 'center', gap: '6px' }}
          >
            <KeyRound size={14} />
            Password
          </button>

          <button
            type="button"
            onClick={() => {
              setActiveTab('danger');
              setMsg(null);
            }}
            style={{
              padding: '7px 14px',
              borderRadius: '999px',
              border: activeTab === 'danger' ? '1px solid #ef4444' : '1px solid transparent',
              background: activeTab === 'danger' ? 'var(--accent-danger-soft)' : 'transparent',
              color: activeTab === 'danger' ? '#fca5a5' : 'var(--text-muted)',
              fontWeight: 600,
              fontSize: '0.8rem',
              cursor: 'pointer',
              display: 'inline-flex',
              alignItems: 'center',
              gap: '6px',
              marginLeft: 'auto',
            }}
          >
            <Trash2 size={14} />
            Delete
          </button>
        </div>

        {/* Message Banner */}
        {msg && (
          <div
            style={{
              display: 'flex',
              alignItems: 'center',
              gap: '8px',
              padding: '10px 14px',
              borderRadius: '10px',
              marginBottom: '16px',
              fontSize: '0.84rem',
              background: msg.type === 'error' ? 'var(--accent-danger-soft)' : 'var(--accent-emerald-soft)',
              border: msg.type === 'error' ? '1px solid rgba(239, 68, 68, 0.35)' : '1px solid rgba(16, 185, 129, 0.35)',
              color: msg.type === 'error' ? '#fca5a5' : '#a7f3d0',
            }}
          >
            {msg.type === 'error' ? <ShieldAlert size={16} /> : <CheckCircle2 size={16} />}
            <span>{msg.text}</span>
          </div>
        )}

        {/* Tab 1: Username Profile */}
        {activeTab === 'profile' && (
          <form onSubmit={handleUpdateUsername} style={{ display: 'flex', flexDirection: 'column', gap: '16px' }}>
            <div>
              <label style={{ display: 'block', color: 'var(--text-secondary)', fontSize: '0.8rem', fontWeight: 600, marginBottom: '6px' }}>
                Change Username
              </label>
              <div style={{ position: 'relative' }}>
                <Edit3 size={15} style={{ position: 'absolute', left: '13px', top: '50%', transform: 'translateY(-50%)', color: 'var(--text-muted)' }} />
                <input
                  type="text"
                  className="input-vault"
                  value={newUsername}
                  onChange={(e) => setNewUsername(e.target.value)}
                  placeholder="New Username"
                  style={{ paddingLeft: '38px' }}
                />
              </div>
              <span style={{ fontSize: '0.74rem', color: 'var(--text-muted)', marginTop: '6px', display: 'block' }}>
                Updates your handle across the local PQC vault and Supabase cloud library.
              </span>
            </div>

            <button className="btn-gold" type="submit" disabled={loading} style={{ padding: '12px', fontSize: '0.9rem' }}>
              {loading ? <Loader2 size={18} className="animate-spin" /> : 'Save New Username'}
            </button>
          </form>
        )}

        {/* Tab 2: Password Reset */}
        {activeTab === 'password' && (
          <form onSubmit={handleUpdatePassword} style={{ display: 'flex', flexDirection: 'column', gap: '16px' }}>
            <div>
              <label style={{ display: 'block', color: 'var(--text-secondary)', fontSize: '0.8rem', fontWeight: 600, marginBottom: '6px' }}>
                New Password
              </label>
              <input
                type="password"
                className="input-vault"
                value={newPassword}
                onChange={(e) => setNewPassword(e.target.value)}
                placeholder="Enter new password"
              />
            </div>

            <div>
              <label style={{ display: 'block', color: 'var(--text-secondary)', fontSize: '0.8rem', fontWeight: 600, marginBottom: '6px' }}>
                Confirm New Password
              </label>
              <input
                type="password"
                className="input-vault"
                value={confirmPassword}
                onChange={(e) => setConfirmPassword(e.target.value)}
                placeholder="Re-enter new password"
              />
            </div>

            <div
              style={{
                display: 'flex',
                alignItems: 'center',
                gap: '8px',
                fontSize: '0.74rem',
                fontFamily: 'var(--font-mono)',
                color: '#7ee8d6',
              }}
            >
              <ShieldCheck size={14} color="var(--accent-emerald)" />
              <span>Derived via SHAKE256-KDF &amp; signed with ML-DSA-65</span>
            </div>

            <button className="btn-gold" type="submit" disabled={loading} style={{ padding: '12px', fontSize: '0.9rem' }}>
              {loading ? <Loader2 size={18} className="animate-spin" /> : 'Update Password'}
            </button>
          </form>
        )}

        {/* Tab 3: Danger Zone */}
        {activeTab === 'danger' && (
          <div style={{ textAlign: 'center' }}>
            <div
              style={{
                width: '56px',
                height: '56px',
                borderRadius: '16px',
                background: 'var(--accent-danger-soft)',
                border: '1px solid rgba(239, 68, 68, 0.35)',
                display: 'flex',
                alignItems: 'center',
                justifyContent: 'center',
                margin: '0 auto 16px auto',
              }}
            >
              <ShieldAlert size={28} color="#ef4444" />
            </div>

            <h3 style={{ color: '#fca5a5', fontSize: '1.15rem', fontWeight: 700, marginBottom: '8px' }}>
              PERMANENT ACCOUNT DELETION
            </h3>
            <p style={{ color: 'var(--text-secondary)', fontSize: '0.86rem', lineHeight: 1.55, marginBottom: '22px' }}>
              Deleting your account will permanently erase your local post-quantum vault profile and your Supabase cloud library records for <strong>{currentUsername}</strong>.
            </p>

            {!showConfirmDelete ? (
              <button
                type="button"
                onClick={() => setShowConfirmDelete(true)}
                style={{
                  width: '100%',
                  padding: '12px',
                  background: 'var(--accent-danger-soft)',
                  border: '1px solid #ef4444',
                  color: '#fca5a5',
                  fontWeight: 700,
                  borderRadius: '10px',
                  cursor: 'pointer',
                }}
              >
                I want to delete my account
              </button>
            ) : (
              <div style={{ display: 'flex', gap: '12px' }}>
                <button
                  type="button"
                  onClick={() => setShowConfirmDelete(false)}
                  className="btn-outline"
                  style={{ flex: 1, padding: '12px' }}
                >
                  Cancel
                </button>

                <button
                  type="button"
                  onClick={handleDelete}
                  disabled={loading}
                  style={{
                    flex: 1,
                    padding: '12px',
                    backgroundColor: '#dc2626',
                    border: 'none',
                    color: '#fff',
                    fontWeight: 700,
                    borderRadius: '10px',
                    cursor: 'pointer',
                    display: 'flex',
                    alignItems: 'center',
                    justifyContent: 'center',
                    gap: '6px',
                  }}
                >
                  {loading ? <Loader2 size={18} className="animate-spin" /> : 'Confirm Deletion'}
                </button>
              </div>
            )}
          </div>
        )}
      </div>
    </div>
  );
};
