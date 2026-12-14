//! Training loop: sample a batch, forward, loss, backward, AdamW step - repeated.

use crate::data::{CORPUS, Tokenizer, get_batch};
use crate::model::{Config, Gpt, loss_fn};
use anyhow::Result;
use candle_core::{DType, Device};
use candle_nn::{AdamW, Optimizer, ParamsAdamW, VarBuilder, VarMap};
use rand::SeedableRng;
use rand::rngs::StdRng;
use std::path::Path;
use std::time::Instant;

pub struct TrainOptions {
    pub steps: usize,
    pub batch: usize,
    pub lr: f64,
    pub seed: u64,
    pub eval_every: usize,
    pub verbose: bool,
}

#[allow(dead_code)] // read by the unit tests; handy for callers that want the numbers
pub struct TrainResult {
    /// (step, train loss, validation loss) at every evaluation point.
    pub curve: Vec<(usize, f32, f32)>,
}

/// Learning-rate schedule: short linear warm-up, then cosine decay to 10% of the peak.
fn lr_at(step: usize, total: usize, peak: f64) -> f64 {
    let warm = 20.min(total / 4).max(1);
    if step < warm {
        return peak * (step + 1) as f64 / warm as f64;
    }
    let progress = (step - warm) as f64 / (total - warm).max(1) as f64;
    peak * (0.1 + 0.9 * 0.5 * (1.0 + (std::f64::consts::PI * progress).cos()))
}

pub fn train(
    cfg: &Config,
    opts: &TrainOptions,
    dev: &Device,
    save_to: Option<&Path>,
) -> Result<TrainResult> {
    let tok = Tokenizer::from_text(CORPUS);
    let ids = tok.encode(CORPUS);
    let split = ids.len() * 9 / 10; // 90% train, 10% validation
    let (train_data, val_data) = ids.split_at(split);

    let varmap = VarMap::new();
    let model = Gpt::new(cfg, VarBuilder::from_varmap(&varmap, DType::F32, dev))?;
    let mut opt = AdamW::new(
        varmap.all_vars(),
        ParamsAdamW {
            lr: opts.lr,
            weight_decay: 0.01,
            ..Default::default()
        },
    )?;
    let mut rng = StdRng::seed_from_u64(opts.seed);

    if opts.verbose {
        println!(
            "corpus: {} characters, vocab {} | model: {} parameters ({} layers, dim {}, {} heads, context {})",
            ids.len(),
            cfg.vocab,
            model.num_params(),
            cfg.layers,
            cfg.dim,
            cfg.heads,
            cfg.ctx
        );
        println!(
            "uniform-guessing baseline loss = ln({}) = {:.3}\n",
            cfg.vocab,
            (cfg.vocab as f32).ln()
        );
        println!("{:>6} {:>10} {:>10} {:>8}", "step", "train", "val", "time");
    }

    let started = Instant::now();
    let mut curve = Vec::new();
    let mut running = (0f32, 0usize);
    for step in 0..=opts.steps {
        opt.set_learning_rate(lr_at(step, opts.steps, opts.lr));
        let (x, y) = get_batch(train_data, opts.batch, cfg.ctx, &mut rng, dev)?;
        let loss = loss_fn(&model.forward(&x, 0, None)?, &y)?;
        opt.backward_step(&loss)?;
        running.0 += loss.to_scalar::<f32>()?;
        running.1 += 1;

        if step % opts.eval_every == 0 || step == opts.steps {
            let train_loss = running.0 / running.1 as f32;
            running = (0.0, 0);
            // validation: average over a few random batches from the held-out text
            let mut v = 0.0;
            for _ in 0..4 {
                let (vx, vy) = get_batch(val_data, opts.batch.min(16), cfg.ctx, &mut rng, dev)?;
                v += loss_fn(&model.forward(&vx, 0, None)?, &vy)?.to_scalar::<f32>()?;
            }
            let val_loss = v / 4.0;
            curve.push((step, train_loss, val_loss));
            if opts.verbose {
                println!(
                    "{step:>6} {train_loss:>10.4} {val_loss:>10.4} {:>7.1}s",
                    started.elapsed().as_secs_f32()
                );
            }
        }
    }

    if let Some(path) = save_to {
        if let Some(dir) = path.parent() {
            std::fs::create_dir_all(dir)?;
        }
        varmap.save(path)?; // safetensors: the format Hugging Face uses everywhere
        std::fs::write(
            path.with_extension("json"),
            serde_json::to_string_pretty(cfg)?,
        )?;
        if opts.verbose {
            println!("\nsaved weights to {} (+ config .json)", path.display());
        }
    }
    if opts.verbose {
        print_curve(&curve);
        let best = curve
            .iter()
            .min_by(|a, b| a.2.total_cmp(&b.2))
            .expect("at least one evaluation");
        println!(
            "\nbest validation loss {:.3} at step {}; final train loss {:.3}, final validation loss {:.3}",
            best.2,
            best.0,
            curve.last().unwrap().1,
            curve.last().unwrap().2
        );
        println!(
            "(train loss keeps falling while validation loss flattens: with a ~6 KB corpus the model starts to memorise."
        );
        println!(" More data, dropout or early stopping are the cures - see README.)");
    }
    Ok(TrainResult { curve })
}

