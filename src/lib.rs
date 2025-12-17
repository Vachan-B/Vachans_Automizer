pub mod hdc;
pub mod thermodynamics;
pub mod spatial;
pub mod encoding;

use crate::hdc::Hypervector;
use crate::thermodynamics::EntropyScanner;
use crate::spatial::HilbertWalker;
use crate::encoding::{GridEncoder, RandomProjection};

pub struct UniversalPacket {
    pub data: Hypervector,
    pub entropy: f64,
    pub coords: (u32, u32),
}

pub enum Modality {
    Image2D,
    Audio1D,
    // Video3D,
}

pub fn ingest_stream(raw_bytes: &[u8], modality: Modality) -> Vec<UniversalPacket> {
    let mut scanner = EntropyScanner::new(16, 3.5); // Window=16, Threshold=3.5 (Tuned)
    let grid_encoder = GridEncoder::new(10); // 10 scales
    let content_encoder = RandomProjection::new(16); // Patch size approx
    
    let mut buffer = Vec::new();
    let mut packets = Vec::new();
    
    // 1. Linearize
    // For simplicity, assuming raw_bytes matches the Hilbert curve length for now.
    // In reality, we'd need to map bytes to the walker.
    let mut walker = HilbertWalker::new(8); // 256x256 image example
    
    for &byte in raw_bytes {
        buffer.push(byte);
        
        let coords = match modality {
            Modality::Image2D => walker.next().unwrap_or((0, 0)),
            Modality::Audio1D => (buffer.len() as u32, 0),
        };

        // 2. Thermodynamic Segmentation
        // println!("Entropy: {}", scanner.current_entropy); // Debug
        if scanner.push(byte) {
            // println!("Triggered! Entropy: {}", scanner.current_entropy);
            // 3. Trigger! We have a patch.
            
            // Encode Content
            let content_hv = content_encoder.project(&buffer);
            
            // Encode Context (Grid Cells)
            // Normalize coords to 0..1 for grid encoder? Or use raw.
            let loc_hv = grid_encoder.encode_position(coords.0 as f64); 
            // TODO: Bind y-coordinate for 2D
            
            // 4. Bind into Holographic Shard
            let shard = content_hv.bind(&loc_hv);
            
            packets.push(UniversalPacket {
                data: shard,
                entropy: scanner.current_entropy,
                coords,
            });
            
            buffer.clear();
        }
    }
    
    packets
}
