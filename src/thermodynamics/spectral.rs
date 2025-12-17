use rustfft::{FftPlanner, num_complex::Complex};

/// Calculates the Spectral Entropy of a signal frame.
pub fn spectral_entropy(signal: &[f64]) -> f64 {
    let n = signal.len();
    if n == 0 {
        return 0.0;
    }

    let mut planner = FftPlanner::new();
    let fft = planner.plan_fft_forward(n);

    let mut buffer: Vec<Complex<f64>> = signal.iter()
        .map(|&x| Complex { re: x, im: 0.0 })
        .collect();

    fft.process(&mut buffer);

    let mut psd = Vec::with_capacity(n / 2 + 1);
    let mut total_power = 0.0;

    for i in 0..=(n / 2) {
        let power = buffer[i].norm_sqr();
        psd.push(power);
        total_power += power;
    }

    if total_power == 0.0 {
        return 0.0;
    }

    let mut entropy = 0.0;
    for &power in &psd {
        if power > 0.0 {
            let p = power / total_power;
            entropy -= p * p.log2();
        }
    }

    entropy
}
