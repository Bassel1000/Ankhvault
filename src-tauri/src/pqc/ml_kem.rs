//! Pure-Rust NIST FIPS 203 — ML-KEM-768 (Module-Lattice-Based Key Encapsulation Mechanism).
//!
//! Security Category: NIST Level 3 (192-bit classical / quantum-resistant key encapsulation).
//! Parameter set: n = 256, q = 3329, k = 3, eta1 = 2, eta2 = 2, du = 10, dv = 4.
//! Standard artifact sizes:
//! - Encapsulation Key (ek): 1,184 bytes
//! - Decapsulation Key (dk): 2,400 bytes
//! - Ciphertext (ct):        1,088 bytes
//! - Shared Secret (ss):        32 bytes

use rand::RngCore;

use super::keccak::{ct_eq, sha3_256, sha3_512, shake128, shake256_xof};

pub const N: usize = 256;
pub const Q: i32 = 3329;
pub const K: usize = 3;
pub const DU: usize = 10;
pub const DV: usize = 4;

pub const EK_BYTES: usize = 384 * K + 32; // 1184
pub const DK_PKE_BYTES: usize = 384 * K; // 1152
pub const DK_BYTES: usize = DK_PKE_BYTES + EK_BYTES + 32 + 32; // 2400
pub const CT_BYTES: usize = 32 * (DU * K + DV); // 1088
pub const SS_BYTES: usize = 32;

/// Precomputed zetas = 17^{BitRev7(i)} mod 3329 for i in 0..128.
const ZETAS: [i32; 128] = [
    1, 1729, 2580, 3289, 2642, 630, 1897, 848, 1062, 1919, 193, 797, 2786, 3260, 569, 1746,
    296, 2447, 1339, 1476, 3046, 56, 2240, 1333, 1426, 2094, 535, 2882, 2393, 2879, 1974, 821,
    289, 331, 3253, 1756, 1197, 2304, 2277, 2055, 650, 1977, 2513, 632, 2865, 33, 1320, 1915,
    2319, 1435, 807, 452, 1438, 2868, 1534, 2402, 2647, 2617, 1481, 648, 2474, 3110, 1227, 910,
    17, 2761, 583, 2649, 1637, 723, 2288, 1100, 1409, 2662, 3281, 233, 756, 2156, 3015, 3050,
    1703, 1651, 2789, 1789, 1847, 952, 1461, 2687, 939, 2308, 2437, 2388, 733, 2337, 268, 641,
    1584, 2298, 2037, 3220, 375, 2549, 2090, 1645, 1063, 319, 2773, 757, 2099, 561, 2466, 2594,
    2804, 1092, 403, 1026, 1143, 2150, 2775, 886, 1722, 1212, 1874, 1029, 2110, 2935, 885, 2154,
];

/// Precomputed gamma_i = 17^{2*BitRev7(i) + 1} mod 3329 for MultiplyNTTs.
const GAMMAS: [i32; 128] = [
    17, 3312, 2761, 568, 583, 2746, 2649, 680, 1637, 1692, 723, 2606, 2288, 1041, 1100, 2229,
    1409, 1920, 2662, 667, 3281, 48, 233, 3096, 756, 2573, 2156, 1173, 3015, 314, 3050, 279,
    1703, 1626, 1651, 1678, 2789, 540, 1789, 1540, 1847, 1482, 952, 2377, 1461, 1868, 2687, 642,
    939, 2390, 2308, 1021, 2437, 892, 2388, 941, 733, 2596, 2337, 992, 268, 3061, 641, 2688,
    1584, 1745, 2298, 1031, 2037, 1292, 3220, 109, 375, 2954, 2549, 780, 2090, 1239, 1645, 1684,
    1063, 2266, 319, 3010, 2773, 556, 757, 2572, 2099, 1230, 561, 2768, 2466, 863, 2594, 735,
    2804, 525, 1092, 2237, 403, 2926, 1026, 2303, 1143, 2186, 2150, 1179, 2775, 554, 886, 2443,
    1722, 1607, 1212, 2117, 1874, 1455, 1029, 2300, 2110, 1219, 2935, 394, 885, 2444, 2154, 1175,
];

