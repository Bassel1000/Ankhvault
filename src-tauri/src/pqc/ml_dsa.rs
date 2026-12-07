//! Pure-Rust NIST FIPS 204 — ML-DSA-65 (Module-Lattice-Based Digital Signature Algorithm).
//!
//! Security Category: NIST Level 3 (post-quantum existential unforgeability under chosen message attack).
//! Parameter set: n = 256, q = 8380417, d = 13, tau = 49, lambda = 192,
//!                gamma1 = 2^19, gamma2 = (q-1)/32, k = 6, l = 5, eta = 4, beta = 196, omega = 55.
//! Standard artifact sizes:
//! - Public Key (pk):  1,952 bytes
//! - Secret Key (sk):  4,032 bytes
//! - Signature (sig):  3,309 bytes

use rand::RngCore;

use super::keccak::{ct_eq, shake128, shake256, shake256_xof};

pub const N: usize = 256;
pub const Q: i64 = 8_380_417;
pub const D: u32 = 13;
pub const TAU: usize = 49;
pub const C_TILDE_BYTES: usize = 48; // lambda / 4 = 192 / 4
pub const GAMMA1: i64 = 1 << 19; // 524,288
pub const GAMMA2: i64 = (Q - 1) / 32; // 261,888
pub const K: usize = 6;
pub const L: usize = 5;
pub const ETA: i64 = 4;
pub const BETA: i64 = (TAU as i64) * ETA; // 196
pub const OMEGA: usize = 55;

pub const PK_BYTES: usize = 32 + 320 * K; // 1952
pub const SK_BYTES: usize = 32 + 32 + 64 + 128 * L + 128 * K + 416 * K; // 4032
pub const SIG_BYTES: usize = C_TILDE_BYTES + 640 * L + OMEGA + K; // 3309

const INV_N: i64 = 8_347_681; // 256^{-1} mod 8380417

/// Compile-time generation of zetas = 1753^{BitRev8(i)} mod 8380417 (FIPS 204 Appendix B).
const fn bitrev8(x: usize) -> usize {
    let mut r = 0usize;
    let mut i = 0;
    while i < 8 {
        if ((x >> i) & 1) != 0 {
            r |= 1 << (7 - i);
        }
        i += 1;
    }
    r
}

const fn pow_mod_q(mut base: i64, mut exp: usize) -> i64 {
    let mut res = 1i64;
    while exp > 0 {
        if (exp & 1) == 1 {
            res = (res * base) % Q;
        }
        base = (base * base) % Q;
        exp >>= 1;
    }
    res
}

const fn build_zetas() -> [i64; 256] {
    let mut table = [0i64; 256];
    let mut i = 0;
    while i < 256 {
        table[i] = pow_mod_q(1753, bitrev8(i));
        i += 1;
    }
    table
}

const ZETAS: [i64; 256] = build_zetas();

#[derive(Clone, Copy)]
struct Poly([i64; N]);

impl Default for Poly {
    fn default() -> Self {
        Self([0i64; N])
    }
}

#[inline]
fn mod_q(x: i64) -> i64 {
    let r = x % Q;
    if r < 0 { r + Q } else { r }
}

/// Centered modulo into (-(q-1)/2, (q-1)/2].
#[inline]
fn mod_pm_q(x: i64) -> i64 {
    let r = mod_q(x);
    if r > (Q - 1) / 2 { r - Q } else { r }
}

/// FIPS 204 Algorithm 41: NTT
fn ntt(w: &Poly) -> Poly {
    let mut a = w.0;
    for c in &mut a {
        *c = mod_q(*c);
    }
    let mut m = 0usize;
    let mut len = 128usize;
    while len >= 1 {
        let mut start = 0;
        while start < N {
            m += 1;
            let z = ZETAS[m];
            for j in start..(start + len) {
                let t = mod_q(z * a[j + len]);
                a[j + len] = mod_q(a[j] - t);
                a[j] = mod_q(a[j] + t);
            }
            start += 2 * len;
        }
        len >>= 1;
    }
    Poly(a)
}

