//! Autoregressive text generation, with and without the KV-cache.

use crate::model::{Gpt, ids_tensor};
use crate::sampling::Sampler;
use anyhow::Result;
use candle_core::Device;
use rand::rngs::StdRng;

/// Feed the prompt, then repeatedly: pick the next token, append it, feed it back.
///
/// * `use_cache = true`: after the first (prefill) pass only the NEWEST token goes through
///   the network; keys/values of the past come from the cache.
/// * `use_cache = false`: every step re-runs the whole (windowed) sequence. Same answers, slower.
///
/// The model only has `ctx` position embeddings. When the cache is full we keep the most
/// recent half of the text and prefill again ("sliding window with re-prefill").
/// Real models use rotary embeddings and ring-buffer caches to avoid that restart.
pub fn generate(
    model: &Gpt,
    prompt: &[u32],
    max_new: usize,
    sampler: &Sampler,
    rng: &mut StdRng,
    use_cache: bool,
    dev: &Device,
) -> Result<Vec<u32>> {
    let ctx = model.cfg.ctx;
    let mut ids = prompt.to_vec();
    assert!(
        !ids.is_empty(),
        "prompt must contain at least one known character"
    );
    let mut caches = model.new_caches();
    let mut cached = 0usize; // how many tokens the cache covers (always the earlier part of `ids`)
    let mut first = true;

    for _ in 0..max_new {
        let logits = if use_cache {
            if cached + 1 > ctx {
                caches = model.new_caches(); // window full: forget and re-prefill
                cached = 0;
            }
            let feed: Vec<u32> = if cached == 0 {
                let window = if first { ctx - 1 } else { ctx / 2 }.min(ids.len());
                ids[ids.len() - window..].to_vec() // prefill
            } else {
                vec![*ids.last().expect("non-empty")] // one new token
            };
            first = false;
            let out = model.forward(&ids_tensor(&feed, dev)?, cached, Some(&mut caches))?;
            cached += feed.len();
            out
        } else {
            let from = ids.len().saturating_sub(ctx);
            model.forward(&ids_tensor(&ids[from..], dev)?, 0, None)?
        };
        let t = logits.dim(1)?;
        let last = logits.get(0)?.get(t - 1)?.to_vec1::<f32>()?;
        ids.push(sampler.sample(&last, rng) as u32);
    }
    Ok(ids)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::Config;
    use candle_core::DType;
    use candle_nn::{VarBuilder, VarMap};
    use rand::SeedableRng;

    fn model() -> Gpt {
        let cfg = Config {
            vocab: 13,
            dim: 16,
            layers: 2,
            heads: 2,
            ctx: 32,
        };
        Gpt::new(
            &cfg,
            VarBuilder::from_varmap(&VarMap::new(), DType::F32, &Device::Cpu),
        )
        .unwrap()
    }

    #[test]
    fn cached_and_uncached_greedy_generation_agree() {
        let m = model();
        let greedy = Sampler {
            temperature: 0.0,
            top_k: 0,
            top_p: 1.0,
        };
        let a = generate(
            &m,
            &[1, 2, 3],
            20,
            &greedy,
            &mut StdRng::seed_from_u64(0),
            true,
            &Device::Cpu,
        )
        .unwrap();
        let b = generate(
            &m,
            &[1, 2, 3],
            20,
            &greedy,
            &mut StdRng::seed_from_u64(0),
            false,
            &Device::Cpu,
        )
        .unwrap();
        assert_eq!(a, b);
    }

    #[test]
    fn generation_longer_than_context_does_not_panic() {
        let m = model();
        let s = Sampler {
            temperature: 1.0,
            top_k: 5,
            top_p: 1.0,
        };
        for use_cache in [true, false] {
            let out = generate(
                &m,
                &[1, 2, 3],
                100,
                &s,
                &mut StdRng::seed_from_u64(0),
                use_cache,
                &Device::Cpu,
            )
            .unwrap();
            assert_eq!(out.len(), 103);
        }
    }
}
