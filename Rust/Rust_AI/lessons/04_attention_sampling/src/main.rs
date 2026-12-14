// =============================================================================
// Lesson 04 - Tokens, attention, KV-cache and sampling, from scratch
// =============================================================================
// Every LLM does the same loop:
//
//   text --tokenizer--> token ids --transformer--> logits (one score per vocab
//   entry) --sampling--> next token id --append--> repeat
//
// This lesson builds each piece by hand with plain tensors so nothing is magic:
//   1. a character-level tokenizer (real models use BPE; the idea is the same)
//   2. causal self-attention (the "mixing" step of a transformer)
//   3. the KV-cache (why generating token N+1 is cheap) - proven numerically
//   4. sampling strategies: greedy, temperature, top-k, top-p (nucleus)
//
// Run it:
//     cargo run --release -p l04-attention-sampling
//
// Status: verified offline in this kit (CPU, no model download needed).
// =============================================================================

use anyhow::Result;
use candle_core::{Device, Tensor};
use candle_nn::ops::softmax_last_dim;
use rand::rngs::StdRng;
use rand::{RngExt, SeedableRng};
use std::collections::BTreeMap;

// ----------------------------------------------------------------------------
// 1. Tokenizer
// ----------------------------------------------------------------------------
/// Maps every distinct character to an integer id and back.
/// Real tokenizers (BPE, SentencePiece - see the `tokenizers` crate) map
/// *pieces of words* instead; vocabularies are 32k-200k entries, not ~30.
pub struct CharTokenizer {
    to_id: BTreeMap<char, u32>,
    to_char: Vec<char>,
}

impl CharTokenizer {
    pub fn from_text(text: &str) -> Self {
        let mut chars: Vec<char> = text.chars().collect();
        chars.sort_unstable();
        chars.dedup();
        let to_id = chars
            .iter()
            .enumerate()
            .map(|(i, &c)| (c, i as u32))
            .collect();
        Self {
            to_id,
            to_char: chars,
        }
    }
    pub fn vocab_size(&self) -> usize {
        self.to_char.len()
    }
    pub fn encode(&self, s: &str) -> Vec<u32> {
        s.chars()
            .filter_map(|c| self.to_id.get(&c).copied())
            .collect()
    }
    pub fn decode(&self, ids: &[u32]) -> String {
        ids.iter().map(|&i| self.to_char[i as usize]).collect()
    }
}

// ----------------------------------------------------------------------------
// 2. Causal self-attention (single head, explicit weights)
// ----------------------------------------------------------------------------
/// Learned projections. In a real model these come from a checkpoint.
pub struct Head {
    wq: Tensor,
    wk: Tensor,
    wv: Tensor,
    dim: usize,
}

impl Head {
    pub fn random(model_dim: usize, head_dim: usize, dev: &Device) -> Result<Self> {
        let w = || Tensor::randn(0f32, 0.5, (model_dim, head_dim), dev);
        Ok(Self {
            wq: w()?,
            wk: w()?,
            wv: w()?,
            dim: head_dim,
        })
    }

    /// Full-sequence attention. `x` is (seq, model_dim). Returns (seq, head_dim) and the weights.
    pub fn forward(&self, x: &Tensor) -> Result<(Tensor, Tensor)> {
        let (q, k, v) = (
            x.matmul(&self.wq)?,
            x.matmul(&self.wk)?,
            x.matmul(&self.wv)?,
        );
        // scores[i][j] = how much position i "looks at" position j. Scale by sqrt(d)
        // so the softmax does not saturate as the dimension grows.
        let scores = (q.matmul(&k.t()?)? / (self.dim as f64).sqrt())?;
        let seq = x.dim(0)?;
        // Causal mask: position i may only look at j <= i (no peeking at the future).
        let mask: Vec<f32> = (0..seq * seq)
            .map(|idx| {
                if idx % seq <= idx / seq {
                    0.0
                } else {
                    f32::NEG_INFINITY
                }
            })
            .collect();
        let mask = Tensor::from_vec(mask, (seq, seq), x.device())?;
        let weights = softmax_last_dim(&scores.broadcast_add(&mask)?)?;
        Ok((weights.matmul(&v)?, weights))
    }

    /// Incremental attention for ONE new token using cached keys/values.
    /// `x_new` is (1, model_dim). The cache grows by one row per step.
    pub fn step(&self, x_new: &Tensor, cache: &mut KvCache) -> Result<Tensor> {
        let q = x_new.matmul(&self.wq)?; // (1, d)
        let k = x_new.matmul(&self.wk)?;
        let v = x_new.matmul(&self.wv)?;
        cache.append(k, v)?;
        let (keys, values) = cache.get()?; // (t, d) each
        let scores = (q.matmul(&keys.t()?)? / (self.dim as f64).sqrt())?; // (1, t)
        // No mask needed: the cache only ever contains the past and present.
        Ok(softmax_last_dim(&scores)?.matmul(&values)?) // (1, d)
    }
}

