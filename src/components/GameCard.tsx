import React from 'react';
import { ShoppingCart, Check, Play, Download, Star, Sparkles, CheckCircle2 } from 'lucide-react';

export interface GameItem {
  id: string;
  title: string;
  category: string;
  price: number;
  rating: number;
  description: string;
  tag: string;
  download_url: string;
  dev_wallet_sol?: string;
  dev_wallet_evm?: string;
}

interface GameCardProps {
  game: GameItem;
  isOwned: boolean;
  isInCart: boolean;
  isInstalled: boolean;
  installProgress?: { percentage: number; status: string } | null;
  onAddToCart: (gameId: string) => void;
  onDownloadAndInstall: (gameId: string, url: string) => void;
  onLaunchGame: (gameId: string) => void;
}

/** Deterministic Neo-Egyptian jewel-tone cover gradient per game ID */
function getCoverGradient(id: string): string {
  const palettes = [
    'linear-gradient(135deg, rgba(226, 185, 84, 0.34) 0%, rgba(23, 145, 158, 0.28) 55%, rgba(11, 15, 25, 0.95) 100%)',
    'linear-gradient(135deg, rgba(26, 178, 192, 0.34) 0%, rgba(59, 130, 246, 0.24) 55%, rgba(11, 15, 25, 0.95) 100%)',
    'linear-gradient(135deg, rgba(16, 185, 129, 0.3) 0%, rgba(226, 185, 84, 0.24) 55%, rgba(11, 15, 25, 0.95) 100%)',
    'linear-gradient(135deg, rgba(217, 119, 6, 0.32) 0%, rgba(124, 58, 237, 0.24) 55%, rgba(11, 15, 25, 0.95) 100%)',
  ];
  let hash = 0;
  for (let i = 0; i < id.length; i++) {
    hash = (hash * 31 + id.charCodeAt(i)) >>> 0;
  }
  return palettes[hash % palettes.length];
}