#[derive(Clone, Copy)]
struct Poly([i32; N]);

impl Default for Poly {
    fn default() -> Self {
        Self([0i32; N])
    }
}

#[inline]
fn mod_q(x: i32) -> i32 {
    let r = x % Q;
    if r < 0 { r + Q } else { r }
}

/// FIPS 203 Algorithm 9: NTT
fn ntt(f: &Poly) -> Poly {
    let mut a = f.0;
    let mut i = 1usize;
    let mut len = 128usize;
    while len >= 2 {
        let mut start = 0;
        while start < N {
            let zeta = ZETAS[i];
            i += 1;
            for j in start..(start + len) {
                let t = mod_q(zeta * a[j + len]);
                a[j + len] = mod_q(a[j] - t);
                a[j] = mod_q(a[j] + t);
            }
            start += 2 * len;
        }
        len >>= 1;
    }
    Poly(a)
}

/// FIPS 203 Algorithm 10: NTT^{-1}
fn inv_ntt(f: &Poly) -> Poly {
    let mut a = f.0;
    let mut i = 127usize;
    let mut len = 2usize;
    while len <= 128 {
        let mut start = 0;
        while start < N {
            let zeta = ZETAS[i];
            i = i.saturating_sub(1);
            for j in start..(start + len) {
                let t = a[j];
                a[j] = mod_q(t + a[j + len]);
                a[j + len] = mod_q(zeta * mod_q(a[j + len] - t));
            }
            start += 2 * len;
        }
        len <<= 1;
    }
    // 3303 = 128^{-1} mod 3329
    for coeff in &mut a {
        *coeff = mod_q(*coeff * 3303);
    }
    Poly(a)
}

/// FIPS 203 Algorithm 11 & 12: MultiplyNTTs
fn multiply_ntts(f: &Poly, g: &Poly) -> Poly {
    let mut h = [0i32; N];
    for i in 0..128 {
        let a0 = f.0[2 * i];
        let a1 = f.0[2 * i + 1];
        let b0 = g.0[2 * i];
        let b1 = g.0[2 * i + 1];
        let gamma = GAMMAS[i];
        h[2 * i] = mod_q(a0 * b0 + mod_q(a1 * b1) * gamma);
        h[2 * i + 1] = mod_q(a0 * b1 + a1 * b0);
    }
    Poly(h)
}

fn poly_add(a: &Poly, b: &Poly) -> Poly {
    let mut out = [0i32; N];
    for i in 0..N {
        out[i] = mod_q(a.0[i] + b.0[i]);
    }
    Poly(out)
}

fn poly_sub(a: &Poly, b: &Poly) -> Poly {
    let mut out = [0i32; N];
    for i in 0..N {
        out[i] = mod_q(a.0[i] - b.0[i]);
    }
    Poly(out)
}

/// FIPS 203 Compress_d(x)
#[inline]
fn compress(d: usize, x: i32) -> u16 {
    let x = mod_q(x) as u64;
    let shifted = (x << d) + (Q as u64 / 2);
    ((shifted / Q as u64) & ((1u64 << d) - 1)) as u16
}

/// FIPS 203 Decompress_d(y)
#[inline]
fn decompress(d: usize, y: u16) -> i32 {
    let prod = (y as u64) * (Q as u64);
    let rounded = (prod + (1u64 << (d - 1))) >> d;
    mod_q(rounded as i32)
}

/// FIPS 203 Algorithm 5: ByteEncode_d
fn byte_encode(d: usize, coeffs: &[u16; N]) -> Vec<u8> {
    let mut out = vec![0u8; 32 * d];
    let mut bit_pos = 0usize;
    for &c in coeffs.iter() {
        for b in 0..d {
            if ((c >> b) & 1) != 0 {
                out[bit_pos / 8] |= 1u8 << (bit_pos % 8);
            }
            bit_pos += 1;
        }
    }
    out
}