/// FIPS 204 Algorithm 42: NTT^{-1}
fn inv_ntt(w_hat: &Poly) -> Poly {
    let mut a = w_hat.0;
    let mut m = 256usize;
    let mut len = 1usize;
    while len < N {
        let mut start = 0;
        while start < N {
            m -= 1;
            let z = mod_q(-ZETAS[m]);
            for j in start..(start + len) {
                let t = a[j];
                a[j] = mod_q(t + a[j + len]);
                a[j + len] = mod_q(z * mod_q(t - a[j + len]));
            }
            start += 2 * len;
        }
        len <<= 1;
    }
    for c in &mut a {
        *c = mod_q(*c * INV_N);
    }
    Poly(a)
}

fn poly_pointwise_mul(a: &Poly, b: &Poly) -> Poly {
    let mut out = [0i64; N];
    for i in 0..N {
        out[i] = mod_q(a.0[i] * b.0[i]);
    }
    Poly(out)
}

fn poly_add(a: &Poly, b: &Poly) -> Poly {
    let mut out = [0i64; N];
    for i in 0..N {
        out[i] = mod_q(a.0[i] + b.0[i]);
    }
    Poly(out)
}

fn poly_sub(a: &Poly, b: &Poly) -> Poly {
    let mut out = [0i64; N];
    for i in 0..N {
        out[i] = mod_q(a.0[i] - b.0[i]);
    }
    Poly(out)
}

fn poly_inf_norm(a: &Poly) -> i64 {
    let mut max_v = 0i64;
    for &c in &a.0 {
        let v = mod_pm_q(c).abs();
        if v > max_v {
            max_v = v;
        }
    }
    max_v
}

/// FIPS 204 Algorithm 35: Power2Round
#[inline]
fn power2round(r: i64) -> (i64, i64) {
    let r_plus = mod_q(r);
    let two_d = 1i64 << D;
    let half = 1i64 << (D - 1);
    let mut r0 = r_plus % two_d;
    if r0 > half {
        r0 -= two_d;
    }
    let r1 = (r_plus - r0) >> D;
    (r1, r0)
}

/// FIPS 204 Algorithm 36: Decompose
#[inline]
fn decompose(r: i64) -> (i64, i64) {
    let r_plus = mod_q(r);
    let two_g2 = 2 * GAMMA2;
    let mut r0 = r_plus % two_g2;
    if r0 > GAMMA2 {
        r0 -= two_g2;
    }
    if r_plus - r0 == Q - 1 {
        (0, r0 - 1)
    } else {
        ((r_plus - r0) / two_g2, r0)
    }
}

#[inline]
fn high_bits(r: i64) -> i64 {
    decompose(r).0
}

#[inline]
fn low_bits(r: i64) -> i64 {
    decompose(r).1
}

/// FIPS 204 Algorithm 39: MakeHint
#[inline]
fn make_hint(z: i64, r: i64) -> bool {
    let r1 = high_bits(r);
    let v1 = high_bits(r + z);
    r1 != v1
}

/// FIPS 204 Algorithm 40: UseHint
#[inline]
fn use_hint(h: bool, r: i64) -> i64 {
    let m = (Q - 1) / (2 * GAMMA2); // 16
    let (r1, r0) = decompose(r);
    if h {
        if r0 > 0 {
            (r1 + 1) % m
        } else {
            (r1 - 1 + m) % m
        }
    } else {
        r1
    }
}

/// Bit-packing helpers (little-endian bit stream).
fn simple_bit_pack(coeffs: &[u32; N], bits: usize) -> Vec<u8> {
    let mut out = vec![0u8; 32 * bits];
    let mut bit_pos = 0usize;
    for &c in coeffs.iter() {
        for b in 0..bits {
            if ((c >> b) & 1) != 0 {
                out[bit_pos / 8] |= 1u8 << (bit_pos % 8);
            }
            bit_pos += 1;
        }
    }
    out
}

fn simple_bit_unpack(bytes: &[u8], bits: usize) -> [u32; N] {
    let mut out = [0u32; N];
    let mut bit_pos = 0usize;
    for c in out.iter_mut() {
        let mut val = 0u32;
        for b in 0..bits {
            let bit = (bytes[bit_pos / 8] >> (bit_pos % 8)) & 1;
            val |= (bit as u32) << b;
            bit_pos += 1;
        }
        *c = val;
    }
    out
}