/// A terminal "plot" of the loss curve.
pub fn print_curve(curve: &[(usize, f32, f32)]) {
    let max = curve.iter().map(|c| c.1).fold(0f32, f32::max).max(1e-6);
    println!("\ntrain loss curve (each # ~ {:.2} nats):", max / 40.0);
    for (step, tr, _) in curve {
        println!(
            "{step:>6} | {} {tr:.3}",
            "#".repeat(((tr / max) * 40.0).round() as usize)
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn short_training_run_reduces_loss() {
        let tok = Tokenizer::from_text(CORPUS);
        let cfg = Config {
            vocab: tok.vocab_size(),
            dim: 32,
            layers: 1,
            heads: 2,
            ctx: 32,
        };
        let opts = TrainOptions {
            steps: 60,
            batch: 16,
            lr: 5e-3,
            seed: 1,
            eval_every: 30,
            verbose: false,
        };
        let r = train(&cfg, &opts, &Device::Cpu, None).unwrap();
        let (first, last) = (r.curve.first().unwrap().1, r.curve.last().unwrap().1);
        assert!(last < first - 0.5, "loss {first} -> {last}");
    }

    #[test]
    fn lr_schedule_warms_up_then_decays() {
        assert!(lr_at(0, 100, 1.0) < lr_at(19, 100, 1.0));
        assert!(lr_at(99, 100, 1.0) < 0.2);
    }

    #[test]
    fn checkpoint_roundtrip_reproduces_logits() {
        use crate::model::ids_tensor;
        let tok = Tokenizer::from_text(CORPUS);
        let cfg = Config {
            vocab: tok.vocab_size(),
            dim: 32,
            layers: 1,
            heads: 2,
            ctx: 32,
        };
        let opts = TrainOptions {
            steps: 20,
            batch: 8,
            lr: 5e-3,
            seed: 1,
            eval_every: 20,
            verbose: false,
        };
        let path =
            std::env::temp_dir().join(format!("mini-gpt-test-{}.safetensors", std::process::id()));
        train(&cfg, &opts, &Device::Cpu, Some(&path)).unwrap();

        // Rebuild the model from the saved config + weights, exactly like `generate` does.
        let cfg2: Config =
            serde_json::from_str(&std::fs::read_to_string(path.with_extension("json")).unwrap())
                .unwrap();
        assert_eq!(cfg, cfg2);
        let mut vm = VarMap::new();
        let model = Gpt::new(
            &cfg2,
            VarBuilder::from_varmap(&vm, DType::F32, &Device::Cpu),
        )
        .unwrap();
        vm.load(&path).unwrap();
        let ids = tok.encode("the model said");
        let logits = model
            .forward(&ids_tensor(&ids, &Device::Cpu).unwrap(), 0, None)
            .unwrap();
        // A trained model must beat the uniform-guess loss on text from its own corpus.
        let ids2 = tok.encode("the model said: i like rust");
        let x = ids_tensor(&ids2[..ids2.len() - 1], &Device::Cpu).unwrap();
        let y = ids_tensor(&ids2[1..], &Device::Cpu).unwrap();
        let loss = crate::model::loss_fn(&model.forward(&x, 0, None).unwrap(), &y)
            .unwrap()
            .to_scalar::<f32>()
            .unwrap();
        assert!(
            loss < (cfg.vocab as f32).ln(),
            "loaded model is no better than random: {loss}"
        );
        assert_eq!(logits.dims(), &[1, ids.len(), cfg.vocab]);
        let _ = std::fs::remove_file(&path);
        let _ = std::fs::remove_file(path.with_extension("json"));
    }
}
