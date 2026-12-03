//! Deterministic cross-platform PRNG (`FNV-1a` 64-bit -> `SplitMix64` -> `Xoshiro256++`).

const FNV1A_OFFSET_BASIS: u64 = 0xcbf2_9ce4_8422_2325;
const FNV1A_PRIME: u64 = 0x0100_0000_01b3;

const SPLITMIX64_GAMMA: u64 = 0x9e37_79b9_7f4a_7c15;
const SPLITMIX64_MUL1: u64 = 0xbf58_476d_1ce4_e5b9;
const SPLITMIX64_MUL2: u64 = 0x94d0_49bb_1331_11eb;

/// Computes a deterministic 64-bit `FNV-1a` hash over arbitrary bytes.
#[must_use]
pub const fn fnv1a_64(bytes: &[u8]) -> u64 {
    let mut hash = FNV1A_OFFSET_BASIS;
    let mut i = 0;
    while i < bytes.len() {
        hash ^= bytes[i] as u64;
        hash = hash.wrapping_mul(FNV1A_PRIME);
        i += 1;
    }
    hash
}

/// Computes the canonical 64-bit world seed from a GitHub username
/// (trimmed and ASCII-lowercased before hashing).
#[must_use]
pub fn seed_from_username(username: &str) -> u64 {
    let mut hash = FNV1A_OFFSET_BASIS;
    for byte in username.trim().bytes() {
        hash ^= u64::from(byte.to_ascii_lowercase());
        hash = hash.wrapping_mul(FNV1A_PRIME);
    }
    hash
}

/// Advances one step of `SplitMix64`, returning `(next_state, mixed_output)`.
#[inline]
const fn splitmix64_next(state: u64) -> (u64, u64) {
    let next = state.wrapping_add(SPLITMIX64_GAMMA);
    let mut z = next;
    z = (z ^ (z >> 30)).wrapping_mul(SPLITMIX64_MUL1);
    z = (z ^ (z >> 27)).wrapping_mul(SPLITMIX64_MUL2);
    (next, z ^ (z >> 31))
}

/// Deterministic `Xoshiro256++` generator seeded via `SplitMix64`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SeededRng {
    seed: u64,
    state: [u64; 4],
}

impl SeededRng {
    /// Creates a new generator from a 64-bit seed using `SplitMix64` expansion.
    #[must_use]
    pub const fn from_seed(seed: u64) -> Self {
        let (s, s0) = splitmix64_next(seed);
        let (s, s1) = splitmix64_next(s);
        let (s, s2) = splitmix64_next(s);
        let (_, s3) = splitmix64_next(s);

        let state = if (s0 | s1 | s2 | s3) == 0 {
            [SPLITMIX64_GAMMA, SPLITMIX64_MUL1, SPLITMIX64_MUL2, 1]
        } else {
            [s0, s1, s2, s3]
        };

        Self { seed, state }
    }

    /// Convenience constructor deriving the seed from a username.
    #[must_use]
    pub fn from_username(username: &str) -> Self {
        Self::from_seed(seed_from_username(username))
    }

    /// Returns the original 64-bit seed.
    #[must_use]
    pub const fn seed(&self) -> u64 {
        self.seed
    }

    /// Derives an independent deterministic child stream for a named subsystem
    /// (e.g. `"sky"`, `"terrain"`, `"props"`, `"particles"`).
    #[must_use]
    pub fn fork(&self, domain_tag: &str) -> Self {
        let combined = self.seed ^ fnv1a_64(domain_tag.as_bytes());
        let (_, child_seed) = splitmix64_next(combined);
        Self::from_seed(child_seed)
    }

    /// Advances state and returns the next `u64`.
    #[inline]
    pub fn next_u64(&mut self) -> u64 {
        let result = self.state[0]
            .wrapping_add(self.state[3])
            .rotate_left(23)
            .wrapping_add(self.state[0]);

        let t = self.state[1] << 17;

        self.state[2] ^= self.state[0];
        self.state[3] ^= self.state[1];
        self.state[1] ^= self.state[2];
        self.state[0] ^= self.state[3];

        self.state[2] ^= t;
        self.state[3] = self.state[3].rotate_left(45);

        result
    }