fn bit_pack_signed(p: &Poly, bound_b: i64, bits: usize) -> Vec<u8> {
    let mut u = [0u32; N];
    for i in 0..N {
        let v = mod_pm_q(p.0[i]);
        u[i] = (bound_b - v) as u32;
    }
    simple_bit_pack(&u, bits)
}

fn bit_unpack_signed(bytes: &[u8], bound_b: i64, bits: usize) -> Poly {
    let u = simple_bit_unpack(bytes, bits);
    let mut p = [0i64; N];
    for i in 0..N {
        p[i] = bound_b - (u[i] as i64);
    }
    Poly(p)
}

/// FIPS 204 Algorithm 30: RejNTTPoly
fn rej_ntt_poly(rho: &[u8; 32], col: u8, row: u8) -> Poly {
    let mut xof = shake128();
    xof.absorb(rho);
    xof.absorb(&[col, row]);

    let mut a = [0i64; N];
    let mut j = 0usize;
    let mut buf = [0u8; 3];
    while j < N {
        xof.squeeze(&mut buf);
        let z = (buf[0] as u32) | ((buf[1] as u32) << 8) | (((buf[2] & 0x7F) as u32) << 16);
        if (z as i64) < Q {
            a[j] = z as i64;
            j += 1;
        }
    }
    Poly(a)
}

/// FIPS 204 Algorithm 31: RejBoundedPoly (eta = 4 for ML-DSA-65)
fn rej_bounded_poly_eta4(rho_prime: &[u8; 64], nonce: u16) -> Poly {
    let mut xof = shake256();
    xof.absorb(rho_prime);
    xof.absorb(&nonce.to_le_bytes());

    let mut a = [0i64; N];
    let mut j = 0usize;
    let mut byte = [0u8; 1];
    while j < N {
        xof.squeeze(&mut byte);
        let z0 = (byte[0] & 0x0F) as i64;
        let z1 = (byte[0] >> 4) as i64;
        if z0 < 9 {
            a[j] = ETA - z0;
            j += 1;
        }
        if z1 < 9 && j < N {
            a[j] = ETA - z1;
            j += 1;
        }
    }
    Poly(a)
}

/// FIPS 204 Algorithm 34: ExpandMask (gamma1 = 2^19 -> 20 bits per coeff = 640 bytes)
fn expand_mask(rho_prime2: &[u8; 64], kappa: u16) -> [Poly; L] {
    let mut y = [Poly::default(); L];
    for r in 0..L {
        let mut xof = shake256();
        xof.absorb(rho_prime2);
        xof.absorb(&(kappa + r as u16).to_le_bytes());
        let mut buf = [0u8; 640];
        xof.squeeze(&mut buf);
        y[r] = bit_unpack_signed(&buf, GAMMA1, 20);
    }
    y
}

/// FIPS 204 Algorithm 29: SampleInBall (tau = 49)
fn sample_in_ball(c_tilde: &[u8; C_TILDE_BYTES]) -> Poly {
    let mut xof = shake256();
    xof.absorb(c_tilde);

    let mut sign_bytes = [0u8; 8];
    xof.squeeze(&mut sign_bytes);
    let mut signs = u64::from_le_bytes(sign_bytes);

    let mut c = [0i64; N];
    let mut byte = [0u8; 1];
    for i in (N - TAU)..N {
        let j = loop {
            xof.squeeze(&mut byte);
            if (byte[0] as usize) <= i {
                break byte[0] as usize;
            }
        };
        c[i] = c[j];
        c[j] = if (signs & 1) == 1 { -1 } else { 1 };
        signs >>= 1;
    }
    Poly(c)
}

/// Encode w1 (each coeff in 0..15 -> 4 bits -> 128 bytes per poly, 768 bytes total).
fn w1_encode(w1: &[Poly; K]) -> [u8; 128 * K] {
    let mut out = [0u8; 128 * K];
    for i in 0..K {
        let mut u = [0u32; N];
        for j in 0..N {
            u[j] = w1[i].0[j] as u32;
        }
        let packed = simple_bit_pack(&u, 4);
        out[i * 128..(i + 1) * 128].copy_from_slice(&packed);
    }
    out
}

