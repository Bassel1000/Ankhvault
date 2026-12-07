import React from 'react';
import { Store, Library, ShoppingCart, ShieldCheck, Lock } from 'lucide-react';
import { SecurityTelemetry } from './VaultSecurityModal';

export type ActiveTab = 'store' | 'library' | 'cart';

interface SidebarProps {
  activeTab: ActiveTab;
  setActiveTab: (tab: ActiveTab) => void;
  cartCount: number;
  libraryCount: number;
  securityTelemetry?: SecurityTelemetry;
  onOpenSecurityModal?: () => void;
}

export const Sidebar: React.FC<SidebarProps> = ({
  activeTab,
  setActiveTab,
  cartCount,
  libraryCount,
  securityTelemetry,
  onOpenSecurityModal,
}) => {
  const navItems = [
    { id: 'store' as ActiveTab, label: 'Store Catalog', icon: Store, badge: null },
    { id: 'library' as ActiveTab, label: 'My Library', icon: Library, badge: libraryCount > 0 ? libraryCount : null },
    { id: 'cart' as ActiveTab, label: 'Shopping Cart', icon: ShoppingCart, badge: cartCount > 0 ? cartCount : null },
  ];

  return (
    <aside
      style={{
        position: 'relative',
        zIndex: 20,
        width: '248px',
        flexShrink: 0,
        background: 'rgba(8, 12, 20, 0.78)',
        backdropFilter: 'blur(20px)',
        WebkitBackdropFilter: 'blur(20px)',
        borderRight: '1px solid var(--border-stroke)',
        padding: '22px 14px 18px 14px',
        display: 'flex',
        flexDirection: 'column',
        gap: '6px',
      }}
    >
      <p
        style={{
          color: 'var(--text-muted)',
          fontSize: '0.68rem',
          fontWeight: 700,
          letterSpacing: '0.14em',
          padding: '0 12px 10px 12px',
          textTransform: 'uppercase',
        }}
      >
        Vault Navigation
      </p>

      {navItems.map((item) => {
        const Icon = item.icon;
        const isActive = activeTab === item.id;

        return (
          <button
            key={item.id}
            type="button"
            onClick={() => setActiveTab(item.id)}
            style={{
              position: 'relative',
              display: 'flex',
              alignItems: 'center',
              justifyContent: 'space-between',
              width: '100%',
              padding: '12px 14px',
              borderRadius: '11px',
              border: isActive ? '1px solid var(--border-active)' : '1px solid transparent',
              background: isActive
                ? 'linear-gradient(90deg, rgba(226, 185, 84, 0.16) 0%, rgba(226, 185, 84, 0.04) 100%)'
                : 'transparent',
              color: isActive ? 'var(--accent-gold)' : 'var(--text-secondary)',
              fontWeight: isActive ? 700 : 500,
              fontSize: '0.9rem',
              cursor: 'pointer',
              transition: 'all 0.2s ease',
              textAlign: 'left',
              boxShadow: isActive ? 'inset 0 1px 0 rgba(255, 255, 255, 0.06)' : 'none',
            }}
          >
            {/* Active Gold Rail Bar */}
            {isActive && (
              <span
                style={{
                  position: 'absolute',
                  left: 0,
                  top: '22%',
                  bottom: '22%',
                  width: '3px',
                  borderRadius: '0 4px 4px 0',
                  background: 'var(--accent-gold)',
                  boxShadow: '0 0 10px var(--accent-gold)',
                }}
              />
            )}

            <div style={{ display: 'flex', alignItems: 'center', gap: '12px' }}>
              <Icon size={18} color={isActive ? 'var(--accent-gold)' : 'var(--text-muted)'} />
              <span>{item.label}</span>
            </div>

            {item.badge !== null && (
              <span
                style={{
                  backgroundColor: isActive ? 'var(--accent-gold)' : 'rgba(226, 185, 84, 0.18)',
                  color: isActive ? '#07090e' : 'var(--accent-gold)',
                  fontSize: '0.72rem',
                  fontWeight: 700,
                  padding: '2px 8px',
                  borderRadius: '999px',
                  fontFamily: 'var(--font-mono)',
                }}
              >
                {item.badge}
              </span>
            )}
          </button>
        );
      })}

      {/* Bottom Post-Quantum Vault Shield Card */}
      <div style={{ marginTop: 'auto', display: 'flex', flexDirection: 'column', gap: '12px' }}>
        <button
          type="button"
          onClick={onOpenSecurityModal}
          className="glass-panel-interactive"
          style={{
            width: '100%',
            textAlign: 'left',
            padding: '14px',
            borderRadius: '13px',
            background:
              'linear-gradient(160deg, rgba(16, 185, 129, 0.09) 0%, rgba(26, 178, 192, 0.06) 55%, rgba(12, 17, 27, 0.85) 100%)',
            border: '1px solid rgba(26, 178, 192, 0.28)',
            cursor: 'pointer',
          }}
        >
          <div style={{ display: 'flex', alignItems: 'center', justifyContent: 'space-between', marginBottom: '8px' }}>
            <span style={{ display: 'inline-flex', alignItems: 'center', gap: '6px', color: '#7ee8d6', fontSize: '0.74rem', fontWeight: 700, letterSpacing: '0.04em' }}>
              <ShieldCheck size={14} />
              PQC VAULT ACTIVE
            </span>
            <span className="pqc-dot" />
          </div>
          <div style={{ fontFamily: 'var(--font-mono)', fontSize: '0.7rem', color: 'var(--text-secondary)', lineHeight: 1.55 }}>
            <div>KEM: <span style={{ color: 'var(--accent-gold)' }}>{securityTelemetry?.kem_algorithm || 'ML-KEM-768'}</span></div>
            <div>SIG: <span style={{ color: 'var(--accent-turquoise)' }}>{securityTelemetry?.dsa_algorithm || 'ML-DSA-65'}</span></div>
          </div>
          <div style={{ marginTop: '8px', display: 'flex', alignItems: 'center', gap: '5px', fontSize: '0.68rem', color: 'var(--text-muted)' }}>
            <Lock size={11} />
            <span>FIPS 203 &amp; 204 &bull; Inspect</span>
          </div>
        </button>

        <div style={{ padding: '4px 10px 0 10px' }}>
          <p style={{ color: 'var(--text-muted)', fontSize: '0.7rem', lineHeight: 1.45 }}>
            Ankhvault Launcher v1.1<br />
            Duat Studio &copy; 2026
          </p>
        </div>
      </div>
    </aside>
  );
};
