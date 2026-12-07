//! Pure-Rust NIST FIPS 202 (SHA-3 & SHAKE XOF) implementation.
//!
//! Used as the cryptographic sponge foundation for NIST FIPS 203 (ML-KEM-768),
//! NIST FIPS 204 (ML-DSA-65), and domain-separated password key derivation.
//! Zero SHA-2 / AES dependencies.

const KECCAK_ROUNDS: usize = 24;

const RC: [u64; KECCAK_ROUNDS] = [
    0x0000_0000_0000_0001,
    0x0000_0000_0000_8082,
    0x8000_0000_0000_808a,
    0x8000_0000_8000_8000,
    0x0000_0000_0000_808b,
    0x0000_0000_8000_0001,
    0x8000_0000_8000_8081,
    0x8000_0000_0000_8009,
    0x0000_0000_0000_008a,
    0x0000_0000_0000_0088,
    0x0000_0000_8000_8009,
    0x0000_0000_8000_000a,
    0x0000_0000_8000_808b,
    0x8000_0000_0000_008b,
    0x8000_0000_0000_8089,
    0x8000_0000_0000_8003,
    0x8000_0000_0000_8002,
    0x8000_0000_0000_0080,
    0x0000_0000_0000_800a,
    0x8000_0000_8000_000a,
    0x8000_0000_8000_8081,
    0x8000_0000_0000_8080,
    0x0000_0000_8000_0001,
    0x8000_0000_8000_8008,
];

const RHO: [u32; 24] = [
    1, 3, 6, 10, 15, 21, 28, 36, 45, 55, 2, 14, 27, 41, 56, 8, 25, 43, 62, 18, 39, 61, 20, 44,
];

const PI: [usize; 24] = [
    10, 7, 11, 17, 18, 3, 5, 16, 8, 21, 24, 4, 15, 23, 19, 13, 12, 2, 20, 14, 22, 9, 6, 1,
];

/// Keccak-f[1600] permutation on a 25-lane (200-byte) state.
pub fn keccak_f1600(state: &mut [u64; 25]) {
    for &rc in &RC {
        // Theta
        let mut c = [0u64; 5];
        for x in 0..5 {
            c[x] = state[x] ^ state[x + 5] ^ state[x + 10] ^ state[x + 15] ^ state[x + 20];
        }
        let mut d = [0u64; 5];
        for x in 0..5 {
            d[x] = c[(x + 4) % 5] ^ c[(x + 1) % 5].rotate_left(1);
        }
        for y in 0..5 {
            for x in 0..5 {
                state[x + 5 * y] ^= d[x];
            }
        }

        // Rho and Pi
        let mut current = state[1];
        for i in 0..24 {
            let j = PI[i];
            let temp = state[j];
            state[j] = current.rotate_left(RHO[i]);
            current = temp;
        }

        // Chi
        for y in 0..5 {
            let row = [
                state[5 * y],
                state[5 * y + 1],
                state[5 * y + 2],
                state[5 * y + 3],
                state[5 * y + 4],
            ];
            for x in 0..5 {
                state[5 * y + x] = row[x] ^ ((!row[(x + 1) % 5]) & row[(x + 2) % 5]);
            }
        }

        // Iota
        state[0] ^= rc;
    }
}

/// Generic Keccak sponge supporting SHA3-256, SHA3-512, SHAKE128, and SHAKE256.
#[derive(Clone)]
pub struct Sponge {
    state: [u64; 25],
    rate: usize,
    pos: usize,
    domain_sep: u8,
    finalized: bool,
}

impl Sponge {
    pub fn new(rate: usize, domain_sep: u8) -> Self {
        Self {
            state: [0u64; 25],
            rate,
            pos: 0,
            domain_sep,
            finalized: false,
        }
    }

    pub fn absorb(&mut self, data: &[u8]) {
        debug_assert!(!self.finalized, "cannot absorb after squeezing");
        let mut idx = 0;
        while idx < data.len() {
            let lane_idx = self.pos / 8;
            let byte_offset = self.pos % 8;
            self.state[lane_idx] ^= (data[idx] as u64) << (8 * byte_offset);
            self.pos += 1;
            idx += 1;
            if self.pos == self.rate {
                keccak_f1600(&mut self.state);
                self.pos = 0;
            }
        }
    }

    fn finalize(&mut self) {
        if self.finalized {
            return;
        }
        let lane_idx = self.pos / 8;
        let byte_offset = self.pos % 8;
        self.state[lane_idx] ^= (self.domain_sep as u64) << (8 * byte_offset);

        let last_lane = (self.rate - 1) / 8;
        let last_offset = (self.rate - 1) % 8;
        self.state[last_lane] ^= 0x80u64 << (8 * last_offset);

        keccak_f1600(&mut self.state);
        self.pos = 0;
        self.finalized = true;
    }