/// FIPS 204 Algorithm 20: HintBitPack
fn hint_bit_pack(h: &[[bool; N]; K]) -> Option<[u8; OMEGA + K]> {
    let mut out = [0u8; OMEGA + K];
    let mut index = 0usize;
    for i in 0..K {
        for j in 0..N {
            if h[i][j] {
                if index >= OMEGA {
                    return None;
                }
                out[index] = j as u8;
                index += 1;
            }
        }
        out[OMEGA + i] = index as u8;
    }
    Some(out)
}

/// FIPS 204 Algorithm 21: HintBitUnpack
fn hint_bit_unpack(y: &[u8]) -> Option<[[bool; N]; K]> {
    if y.len() != OMEGA + K {
        return None;
    }
    let mut h = [[false; N]; K];
    let mut index = 0usize;
    for i in 0..K {
        let limit = y[OMEGA + i] as usize;
        if limit < index || limit > OMEGA {
            return None;
        }
        let first = index;
        while index < limit {
            if index > first && y[index - 1] >= y[index] {
                return None;
            }
            h[i][y[index] as usize] = true;
            index += 1;
        }
    }
    for i in index..OMEGA {
        if y[i] != 0 {
            return None;
        }
    }
    Some(h)
}

/// ML-DSA-65 Public Key (1,952 bytes) and Secret Key (4,032 bytes).
#[derive(Clone)]
pub struct MlDsa65Keypair {
    pub pk: [u8; PK_BYTES],
    pub sk: [u8; SK_BYTES],
}

impl MlDsa65Keypair {
    /// FIPS 204 Algorithm 1: ML-DSA.KeyGen
    pub fn generate() -> Self {
        let mut xi = [0u8; 32];
        rand::thread_rng().fill_bytes(&mut xi);
        Self::generate_from_seed(&xi)
    }

    /// FIPS 204 Algorithm 6: ML-DSA.KeyGen_internal
    pub fn generate_from_seed(xi: &[u8; 32]) -> Self {
        let mut h_in = [0u8; 34];
        h_in[..32].copy_from_slice(xi);
        h_in[32] = K as u8;
        h_in[33] = L as u8;
        let mut expanded = [0u8; 128];
        shake256_xof(&h_in, &mut expanded);

        let mut rho = [0u8; 32];
        let mut rho_prime = [0u8; 64];
        let mut key_k = [0u8; 32];
        rho.copy_from_slice(&expanded[0..32]);
        rho_prime.copy_from_slice(&expanded[32..96]);
        key_k.copy_from_slice(&expanded[96..128]);

        let mut a_hat = [[Poly::default(); L]; K];
        for r in 0..K {
            for s in 0..L {
                a_hat[r][s] = rej_ntt_poly(&rho, s as u8, r as u8);
            }
        }

        let mut s1 = [Poly::default(); L];
        for r in 0..L {
            s1[r] = rej_bounded_poly_eta4(&rho_prime, r as u16);
        }
        let mut s2 = [Poly::default(); K];
        for r in 0..K {
            s2[r] = rej_bounded_poly_eta4(&rho_prime, (L + r) as u16);
        }

        let mut s1_hat = [Poly::default(); L];
        for r in 0..L {
            s1_hat[r] = ntt(&s1[r]);
        }

        // t = NTT^{-1}(A_hat * s1_hat) + s2
        let mut t1 = [Poly::default(); K];
        let mut t0 = [Poly::default(); K];
        for r in 0..K {
            let mut acc = Poly::default();
            for s in 0..L {
                let prod = poly_pointwise_mul(&a_hat[r][s], &s1_hat[s]);
                acc = poly_add(&acc, &prod);
            }
            let t_r = poly_add(&inv_ntt(&acc), &s2[r]);
            for j in 0..N {
                let (hi, lo) = power2round(t_r.0[j]);
                t1[r].0[j] = hi;
                t0[r].0[j] = lo;
            }
        }

        // Pack pk = rho || t1 (10 bits per coeff = 320 bytes per poly)
        let mut pk = [0u8; PK_BYTES];
        pk[0..32].copy_from_slice(&rho);
        for i in 0..K {
            let mut u = [0u32; N];
            for j in 0..N {
                u[j] = t1[i].0[j] as u32;
            }
            let packed = simple_bit_pack(&u, 10);
            pk[32 + i * 320..32 + (i + 1) * 320].copy_from_slice(&packed);
        }

        // tr = SHAKE256(pk, 64)
        let mut tr = [0u8; 64];
        shake256_xof(&pk, &mut tr);

        // Pack sk = rho || K || tr || s1 || s2 || t0
        let mut sk = [0u8; SK_BYTES];
        let mut off = 0;
        sk[off..off + 32].copy_from_slice(&rho);
        off += 32;
        sk[off..off + 32].copy_from_slice(&key_k);
        off += 32;
        sk[off..off + 64].copy_from_slice(&tr);
        off += 64;

        for i in 0..L {
            let packed = bit_pack_signed(&s1[i], ETA, 4);
            sk[off..off + 128].copy_from_slice(&packed);
            off += 128;
        }
        for i in 0..K {
            let packed = bit_pack_signed(&s2[i], ETA, 4);
            sk[off..off + 128].copy_from_slice(&packed);
            off += 128;
        }
        for i in 0..K {
            let packed = bit_pack_signed(&t0[i], 1 << (D - 1), 13);
            sk[off..off + 416].copy_from_slice(&packed);
            off += 416;
        }
        debug_assert_eq!(off, SK_BYTES);

        Self { pk, sk }
    }

