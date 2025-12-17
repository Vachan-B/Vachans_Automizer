use std::collections::VecDeque;

pub struct EntropyScanner {
    window: VecDeque<u8>,
    counts: [u32; 256],
    pub current_entropy: f64,
    window_size: usize,
    threshold: f64,
}

impl EntropyScanner {
    pub fn new(window_size: usize, threshold: f64) -> Self {
        Self {
            window: VecDeque::with_capacity(window_size),
            counts: [0; 256],
            current_entropy: 0.0,
            window_size,
            threshold,
        }
    }

    /// Pushes a byte into the rolling window.
    /// Returns true if entropy exceeds threshold (Trigger).
    pub fn push(&mut self, byte: u8) -> bool {
        // 1. Add new byte
        self.window.push_back(byte);
        // let old_count = self.counts[byte as usize]; // Unused
        self.counts[byte as usize] += 1;
        
        // 2. Remove old byte if window is full
        if self.window.len() > self.window_size {
            if let Some(old_byte) = self.window.pop_front() {
                self.counts[old_byte as usize] -= 1;
            }
        }

        // 3. Recalculate entropy
        // Optimization: We could update entropy incrementally, but floating point errors might accumulate.
        // For N=256 (counts array), iterating is fast enough (256 ops).
        // True O(1) incremental update is possible but complex to get right with logs.
        // Given "minimise loc", re-scanning the 256 counts is O(1) relative to window size N.
        self.current_entropy = self.calculate_entropy();

        self.current_entropy > self.threshold
    }

    fn calculate_entropy(&self) -> f64 {
        let total = self.window.len() as f64;
        if total == 0.0 {
            return 0.0;
        }

        let mut entropy = 0.0;
        for &count in &self.counts {
            if count > 0 {
                let p = count as f64 / total;
                entropy -= p * p.log2();
            }
        }
        entropy
    }
}