    pub fn squeeze(&mut self, out: &mut [u8]) {
        self.finalize();
        let mut idx = 0;
        while idx < out.len() {
            if self.pos == self.rate {
                keccak_f1600(&mut self.state);
                self.pos = 0;
            }
            let lane_idx = self.pos / 8;
            let byte_offset = self.pos % 8;
            out[idx] = ((self.state[lane_idx] >> (8 * byte_offset)) & 0xFF) as u8;
            self.pos += 1;
            idx += 1;
        }
    }
}

/// SHA3-256 (FIPS 202, rate = 136 bytes, domain = 0x06)
pub fn sha3_256(data: &[u8]) -> [u8; 32] {
    let mut s = Sponge::new(136, 0x06);
    s.absorb(data);
    let mut out = [0u8; 32];
    s.squeeze(&mut out);
    out
}

/// SHA3-512 (FIPS 202, rate = 72 bytes, domain = 0x06)
pub fn sha3_512(data: &[u8]) -> [u8; 64] {
    let mut s = Sponge::new(72, 0x06);
    s.absorb(data);
    let mut out = [0u8; 64];
    s.squeeze(&mut out);
    out
}

/// Streaming SHAKE128 XOF (FIPS 202, rate = 168 bytes, domain = 0x1F)
pub fn shake128() -> Sponge {
    Sponge::new(168, 0x1F)
}

/// Streaming SHAKE256 XOF (FIPS 202, rate = 136 bytes, domain = 0x1F)
pub fn shake256() -> Sponge {
    Sponge::new(136, 0x1F)
}

/// One-shot SHAKE256 producing `out_len` bytes.
pub fn shake256_xof(data: &[u8], out: &mut [u8]) {
    let mut s = shake256();
    s.absorb(data);
    s.squeeze(out);
}

/// Constant-time byte-slice equality check.
pub fn ct_eq(a: &[u8], b: &[u8]) -> bool {
    if a.len() != b.len() {
        return false;
    }
    let mut diff = 0u8;
    for (&x, &y) in a.iter().zip(b.iter()) {
        diff |= x ^ y;
    }
    diff == 0
}

/// Domain-separated iterated SHAKE256 password KDF (100,000 rounds, zero SHA-2).
pub fn derive_password_verifier(password: &str, salt: &[u8]) -> [u8; 32] {
    const ROUNDS: u32 = 100_000;
    let mut state = [0u8; 32];
    {
        let mut s = shake256();
        s.absorb(b"Ankhvault-PQC-KDF-v2");
        s.absorb(&(salt.len() as u32).to_le_bytes());
        s.absorb(salt);
        s.absorb(&(password.len() as u32).to_le_bytes());
        s.absorb(password.as_bytes());
        s.squeeze(&mut state);
    }
    for round in 0..ROUNDS {
        let mut s = shake256();
        s.absorb(&state);
        s.absorb(salt);
        s.absorb(&round.to_le_bytes());
        s.squeeze(&mut state);
    }
    state
}

#[cfg(test)]
mod tests {
    use super::*;

    fn to_hex(bytes: &[u8]) -> String {
        bytes.iter().map(|b| format!("{:02x}", b)).collect()
    }

    #[test]
    fn test_fips202_sha3_256_empty() {
        // Official NIST FIPS 202 test vector for SHA3-256("")
        let digest = sha3_256(b"");
        assert_eq!(
            to_hex(&digest),
            "a7ffc6f8bf1ed76651c14756a061d662f580ff4de43b49fa82d80a4b80f8434a"
        );
    }

    #[test]
    fn test_fips202_sha3_512_abc() {
        // Official NIST FIPS 202 test vector for SHA3-512("abc")
        let digest = sha3_512(b"abc");
        assert_eq!(
            to_hex(&digest),
            "b751850b1a57168a5693cd924b6b096e08f621827444f70d884f5d0240d2712e10e116e9192af3c91a7ec57647e3934057340b4cf408d5a56592f8274eec53f0"
        );
    }

    #[test]
    fn test_fips202_shake256_empty() {
        // Official NIST FIPS 202 test vector for SHAKE256("", 32)
        let mut out = [0u8; 32];
        shake256_xof(b"", &mut out);
        assert_eq!(
            to_hex(&out),
            "46b9dd2b0ba88d13233b3feb743eeb243fcd52ea62b81b82b50c27646ed5762f"
        );
    }
}
