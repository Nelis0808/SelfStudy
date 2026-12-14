// =============================================================================
// Lesson 01 - Tensors in Candle
// =============================================================================
// A *tensor* is an n-dimensional array of numbers plus a dtype (f32, u8, ...)
// and a device (CPU, CUDA, Metal). Every AI framework is built on top of them.
//
// Candle is Hugging Face's minimalist Rust ML framework. If you know NumPy or
// PyTorch, almost everything here will look familiar - with two Rust twists:
//
//   1. Almost every operation returns a `Result` (shapes can mismatch, devices
//      can be missing...), so you will see `?` everywhere.
//   2. Operations take references (`&a + &b`), because tensors are cheap,
//      reference-counted handles to the underlying data.
//
// Run it:
//     cargo run -p l01-candle-tensors
//
// Status: verified offline in this kit (CPU only).
// =============================================================================

use candle_core::{DType, Device, Result, Tensor};

fn main() -> anyhow::Result<()> {
    section_creation()?;
    section_dtypes_and_devices()?;
    section_elementwise_and_broadcasting()?;
    section_matmul()?;
    section_reductions_and_shape_ops()?;
    section_why_matmul_matters()?;
    Ok(())
}

fn section_creation() -> Result<()> {
    println!("\n=== 1. Creating tensors ===");
    let dev = Device::Cpu;

    // From a Rust slice, with an explicit shape.
    let a = Tensor::new(&[[1f32, 2., 3.], [4., 5., 6.]], &dev)?;
    println!("a (2x3):\n{a}");
    println!("shape = {:?}, dtype = {:?}", a.dims(), a.dtype());

    // Constructors you will use all the time.
    let zeros = Tensor::zeros((2, 3), DType::F32, &dev)?;
    let ones = Tensor::ones((2, 3), DType::F32, &dev)?;
    let randn = Tensor::randn(0f32, 1f32, (2, 3), &dev)?; // mean 0, std 1
    println!("zeros:\n{zeros}\nones:\n{ones}");
    println!("randn has shape {:?}", randn.dims());

    // A vector of numbers 0..6 reshaped into a matrix.
    let r = Tensor::arange(0f32, 6., &dev)?.reshape((2, 3))?;
    println!("arange(0,6).reshape(2,3):\n{r}");
    Ok(())
}

fn section_dtypes_and_devices() -> Result<()> {
    println!("\n=== 2. dtypes and devices ===");
    let dev = Device::Cpu;
    let x = Tensor::new(&[0.1f32, 0.2, 0.3], &dev)?;

    // Models are trained in f32/bf16 but often *served* in f16 or quantised
    // formats to save memory. Converting is one call.
    let half = x.to_dtype(DType::F16)?;
    let bf = x.to_dtype(DType::BF16)?;
    println!("f32 : {:?}", x.to_vec1::<f32>()?);
    println!(
        "f16 : {:?}  (dtype {:?})",
        half.to_dtype(DType::F32)?.to_vec1::<f32>()?,
        half.dtype()
    );
    println!(
        "bf16: {:?}  (dtype {:?})",
        bf.to_dtype(DType::F32)?.to_vec1::<f32>()?,
        bf.dtype()
    );
    println!("-> note the tiny rounding differences: fewer bits = less precision.");

    // Devices: on a machine built with `--features cuda` or `--features metal`
    // you could write `Device::new_cuda(0)?`. We stay on the CPU so this runs
    // everywhere. `cuda_is_available()` is always safe to call.
    println!(
        "CUDA available in this build? {}",
        candle_core::utils::cuda_is_available()
    );
    println!(
        "Metal available in this build? {}",
        candle_core::utils::metal_is_available()
    );
    Ok(())
}

fn section_elementwise_and_broadcasting() -> Result<()> {
    println!("\n=== 3. Element-wise ops and broadcasting ===");
    let dev = Device::Cpu;
    let m = Tensor::new(&[[1f32, 2., 3.], [4., 5., 6.]], &dev)?; // 2x3
    let row = Tensor::new(&[[10f32, 20., 30.]], &dev)?; // 1x3

    // Same shape: element by element.
    println!("m + m:\n{}", (&m + &m)?);

    // Different shapes: a (1x3) row is *broadcast* over every row of the (2x3) matrix.
    // Candle is stricter than NumPy: you use `broadcast_add` to say "yes, I mean it".
    println!("m.broadcast_add(row):\n{}", m.broadcast_add(&row)?);

    // Scalar ops and activation functions.
    println!("m * 2 + 1:\n{}", ((&m * 2.0)? + 1.0)?);
    println!("relu(m - 3):\n{}", (&m - 3.0)?.relu()?);
    println!("exp(m / 3):\n{}", (&m / 3.0)?.exp()?);
    Ok(())
}