    pub fn to_bytes(&self) -> Vec<u8> {
        let mut out = Vec::with_capacity(PK_BYTES + SK_BYTES);
        out.extend_from_slice(&self.pk);
        out.extend_from_slice(&self.sk);
        out
    }

    pub fn from_bytes(bytes: &[u8]) -> Result<Self, String> {
        if bytes.len() != PK_BYTES + SK_BYTES {
            return Err("Invalid ML-DSA-65 keypair length".to_string());
        }
        let mut pk = [0u8; PK_BYTES];
        let mut sk = [0u8; SK_BYTES];
        pk.copy_from_slice(&bytes[..PK_BYTES]);
        sk.copy_from_slice(&bytes[PK_BYTES..]);
        Ok(Self { pk, sk })
    }
}

/// FIPS 204 Algorithm 2 & 7: ML-DSA-65 Sign (hedged signing with context string).
pub fn sign(sk: &[u8; SK_BYTES], msg: &[u8], ctx: &[u8]) -> [u8; SIG_BYTES] {
    let mut rnd = [0u8; 32];
    rand::thread_rng().fill_bytes(&mut rnd);
    sign_internal(sk, msg, ctx, &rnd)
}

fn sign_internal(sk: &[u8; SK_BYTES], msg: &[u8], ctx: &[u8], rnd: &[u8; 32]) -> [u8; SIG_BYTES] {
    let mut off = 0;
    let mut rho = [0u8; 32];
    let mut key_k = [0u8; 32];
    let mut tr = [0u8; 64];
    rho.copy_from_slice(&sk[off..off + 32]);
    off += 32;
    key_k.copy_from_slice(&sk[off..off + 32]);
    off += 32;
    tr.copy_from_slice(&sk[off..off + 64]);
    off += 64;

    let mut s1_hat = [Poly::default(); L];
    for i in 0..L {
        s1_hat[i] = ntt(&bit_unpack_signed(&sk[off..off + 128], ETA, 4));
        off += 128;
    }
    let mut s2_hat = [Poly::default(); K];
    for i in 0..K {
        s2_hat[i] = ntt(&bit_unpack_signed(&sk[off..off + 128], ETA, 4));
        off += 128;
    }
    let mut t0_hat = [Poly::default(); K];
    for i in 0..K {
        t0_hat[i] = ntt(&bit_unpack_signed(&sk[off..off + 416], 1 << (D - 1), 13));
        off += 416;
    }

    let mut a_hat = [[Poly::default(); L]; K];
    for r in 0..K {
        for s in 0..L {
            a_hat[r][s] = rej_ntt_poly(&rho, s as u8, r as u8);
        }
    }

    // mu = SHAKE256(tr || 0x00 || len(ctx) || ctx || msg, 64)
    let mut mu = [0u8; 64];
    {
        let mut s = shake256();
        s.absorb(&tr);
        s.absorb(&[0x00, ctx.len() as u8]);
        s.absorb(ctx);
        s.absorb(msg);
        s.squeeze(&mut mu);
    }

    // rho_prime2 = SHAKE256(K || rnd || mu, 64)
    let mut rho_prime2 = [0u8; 64];
    {
        let mut s = shake256();
        s.absorb(&key_k);
        s.absorb(rnd);
        s.absorb(&mu);
        s.squeeze(&mut rho_prime2);
    }

    let mut kappa: u16 = 0;
    loop {
        let y = expand_mask(&rho_prime2, kappa);
        kappa = kappa.wrapping_add(L as u16);

        let mut y_hat = [Poly::default(); L];
        for i in 0..L {
            y_hat[i] = ntt(&y[i]);
        }

        // w = NTT^{-1}(A_hat * y_hat)
        let mut w = [Poly::default(); K];
        let mut w1 = [Poly::default(); K];
        for r in 0..K {
            let mut acc = Poly::default();
            for s in 0..L {
                let prod = poly_pointwise_mul(&a_hat[r][s], &y_hat[s]);
                acc = poly_add(&acc, &prod);
            }
            w[r] = inv_ntt(&acc);
            for j in 0..N {
                w1[r].0[j] = high_bits(w[r].0[j]);
            }
        }

        let w1_bytes = w1_encode(&w1);
        let mut c_tilde = [0u8; C_TILDE_BYTES];
        {
            let mut s = shake256();
            s.absorb(&mu);
            s.absorb(&w1_bytes);
            s.squeeze(&mut c_tilde);
        }

        let c = sample_in_ball(&c_tilde);
        let c_hat = ntt(&c);

        // z = y + NTT^{-1}(c_hat * s1_hat)
        let mut z = [Poly::default(); L];
        let mut reject = false;
        for i in 0..L {
            let cs1 = inv_ntt(&poly_pointwise_mul(&c_hat, &s1_hat[i]));
            z[i] = poly_add(&y[i], &cs1);
            if poly_inf_norm(&z[i]) >= GAMMA1 - BETA {
                reject = true;
                break;
            }
        }
        if reject {
            continue;
        }

        // r0 = LowBits(w - NTT^{-1}(c_hat * s2_hat))
        let mut cs2 = [Poly::default(); K];
        for i in 0..K {
            cs2[i] = inv_ntt(&poly_pointwise_mul(&c_hat, &s2_hat[i]));
            let diff = poly_sub(&w[i], &cs2[i]);
            let mut r0 = Poly::default();
            for j in 0..N {
                r0.0[j] = low_bits(diff.0[j]);
            }
            if poly_inf_norm(&r0) >= GAMMA2 - BETA {
                reject = true;
                break;
            }
        }
        if reject {
            continue;
        }

        // ct0 = NTT^{-1}(c_hat * t0_hat)
        let mut h = [[false; N]; K];
        let mut hint_count = 0usize;
        for i in 0..K {
            let ct0 = inv_ntt(&poly_pointwise_mul(&c_hat, &t0_hat[i]));
            if poly_inf_norm(&ct0) >= GAMMA2 {
                reject = true;
                break;
            }
            let w_minus_cs2_plus_ct0 = poly_add(&poly_sub(&w[i], &cs2[i]), &ct0);
            for j in 0..N {
                if make_hint(-ct0.0[j], w_minus_cs2_plus_ct0.0[j]) {
                    h[i][j] = true;
                    hint_count += 1;
                }
            }
        }
        if reject || hint_count > OMEGA {
            continue;
        }

        let Some(packed_h) = hint_bit_pack(&h) else {
            continue;
        };

        // Pack sig = c_tilde || z || h
        let mut sig = [0u8; SIG_BYTES];
        let mut soff = 0;
        sig[soff..soff + C_TILDE_BYTES].copy_from_slice(&c_tilde);
        soff += C_TILDE_BYTES;
        for i in 0..L {
            let packed_z = bit_pack_signed(&z[i], GAMMA1, 20);
            sig[soff..soff + 640].copy_from_slice(&packed_z);
            soff += 640;
        }
        sig[soff..soff + OMEGA + K].copy_from_slice(&packed_h);
        debug_assert_eq!(soff + OMEGA + K, SIG_BYTES);
        return sig;
    }
}

