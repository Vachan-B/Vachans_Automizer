use image::{GrayImage, GenericImageView};

/// Calculates the local visual entropy of a region.
/// E(x, Omega) = - sum(p(k) * log2(p(k)))
/// where p(k) is the normalized frequency of intensity k.
pub fn visual_entropy(image_region: &GrayImage) -> f64 {
    let mut counts = [0u32; 256];
    let mut total_pixels = 0;

    for pixel in image_region.pixels() {
        counts[pixel.0[0] as usize] += 1;
        total_pixels += 1;
    }

    if total_pixels == 0 {
        return 0.0;
    }

    let total = total_pixels as f64;
    let mut entropy = 0.0;

    for &count in &counts {
        if count > 0 {
            let p = count as f64 / total;
            entropy -= p * p.log2();
        }
    }

    entropy
}