fn section_matmul() -> Result<()> {
    println!("\n=== 4. Matrix multiplication ===");
    let dev = Device::Cpu;
    let x = Tensor::new(&[[1f32, 2.], [3., 4.], [5., 6.]], &dev)?; // 3x2
    let w = Tensor::new(&[[1f32, 0., -1.], [0., 1., 1.]], &dev)?; // 2x3
    let y = x.matmul(&w)?; // (3x2)·(2x3) = 3x3
    println!("x (3x2) · w (2x3) = y (3x3):\n{y}");

    // Batched matmul: the leading dimensions are "batch" dimensions.
    // This is exactly what a transformer does for every attention head.
    let q = Tensor::randn(0f32, 1f32, (4, 8, 16), &dev)?; // batch=4, seq=8, dim=16
    let k = Tensor::randn(0f32, 1f32, (4, 8, 16), &dev)?;
    let scores = q.matmul(&k.transpose(1, 2)?)?; // (4,8,16)·(4,16,8) = (4,8,8)
    println!(
        "batched q·kᵀ has shape {:?}  <- one 8x8 score matrix per batch item",
        scores.dims()
    );
    Ok(())
}

fn section_reductions_and_shape_ops() -> Result<()> {
    println!("\n=== 5. Reductions and shape manipulation ===");
    let dev = Device::Cpu;
    let m = Tensor::new(&[[1f32, 2., 3.], [4., 5., 6.]], &dev)?;

    println!("sum over everything : {}", m.sum_all()?.to_scalar::<f32>()?);
    println!("sum over dim 0      : {:?}", m.sum(0)?.to_vec1::<f32>()?);
    println!("mean over dim 1     : {:?}", m.mean(1)?.to_vec1::<f32>()?);
    println!("argmax over dim 1   : {:?}", m.argmax(1)?.to_vec1::<u32>()?);

    // Softmax turns arbitrary scores into probabilities that sum to 1.
    let p = softmax_by_hand(&m)?;
    println!("softmax(rows):\n{p}");
    println!("row sums: {:?}", p.sum(1)?.to_vec1::<f32>()?);

    // reshape / transpose / narrow (slice) / cat (concatenate).
    let t = m.t()?;
    println!("transpose shape  : {:?}", t.dims());
    println!(
        "reshape to (3,2) : {:?}",
        m.reshape((3, 2))?.to_vec2::<f32>()?
    );
    println!("narrow(dim 1, start 1, len 2):\n{}", m.narrow(1, 1, 2)?);
    println!(
        "cat([m, m], dim 0) shape: {:?}",
        Tensor::cat(&[&m, &m], 0)?.dims()
    );
    Ok(())
}

/// A softmax written with plain tensor ops, so you can see what it does:
/// exp(x - max) / sum(exp(x - max)). Subtracting the max is the standard
/// trick that stops exp() from overflowing.
fn softmax_by_hand(x: &Tensor) -> Result<Tensor> {
    let max = x.max_keepdim(1)?;
    let e = x.broadcast_sub(&max)?.exp()?;
    let denom = e.sum_keepdim(1)?;
    e.broadcast_div(&denom)
}

fn section_why_matmul_matters() -> Result<()> {
    println!("\n=== 6. A linear layer is just matmul + bias ===");
    let dev = Device::Cpu;
    // y = x·W + b   <- the building block of every neural network.
    let x = Tensor::randn(0f32, 1f32, (5, 3), &dev)?; // 5 samples, 3 features
    let w = Tensor::randn(0f32, 1f32, (3, 2), &dev)?; // 3 -> 2 features
    let b = Tensor::zeros((1, 2), DType::F32, &dev)?;
    let y = x.matmul(&w)?.broadcast_add(&b)?;
    println!("5 samples x 3 features -> {:?} outputs", y.dims());
    println!("\nNEXT: lesson 02 trains such layers to learn something (autograd + optimiser).");
    Ok(())
}

// -----------------------------------------------------------------------------
// TRY THIS
//   * Change `DType::F16` to `DType::U8` in section 2. What error do you get, and why?
//   * Break section 3: broadcast a (1x4) row onto the (2x3) matrix. Read the error.
//   * Replace `Device::Cpu` with `Device::new_cuda(0)?` if you have an NVIDIA GPU
//     and build with `cargo run -p l01-candle-tensors --features candle-core/cuda`.
// -----------------------------------------------------------------------------

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn softmax_rows_sum_to_one() -> Result<()> {
        let x = Tensor::new(&[[1f32, 2., 3.], [10., 0., -10.]], &Device::Cpu)?;
        let p = softmax_by_hand(&x)?;
        for s in p.sum(1)?.to_vec1::<f32>()? {
            assert!((s - 1.0).abs() < 1e-5);
        }
        Ok(())
    }

    #[test]
    fn matmul_shape() -> Result<()> {
        let a = Tensor::zeros((3, 2), DType::F32, &Device::Cpu)?;
        let b = Tensor::zeros((2, 5), DType::F32, &Device::Cpu)?;
        assert_eq!(a.matmul(&b)?.dims(), &[3, 5]);
        Ok(())
    }
}