/// FIPS 203 Algorithm 6: ByteDecode_d
fn byte_decode(d: usize, bytes: &[u8]) -> [u16; N] {
    let mut coeffs = [0u16; N];
    let mut bit_pos = 0usize;
    let m: u16 = if d == 12 { Q as u16 } else { 1u16 << d };
    for c in coeffs.iter_mut() {
        let mut val = 0u16;
        for b in 0..d {
            let bit = (bytes[bit_pos / 8] >> (bit_pos % 8)) & 1;
            val |= (bit as u16) << b;
            bit_pos += 1;
        }
        *c = val % m;
    }
    coeffs
}

fn poly_to_u16(p: &Poly) -> [u16; N] {
    let mut out = [0u16; N];
    for i in 0..N {
        out[i] = mod_q(p.0[i]) as u16;
    }
    out
}

fn u16_to_poly(arr: &[u16; N]) -> Poly {
    let mut out = [0i32; N];
    for i in 0..N {
        out[i] = arr[i] as i32;
    }
    Poly(out)
}

/// FIPS 203 Algorithm 7: SampleNTT
fn sample_ntt(rho: &[u8; 32], col: u8, row: u8) -> Poly {
    let mut xof = shake128();
    xof.absorb(rho);
    xof.absorb(&[col, row]);

    let mut a = [0i32; N];
    let mut j = 0usize;
    let mut buf = [0u8; 3];
    while j < N {
        xof.squeeze(&mut buf);
        let d1 = (buf[0] as u16) | (((buf[1] & 0x0F) as u16) << 8);
        let d2 = ((buf[1] >> 4) as u16) | ((buf[2] as u16) << 4);
        if (d1 as i32) < Q {
            a[j] = d1 as i32;
            j += 1;
        }
        if (d2 as i32) < Q && j < N {
            a[j] = d2 as i32;
            j += 1;
        }
    }
    Poly(a)
}

/// FIPS 203 Algorithm 8: SamplePolyCBD_2 (eta = 2 for ML-KEM-768)
fn sample_poly_cbd2(sigma: &[u8; 32], nonce: u8) -> Poly {
    let mut input = [0u8; 33];
    input[..32].copy_from_slice(sigma);
    input[32] = nonce;
    let mut bytes = [0u8; 128]; // 64 * eta = 128
    shake256_xof(&input, &mut bytes);

    let mut f = [0i32; N];
    for i in 0..N {
        let bit_base = 4 * i;
        let get_bit = |idx: usize| -> i32 { ((bytes[idx / 8] >> (idx % 8)) & 1) as i32 };
        let x = get_bit(bit_base) + get_bit(bit_base + 1);
        let y = get_bit(bit_base + 2) + get_bit(bit_base + 3);
        f[i] = mod_q(x - y);
    }
    Poly(f)
}

/// FIPS 203 Algorithm 13: K-PKE.KeyGen
fn k_pke_keygen(d: &[u8; 32]) -> ([u8; EK_BYTES], [u8; DK_PKE_BYTES]) {
    let mut g_in = [0u8; 33];
    g_in[..32].copy_from_slice(d);
    g_in[32] = K as u8;
    let g_out = sha3_512(&g_in);

    let mut rho = [0u8; 32];
    let mut sigma = [0u8; 32];
    rho.copy_from_slice(&g_out[..32]);
    sigma.copy_from_slice(&g_out[32..]);

    let mut a_hat = [[Poly::default(); K]; K];
    for i in 0..K {
        for j in 0..K {
            a_hat[i][j] = sample_ntt(&rho, j as u8, i as u8);
        }
    }

    let mut s_hat = [Poly::default(); K];
    let mut e_hat = [Poly::default(); K];
    for i in 0..K {
        s_hat[i] = ntt(&sample_poly_cbd2(&sigma, i as u8));
    }
    for i in 0..K {
        e_hat[i] = ntt(&sample_poly_cbd2(&sigma, (K + i) as u8));
    }

    // t_hat = A_hat * s_hat + e_hat
    let mut t_hat = [Poly::default(); K];
    for i in 0..K {
        let mut acc = e_hat[i];
        for j in 0..K {
            let prod = multiply_ntts(&a_hat[i][j], &s_hat[j]);
            acc = poly_add(&acc, &prod);
        }
        t_hat[i] = acc;
    }

    let mut ek_pke = [0u8; EK_BYTES];
    for i in 0..K {
        let encoded = byte_encode(12, &poly_to_u16(&t_hat[i]));
        ek_pke[i * 384..(i + 1) * 384].copy_from_slice(&encoded);
    }
    ek_pke[384 * K..].copy_from_slice(&rho);

    let mut dk_pke = [0u8; DK_PKE_BYTES];
    for i in 0..K {
        let encoded = byte_encode(12, &poly_to_u16(&s_hat[i]));
        dk_pke[i * 384..(i + 1) * 384].copy_from_slice(&encoded);
    }

    (ek_pke, dk_pke)
}

