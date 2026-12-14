// =============================================================================
// Lesson 05 - Quantization from scratch (int8, 4-bit, block-wise, GGUF-style)
// =============================================================================
// A 7-billion-parameter model in f16 needs 14 GB of memory. In 4-bit it needs
// about 4 GB. That is the difference between "needs a datacentre GPU" and
// "runs on a laptop". Quantization stores weights with fewer bits, plus a
// small *scale* so we can approximately recover the original numbers:
//
//     w  ≈  scale * q        where q is a small integer (int8: -127..127, int4: -8..7)
//
// This lesson builds three schemes by hand, measures the error each one
// introduces, and then compares with Candle's built-in GGML/GGUF formats
// (Q8_0, Q4_0) - the same formats llama.cpp and mistral.rs load from .gguf files.
//
// Run it:
//     cargo run --release -p l05-quantization
//
// Status: verified offline in this kit.
// =============================================================================

use anyhow::Result;
use candle_core::quantized::{GgmlDType, QTensor};
use candle_core::{Device, Tensor};

// ----------------------------------------------------------------------------
// Scheme A: one scale for the whole tensor (per-tensor absmax int8)
// ----------------------------------------------------------------------------
pub fn quantize_int8_per_tensor(w: &[f32]) -> (Vec<i8>, f32) {
    let absmax = w.iter().fold(0f32, |m, &x| m.max(x.abs()));
    let scale = if absmax == 0.0 { 1.0 } else { absmax / 127.0 };
    let q = w
        .iter()
        .map(|&x| (x / scale).round().clamp(-127.0, 127.0) as i8)
        .collect();
    (q, scale)
}

pub fn dequantize_int8_per_tensor(q: &[i8], scale: f32) -> Vec<f32> {
    q.iter().map(|&v| f32::from(v) * scale).collect()
}

// ----------------------------------------------------------------------------
// Scheme B: one scale per block of 32 weights (block-wise int8) - what Q8_0 does
// ----------------------------------------------------------------------------
pub const BLOCK: usize = 32;

pub fn quantize_int8_blockwise(w: &[f32]) -> (Vec<i8>, Vec<f32>) {
    let mut q = Vec::with_capacity(w.len());
    let mut scales = Vec::new();
    for block in w.chunks(BLOCK) {
        let (qb, s) = quantize_int8_per_tensor(block);
        q.extend(qb);
        scales.push(s);
    }
    (q, scales)
}

pub fn dequantize_int8_blockwise(q: &[i8], scales: &[f32]) -> Vec<f32> {
    q.chunks(BLOCK)
        .zip(scales)
        .flat_map(|(qb, &s)| dequantize_int8_per_tensor(qb, s))
        .collect()
}

// ----------------------------------------------------------------------------
// Scheme C: 4-bit, block-wise, two weights packed per byte - the idea of Q4_0
// ----------------------------------------------------------------------------
/// Returns packed bytes (2 weights each) and one scale per block.
pub fn quantize_int4_blockwise(w: &[f32]) -> (Vec<u8>, Vec<f32>) {
    assert!(w.len().is_multiple_of(2));
    let mut nibbles: Vec<u8> = Vec::with_capacity(w.len());
    let mut scales = Vec::new();
    for block in w.chunks(BLOCK) {
        let absmax = block.iter().fold(0f32, |m, &x| m.max(x.abs()));
        let scale = if absmax == 0.0 { 1.0 } else { absmax / 7.0 }; // signed 4-bit: -8..7
        scales.push(scale);
        for &x in block {
            let q = (x / scale).round().clamp(-8.0, 7.0) as i8;
            nibbles.push((q + 8) as u8); // store as unsigned 0..15
        }
    }
    let packed = nibbles.chunks(2).map(|p| p[0] | (p[1] << 4)).collect();
    (packed, scales)
}

pub fn dequantize_int4_blockwise(packed: &[u8], scales: &[f32]) -> Vec<f32> {
    let nibbles: Vec<u8> = packed.iter().flat_map(|b| [b & 0x0F, b >> 4]).collect();
    nibbles
        .chunks(BLOCK)
        .zip(scales)
        .flat_map(|(blk, &s)| blk.iter().map(move |&n| f32::from(n as i8 - 8) * s))
        .collect()
}

// ----------------------------------------------------------------------------
// Measuring error
// ----------------------------------------------------------------------------
pub struct ErrorStats {
    pub rmse: f32,
    pub max_abs: f32,
}

pub fn error(a: &[f32], b: &[f32]) -> ErrorStats {
    let mut se = 0f32;
    let mut mx = 0f32;
    for (x, y) in a.iter().zip(b) {
        let d = (x - y).abs();
        se += d * d;
        mx = mx.max(d);
    }
    ErrorStats {
        rmse: (se / a.len() as f32).sqrt(),
        max_abs: mx,
    }
}

fn report(name: &str, bytes: usize, original_bytes: usize, e: ErrorStats) {
    println!(
        "{name:<28} {:>8} bytes  ({:>5.2} bits/weight, {:>4.1}x smaller)   RMSE {:.5}   max err {:.5}",
        bytes,
        bytes as f32 * 8.0 / (original_bytes / 4) as f32,
        original_bytes as f32 / bytes as f32,
        e.rmse,
        e.max_abs
    );
}

