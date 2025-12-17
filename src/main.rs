use vachan_s_universal_binary_atomizer::{ingest_stream, Modality};
use std::fs;
use std::path::Path;

fn main() {
    println!("--- UNIVERSAL BINARY ATOMIZER ---");
    println!("Initializing Thermodynamic Engine...");

    // TEST: Ingest our own source code
    let file_path = "src/main.rs";
    
    // Safety check for file existence
    let raw_bytes = match fs::read(file_path) {
        Ok(bytes) => {
            println!("Loaded file: '{}' ({} bytes)", file_path, bytes.len());
            bytes
        },
        Err(_) => {
            println!("File not found. Using Synthetic Data.");
            let mut data = vec![0u8; 512]; // Silence
            let mut rng = rand::rng();
            use rand::Rng;
            for _ in 0..512 { data.push(rng.random()); } // Noise
            data
        }
    };

    // 1. THERMODYNAMIC INGESTION
    // We treat code as "Text" (1D), but you can try Image2D to see the Hilbert curve map it!
    let packets = ingest_stream(&raw_bytes, Modality::Image2D);

    println!("\n[THERMODYNAMICS]");
    println!("Input Entropy: Variable (Code Structure)");
    println!("Packets Generated: {}", packets.len());
    
    let compression = packets.len() as f32 / raw_bytes.len() as f32;
    println!("Thermodynamic Efficiency: {:.2}%", compression * 100.0);
    println!("(Note: Code has high entropy, so high packet count is expected)");

    // 2. HOLOGRAPHIC MEMORY
    println!("\n[HIPPOCAMPUS]");
    println!("Bundling state into Hypervector...");
    
    let all_vectors: Vec<_> = packets.iter().map(|p| p.data).collect();
    use vachan_s_universal_binary_atomizer::hdc::Hypervector;
    let memory = Hypervector::bundle(&all_vectors);
    
    // 3. RECALL CHECK
    if !packets.is_empty() {
        let target = &packets[packets.len() / 2]; // Pick a packet from the middle
        let dist = memory.hamming_distance(&target.data);
        println!("Trace Recall Test: {} bits (Random ≈ 5000)", dist);
    }
}
