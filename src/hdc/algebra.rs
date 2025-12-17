use rand::Rng;
use std::ops::{BitXor, BitXorAssign};

/// The dimensionality of the hypervector.
/// 10,000 bits is the standard for HDC.
/// We use u64 chunks for efficiency. 10000 / 64 = 156.25 -> 157 chunks.
pub const D: usize = 10_000;
const CHUNKS: usize = (D + 63) / 64;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Hypervector {
    pub data: [u64; CHUNKS],
}

impl Hypervector {
    /// Creates a new zero-initialized hypervector.
    pub fn new() -> Self {
        Self { data: [0; CHUNKS] }
    }

    /// Creates a random hypervector (approx 50% 1s and 0s).
    pub fn random() -> Self {
        let mut rng = rand::thread_rng();
        let mut data = [0; CHUNKS];
        for i in 0..CHUNKS {
            data[i] = rng.gen();
        }
        // Mask the last chunk to ensure exactly D bits (optional, but good for consistency)
        let unused_bits = (CHUNKS * 64) - D;
        if unused_bits > 0 {
            data[CHUNKS - 1] &= !0 >> unused_bits;
        }
        Self { data }
    }

    /// Binding operation (XOR).
    /// Associates two vectors. Invertible: A * B * B = A.
    pub fn bind(&self, other: &Self) -> Self {
        let mut result = self.clone();
        for i in 0..CHUNKS {
            result.data[i] ^= other.data[i];
        }
        result
    }

    /// Permutation (Cyclic Shift).
    /// Encodes sequence/order.
    pub fn permute(&self, shifts: i32) -> Self {
        let mut result = Self::new();
        let shifts = shifts.rem_euclid(D as i32) as usize;
        
        // This is a bit complex with u64 chunks. 
        // For a simple implementation, we can iterate bits, but that's slow.
        // Optimization: Shift whole chunks then remaining bits.
        // For now, implementing a bit-wise copy for correctness, optimize later.
        
        for i in 0..D {
            let source_idx = (i + D - shifts) % D;
            if self.get_bit(source_idx) {
                result.set_bit(i, true);
            }
        }
        result
    }

    /// Bundling (Majority Sum).
    /// Superposition of multiple vectors.
    /// Note: This is usually done by summing integer vectors and then thresholding.
    /// Since we store packed bits, we can't just "add" them.
    /// We need a temporary integer buffer for the bundle process.
    pub fn bundle(vectors: &[&Hypervector]) -> Self {
        let mut counts = vec![0u32; D];
        
        for vec in vectors {
            for i in 0..D {
                if vec.get_bit(i) {
                    counts[i] += 1;
                }
            }
        }

        let threshold = (vectors.len() / 2) as u32;
        let mut result = Self::new();
        for i in 0..D {
            if counts[i] > threshold {
                result.set_bit(i, true);
            } else if counts[i] == threshold && vectors.len() % 2 == 0 {
                 // Tie-breaking: usually random, but for determinism we can pick 0 or 1.
                 // Or use the existing bit from the first vector (common trick).
                 // For now, default to 0.
            }
        }
        result
    }

    // Helper to get a bit
    fn get_bit(&self, index: usize) -> bool {
        let chunk = index / 64;
        let offset = index % 64;
        (self.data[chunk] >> offset) & 1 == 1
    }

    // Helper to set a bit
    fn set_bit(&mut self, index: usize, value: bool) {
        let chunk = index / 64;
        let offset = index % 64;
        if value {
            self.data[chunk] |= 1 << offset;
        } else {
            self.data[chunk] &= !(1 << offset);
        }
    }
    
    /// Returns the Hamming distance between two hypervectors.
    /// ~0.5 for orthogonal vectors, ~0.0 for similar ones.
    pub fn similarity(&self, other: &Self) -> f64 {
        let mut diff_bits = 0;
        for i in 0..CHUNKS {
            diff_bits += (self.data[i] ^ other.data[i]).count_ones();
        }
        1.0 - (diff_bits as f64 / D as f64)
    }
}