// ----------------------------------------------------------------------------
// 3. KV cache
// ----------------------------------------------------------------------------
/// Keys and values of all previous tokens never change, so we compute them once.
/// Without the cache, generating N tokens costs O(N^2) projections; with it, O(N).
#[derive(Default)]
pub struct KvCache {
    k: Option<Tensor>,
    v: Option<Tensor>,
}

impl KvCache {
    fn append(&mut self, k: Tensor, v: Tensor) -> Result<()> {
        self.k = Some(match &self.k {
            Some(old) => Tensor::cat(&[old, &k], 0)?,
            None => k,
        });
        self.v = Some(match &self.v {
            Some(old) => Tensor::cat(&[old, &v], 0)?,
            None => v,
        });
        Ok(())
    }
    fn get(&self) -> Result<(Tensor, Tensor)> {
        Ok((
            self.k.clone().expect("empty cache"),
            self.v.clone().expect("empty cache"),
        ))
    }
    pub fn len(&self) -> usize {
        self.k.as_ref().map_or(0, |t| t.dims()[0])
    }
    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }
}

// ----------------------------------------------------------------------------
// 4. Sampling
// ----------------------------------------------------------------------------
fn softmax_vec(logits: &[f32], temperature: f32) -> Vec<f32> {
    let t = temperature.max(1e-6);
    let max = logits.iter().copied().fold(f32::NEG_INFINITY, f32::max);
    let exps: Vec<f32> = logits.iter().map(|&l| ((l - max) / t).exp()).collect();
    let sum: f32 = exps.iter().sum();
    exps.into_iter().map(|e| e / sum).collect()
}

/// Always pick the highest score. Deterministic, but repetitive.
pub fn greedy(logits: &[f32]) -> usize {
    logits
        .iter()
        .enumerate()
        .max_by(|a, b| a.1.total_cmp(b.1))
        .map(|(i, _)| i)
        .unwrap()
}

/// Sampling settings. `top_k = 0` and `top_p = 1.0` mean "off".
#[derive(Clone, Copy, Debug)]
pub struct Sampler {
    pub temperature: f32,
    pub top_k: usize,
    pub top_p: f32,
}

impl Sampler {
    pub fn sample(&self, logits: &[f32], rng: &mut StdRng) -> usize {
        if self.temperature <= 0.0 {
            return greedy(logits);
        }
        // Temperature < 1 sharpens the distribution, > 1 flattens it.
        let mut probs: Vec<(usize, f32)> = softmax_vec(logits, self.temperature)
            .into_iter()
            .enumerate()
            .collect();
        probs.sort_by(|a, b| b.1.total_cmp(&a.1)); // most likely first

        // Top-k: keep only the k most likely tokens.
        if self.top_k > 0 && self.top_k < probs.len() {
            probs.truncate(self.top_k);
        }
        // Top-p (nucleus): keep the smallest set whose probabilities add up to p.
        if self.top_p < 1.0 {
            let mut cum = 0.0;
            let mut keep = probs.len();
            for (i, (_, p)) in probs.iter().enumerate() {
                cum += p;
                if cum >= self.top_p {
                    keep = i + 1;
                    break;
                }
            }
            probs.truncate(keep);
        }
        // Renormalise what is left and draw from it.
        let total: f32 = probs.iter().map(|p| p.1).sum();
        let mut r = rng.random_range(0.0..total);
        for (idx, p) in &probs {
            if r < *p {
                return *idx;
            }
            r -= p;
        }
        probs.last().unwrap().0
    }
}