fn main() -> Result<()> {
    let dev = Device::Cpu;
    let n = 4096;

    // Weights of a trained layer look roughly Gaussian with a few big outliers.
    let mut w = Tensor::randn(0f32, 0.05, n, &dev)?.to_vec1::<f32>()?;
    w[100] = 1.5; // one outlier weight - common in real LLMs, and the enemy of per-tensor scaling
    w[2000] = -1.2;
    let original = n * 4; // f32 bytes

    println!("=== {n} weights (f32 = {original} bytes), with two large outliers ===\n");

    let (q, s) = quantize_int8_per_tensor(&w);
    report(
        "A: int8, one scale",
        q.len() + 4,
        original,
        error(&w, &dequantize_int8_per_tensor(&q, s)),
    );

    let (q, s) = quantize_int8_blockwise(&w);
    report(
        "B: int8, scale per 32",
        q.len() + s.len() * 4,
        original,
        error(&w, &dequantize_int8_blockwise(&q, &s)),
    );

    let (p, s) = quantize_int4_blockwise(&w);
    report(
        "C: int4, scale per 32",
        p.len() + s.len() * 4,
        original,
        error(&w, &dequantize_int4_blockwise(&p, &s)),
    );

    println!(
        "\n-> A's single scale is dictated by the outlier (1.5), so every normal weight is rounded"
    );
    println!("   very coarsely. B limits the damage to the one block that contains the outlier.");
    println!("   This is why every practical format is block-wise.\n");

    // ---- Candle's built-in GGML quantised tensors (what GGUF files contain) ----
    println!("=== Candle's built-in GGML formats (as stored in .gguf files) ===");
    let t = Tensor::from_vec(w.clone(), (64, 64), &dev)?; // rows must be a multiple of the block size
    for dtype in [GgmlDType::Q8_0, GgmlDType::Q4_0, GgmlDType::Q4K] {
        // Q4K needs rows that are a multiple of 256 - use a (16, 256) view of the data.
        let src = if dtype == GgmlDType::Q4K {
            t.reshape((16, 256))?
        } else {
            t.clone()
        };
        let qt = QTensor::quantize(&src, dtype)?;
        let back = qt.dequantize(&dev)?.flatten_all()?.to_vec1::<f32>()?;
        report(
            &format!("{dtype:?}"),
            qt.storage_size_in_bytes(),
            original,
            error(&w, &back),
        );
    }

    // ---- Why we care: does the *output* of a layer still look right? ----
    println!("\n=== Effect on a matrix-vector product (what a layer actually computes) ===");
    let x = Tensor::randn(0f32, 1f32, (64, 1), &dev)?;
    let y_exact = t.matmul(&x)?.flatten_all()?.to_vec1::<f32>()?;
    let (p, s) = quantize_int4_blockwise(&w);
    let w4 = Tensor::from_vec(dequantize_int4_blockwise(&p, &s), (64, 64), &dev)?;
    let y4 = w4.matmul(&x)?.flatten_all()?.to_vec1::<f32>()?;
    let e = error(&y_exact, &y4);
    let scale: f32 = (y_exact.iter().map(|v| v * v).sum::<f32>() / y_exact.len() as f32).sqrt();
    println!(
        "typical output magnitude (RMS) {scale:.3}; RMSE after int4 weights {:.3} ({:.1}% relative)",
        e.rmse,
        100.0 * e.rmse / scale
    );
    println!(
        "\nIn real LLMs: Q8_0 is almost indistinguishable from f16; Q4_K_M is the popular sweet spot;"
    );
    println!(
        "below ~3 bits quality drops quickly unless the method is smarter (GPTQ, AWQ, QAT...)."
    );
    println!(
        "\nNEXT: lesson 06 runs a model that someone else trained, exported as ONNX, using tract."
    );
    Ok(())
}

// -----------------------------------------------------------------------------
// TRY THIS
//   * Remove the two outlier lines. How do A and B compare now?
//   * Change BLOCK to 8, then 256. Smaller blocks = better accuracy but more scale overhead.
//   * Quantize a tensor of all identical values. Why is the error exactly zero?
// -----------------------------------------------------------------------------

#[cfg(test)]
mod tests {
    use super::*;

    fn sample() -> Vec<f32> {
        (0..256).map(|i| ((i as f32) * 0.37).sin() * 0.5).collect()
    }

    #[test]
    fn int8_roundtrip_error_is_small() {
        let w = sample();
        let (q, s) = quantize_int8_per_tensor(&w);
        assert!(error(&w, &dequantize_int8_per_tensor(&q, s)).max_abs <= s / 2.0 + 1e-6);
    }

    #[test]
    fn blockwise_beats_per_tensor_with_outlier() {
        let mut w = sample();
        w[3] = 40.0;
        let (q, s) = quantize_int8_per_tensor(&w);
        let a = error(&w, &dequantize_int8_per_tensor(&q, s)).rmse;
        let (q, s) = quantize_int8_blockwise(&w);
        let b = error(&w, &dequantize_int8_blockwise(&q, &s)).rmse;
        assert!(b < a);
    }

    #[test]
    fn int4_packing_roundtrip_matches_levels() {
        let w = sample();
        let (p, s) = quantize_int4_blockwise(&w);
        assert_eq!(p.len(), w.len() / 2);
        let back = dequantize_int4_blockwise(&p, &s);
        assert_eq!(back.len(), w.len());
        // each value is within half a quantisation step of the original
        for (i, (a, b)) in w.iter().zip(&back).enumerate() {
            assert!((a - b).abs() <= s[i / BLOCK] / 2.0 + 1e-6);
        }
    }
}