/// FIPS 204 Algorithm 3 & 8: ML-DSA-65 Verify.
pub fn verify(pk: &[u8; PK_BYTES], msg: &[u8], ctx: &[u8], sig: &[u8; SIG_BYTES]) -> bool {
    let mut rho = [0u8; 32];
    rho.copy_from_slice(&pk[0..32]);

    let mut t1_hat = [Poly::default(); K];
    for i in 0..K {
        let u = simple_bit_unpack(&pk[32 + i * 320..32 + (i + 1) * 320], 10);
        let mut p = Poly::default();
        for j in 0..N {
            p.0[j] = (u[j] as i64) << D;
        }
        t1_hat[i] = ntt(&p);
    }

    let mut c_tilde = [0u8; C_TILDE_BYTES];
    c_tilde.copy_from_slice(&sig[0..C_TILDE_BYTES]);

    let mut z_hat = [Poly::default(); L];
    let mut soff = C_TILDE_BYTES;
    for i in 0..L {
        let z_i = bit_unpack_signed(&sig[soff..soff + 640], GAMMA1, 20);
        if poly_inf_norm(&z_i) >= GAMMA1 - BETA {
            return false;
        }
        z_hat[i] = ntt(&z_i);
        soff += 640;
    }

    let Some(h) = hint_bit_unpack(&sig[soff..soff + OMEGA + K]) else {
        return false;
    };

    let mut a_hat = [[Poly::default(); L]; K];
    for r in 0..K {
        for s in 0..L {
            a_hat[r][s] = rej_ntt_poly(&rho, s as u8, r as u8);
        }
    }

    let mut tr = [0u8; 64];
    shake256_xof(pk, &mut tr);

    let mut mu = [0u8; 64];
    {
        let mut s = shake256();
        s.absorb(&tr);
        s.absorb(&[0x00, ctx.len() as u8]);
        s.absorb(ctx);
        s.absorb(msg);
        s.squeeze(&mut mu);
    }

    let c = sample_in_ball(&c_tilde);
    let c_hat = ntt(&c);

    // w'_approx = NTT^{-1}(A_hat * z_hat - c_hat * (t1 * 2^d)_hat)
    let mut w1_prime = [Poly::default(); K];
    for r in 0..K {
        let mut acc = Poly::default();
        for s in 0..L {
            let prod = poly_pointwise_mul(&a_hat[r][s], &z_hat[s]);
            acc = poly_add(&acc, &prod);
        }
        let ct1 = poly_pointwise_mul(&c_hat, &t1_hat[r]);
        let w_approx = inv_ntt(&poly_sub(&acc, &ct1));
        for j in 0..N {
            w1_prime[r].0[j] = use_hint(h[r][j], w_approx.0[j]);
        }
    }

    let w1_bytes = w1_encode(&w1_prime);
    let mut c_tilde_prime = [0u8; C_TILDE_BYTES];
    {
        let mut s = shake256();
        s.absorb(&mu);
        s.absorb(&w1_bytes);
        s.squeeze(&mut c_tilde_prime);
    }

    ct_eq(&c_tilde, &c_tilde_prime)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_ml_dsa_65_sign_and_verify() {
        let kp = MlDsa65Keypair::generate();
        assert_eq!(kp.pk.len(), 1952);
        assert_eq!(kp.sk.len(), 4032);

        let msg = b"Ankhvault Post-Quantum Vault Integrity Payload";
        let ctx = b"ankhvault:v2";
        let sig = sign(&kp.sk, msg, ctx);
        assert_eq!(sig.len(), 3309);

        assert!(verify(&kp.pk, msg, ctx, &sig), "Valid signature must verify");
        assert!(
            !verify(&kp.pk, b"Tampered message", ctx, &sig),
            "Tampered message must fail verification"
        );
        assert!(
            !verify(&kp.pk, msg, b"wrong-ctx", &sig),
            "Wrong context must fail verification"
        );

        let mut bad_sig = sig;
        bad_sig[100] ^= 0x80;
        assert!(
            !verify(&kp.pk, msg, ctx, &bad_sig),
            "Tampered signature must fail verification"
        );
    }
}
