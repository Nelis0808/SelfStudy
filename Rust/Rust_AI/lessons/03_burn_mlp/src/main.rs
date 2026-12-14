// =============================================================================
// Lesson 03 - The same MLP in Burn (and what is new in Burn 0.22)
// =============================================================================
// Burn is the other big Rust deep-learning framework. Where Candle is
// "minimalist inference-first, PyTorch-like", Burn is "full framework":
// modules with a derive macro, optimisers, a Learner/training dashboard,
// datasets, and kernels that run on CPU, CUDA, ROCm, Metal, Vulkan, WebGPU.
//
// IMPORTANT - up-and-coming API change. Older Burn tutorials (<= 0.19) write
//
//     struct Mlp<B: Backend> { ... }          // backend as a *type* parameter
//     type MyBackend = Autodiff<NdArray>;
//
// Burn 0.22 moved the backend to *runtime*: you pick a `Device`
// (`Device::flex()`), switch on autodiff with `.autodiff()`, and tensors are
// just `Tensor<2>` (rank only). The old `burn-ndarray` crate is deprecated;
// `flex` (pure-Rust CPU backend) is the portable replacement we use here.
// If you copy code from an older blog post it will NOT compile - that is
// expected. Check the version of the post!
//
// Run it:
//     cargo run --release -p l03-burn-mlp
//
// Status: verified offline in this kit (CPU / flex backend).
// =============================================================================

use burn::module::Module;
use burn::nn::loss::CrossEntropyLossConfig;
use burn::nn::{Linear, LinearConfig, Relu};
use burn::optim::{AdamWConfig, GradientsParams};
use burn::tensor::{Device, Int, Tensor, TensorData};
use rand::rngs::StdRng;
use rand::{RngExt, SeedableRng};

/// `#[derive(Module)]` makes every field with parameters trainable, savable,
/// movable between devices... all for free. Compare with Candle's manual `VarMap`.
#[derive(Module, Debug)]
struct Mlp {
    l1: Linear,
    l2: Linear,
    act: Relu,
}

impl Mlp {
    fn new(hidden: usize, device: &Device) -> Self {
        Self {
            l1: LinearConfig::new(2, hidden).init(device),
            l2: LinearConfig::new(hidden, 2).init(device),
            act: Relu::new(),
        }
    }

    fn forward(&self, x: Tensor<2>) -> Tensor<2> {
        self.l2.forward(self.act.forward(self.l1.forward(x)))
    }
}

/// Same synthetic XOR-style data as lesson 02.
fn make_data(n: usize, seed: u64, device: &Device) -> (Tensor<2>, Tensor<1, Int>, Vec<i64>) {
    let mut rng = StdRng::seed_from_u64(seed);
    let mut xs = Vec::with_capacity(n * 2);
    let mut ys = Vec::with_capacity(n);
    for _ in 0..n {
        let x: f32 = rng.random_range(-1.0..1.0);
        let y: f32 = rng.random_range(-1.0..1.0);
        xs.extend([x, y]);
        ys.push(i64::from(x * y > 0.0));
    }
    let x = Tensor::<2>::from_data(TensorData::new(xs, [n, 2]), device);
    let y = Tensor::<1, Int>::from_data(TensorData::new(ys.clone(), [n]), device);
    (x, y, ys)
}

fn scalar(t: &Tensor<1>) -> f32 {
    t.clone()
        .into_data()
        .try_to_vec::<f32>()
        .expect("f32 tensor")[0]
}

fn accuracy(logits: Tensor<2>, labels: &[i64]) -> f32 {
    let flat = logits.into_data().try_to_vec::<f32>().expect("f32 logits");
    let correct = flat
        .chunks(2)
        .zip(labels)
        .filter(|(l, y)| i64::from(l[1] > l[0]) == **y)
        .count();
    correct as f32 / labels.len() as f32
}

/// Returns (first loss, last loss, test accuracy).
fn train(epochs: usize, verbose: bool) -> (f32, f32, f32) {
    // CPU backend + autodiff switched on at runtime.
    let device = Device::flex().autodiff();
    let (x_train, y_train, _) = make_data(512, 1, &device);
    let (x_test, _, y_test_vec) = make_data(256, 2, &device);

    let mut model = Mlp::new(16, &device);
    let mut optim = AdamWConfig::new().init();
    let loss_fn = CrossEntropyLossConfig::new().init(&device);

    let (mut first, mut last) = (f32::NAN, f32::NAN);
    for epoch in 0..=epochs {
        let logits = model.forward(x_train.clone()); // 1. forward
        let loss = loss_fn.forward(logits, y_train.clone()); // 2. loss
        let l = scalar(&loss);
        let grads = loss.backward(); // 3. backward
        let grads = GradientsParams::from_grads(grads, &model);
        model = optim.step(0.02, model, grads); // 4. update; returns the new model

        if epoch == 0 {
            first = l;
        }
        last = l;
        if verbose && epoch % 20 == 0 {
            let acc = accuracy(model.forward(x_test.clone()), &y_test_vec);
            println!(
                "epoch {epoch:>3}  loss {l:.4}  test accuracy {:.1}%",
                acc * 100.0
            );
        }
    }
    let acc = accuracy(model.forward(x_test), &y_test_vec);
    (first, last, acc)
}

fn main() {
    println!("=== Training the same MLP with Burn 0.22 (flex backend) ===");
    let (first, last, acc) = train(200, true);
    println!(
        "\nloss fell from {first:.4} to {last:.4}; final test accuracy {:.1}%",
        acc * 100.0
    );
    println!("{COMPARISON}");
}

const COMPARISON: &str = r#"
Candle vs Burn at a glance
--------------------------
                  Candle (0.11)                       Burn (0.22)
Philosophy        minimal, PyTorch-like, inference    full framework: train, serve, deploy
Define a model    struct + VarBuilder + Module trait  #[derive(Module)] + Config::init(&device)
Parameters        VarMap handed to the optimiser      owned by the module; optim.step() returns a new one
Autodiff          loss.backward() on Var-backed ops   Device::autodiff(), loss.backward(), GradientsParams
Backends          CPU, CUDA, Metal (feature flags)    flex (CPU), CUDA, ROCm, Metal, Vulkan, WebGPU (runtime)
Model zoo         huge: LLaMA, Mistral, Whisper, ...  smaller; ONNX import via the burn-onnx project
Training helpers  optimisers, losses                  Learner, metrics dashboard, datasets, LR schedulers
Best for          running HF models, small tools      training from scratch, portable deployment (incl. WASM)

NEXT: lesson 04 builds the heart of a transformer - attention - from scratch."#;

// -----------------------------------------------------------------------------
// TRY THIS
//   * Remove `.autodiff()` from `Device::flex().autodiff()` and run again. `loss.backward()`
//     no longer works - autodiff is a *decoration you switch on per device*.
//   * Print the model: `println!("{model}")` shows the module tree and parameter count.
//   * Burn can compile to WebAssembly (Flex) - see the "mnist-inference-web" example in its repo.
// -----------------------------------------------------------------------------

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn loss_falls_and_model_learns_xor() {
        let (first, last, acc) = train(200, false);
        assert!(
            last < first * 0.5,
            "loss should at least halve: {first} -> {last}"
        );
        assert!(acc > 0.9, "test accuracy too low: {acc}");
    }
}
