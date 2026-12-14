// =============================================================================
// Lesson 02 - Autograd and training a tiny MLP with candle-nn
// =============================================================================
// "Training" = repeat: (1) forward pass, (2) measure the loss, (3) backward
// pass (automatic differentiation computes d loss / d every weight), (4) the
// optimiser nudges the weights downhill.
//
// The task: classify 2D points. The label is 1 when x and y have the SAME sign
// (quadrants 1 and 3), else 0. That is the classic XOR problem - a single
// linear layer cannot solve it, a network with one hidden layer can.
//
// Run it:
//     cargo run --release -p l02-candle-mlp
//
// Status: verified offline in this kit (CPU only, finishes in about a second).
// =============================================================================

use anyhow::Result;
use candle_core::{DType, Device, Tensor, Var};
use candle_nn::{AdamW, Linear, Module, Optimizer, ParamsAdamW, VarBuilder, VarMap, loss, ops};
use rand::rngs::StdRng;
use rand::{RngExt, SeedableRng};

/// Two-layer perceptron: 2 inputs -> hidden (ReLU) -> 2 class scores ("logits").
struct Mlp {
    l1: Linear,
    l2: Linear,
}

impl Mlp {
    /// `VarBuilder` hands out trainable variables registered inside a `VarMap`.
    /// The VarMap is what the optimiser later iterates over.
    fn new(vb: VarBuilder, hidden: usize) -> Result<Self> {
        let l1 = candle_nn::linear(2, hidden, vb.pp("l1"))?; // pp = push prefix ("l1.weight", "l1.bias")
        let l2 = candle_nn::linear(hidden, 2, vb.pp("l2"))?;
        Ok(Self { l1, l2 })
    }
}

impl Module for Mlp {
    fn forward(&self, x: &Tensor) -> candle_core::Result<Tensor> {
        let h = self.l1.forward(x)?.relu()?;
        self.l2.forward(&h)
    }
}

/// Synthetic dataset: `n` random points in [-1, 1]^2 with the XOR-style label.
fn make_data(n: usize, seed: u64, dev: &Device) -> Result<(Tensor, Tensor)> {
    let mut rng = StdRng::seed_from_u64(seed);
    let mut xs = Vec::with_capacity(n * 2);
    let mut ys = Vec::with_capacity(n);
    for _ in 0..n {
        let x: f32 = rng.random_range(-1.0..1.0);
        let y: f32 = rng.random_range(-1.0..1.0);
        xs.extend([x, y]);
        ys.push(u32::from(x * y > 0.0));
    }
    Ok((
        Tensor::from_vec(xs, (n, 2), dev)?,
        Tensor::from_vec(ys, n, dev)?,
    ))
}

fn accuracy(logits: &Tensor, labels: &Tensor) -> Result<f32> {
    let pred = logits.argmax(1)?;
    let correct = pred.eq(labels)?.to_dtype(DType::F32)?.mean_all()?;
    Ok(correct.to_scalar::<f32>()?)
}

/// Train and return (first loss, last loss, final test accuracy).
fn train(epochs: usize, verbose: bool) -> Result<(f32, f32, f32)> {
    let dev = Device::Cpu;
    let (x_train, y_train) = make_data(512, 1, &dev)?;
    let (x_test, y_test) = make_data(256, 2, &dev)?;

    let varmap = VarMap::new();
    let vb = VarBuilder::from_varmap(&varmap, DType::F32, &dev);
    let model = Mlp::new(vb, 16)?;

    // AdamW is the default optimiser for almost all modern deep learning.
    let params = ParamsAdamW {
        lr: 0.02,
        ..Default::default()
    };
    let mut opt = AdamW::new(varmap.all_vars(), params)?;

    let (mut first, mut last) = (f32::NAN, f32::NAN);
    for epoch in 0..=epochs {
        let logits = model.forward(&x_train)?; // 1. forward
        let l = loss::cross_entropy(&logits, &y_train)?; // 2. loss
        opt.backward_step(&l)?; // 3 + 4. backward pass + weight update

        let l = l.to_scalar::<f32>()?;
        if epoch == 0 {
            first = l;
        }
        last = l;
        if verbose && epoch % 20 == 0 {
            let acc = accuracy(&model.forward(&x_test)?, &y_test)?;
            println!(
                "epoch {epoch:>3}  loss {l:.4}  test accuracy {:.1}%",
                acc * 100.0
            );
        }
    }
    let acc = accuracy(&model.forward(&x_test)?, &y_test)?;

    if verbose {
        // Probabilities for a few hand-picked points: softmax turns logits into probabilities.
        let probe = Tensor::new(
            &[[0.8f32, 0.9], [-0.7, -0.6], [0.8, -0.9], [-0.5, 0.4]],
            &dev,
        )?;
        let p = ops::softmax(&model.forward(&probe)?, 1)?.to_vec2::<f32>()?;
        println!("\nP(label = 1) for some probe points (1 = same sign):");
        for (pt, pr) in probe.to_vec2::<f32>()?.iter().zip(p) {
            println!("  ({:+.1}, {:+.1}) -> {:.3}", pt[0], pt[1], pr[1]);
        }
    }
    Ok((first, last, acc))
}

/// Autograd in isolation, so you can see what `backward` really does.
fn autograd_demo() -> Result<()> {
    println!("=== Autograd by hand: f(w) = (3w - 6)^2 ===");
    let w = Var::new(&[[0f32]], &Device::Cpu)?; // a trainable scalar (as a 1x1 tensor)
    let lr = 0.05;
    for step in 0..=5 {
        let f = ((w.as_tensor() * 3.0)? - 6.0)?.sqr()?.sum_all()?;
        let grads = f.backward()?; // d f / d w, computed automatically
        let g = grads.get(&w).expect("w has a gradient").to_vec2::<f32>()?[0][0];
        let wv = w.as_tensor().to_vec2::<f32>()?[0][0];
        println!(
            "step {step}: w = {wv:.4}  f = {:.4}  df/dw = {g:.4}",
            f.to_scalar::<f32>()?
        );
        // Gradient descent by hand: w <- w - lr * grad
        w.set(&(w.as_tensor() - (grads.get(&w).unwrap() * lr)?)?)?;
    }
    println!("(analytic gradient is 18w - 36; the minimum is at w = 2)\n");
    Ok(())
}

fn main() -> Result<()> {
    autograd_demo()?;
    println!("=== Training an MLP on XOR-style data ===");
    let (first, last, acc) = train(200, true)?;
    println!(
        "\nloss fell from {first:.4} to {last:.4}; final test accuracy {:.1}%",
        acc * 100.0
    );
    println!("\nNEXT: lesson 03 solves the same task in Burn, the other big Rust framework.");
    Ok(())
}

// -----------------------------------------------------------------------------
// TRY THIS
//   * Set the hidden size to 1 (in `Mlp::new(vb, 16)`). Can the network still solve XOR?
//   * Make `lr` 10.0, then 0.00001. What does the loss do? (Too big diverges, too small crawls.)
//   * Replace `.relu()` with `.tanh()`.
// -----------------------------------------------------------------------------

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn loss_falls_and_model_learns_xor() {
        let (first, last, acc) = train(200, false).unwrap();
        assert!(
            last < first * 0.5,
            "loss should at least halve: {first} -> {last}"
        );
        assert!(acc > 0.9, "test accuracy too low: {acc}");
    }
}