/// FIPS 203 Algorithm 14: K-PKE.Encrypt
fn k_pke_encrypt(ek_pke: &[u8; EK_BYTES], m: &[u8; 32], r_seed: &[u8; 32]) -> [u8; CT_BYTES] {
    let mut t_hat = [Poly::default(); K];
    for i in 0..K {
        t_hat[i] = u16_to_poly(&byte_decode(12, &ek_pke[i * 384..(i + 1) * 384]));
    }
    let mut rho = [0u8; 32];
    rho.copy_from_slice(&ek_pke[384 * K..]);

    let mut a_hat = [[Poly::default(); K]; K];
    for i in 0..K {
        for j in 0..K {
            a_hat[i][j] = sample_ntt(&rho, j as u8, i as u8);
        }
    }

    let mut y_hat = [Poly::default(); K];
    let mut e1 = [Poly::default(); K];
    for i in 0..K {
        y_hat[i] = ntt(&sample_poly_cbd2(r_seed, i as u8));
    }
    for i in 0..K {
        e1[i] = sample_poly_cbd2(r_seed, (K + i) as u8);
    }
    let e2 = sample_poly_cbd2(r_seed, (2 * K) as u8);

    // u = NTT^{-1}(A_hat^T * y_hat) + e1
    let mut u = [Poly::default(); K];
    for i in 0..K {
        let mut acc = Poly::default();
        for j in 0..K {
            let prod = multiply_ntts(&a_hat[j][i], &y_hat[j]);
            acc = poly_add(&acc, &prod);
        }
        u[i] = poly_add(&inv_ntt(&acc), &e1[i]);
    }

    // mu = Decompress_1(ByteDecode_1(m))
    let m_bits = byte_decode(1, m);
    let mut mu = Poly::default();
    for i in 0..N {
        mu.0[i] = decompress(1, m_bits[i]);
    }

    // v = NTT^{-1}(t_hat^T * y_hat) + e2 + mu
    let mut v_hat = Poly::default();
    for i in 0..K {
        let prod = multiply_ntts(&t_hat[i], &y_hat[i]);
        v_hat = poly_add(&v_hat, &prod);
    }
    let v = poly_add(&poly_add(&inv_ntt(&v_hat), &e2), &mu);

    let mut ct = [0u8; CT_BYTES];
    let c1_poly_len = 32 * DU; // 320
    for i in 0..K {
        let mut comp = [0u16; N];
        for j in 0..N {
            comp[j] = compress(DU, u[i].0[j]);
        }
        let encoded = byte_encode(DU, &comp);
        ct[i * c1_poly_len..(i + 1) * c1_poly_len].copy_from_slice(&encoded);
    }

    let mut comp_v = [0u16; N];
    for j in 0..N {
        comp_v[j] = compress(DV, v.0[j]);
    }
    let encoded_v = byte_encode(DV, &comp_v);
    ct[K * c1_poly_len..].copy_from_slice(&encoded_v);

    ct
}

