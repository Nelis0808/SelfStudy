// =============================================================================
// Lesson 06 - Running someone else's model: ONNX inference with `tract`
// =============================================================================
// Most models are *trained* in Python (PyTorch, TensorFlow, JAX) and then
// *exported* to a neutral file format. ONNX is the most widely supported one.
// A Rust service can load that file and run it - no Python in production.
//
//   Python (train) --export--> model.onnx --load--> Rust (serve)
//
// Two mainstream Rust runtimes for ONNX:
//   * `tract` (this lesson) - pure Rust, tiny, builds everywhere, great for
//     small/medium models, edge devices and WebAssembly.
//   * `ort` - bindings to Microsoft's ONNX Runtime (C++): faster on big models
//     and supports GPUs/accelerators, but downloads native binaries at build
//     time. Not run in this kit; see README for a snippet.
//
// Setup (only needed if you want to regenerate the model; model.onnx is committed):
//     cd lessons/06_tract_onnx
//     python3 -m venv .venv && . .venv/bin/activate
//     pip install onnx numpy
//     python make_model.py
//
// Run it:
//     cargo run --release -p l06-tract-onnx
//
// Status: verified offline in this kit. (Model produced by make_model.py, onnx 1.23.)
// =============================================================================

use anyhow::{Result, ensure};
use serde::Deserialize;
use tract_onnx::prelude::*;

#[derive(Deserialize)]
struct Expected {
    input: Vec<Vec<f32>>,
    probs: Vec<Vec<f32>>,
}

/// Load the ONNX graph, fix the input shape (batch of `batch` rows x 2 features),
/// optimise it and turn it into something runnable.
fn load_model(batch: usize) -> Result<Arc<TypedRunnableModel>> {
    let path = concat!(env!("CARGO_MANIFEST_DIR"), "/model.onnx");
    let model = tract_onnx::onnx()
        .model_for_path(path)?
        .with_input_fact(0, f32::fact([batch, 2]).into())?
        .into_optimized()? // constant folding, operator fusion, ...
        .into_runnable()?;
    Ok(model)
}

fn predict(model: &Arc<TypedRunnableModel>, rows: &[Vec<f32>]) -> Result<Vec<Vec<f32>>> {
    let flat: Vec<f32> = rows.iter().flatten().copied().collect();
    let input = tract_ndarray::Array2::from_shape_vec((rows.len(), 2), flat)?;
    let outputs = model.run(tvec!(Tensor::from(input).into()))?;
    let view = outputs[0].to_plain_array_view::<f32>()?;
    Ok(view.rows().into_iter().map(|r| r.to_vec()).collect())
}

fn main() -> Result<()> {
    let expected: Expected = serde_json::from_str(include_str!("../expected.json"))?;
    let model = load_model(expected.input.len())?;

    println!("Loaded model.onnx (2 -> 16 -> 2 MLP, Gemm/Relu/Gemm/Softmax)\n");
    let got = predict(&model, &expected.input)?;

    println!(
        "{:<14} {:<22} {:<22} max diff",
        "input", "tract P(class 0,1)", "python P(class 0,1)"
    );
    let mut worst = 0f32;
    for ((inp, g), e) in expected.input.iter().zip(&got).zip(&expected.probs) {
        let diff = g
            .iter()
            .zip(e)
            .map(|(a, b)| (a - b).abs())
            .fold(0f32, f32::max);
        worst = worst.max(diff);
        println!(
            "({:+.1}, {:+.1})   [{:.4}, {:.4}]       [{:.4}, {:.4}]       {diff:.1e}",
            inp[0], inp[1], g[0], g[1], e[0], e[1]
        );
    }
    ensure!(worst < 1e-4, "Rust and Python disagree by {worst}");
    println!("\nRust (tract) reproduces the NumPy model to within {worst:.1e}.");
    println!("\nNEXT: lesson 07 - searching by *meaning*: embeddings and vector search.");
    Ok(())
}

// -----------------------------------------------------------------------------
// TRY THIS
//   * Open model.onnx in https://netron.app to see the graph (drag and drop the file).
//   * Replace `f32::fact([batch, 2])` with a symbolic batch size (see tract's docs:
//     `Symbol`/`TDim`) so one model handles any number of rows.
//   * Time 10 000 calls to `predict` and compare with the Python version in make_model.py.
// -----------------------------------------------------------------------------

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn matches_python_reference() -> Result<()> {
        let expected: Expected = serde_json::from_str(include_str!("../expected.json"))?;
        let model = load_model(expected.input.len())?;
        let got = predict(&model, &expected.input)?;
        for (g, e) in got.iter().zip(&expected.probs) {
            for (a, b) in g.iter().zip(e) {
                assert!((a - b).abs() < 1e-4);
            }
        }
        Ok(())
    }

    #[test]
    fn probabilities_sum_to_one() -> Result<()> {
        let model = load_model(1)?;
        let out = predict(&model, &[vec![0.3, -0.2]])?;
        assert!((out[0].iter().sum::<f32>() - 1.0).abs() < 1e-5);
        Ok(())
    }
}