export const GameCard: React.FC<GameCardProps> = ({
  game,
  isOwned,
  isInCart,
  isInstalled,
  installProgress,
  onAddToCart,
  onDownloadAndInstall,
  onLaunchGame,
}) => {
  const isInstalling = installProgress && installProgress.percentage < 100;

  return (
    <div
      className="glass-card"
      style={{
        display: 'flex',
        flexDirection: 'column',
        height: '100%',
        overflow: 'hidden',
        position: 'relative',
      }}
    >
      {/* Decorative Neo-Egyptian Cover Banner */}
      <div
        style={{
          position: 'relative',
          height: '112px',
          background: getCoverGradient(game.id),
          borderBottom: '1px solid var(--border-subtle)',
          padding: '14px 16px',
          display: 'flex',
          flexDirection: 'column',
          justifyContent: 'space-between',
          overflow: 'hidden',
        }}
      >
        <span
          style={{
            position: 'absolute',
            right: '14px',
            bottom: '-14px',
            fontSize: '4.8rem',
            fontFamily: 'var(--font-cinzel)',
            color: 'rgba(255, 255, 255, 0.06)',
            pointerEvents: 'none',
            lineHeight: 1,
          }}
        >
          ☥
        </span>

        {/* Top Badges */}
        <div style={{ display: 'flex', justifyContent: 'space-between', alignItems: 'center', zIndex: 1 }}>
          <span
            style={{
              background: 'rgba(6, 10, 18, 0.72)',
              backdropFilter: 'blur(8px)',
              color: 'var(--accent-turquoise)',
              fontSize: '0.7rem',
              fontWeight: 700,
              padding: '4px 10px',
              borderRadius: '999px',
              border: '1px solid rgba(26, 178, 192, 0.4)',
              letterSpacing: '0.03em',
            }}
          >
            {game.tag}
          </span>

          <div
            style={{
              display: 'inline-flex',
              alignItems: 'center',
              gap: '4px',
              background: 'rgba(6, 10, 18, 0.72)',
              padding: '4px 9px',
              borderRadius: '999px',
              border: '1px solid rgba(251, 191, 36, 0.3)',
              color: '#fbbf24',
              fontSize: '0.78rem',
              fontWeight: 700,
            }}
          >
            <Star size={12} fill="#fbbf24" />
            {game.rating.toFixed(1)}
          </div>
        </div>

        {/* Owned / Installed Status Ribbon */}
        <div style={{ display: 'flex', alignItems: 'center', gap: '8px', zIndex: 1 }}>
          <span
            style={{
              fontSize: '0.72rem',
              fontWeight: 600,
              color: 'rgba(244, 239, 228, 0.85)',
              letterSpacing: '0.06em',
              textTransform: 'uppercase',
            }}
          >
            {game.category}
          </span>
          {isOwned && (
            <span
              style={{
                marginLeft: 'auto',
                display: 'inline-flex',
                alignItems: 'center',
                gap: '4px',
                fontSize: '0.68rem',
                fontWeight: 700,
                color: isInstalled ? '#6ee7b7' : 'var(--accent-gold)',
                background: isInstalled ? 'rgba(16, 185, 129, 0.2)' : 'rgba(226, 185, 84, 0.18)',
                border: isInstalled ? '1px solid rgba(16, 185, 129, 0.45)' : '1px solid var(--border-active)',
                padding: '2px 8px',
                borderRadius: '999px',
              }}
            >
              <CheckCircle2 size={11} />
              {isInstalled ? 'Installed' : 'In Vault'}
            </span>
          )}
        </div>
      </div>

      {/* Card Body */}
      <div style={{ padding: '18px 20px 20px 20px', display: 'flex', flexDirection: 'column', flexGrow: 1 }}>
        <h3
          style={{
            fontFamily: 'var(--font-cinzel)',
            color: 'var(--text-primary)',
            fontSize: '1.14rem',
            fontWeight: 700,
            marginBottom: '8px',
            letterSpacing: '0.02em',
          }}
        >
          {game.title}
        </h3>

        <p
          style={{
            color: 'var(--text-secondary)',
            fontSize: '0.84rem',
            lineHeight: 1.55,
            marginBottom: '20px',
            flexGrow: 1,
          }}
        >
          {game.description}
        </p>

        {/* Footer: Price & Action */}
        <div
          style={{
            display: 'flex',
            justifyContent: 'space-between',
            alignItems: 'center',
            marginTop: 'auto',
            paddingTop: '14px',
            borderTop: '1px solid var(--border-subtle)',
            gap: '12px',
          }}
        >
          <div>
            <span style={{ fontSize: '0.68rem', color: 'var(--text-muted)', display: 'block', textTransform: 'uppercase', letterSpacing: '0.08em' }}>
              {isOwned ? 'Vault License' : 'Price'}
            </span>
            <span
              style={{
                fontSize: '1.15rem',
                color: isOwned
                  ? 'var(--accent-gold)'
                  : game.price === 0
                  ? 'var(--accent-emerald)'
                  : 'var(--text-primary)',
                fontWeight: 800,
                fontFamily: 'var(--font-inter)',
              }}
            >
              {isOwned ? 'Owned' : game.price === 0 ? 'Free' : `$${game.price.toFixed(2)}`}
            </span>
          </div>

          {isOwned ? (
            isInstalled ? (
              <button type="button" className="btn-gold" onClick={() => onLaunchGame(game.id)} style={{ padding: '9px 18px', fontSize: '0.86rem' }}>
                <Play size={15} fill="#07090e" />
                Play
              </button>
            ) : isInstalling ? (
              <div style={{ width: '132px' }}>
                <div style={{ display: 'flex', justifyContent: 'space-between', fontSize: '0.7rem', color: 'var(--accent-gold)', marginBottom: '5px', fontFamily: 'var(--font-mono)' }}>
                  <span>Installing</span>
                  <span>{installProgress.percentage}%</span>
                </div>
                <div className="progress-track">
                  <div className="progress-fill" style={{ width: `${installProgress.percentage}%` }} />
                </div>
              </div>
            ) : (
              <button type="button" className="btn-turquoise" onClick={() => onDownloadAndInstall(game.id, game.download_url)} style={{ padding: '9px 16px', fontSize: '0.86rem' }}>
                <Download size={15} />
                Install
              </button>
            )
          ) : isInCart ? (
            <button type="button" className="btn-outline" disabled style={{ padding: '9px 15px', fontSize: '0.84rem' }}>
              <Check size={15} />
              In Cart
            </button>
          ) : (
            <button
              type="button"
              className={game.price === 0 ? 'btn-turquoise' : 'btn-gold'}
              onClick={() => onAddToCart(game.id)}
              style={{ padding: '9px 16px', fontSize: '0.85rem' }}
            >
              {game.price === 0 ? (
                <>
                  <Sparkles size={15} />
                  Claim Free
                </>
              ) : (
                <>
                  <ShoppingCart size={15} />
                  Add to Cart
                </>
              )}
            </button>
          )}
        </div>
      </div>
    </div>
  );
};