/// FIPS 203 Algorithm 15: K-PKE.Decrypt
fn k_pke_decrypt(dk_pke: &[u8; DK_PKE_BYTES], ct: &[u8; CT_BYTES]) -> [u8; 32] {
    let c1_poly_len = 32 * DU;
    let mut u_hat = [Poly::default(); K];
    for i in 0..K {
        let dec = byte_decode(DU, &ct[i * c1_poly_len..(i + 1) * c1_poly_len]);
        let mut p = Poly::default();
        for j in 0..N {
            p.0[j] = decompress(DU, dec[j]);
        }
        u_hat[i] = ntt(&p);
    }

    let dec_v = byte_decode(DV, &ct[K * c1_poly_len..]);
    let mut v = Poly::default();
    for j in 0..N {
        v.0[j] = decompress(DV, dec_v[j]);
    }

    let mut s_hat = [Poly::default(); K];
    for i in 0..K {
        s_hat[i] = u16_to_poly(&byte_decode(12, &dk_pke[i * 384..(i + 1) * 384]));
    }

    let mut acc = Poly::default();
    for i in 0..K {
        let prod = multiply_ntts(&s_hat[i], &u_hat[i]);
        acc = poly_add(&acc, &prod);
    }
    let w = poly_sub(&v, &inv_ntt(&acc));

    let mut m_bits = [0u16; N];
    for i in 0..N {
        m_bits[i] = compress(1, w.0[i]);
    }
    let encoded = byte_encode(1, &m_bits);
    let mut m = [0u8; 32];
    m.copy_from_slice(&encoded);
    m
}

/// ML-KEM-768 Encapsulation Key (1,184 bytes) and Decapsulation Key (2,400 bytes).
#[derive(Clone)]
pub struct MlKem768Keypair {
    pub ek: [u8; EK_BYTES],
    pub dk: [u8; DK_BYTES],
}

impl MlKem768Keypair {
    /// FIPS 203 Algorithm 19: ML-KEM.KeyGen
    pub fn generate() -> Self {
        let mut d = [0u8; 32];
        let mut z = [0u8; 32];
        let mut rng = rand::thread_rng();
        rng.fill_bytes(&mut d);
        rng.fill_bytes(&mut z);
        Self::generate_from_seeds(&d, &z)
    }

    /// FIPS 203 Algorithm 16: ML-KEM.KeyGen_internal
    pub fn generate_from_seeds(d: &[u8; 32], z: &[u8; 32]) -> Self {
        let (ek, dk_pke) = k_pke_keygen(d);
        let h_ek = sha3_256(&ek);

        let mut dk = [0u8; DK_BYTES];
        dk[0..DK_PKE_BYTES].copy_from_slice(&dk_pke);
        dk[DK_PKE_BYTES..DK_PKE_BYTES + EK_BYTES].copy_from_slice(&ek);
        dk[DK_PKE_BYTES + EK_BYTES..DK_PKE_BYTES + EK_BYTES + 32].copy_from_slice(&h_ek);
        dk[DK_PKE_BYTES + EK_BYTES + 32..].copy_from_slice(z);

        Self { ek, dk }
    }

    pub fn to_bytes(&self) -> Vec<u8> {
        let mut out = Vec::with_capacity(EK_BYTES + DK_BYTES);
        out.extend_from_slice(&self.ek);
        out.extend_from_slice(&self.dk);
        out
    }

    pub fn from_bytes(bytes: &[u8]) -> Result<Self, String> {
        if bytes.len() != EK_BYTES + DK_BYTES {
            return Err("Invalid ML-KEM-768 keypair length".to_string());
        }
        let mut ek = [0u8; EK_BYTES];
        let mut dk = [0u8; DK_BYTES];
        ek.copy_from_slice(&bytes[..EK_BYTES]);
        dk.copy_from_slice(&bytes[EK_BYTES..]);
        Ok(Self { ek, dk })
    }
}

/// FIPS 203 Algorithm 20: ML-KEM.Encaps
pub fn encaps(ek: &[u8; EK_BYTES]) -> ([u8; CT_BYTES], [u8; SS_BYTES]) {
    let mut m = [0u8; 32];
    rand::thread_rng().fill_bytes(&mut m);
    encaps_internal(ek, &m)
}

