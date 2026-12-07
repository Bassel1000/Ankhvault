import React, { useMemo, useState } from 'react';
import { GameCard, GameItem } from './GameCard';
import { Sparkles, Gamepad2, ShieldCheck, Zap, Coins } from 'lucide-react';

interface StoreViewProps {
  catalog: GameItem[];
  userLibrary: string[];
  userCart: string[];
  installedGames: Record<string, boolean>;
  installProgressMap: Record<string, { percentage: number; status: string }>;
  searchQuery: string;
  onAddToCart: (gameId: string) => void;
  onDownloadAndInstall: (gameId: string, url: string) => void;
  onLaunchGame: (gameId: string) => void;
}

export const StoreView: React.FC<StoreViewProps> = ({
  catalog,
  userLibrary,
  userCart,
  installedGames,
  installProgressMap,
  searchQuery,
  onAddToCart,
  onDownloadAndInstall,
  onLaunchGame,
}) => {
  const [selectedCategory, setSelectedCategory] = useState<string>('All');

  const categories = useMemo(() => {
    const unique = Array.from(new Set(catalog.map((g) => g.category).filter(Boolean)));
    return ['All', ...unique];
  }, [catalog]);

  const filteredCatalog = catalog.filter((game) => {
    const matchesCategory = selectedCategory === 'All' || game.category === selectedCategory;
    const q = searchQuery.trim().toLowerCase();
    const matchesSearch =
      !q ||
      game.title.toLowerCase().includes(q) ||
      game.category.toLowerCase().includes(q) ||
      game.description.toLowerCase().includes(q) ||
      game.tag.toLowerCase().includes(q);
    return matchesCategory && matchesSearch;
  });

  return (
    <div style={{ padding: '28px 32px', overflowY: 'auto', height: '100%' }}>
      {/* Cinematic Neo-Egyptian Hero Banner */}
      <div className="hero-banner animate-fade-in" style={{ marginBottom: '28px' }}>
        <div style={{ position: 'relative', zIndex: 1, maxWidth: '680px' }}>
          <div style={{ display: 'inline-flex', alignItems: 'center', gap: '8px', marginBottom: '10px' }}>
            <span
              style={{
                color: 'var(--accent-gold)',
                fontSize: '0.72rem',
                fontWeight: 700,
                letterSpacing: '0.16em',
                textTransform: 'uppercase',
              }}
            >
              Duat Studio &bull; Guardian Vault Store
            </span>
          </div>

          <h2
            style={{
              fontFamily: 'var(--font-cinzel)',
              color: 'var(--text-primary)',
              fontSize: '2.25rem',
              fontWeight: 900,
              letterSpacing: '0.03em',
              lineHeight: 1.15,
              marginBottom: '12px',
            }}
          >
            ANKHVAULT{' '}
            <span
              style={{
                background: 'linear-gradient(135deg, #f3d27a 0%, #d4af37 50%, #1ab2c0 100%)',
                WebkitBackgroundClip: 'text',
                WebkitTextFillColor: 'transparent',
              }}
            >
              CATALOG
            </span>
          </h2>

          <p style={{ color: 'var(--text-secondary)', fontSize: '0.94rem', lineHeight: 1.6, marginBottom: '22px' }}>
            Curated indie and flagship releases delivered through a native Rust launcher. Creators keep 95% of gross revenue, secured by NIST post-quantum vault cryptography.
          </p>

          {/* Feature Highlight Chips */}
          <div style={{ display: 'flex', flexWrap: 'wrap', gap: '10px' }}>
            <span
              style={{
                display: 'inline-flex',
                alignItems: 'center',
                gap: '6px',
                padding: '6px 12px',
                borderRadius: '999px',
                background: 'rgba(226, 185, 84, 0.12)',
                border: '1px solid rgba(226, 185, 84, 0.3)',
                color: 'var(--accent-gold)',
                fontSize: '0.76rem',
                fontWeight: 600,
              }}
            >
              <Coins size={13} />
              95% Developer Split
            </span>
            <span
              style={{
                display: 'inline-flex',
                alignItems: 'center',
                gap: '6px',
                padding: '6px 12px',
                borderRadius: '999px',
                background: 'rgba(16, 185, 129, 0.12)',
                border: '1px solid rgba(16, 185, 129, 0.32)',
                color: '#7ee8d6',
                fontSize: '0.76rem',
                fontWeight: 600,
                fontFamily: 'var(--font-mono)',
              }}
            >
              <ShieldCheck size={13} />
              ML-KEM-768 + ML-DSA-65
            </span>
            <span
              style={{
                display: 'inline-flex',
                alignItems: 'center',
                gap: '6px',
                padding: '6px 12px',
                borderRadius: '999px',
                background: 'rgba(26, 178, 192, 0.12)',
                border: '1px solid rgba(26, 178, 192, 0.32)',
                color: 'var(--accent-turquoise)',
                fontSize: '0.76rem',
                fontWeight: 600,
              }}
            >
              <Zap size={13} />
              x402 Web3 Settlement
            </span>
          </div>
        </div>
      </div>

      {/* Section Header & Category Filter Pills */}
      <div
        style={{
          display: 'flex',
          flexWrap: 'wrap',
          justifyContent: 'space-between',
          alignItems: 'center',
          gap: '14px',
          marginBottom: '22px',
        }}
      >
        <div style={{ display: 'flex', alignItems: 'baseline', gap: '10px' }}>
          <h3
            style={{
              fontFamily: 'var(--font-cinzel)',
              color: 'var(--accent-gold)',
              fontSize: '1.2rem',
              fontWeight: 700,
              letterSpacing: '0.05em',
            }}
          >
            EXPLORE TITLES
          </h3>
          <span style={{ fontFamily: 'var(--font-mono)', fontSize: '0.78rem', color: 'var(--text-muted)' }}>
            ({filteredCatalog.length})
          </span>
        </div>

        {categories.length > 1 && (
          <div style={{ display: 'flex', flexWrap: 'wrap', gap: '8px' }}>
            {categories.map((cat) => (
              <button
                key={cat}
                type="button"
                className={`filter-pill ${selectedCategory === cat ? 'active' : ''}`}
                onClick={() => setSelectedCategory(cat)}
              >
                {cat}
              </button>
            ))}
          </div>
        )}
      </div>

      {/* Store Grid or Empty State */}
      {catalog.length === 0 ? (
        <div
          className="glass-panel"
          style={{
            padding: '56px 36px',
            textAlign: 'center',
            margin: '20px auto',
            maxWidth: '620px',
            border: '1px solid var(--border-active)',
          }}
        >
          <div
            style={{
              width: '64px',
              height: '64px',
              borderRadius: '18px',
              background: 'var(--accent-gold-soft)',
              border: '1px solid var(--border-active)',
              display: 'flex',
              alignItems: 'center',
              justifyContent: 'center',
              margin: '0 auto 20px auto',
            }}
          >
            <Sparkles size={30} color="var(--accent-gold)" />
          </div>
          <h2
            style={{
              fontFamily: 'var(--font-cinzel)',
              color: 'var(--accent-gold)',
              fontSize: '1.6rem',
              fontWeight: 700,
              marginBottom: '12px',
            }}
          >
            STAY TUNED &mdash; STORE OPENING SOON
          </h2>
          <p style={{ color: 'var(--text-secondary)', fontSize: '0.92rem', lineHeight: 1.65, marginBottom: '22px' }}>
            No titles have been published yet. As game creators submit builds through the Duat Studio Developer Portal, they will appear live right here in your Ankhvault Store.
          </p>
          <div
            style={{
              display: 'inline-flex',
              alignItems: 'center',
              gap: '8px',
              color: 'var(--accent-turquoise)',
              fontSize: '0.82rem',
              fontWeight: 600,
              background: 'var(--accent-turquoise-soft)',
              padding: '7px 16px',
              borderRadius: '999px',
              border: '1px solid rgba(26, 178, 192, 0.35)',
            }}
          >
            <Gamepad2 size={15} />
            <span>Developer Self-Service Upload Active</span>
          </div>
        </div>
      ) : filteredCatalog.length === 0 ? (
        <div className="glass-panel" style={{ padding: '48px', textAlign: 'center', color: 'var(--text-muted)' }}>
          No games found matching "{searchQuery}"
        </div>
      ) : (
        <div style={{ display: 'grid', gridTemplateColumns: 'repeat(auto-fill, minmax(290px, 1fr))', gap: '22px' }}>
          {filteredCatalog.map((game) => (
            <GameCard
              key={game.id}
              game={game}
              isOwned={userLibrary.includes(game.id)}
              isInCart={userCart.includes(game.id)}
              isInstalled={!!installedGames[game.id]}
              installProgress={installProgressMap[game.id]}
              onAddToCart={onAddToCart}
              onDownloadAndInstall={onDownloadAndInstall}
              onLaunchGame={onLaunchGame}
            />
          ))}
        </div>
      )}
    </div>
  );
};