    /// Returns a uniform `u32` in `0..bound` using Lemire/rejection sampling
    /// (returns `0` if `bound == 0`).
    pub fn gen_range_u32(&mut self, bound: u32) -> u32 {
        if bound <= 1 {
            return 0;
        }

        let bound64 = u64::from(bound);
        let mut x = (self.next_u64() >> 32) as u32;
        let mut m = u64::from(x) * bound64;
        let mut l = m as u32;

        if l < bound {
            let threshold = bound.wrapping_neg() % bound;
            while l < threshold {
                x = (self.next_u64() >> 32) as u32;
                m = u64::from(x) * bound64;
                l = m as u32;
            }
        }

        (m >> 32) as u32
    }

    /// Returns a uniform `i32` in `min..=max` (if `min >= max`, returns `min`).
    pub fn gen_range_i32(&mut self, min: i32, max: i32) -> i32 {
        if min >= max {
            return min;
        }

        let span = i64::from(max) - i64::from(min);
        let offset = if span == i64::from(u32::MAX) {
            i64::from((self.next_u64() >> 32) as u32)
        } else {
            i64::from(self.gen_range_u32((span + 1) as u32))
        };

        (i64::from(min) + offset) as i32
    }

    /// Returns a uniform `usize` in `0..bound` (returns `0` if `bound == 0`).
    pub fn gen_range_usize(&mut self, bound: usize) -> usize {
        if bound <= 1 {
            return 0;
        }
        if let Ok(bound32) = u32::try_from(bound) {
            return self.gen_range_u32(bound32) as usize;
        }

        let bound64 = bound as u64;
        let bound128 = u128::from(bound64);
        let mut m = u128::from(self.next_u64()) * bound128;
        let mut l = m as u64;

        if l < bound64 {
            let threshold = bound64.wrapping_neg() % bound64;
            while l < threshold {
                m = u128::from(self.next_u64()) * bound128;
                l = m as u64;
            }
        }

        (m >> 64) as usize
    }

    /// Returns a uniform `f32` in `[0.0, 1.0)`.
    pub fn next_f32(&mut self) -> f32 {
        const INV_2_POW_24: f32 = 1.0 / 16_777_216.0;
        let bits = (self.next_u64() >> 40) as u32;
        (bits as f32) * INV_2_POW_24
    }

    /// Returns `true` with probability `p` clamped to `[0.0, 1.0]`.
    pub fn chance(&mut self, p: f32) -> bool {
        let roll = self.next_f32();
        if p.is_nan() {
            return false;
        }
        roll < p.clamp(0.0, 1.0)
    }

