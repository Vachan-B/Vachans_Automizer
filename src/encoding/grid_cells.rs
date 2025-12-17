use crate::hdc::Hypervector;

pub struct GridEncoder {
    // Random "Scale" vectors for different frequencies
    scales: Vec<Hypervector>,
    frequencies: Vec<f64>,
}

impl GridEncoder {
    pub fn new(num_scales: usize) -> Self {
        let mut scales = Vec::with_capacity(num_scales);
        let mut frequencies = Vec::with_capacity(num_scales);
        
        for i in 0..num_scales {
            scales.push(Hypervector::random());
            // Example frequencies: geometric progression or primes
            frequencies.push((i + 1) as f64); 
        }
        
        Self { scales, frequencies }
    }

    /// Encodes a continuous position x into a Hypervector.
    /// L(x) = Shift(S1, x*k1) XOR Shift(S2, x*k2)...
    pub fn encode_position(&self, x: f64) -> Hypervector {
        let mut final_vec = Hypervector::new(); // Start with zero (identity for XOR)
        
        for (i, scale_vec) in self.scales.iter().enumerate() {
            let shift_amount = (x * self.frequencies[i]) as usize;
            final_vec = final_vec.bind(&scale_vec.permute(shift_amount));
        }
        
        final_vec
    }
}
