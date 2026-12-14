//! mini-gpt: a tiny character-level GPT, trained from scratch on CPU with Candle.
//!
//!   cargo run --release -p mini-gpt -- train
//!   cargo run --release -p mini-gpt -- generate --prompt "the model said"
//!
//! See README.md in this folder for a guided tour.

mod data;
mod generate;
mod model;
mod sampling;
mod train;

use anyhow::{Result, bail};
use candle_core::{DType, Device};
use candle_nn::{VarBuilder, VarMap};
use clap::{Parser, Subcommand};
use data::{CORPUS, Tokenizer};
use model::{Config, Gpt};
use rand::SeedableRng;
use rand::rngs::StdRng;
use sampling::Sampler;
use std::path::PathBuf;
use std::time::Instant;

#[derive(Parser)]
#[command(about = "A tiny character-level GPT trained from scratch with Candle")]
struct Cli {
    #[command(subcommand)]
    command: Command,
    /// cpu | cuda | metal  (cuda/metal need the matching cargo feature; not verified in this kit)
    #[arg(long, global = true, default_value = "cpu")]
    device: String,
}

#[derive(Subcommand)]
enum Command {
    /// Train from scratch on the embedded corpus and save a checkpoint.
    Train {
        #[arg(long, default_value_t = 500)]
        steps: usize,
        #[arg(long, default_value_t = 32)]
        batch: usize,
        #[arg(long, default_value_t = 3e-3)]
        lr: f64,
        #[arg(long, default_value_t = 1)]
        seed: u64,
        #[arg(long, default_value_t = 50)]
        eval_every: usize,
        /// Model width (embedding size).
        #[arg(long, default_value_t = 64)]
        dim: usize,
        /// Number of transformer blocks.
        #[arg(long, default_value_t = 2)]
        layers: usize,
        /// Attention heads (must divide --dim).
        #[arg(long, default_value_t = 4)]
        heads: usize,
        /// Context window in characters.
        #[arg(long, default_value_t = 64)]
        ctx: usize,
        #[arg(long, default_value = "checkpoints/mini-gpt.safetensors")]
        out: PathBuf,
    },
    /// Load a checkpoint and generate text.
    Generate {
        #[arg(long, default_value = "the ")]
        prompt: String,
        #[arg(long, default_value_t = 300)]
        max_new: usize,
        /// 0 = greedy
        #[arg(long, default_value_t = 0.8)]
        temperature: f32,
        /// 0 = off
        #[arg(long, default_value_t = 20)]
        top_k: usize,
        /// 1.0 = off
        #[arg(long, default_value_t = 1.0)]
        top_p: f32,
        #[arg(long, default_value_t = 42)]
        seed: u64,
        /// Disable the KV-cache (slower; same output for a given seed while the text fits in the window).
        #[arg(long)]
        no_cache: bool,
        #[arg(long, default_value = "checkpoints/mini-gpt.safetensors")]
        ckpt: PathBuf,
    },
}

fn pick_device(name: &str) -> Result<Device> {
    Ok(match name {
        "cpu" => Device::Cpu,
        "cuda" => Device::new_cuda(0)?,
        "metal" => Device::new_metal(0)?,
        other => bail!("unknown device {other:?} (use cpu, cuda or metal)"),
    })
}

fn main() -> Result<()> {
    let cli = Cli::parse();
    let dev = pick_device(&cli.device)?;
    let tok = Tokenizer::from_text(CORPUS);

    match cli.command {
        Command::Train {
            steps,
            batch,
            lr,
            seed,
            eval_every,
            dim,
            layers,
            heads,
            ctx,
            out,
        } => {
            let cfg = Config {
                vocab: tok.vocab_size(),
                dim,
                layers,
                heads,
                ctx,
            };
            let opts = train::TrainOptions {
                steps,
                batch,
                lr,
                seed,
                eval_every,
                verbose: true,
            };
            train::train(&cfg, &opts, &dev, Some(&out))?;
            println!(
                "\nnow try: cargo run --release -p mini-gpt -- generate --prompt \"the model said\""
            );
        }
        Command::Generate {
            prompt,
            max_new,
            temperature,
            top_k,
            top_p,
            seed,
            no_cache,
            ckpt,
        } => {
            let cfg: Config = serde_json::from_str(&std::fs::read_to_string(ckpt.with_extension("json")).map_err(|e| {
                anyhow::anyhow!("cannot read checkpoint config ({e}). Train first: cargo run --release -p mini-gpt -- train")
            })?)?;
            let mut varmap = VarMap::new();
            let model = Gpt::new(&cfg, VarBuilder::from_varmap(&varmap, DType::F32, &dev))?;
            varmap.load(&ckpt)?; // fill the freshly created variables from the safetensors file

            // Sanity check: how well does the loaded model predict the text it was trained on?
            let all = tok.encode(CORPUS);
            let mut chk = StdRng::seed_from_u64(0);
            let (cx, cy) = data::get_batch(&all, 16, cfg.ctx, &mut chk, &dev)?;
            let check = model::loss_fn(&model.forward(&cx, 0, None)?, &cy)?.to_scalar::<f32>()?;
            eprintln!(
                "[loaded checkpoint: loss on corpus windows = {check:.3} (uniform guessing would be {:.3})]",
                (cfg.vocab as f32).ln()
            );

            let ids = tok.encode(&prompt);
            if ids.is_empty() {
                bail!(
                    "none of the prompt characters are in the vocabulary: {:?}",
                    tok.decode(&(0..tok.vocab_size() as u32).collect::<Vec<_>>())
                );
            }
            let sampler = Sampler {
                temperature,
                top_k,
                top_p,
            };
            let mut rng = StdRng::seed_from_u64(seed);
            let t = Instant::now();
            let out =
                generate::generate(&model, &ids, max_new, &sampler, &mut rng, !no_cache, &dev)?;
            let secs = t.elapsed().as_secs_f32();
            println!("{}", tok.decode(&out));
            eprintln!(
                "\n[{} new characters in {secs:.2}s = {:.0} chars/s, kv-cache {}]",
                max_new,
                max_new as f32 / secs,
                if no_cache { "off" } else { "on" }
            );
        }
    }
    Ok(())
}