/// FIPS 203 Algorithm 17: ML-KEM.Encaps_internal
pub fn encaps_internal(ek: &[u8; EK_BYTES], m: &[u8; 32]) -> ([u8; CT_BYTES], [u8; SS_BYTES]) {
    let h_ek = sha3_256(ek);
    let mut g_in = [0u8; 64];
    g_in[..32].copy_from_slice(m);
    g_in[32..].copy_from_slice(&h_ek);
    let g_out = sha3_512(&g_in);

    let mut k_shared = [0u8; SS_BYTES];
    let mut r_seed = [0u8; 32];
    k_shared.copy_from_slice(&g_out[..32]);
    r_seed.copy_from_slice(&g_out[32..]);

    let ct = k_pke_encrypt(ek, m, &r_seed);
    (ct, k_shared)
}

/// FIPS 203 Algorithm 21 / 18: ML-KEM.Decaps (with constant-time implicit rejection)
pub fn decaps(dk: &[u8; DK_BYTES], ct: &[u8; CT_BYTES]) -> [u8; SS_BYTES] {
    let mut dk_pke = [0u8; DK_PKE_BYTES];
    let mut ek_pke = [0u8; EK_BYTES];
    let mut h_ek = [0u8; 32];
    let mut z = [0u8; 32];

    dk_pke.copy_from_slice(&dk[0..DK_PKE_BYTES]);
    ek_pke.copy_from_slice(&dk[DK_PKE_BYTES..DK_PKE_BYTES + EK_BYTES]);
    h_ek.copy_from_slice(&dk[DK_PKE_BYTES + EK_BYTES..DK_PKE_BYTES + EK_BYTES + 32]);
    z.copy_from_slice(&dk[DK_PKE_BYTES + EK_BYTES + 32..]);

    let m_prime = k_pke_decrypt(&dk_pke, ct);

    let mut g_in = [0u8; 64];
    g_in[..32].copy_from_slice(&m_prime);
    g_in[32..].copy_from_slice(&h_ek);
    let g_out = sha3_512(&g_in);

    let mut k_prime = [0u8; SS_BYTES];
    let mut r_prime = [0u8; 32];
    k_prime.copy_from_slice(&g_out[..32]);
    r_prime.copy_from_slice(&g_out[32..]);

    // Implicit rejection key: K_bar = J(z || c) = SHAKE256(z || c, 32)
    let mut j_in = Vec::with_capacity(32 + CT_BYTES);
    j_in.extend_from_slice(&z);
    j_in.extend_from_slice(ct);
    let mut k_bar = [0u8; SS_BYTES];
    shake256_xof(&j_in, &mut k_bar);

    let ct_prime = k_pke_encrypt(&ek_pke, &m_prime, &r_prime);
    let valid = ct_eq(ct, &ct_prime);

    let mask = if valid { 0xFFu8 } else { 0x00u8 };
    let mut out = [0u8; SS_BYTES];
    for i in 0..SS_BYTES {
        out[i] = (k_prime[i] & mask) | (k_bar[i] & !mask);
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_ml_kem_768_roundtrip() {
        let kp = MlKem768Keypair::generate();
        assert_eq!(kp.ek.len(), 1184);
        assert_eq!(kp.dk.len(), 2400);

        let (ct, ss_enc) = encaps(&kp.ek);
        assert_eq!(ct.len(), 1088);
        assert_eq!(ss_enc.len(), 32);

        let ss_dec = decaps(&kp.dk, &ct);
        assert_eq!(ss_enc, ss_dec, "ML-KEM-768 shared secrets must match");
    }

    #[test]
    fn test_ml_kem_768_implicit_rejection_on_tampered_ct() {
        let kp = MlKem768Keypair::generate();
        let (mut ct, ss_enc) = encaps(&kp.ek);
        ct[42] ^= 0x01; // Flip a single bit in the ciphertext
        let ss_dec = decaps(&kp.dk, &ct);
        assert_ne!(
            ss_enc, ss_dec,
            "Tampered ciphertext must trigger implicit rejection"
        );
    }
}
