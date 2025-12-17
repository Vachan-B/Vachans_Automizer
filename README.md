# Universal Binary Atomizer

> **"The Maxwell's Demon for Data"**

A thermodynamic ingestion engine that converts raw binary streams (Images, Audio, Text, Sensors) into **Holographic Hypervectors** (10,048-bit binary patterns) based on information density.

## Core Principles

1.  **Thermodynamic Segmentation**:
    *   Unlike tokenizers that chop data into fixed chunks, this engine scans the stream for "Surprise" (Entropy).
    *   **Low Entropy** (Silence/Structure) -> Compressed/Ignored.
    *   **High Entropy** (Noise/Edges) -> Triggered & Atomized.

2.  **Holographic Representation**:
    *   Every data packet is converted into a **10,048-bit Hypervector**.
    *   **Content** is bound with **Context** (Space/Time) using Vector Symbolic Architectures (HDC).
    *   Result: A "Holographic Shard" that contains both *what* and *where*.

3.  **Digital Hippocampus**:
    *   Shards are bundled (superposed) into a single **Episodic Memory**.
    *   Compresses time (sequences) into state (one vector).

## Architecture (The Crate)

*   `src/thermodynamics`: **EntropyScanner** (O(1) Rolling Histogram).
*   `src/spatial`: **HilbertWalker** (Locality-preserving linearization).
*   `src/hdc`: **Hypervector** Algebra (XOR, Majority, Shift).
*   `src/encoding`: **GridEncoder** (Fractional Power Encoding).

## Performance (Quine Test)

Ingesting its own source code (`src/main.rs`):

```
[THERMODYNAMICS]
Input Entropy: Variable (Code Structure)
Packets Generated: 565
Thermodynamic Efficiency: 28.65%
```

*   **28.65% Efficiency**: The engine successfully compressed the structured code, generating packets only for meaningful transitions.
*   **Trace Recall**: The bundled memory retained a trace of the individual packets (Distance < Random).

## Usage

```bash
cargo run
```

## License

Apache 2.0
