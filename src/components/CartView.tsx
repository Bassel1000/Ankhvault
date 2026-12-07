import React from 'react';
import { GameItem } from './GameCard';
import { Trash2, ShoppingCart, ShieldCheck, ArrowRight, Sparkles } from 'lucide-react';

interface CartViewProps {
  catalog: GameItem[];
  userCart: string[];
  onRemoveFromCart: (gameId: string) => void;
  onClearCart: () => void;
  onCheckout: () => void;
}

export const CartView: React.FC<CartViewProps> = ({
  catalog,
  userCart,
  onRemoveFromCart,
  onClearCart,
  onCheckout,
}) => {
  const cartGames = catalog.filter((game) => userCart.includes(game.id));
  const subtotal = cartGames.reduce((acc, game) => acc + game.price, 0);
  const devShare = subtotal * 0.95;

  return (
    <div style={{ padding: '28px 32px', overflowY: 'auto', height: '100%' }}>
      <div
        style={{
          display: 'flex',
          justifyContent: 'space-between',
          alignItems: 'flex-end',
          marginBottom: '26px',
          maxWidth: '1080px',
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
            x402 Settlement Gateway
          </span>
          <h2 style={{ fontFamily: 'var(--font-cinzel)', color: 'var(--text-primary)', fontSize: '1.75rem', fontWeight: 700, marginTop: '4px' }}>
            SHOPPING CART ({cartGames.length})
          </h2>
          <p style={{ color: 'var(--text-muted)', fontSize: '0.86rem', marginTop: '4px' }}>
            Review your selected titles before proceeding to x402 Web3 checkout (Demo).
          </p>
        </div>

        {cartGames.length > 0 && (
          <button type="button" className="btn-outline" onClick={onClearCart} style={{ fontSize: '0.8rem', padding: '7px 14px' }}>
            Clear Cart
          </button>
        )}
      </div>

      {cartGames.length === 0 ? (
        <div
          className="glass-panel animate-fade-in"
          style={{
            padding: '60px 36px',
            textAlign: 'center',
            maxWidth: '520px',
            margin: '48px auto',
            border: '1px solid var(--border-stroke)',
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
            <ShoppingCart size={28} color="var(--accent-gold)" />
          </div>
          <h3 style={{ fontFamily: 'var(--font-cinzel)', color: 'var(--text-primary)', fontSize: '1.35rem', marginBottom: '8px' }}>
            Your Cart is Empty
          </h3>
          <p style={{ color: 'var(--text-secondary)', fontSize: '0.88rem', lineHeight: 1.6 }}>
            Add premium or free games from the Store Catalog to begin checkout.
          </p>
        </div>
      ) : (
        <div
          style={{
            display: 'grid',
            gridTemplateColumns: 'minmax(0, 1.5fr) minmax(300px, 1fr)',
            gap: '24px',
            alignItems: 'start',
            maxWidth: '1080px',
          }}
        >
          {/* Left: Cart Item List */}
          <div style={{ display: 'flex', flexDirection: 'column', gap: '12px' }}>
            {cartGames.map((game) => (
              <div
                key={game.id}
                className="glass-panel"
                style={{
                  padding: '18px 22px',
                  display: 'flex',
                  justifyContent: 'space-between',
                  alignItems: 'center',
                  gap: '16px',
                }}
              >
                <div>
                  <span
                    style={{
                      fontSize: '0.68rem',
                      fontWeight: 700,
                      color: 'var(--accent-turquoise)',
                      textTransform: 'uppercase',
                      letterSpacing: '0.08em',
                    }}
                  >
                    {game.category}
                  </span>
                  <h4
                    style={{
                      fontFamily: 'var(--font-cinzel)',
                      color: 'var(--text-primary)',
                      fontSize: '1.1rem',
                      fontWeight: 700,
                      marginTop: '2px',
                    }}
                  >
                    {game.title}
                  </h4>
                </div>

                <div style={{ display: 'flex', alignItems: 'center', gap: '18px' }}>
                  <span
                    style={{
                      fontSize: '1.15rem',
                      color: game.price === 0 ? 'var(--accent-emerald)' : 'var(--accent-gold)',
                      fontWeight: 800,
                      fontFamily: 'var(--font-mono)',
                    }}
                  >
                    {game.price === 0 ? 'FREE' : `$${game.price.toFixed(2)}`}
                  </span>

                  <button
                    type="button"
                    onClick={() => onRemoveFromCart(game.id)}
                    className="btn-ghost"
                    style={{ color: '#f87171', padding: '7px' }}
                    title="Remove from cart"
                  >
                    <Trash2 size={17} />
                  </button>
                </div>
              </div>
            ))}
          </div>

          {/* Right: Order Summary */}
          <div
            className="glass-panel"
            style={{
              padding: '24px',
              background:
                'linear-gradient(180deg, rgba(226, 185, 84, 0.1) 0%, rgba(12, 17, 27, 0.9) 100%)',
              border: '1px solid var(--border-active)',
            }}
          >
            <h3
              style={{
                fontFamily: 'var(--font-cinzel)',
                color: 'var(--accent-gold)',
                fontSize: '1.05rem',
                fontWeight: 700,
                letterSpacing: '0.06em',
                marginBottom: '18px',
              }}
            >
              ORDER SUMMARY
            </h3>

            <div style={{ display: 'flex', flexDirection: 'column', gap: '10px', marginBottom: '18px', fontSize: '0.86rem' }}>
              <div style={{ display: 'flex', justifyContent: 'space-between', color: 'var(--text-secondary)' }}>
                <span>Items ({cartGames.length})</span>
                <span style={{ fontFamily: 'var(--font-mono)' }}>${subtotal.toFixed(2)}</span>
              </div>
              {subtotal > 0 && (
                <div style={{ display: 'flex', justifyContent: 'space-between', color: 'var(--text-muted)', fontSize: '0.8rem' }}>
                  <span>Creator Direct Payout (95%)</span>
                  <span style={{ color: 'var(--accent-emerald)', fontFamily: 'var(--font-mono)' }}>
                    ${devShare.toFixed(2)}
                  </span>
                </div>
              )}
              <div
                style={{
                  display: 'flex',
                  justifyContent: 'space-between',
                  alignItems: 'baseline',
                  paddingTop: '14px',
                  borderTop: '1px solid var(--border-stroke)',
                }}
              >
                <span style={{ color: 'var(--text-primary)', fontWeight: 700 }}>Total Due</span>
                <span style={{ color: 'var(--accent-gold)', fontSize: '1.55rem', fontWeight: 800, fontFamily: 'var(--font-mono)' }}>
                  ${subtotal.toFixed(2)}
                </span>
              </div>
            </div>

            <div
              style={{
                display: 'flex',
                alignItems: 'flex-start',
                gap: '8px',
                color: 'var(--text-secondary)',
                fontSize: '0.78rem',
                lineHeight: 1.45,
                padding: '10px 12px',
                borderRadius: '10px',
                background: 'rgba(26, 178, 192, 0.08)',
                border: '1px solid rgba(26, 178, 192, 0.24)',
                marginBottom: '20px',
              }}
            >
              <ShieldCheck size={16} color="var(--accent-turquoise)" style={{ flexShrink: 0, marginTop: '2px' }} />
              <span>
                {subtotal === 0
                  ? 'Free games require zero payment verification and unlock immediately.'
                  : '1:1 USD Stablecoin settlement via x402 Protocol Gateway (USDT / USDC Demo).'}
              </span>
            </div>

            <button
              type="button"
              className={subtotal === 0 ? 'btn-turquoise glow-pulse' : 'btn-gold glow-pulse'}
              onClick={onCheckout}
              style={{ width: '100%', padding: '13px', fontSize: '0.96rem' }}
            >
              {subtotal === 0 ? (
                <>
                  <Sparkles size={17} />
                  Claim Free Games
                </>
              ) : (
                <>
                  Proceed to x402 Checkout
                  <ArrowRight size={17} />
                </>
              )}
            </button>
          </div>
        </div>
      )}
    </div>
  );
};