// ----------------------------------------------------------------------------
fn main() -> Result<()> {
    let dev = Device::Cpu;

    println!("=== 1. Tokenizer ===");
    let text = "the cat sat on the mat";
    let tok = CharTokenizer::from_text(text);
    let ids = tok.encode("the cat");
    println!("vocab ({} chars): {:?}", tok.vocab_size(), tok.to_char);
    println!("encode(\"the cat\") = {ids:?}");
    println!("decode(...)       = {:?}", tok.decode(&ids));

    println!("\n=== 2. Causal self-attention ===");
    let seq = 5;
    let model_dim = 8;
    let head = Head::random(model_dim, 4, &dev)?;
    let x = Tensor::randn(0f32, 1f32, (seq, model_dim), &dev)?; // pretend these are embeddings
    let (out, weights) = head.forward(&x)?;
    println!("output shape: {:?}", out.dims());
    println!(
        "attention weights (row i = where token i looks; zeros above the diagonal = causal mask):"
    );
    for row in weights.to_vec2::<f32>()? {
        println!(
            "  {}",
            row.iter()
                .map(|w| format!("{w:5.2}"))
                .collect::<Vec<_>>()
                .join(" ")
        );
    }

    println!("\n=== 3. KV-cache gives identical results, token by token ===");
    let mut cache = KvCache::default();
    let mut max_diff = 0f32;
    for t in 0..seq {
        let x_t = x.narrow(0, t, 1)?; // just the newest token
        let incremental = head.step(&x_t, &mut cache)?;
        let full_row = out.narrow(0, t, 1)?;
        let diff = (incremental - full_row)?
            .abs()?
            .max_all()?
            .to_scalar::<f32>()?;
        max_diff = max_diff.max(diff);
        println!(
            "step {t}: cache holds {} positions, max |difference| vs full recompute = {diff:.2e}",
            cache.len()
        );
    }
    println!(
        "-> worst difference {max_diff:.2e} (float rounding only). Same answer, far less work."
    );

    println!("\n=== 4. Sampling from the same logits ===");
    let names = ["the", "a", "cat", "dog", "zebra"];
    let logits = [3.0f32, 2.5, 2.0, 1.0, -1.0];
    println!("logits: {logits:?}");
    println!("probabilities at T=1: {:.3?}", softmax_vec(&logits, 1.0));
    println!("greedy pick: {}", names[greedy(&logits)]);
    let configs = [
        (
            "T=1.0, no filter",
            Sampler {
                temperature: 1.0,
                top_k: 0,
                top_p: 1.0,
            },
        ),
        (
            "T=0.3 (sharper)",
            Sampler {
                temperature: 0.3,
                top_k: 0,
                top_p: 1.0,
            },
        ),
        (
            "T=2.0 (flatter)",
            Sampler {
                temperature: 2.0,
                top_k: 0,
                top_p: 1.0,
            },
        ),
        (
            "T=1.0, top-k=2",
            Sampler {
                temperature: 1.0,
                top_k: 2,
                top_p: 1.0,
            },
        ),
        (
            "T=1.0, top-p=0.8",
            Sampler {
                temperature: 1.0,
                top_k: 0,
                top_p: 0.8,
            },
        ),
    ];
    for (label, s) in configs {
        let mut rng = StdRng::seed_from_u64(42);
        let mut counts = [0usize; 5];
        for _ in 0..2000 {
            counts[s.sample(&logits, &mut rng)] += 1;
        }
        let summary: Vec<String> = names
            .iter()
            .zip(counts)
            .map(|(n, c)| format!("{n}:{c:>4}"))
            .collect();
        println!("{label:<18} -> {}", summary.join("  "));
    }
    println!("\nNEXT: lesson 05 shrinks the model: quantization.");
    Ok(())
}

// -----------------------------------------------------------------------------
// TRY THIS
//   * Make the sampler temperature 0.0 - it becomes greedy.
//   * Add a second head and concatenate the outputs: that is "multi-head" attention.
//   * Remove the causal mask in `forward`. The KV-cache check in section 3 now FAILS,
//     because the full computation lets tokens peek at the future. Why does that matter for generation?
// -----------------------------------------------------------------------------

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tokenizer_roundtrip() {
        let tok = CharTokenizer::from_text("hello world");
        assert_eq!(tok.decode(&tok.encode("low")), "low");
    }

    #[test]
    fn kv_cache_matches_full_attention() -> Result<()> {
        let dev = Device::Cpu;
        let head = Head::random(8, 4, &dev)?;
        let x = Tensor::randn(0f32, 1f32, (6, 8), &dev)?;
        let (full, _) = head.forward(&x)?;
        let mut cache = KvCache::default();
        for t in 0..6 {
            let inc = head.step(&x.narrow(0, t, 1)?, &mut cache)?;
            let diff = (inc - full.narrow(0, t, 1)?)?
                .abs()?
                .max_all()?
                .to_scalar::<f32>()?;
            assert!(diff < 1e-4, "step {t} differs by {diff}");
        }
        Ok(())
    }

    #[test]
    fn top_k_never_returns_filtered_token() {
        let logits = [5.0f32, 4.0, 0.0, -1.0];
        let s = Sampler {
            temperature: 1.0,
            top_k: 2,
            top_p: 1.0,
        };
        let mut rng = StdRng::seed_from_u64(7);
        for _ in 0..500 {
            assert!(s.sample(&logits, &mut rng) < 2);
        }
    }

    #[test]
    fn greedy_picks_max() {
        assert_eq!(greedy(&[0.1, 0.9, 0.3]), 1);
    }
}
