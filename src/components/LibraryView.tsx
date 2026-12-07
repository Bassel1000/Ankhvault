import React, { useState } from 'react';
import { GameCard, GameItem } from './GameCard';
import { Library, Store, HardDrive, ShieldCheck } from 'lucide-react';

interface LibraryViewProps {
  catalog: GameItem[];
  userLibrary: string[];
  installedGames: Record<string, boolean>;
  installProgressMap: Record<string, { percentage: number; status: string }>;
  onGoToStore: () => void;
  onDownloadAndInstall: (gameId: string, url: string) => void;
  onLaunchGame: (gameId: string) => void;
}

export const LibraryView: React.FC<LibraryViewProps> = ({
  catalog,
  userLibrary,
  installedGames,
  installProgressMap,
  onGoToStore,
  onDownloadAndInstall,
  onLaunchGame,
}) => {
  const [filter, setFilter] = useState<'all' | 'installed'>('all');

  const ownedGames = catalog.filter((game) => userLibrary.includes(game.id));
  const installedCount = ownedGames.filter((g) => !!installedGames[g.id]).length;
  const visibleGames = filter === 'installed' ? ownedGames.filter((g) => !!installedGames[g.id]) : ownedGames;

  return (
    <div style={{ padding: '28px 32px', overflowY: 'auto', height: '100%' }}>
      {/* Library Header + Quick Stats */}
      <div
        style={{
          display: 'flex',
          flexWrap: 'wrap',
          justifyContent: 'space-between',
          alignItems: 'flex-end',
          gap: '18px',
          marginBottom: '26px',
        }}
      >
        <div>
          <span
            style={{
              color: 'var(--accent-gold)',
              fontSize: '0.7rem',
              fontWeight: 700,
              letterSpacing: '0.15em',
              textTransform: 'uppercase',
            }}
          >
            Encrypted Vault Collection
          </span>
          <h2
            style={{
              fontFamily: 'var(--font-cinzel)',
              color: 'var(--text-primary)',
              fontSize: '1.75rem',
              fontWeight: 700,
              marginTop: '4px',
            }}
          >
            MY GAME LIBRARY
          </h2>
          <p style={{ color: 'var(--text-muted)', fontSize: '0.86rem', marginTop: '4px' }}>
            Owned titles sealed inside your ML-KEM-768 + ML-DSA-65 post-quantum vault.
          </p>
        </div>

        {/* Stat Chips & Filter */}
        <div style={{ display: 'flex', alignItems: 'center', gap: '10px', flexWrap: 'wrap' }}>
          <div
            className="glass-panel"
            style={{
              padding: '8px 14px',
              borderRadius: '11px',
              display: 'flex',
              alignItems: 'center',
              gap: '8px',
              fontSize: '0.8rem',
            }}
          >
            <ShieldCheck size={15} color="var(--accent-gold)" />
            <span style={{ color: 'var(--text-muted)' }}>Owned:</span>
            <strong style={{ color: 'var(--text-primary)', fontFamily: 'var(--font-mono)' }}>{ownedGames.length}</strong>
          </div>

          <div
            className="glass-panel"
            style={{
              padding: '8px 14px',
              borderRadius: '11px',
              display: 'flex',
              alignItems: 'center',
              gap: '8px',
              fontSize: '0.8rem',
            }}
          >
            <HardDrive size={15} color="var(--accent-turquoise)" />
            <span style={{ color: 'var(--text-muted)' }}>Installed:</span>
            <strong style={{ color: 'var(--accent-emerald)', fontFamily: 'var(--font-mono)' }}>{installedCount}</strong>
          </div>

          {ownedGames.length > 0 && (
            <div style={{ display: 'flex', gap: '6px', marginLeft: '6px' }}>
              <button
                type="button"
                className={`filter-pill ${filter === 'all' ? 'active' : ''}`}
                onClick={() => setFilter('all')}
              >
                All ({ownedGames.length})
              </button>
              <button
                type="button"
                className={`filter-pill ${filter === 'installed' ? 'active' : ''}`}
                onClick={() => setFilter('installed')}
              >
                Installed ({installedCount})
              </button>
            </div>
          )}
        </div>
      </div>

      {ownedGames.length === 0 ? (
        <div
          className="glass-panel animate-fade-in"
          style={{
            padding: '60px 36px',
            textAlign: 'center',
            maxWidth: '520px',
            margin: '48px auto',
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
              margin: '0 auto 18px auto',
            }}
          >
            <Library size={30} color="var(--accent-gold)" />
          </div>
          <h3 style={{ fontFamily: 'var(--font-cinzel)', color: 'var(--text-primary)', fontSize: '1.35rem', marginBottom: '8px' }}>
            Your Vault Library is Empty
          </h3>
          <p style={{ color: 'var(--text-secondary)', fontSize: '0.88rem', lineHeight: 1.6, marginBottom: '24px' }}>
            Explore the Ankhvault Store catalog to claim free-to-play titles or acquire flagship indie games.
          </p>
          <button type="button" className="btn-gold" onClick={onGoToStore}>
            <Store size={17} />
            Explore Store Catalog
          </button>
        </div>
      ) : visibleGames.length === 0 ? (
        <div className="glass-panel" style={{ padding: '48px', textAlign: 'center', color: 'var(--text-muted)' }}>
          No installed games yet. Switch to "All" to install your owned titles.
        </div>
      ) : (
        <div style={{ display: 'grid', gridTemplateColumns: 'repeat(auto-fill, minmax(290px, 1fr))', gap: '22px' }}>
          {visibleGames.map((game) => (
            <GameCard
              key={game.id}
              game={game}
              isOwned={true}
              isInCart={false}
              isInstalled={!!installedGames[game.id]}
              installProgress={installProgressMap[game.id]}
              onAddToCart={() => {}}
              onDownloadAndInstall={onDownloadAndInstall}
              onLaunchGame={onLaunchGame}
            />
          ))}
        </div>
      )}
    </div>
  );
};