    /// Picks a deterministic element from a non-empty slice.
    #[must_use]
    pub fn choose<'a, T>(&mut self, items: &'a [T]) -> Option<&'a T> {
        if items.is_empty() {
            return None;
        }
        let idx = self.gen_range_usize(items.len());
        items.get(idx)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fnv1a_64_matches_known_reference_vectors() {
        assert_eq!(fnv1a_64(b""), 0xcbf2_9ce4_8422_2325);
        assert_eq!(fnv1a_64(b"a"), 0xaf63_dc4c_8601_ec8c);
        assert_eq!(fnv1a_64(b"foobar"), 0x8594_4171_f739_67e8);
    }

    #[test]
    fn seed_from_username_normalizes_case_and_whitespace() {
        let base = seed_from_username("octocat");
        assert_eq!(base, seed_from_username("OctoCat"));
        assert_eq!(base, seed_from_username("  OCTOCAT \n"));
        assert_eq!(base, fnv1a_64(b"octocat"));
        assert_ne!(base, seed_from_username("octocat2"));
    }

    #[test]
    fn seeded_rng_is_deterministic_across_instances() {
        let mut a = SeededRng::from_username("ferris-forge");
        let mut b = SeededRng::from_username("  FERRIS-FORGE ");

        assert_eq!(a.seed(), b.seed());
        for _ in 0..64 {
            assert_eq!(a.next_u64(), b.next_u64());
        }
    }

    #[test]
    fn fork_produces_independent_deterministic_substreams() {
        let root = SeededRng::from_username("thimira20011");
        let mut sky_a = root.fork("sky");
        let mut sky_b = root.fork("sky");
        let mut terrain = root.fork("terrain");
        let mut nested_same = sky_a.fork("sky");

        assert_eq!(sky_a.seed(), sky_b.seed());
        assert_ne!(sky_a.seed(), root.seed());
        assert_ne!(sky_a.seed(), terrain.seed());
        assert_ne!(nested_same.seed(), root.seed());

        let seq_a: Vec<u64> = (0..16).map(|_| sky_a.next_u64()).collect();
        let seq_b: Vec<u64> = (0..16).map(|_| sky_b.next_u64()).collect();
        let seq_t: Vec<u64> = (0..16).map(|_| terrain.next_u64()).collect();
        let seq_n: Vec<u64> = (0..16).map(|_| nested_same.next_u64()).collect();

        assert_eq!(seq_a, seq_b);
        assert_ne!(seq_a, seq_t);
        assert_ne!(seq_a, seq_n);
    }

    #[test]
    fn gen_range_u32_respects_bounds_and_zero_edge_case() {
        let mut rng = SeededRng::from_seed(42);
        assert_eq!(rng.gen_range_u32(0), 0);
        assert_eq!(rng.gen_range_u32(1), 0);

        let mut seen = [false; 7];
        for _ in 0..500 {
            let v = rng.gen_range_u32(7);
            assert!(v < 7);
            seen[v as usize] = true;
        }
        assert!(seen.iter().all(|&hit| hit));
    }

    #[test]
    fn gen_range_i32_handles_negative_and_full_i32_bounds() {
        let mut rng = SeededRng::from_seed(99);
        assert_eq!(rng.gen_range_i32(5, 5), 5);
        assert_eq!(rng.gen_range_i32(10, 3), 10);

        let mut saw_min = false;
        let mut saw_max = false;
        for _ in 0..500 {
            let v = rng.gen_range_i32(-3, 3);
            assert!((-3..=3).contains(&v));
            if v == -3 {
                saw_min = true;
            }
            if v == 3 {
                saw_max = true;
            }
        }
        assert!(saw_min && saw_max);

        // Full-range span must not overflow.
        for _ in 0..32 {
            let _ = rng.gen_range_i32(i32::MIN, i32::MAX);
        }
    }

    #[test]
    fn gen_range_usize_and_choose_behave_safely() {
        let mut rng = SeededRng::from_seed(7);
        assert_eq!(rng.gen_range_usize(0), 0);
        assert_eq!(rng.gen_range_usize(1), 0);
        assert_eq!(rng.choose::<u8>(&[]), None);

        let items = ["oak", "pine", "maple"];
        for _ in 0..64 {
            let picked = rng.choose(&items).expect("non-empty slice yields Some");
            assert!(items.contains(picked));
        }
    }

    #[test]
    fn next_f32_and_chance_stay_within_unit_interval() {
        let mut rng = SeededRng::from_seed(1_234_567);
        for _ in 0..1000 {
            let v = rng.next_f32();
            assert!((0.0..1.0).contains(&v));
        }

        for _ in 0..64 {
            assert!(!rng.chance(0.0));
            assert!(!rng.chance(-1.0));
            assert!(!rng.chance(f32::NAN));
            assert!(rng.chance(1.0));
            assert!(rng.chance(2.0));
            assert!(rng.chance(f32::INFINITY));
        }
    }
}
