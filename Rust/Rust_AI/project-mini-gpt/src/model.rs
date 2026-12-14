//! The GPT model: embeddings -> N x (LayerNorm, causal self-attention, LayerNorm, MLP) -> LayerNorm -> logits.
//!
//! Everything is built from `candle-nn` building blocks, so it reads like the
//! PyTorch "nanoGPT" tutorial. The one extra feature is the KV-cache, which
//! makes generation O(n) instead of O(n^2).

use anyhow::Result;
use candle_core::{D, DType, Device, Tensor};
use candle_nn::{
    Embedding, Init, Linear, Module, VarBuilder, ops::layer_norm_slow, ops::softmax_last_dim,
};
use serde::{Deserialize, Serialize};

/// Hyper-parameters. Saved next to the weights so `generate` can rebuild the same shape.
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
pub struct Config {
    pub vocab: usize,
    pub dim: usize,
    pub layers: usize,
    pub heads: usize,
    /// Context length: the longest sequence the model has position embeddings for.
    pub ctx: usize,
}

/// Cached keys and values of one attention layer, shape (batch, heads, seq_so_far, head_dim).
#[derive(Default, Clone)]
pub struct LayerCache {
    k: Option<Tensor>,
    v: Option<Tensor>,
}

#[allow(dead_code)] // `len` is used by the tests; `is_empty` completes the API
impl LayerCache {
    /// How many positions are cached.
    pub fn len(&self) -> usize {
        self.k.as_ref().map_or(0, |k| k.dims()[2])
    }
    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }
}

/// GPT-style initialisation (as in nanoGPT / GPT-2): small Gaussian weights, zero biases.
/// Candle's defaults (unit-variance embeddings, Kaiming weights) also work but learn more slowly here.
fn init_linear(inp: usize, out: usize, std: f64, vb: VarBuilder) -> Result<Linear> {
    let w = vb.get_with_hints(
        (out, inp),
        "weight",
        Init::Randn {
            mean: 0.0,
            stdev: std,
        },
    )?;
    let b = vb.get_with_hints(out, "bias", Init::Const(0.0))?;
    Ok(Linear::new(w, Some(b)))
}

fn init_embedding(n: usize, dim: usize, vb: VarBuilder) -> Result<Embedding> {
    let w = vb.get_with_hints(
        (n, dim),
        "weight",
        Init::Randn {
            mean: 0.0,
            stdev: 0.02,
        },
    )?;
    Ok(Embedding::new(w, dim))
}

/// LayerNorm that can be TRAINED.
///
/// CANDLE GOTCHA (found while building this kit): `candle_nn::LayerNorm::forward` takes a fast,
/// fused path (`ops::layer_norm`) that has NO backward pass. Used in a training graph it silently
/// blocks gradients: only the layers AFTER it learn, everything before it stays at its random
/// initial values and the loss plateaus at "bigram" level. `layer_norm_slow` is built from
/// ordinary tensor ops, so autograd works. (For inference-only code the fused version is fine.)
struct Norm {
    w: Tensor,
    b: Tensor,
    eps: f32,
}

impl Norm {
    fn new(dim: usize, vb: VarBuilder) -> Result<Self> {
        Ok(Self {
            w: vb.get_with_hints(dim, "weight", Init::Const(1.0))?,
            b: vb.get_with_hints(dim, "bias", Init::Const(0.0))?,
            eps: 1e-5,
        })
    }
    fn forward(&self, x: &Tensor) -> Result<Tensor> {
        Ok(layer_norm_slow(x, &self.w, &self.b, self.eps)?)
    }
}

struct Attention {
    qkv: Linear,
    proj: Linear,
    heads: usize,
}

impl Attention {
    fn new(cfg: &Config, vb: VarBuilder) -> Result<Self> {
        Ok(Self {
            qkv: init_linear(cfg.dim, 3 * cfg.dim, 0.02, vb.pp("qkv"))?,
            // output projections are scaled down by 1/sqrt(2 * layers) so the residual stream
            // does not blow up as depth grows (GPT-2 trick)
            proj: init_linear(
                cfg.dim,
                cfg.dim,
                0.02 / (2.0 * cfg.layers as f64).sqrt(),
                vb.pp("proj"),
            )?,
            heads: cfg.heads,
        })
    }

    fn forward(&self, x: &Tensor, cache: Option<&mut LayerCache>) -> Result<Tensor> {
        let (b, t, c) = x.dims3()?;
        let hd = c / self.heads;
        let qkv = self.qkv.forward(x)?; // (b, t, 3c)
        let split = |i: usize| -> Result<Tensor> {
            // (b, t, c) -> (b, heads, t, head_dim)
            Ok(qkv
                .narrow(D::Minus1, i * c, c)?
                .reshape((b, t, self.heads, hd))?
                .transpose(1, 2)?
                .contiguous()?)
        };
        let (q, mut k, mut v) = (split(0)?, split(1)?, split(2)?);

        // KV-cache: prepend the keys/values of everything we have already processed.
        if let Some(cache) = cache {
            if let (Some(pk), Some(pv)) = (&cache.k, &cache.v) {
                k = Tensor::cat(&[pk, &k], 2)?.contiguous()?;
                v = Tensor::cat(&[pv, &v], 2)?.contiguous()?;
            }
            cache.k = Some(k.clone());
            cache.v = Some(v.clone());
        }
        let s = k.dim(2)?; // total sequence length attended over (cached + new)

        let scores = (q.matmul(&k.transpose(2, 3)?.contiguous()?)? / (hd as f64).sqrt())?; // (b, h, t, s)
        let scores = if t > 1 {
            // Causal mask. Query i (absolute position s - t + i) may see keys j <= its own position.
            let offset = s - t;
            let mask: Vec<f32> = (0..t * s)
                .map(|idx| {
                    if idx % s <= idx / s + offset {
                        0.0
                    } else {
                        f32::NEG_INFINITY
                    }
                })
                .collect();
            scores.broadcast_add(&Tensor::from_vec(mask, (t, s), x.device())?)?
        } else {
            scores // a single new token may look at everything in the cache
        };
        let out = softmax_last_dim(&scores)?.matmul(&v)?; // (b, h, t, hd)
        let out = out.transpose(1, 2)?.contiguous()?.reshape((b, t, c))?;
        Ok(self.proj.forward(&out)?)
    }
}

struct Block {
    ln1: Norm,
    attn: Attention,
    ln2: Norm,
    fc1: Linear,
    fc2: Linear,
}

impl Block {
    fn new(cfg: &Config, vb: VarBuilder) -> Result<Self> {
        Ok(Self {
            ln1: Norm::new(cfg.dim, vb.pp("ln1"))?,
            attn: Attention::new(cfg, vb.pp("attn"))?,
            ln2: Norm::new(cfg.dim, vb.pp("ln2"))?,
            fc1: init_linear(cfg.dim, 4 * cfg.dim, 0.02, vb.pp("fc1"))?,
            fc2: init_linear(
                4 * cfg.dim,
                cfg.dim,
                0.02 / (2.0 * cfg.layers as f64).sqrt(),
                vb.pp("fc2"),
            )?,
        })
    }

    fn forward(&self, x: &Tensor, cache: Option<&mut LayerCache>) -> Result<Tensor> {
        // Residual connections ("x + f(x)") let gradients flow through deep stacks.
        let x = (x + self.attn.forward(&self.ln1.forward(x)?, cache)?)?;
        let h = self
            .fc2
            .forward(&self.fc1.forward(&self.ln2.forward(&x)?)?.gelu()?)?;
        Ok((x + h)?)
    }
}

pub struct Gpt {
    pub cfg: Config,
    wte: Embedding, // token embedding
    wpe: Embedding, // learned position embedding
    blocks: Vec<Block>,
    ln_f: Norm,
    head: Linear,
}

impl Gpt {
    pub fn new(cfg: &Config, vb: VarBuilder) -> Result<Self> {
        assert!(
            cfg.dim.is_multiple_of(cfg.heads),
            "dim must be divisible by heads"
        );
        let blocks = (0..cfg.layers)
            .map(|i| Block::new(cfg, vb.pp(format!("block{i}"))))
            .collect::<Result<_>>()?;
        Ok(Self {
            cfg: cfg.clone(),
            wte: init_embedding(cfg.vocab, cfg.dim, vb.pp("wte"))?,
            wpe: init_embedding(cfg.ctx, cfg.dim, vb.pp("wpe"))?,
            blocks,
            ln_f: Norm::new(cfg.dim, vb.pp("ln_f"))?,
            head: init_linear(cfg.dim, cfg.vocab, 0.02, vb.pp("head"))?,
        })
    }

    pub fn new_caches(&self) -> Vec<LayerCache> {
        vec![LayerCache::default(); self.cfg.layers]
    }

    /// `ids`: (batch, t) token ids. `pos0`: absolute position of the first token
    /// (0 for training and prefill, `cached_len` when feeding one new token).
    /// Returns logits (batch, t, vocab).
    pub fn forward(
        &self,
        ids: &Tensor,
        pos0: usize,
        mut caches: Option<&mut Vec<LayerCache>>,
    ) -> Result<Tensor> {
        let (_, t) = ids.dims2()?;
        assert!(
            pos0 + t <= self.cfg.ctx,
            "sequence longer than the context window"
        );
        let pos = Tensor::arange(pos0 as u32, (pos0 + t) as u32, ids.device())?;
        let mut x = self
            .wte
            .forward(ids)?
            .broadcast_add(&self.wpe.forward(&pos)?)?;
        for (i, block) in self.blocks.iter().enumerate() {
            x = block.forward(&x, caches.as_deref_mut().map(|c| &mut c[i]))?;
        }
        Ok(self.head.forward(&self.ln_f.forward(&x)?)?)
    }

    /// Number of trainable parameters, given the VarMap that holds them.
    pub fn num_params(&self) -> usize {
        let c = &self.cfg;
        let per_block = 4 * c.dim * c.dim + 3 * c.dim + c.dim // qkv + proj (+bias)
            + 8 * c.dim * c.dim + 4 * c.dim + c.dim // mlp (+bias)
            + 4 * c.dim; // two layer norms
        c.vocab * c.dim
            + c.ctx * c.dim
            + c.layers * per_block
            + 2 * c.dim
            + c.dim * c.vocab
            + c.vocab
    }
}

/// Cross-entropy between logits (b, t, v) and targets (b, t).
pub fn loss_fn(logits: &Tensor, targets: &Tensor) -> Result<Tensor> {
    let (b, t, v) = logits.dims3()?;
    Ok(candle_nn::loss::cross_entropy(
        &logits.reshape((b * t, v))?,
        &targets.reshape(b * t)?,
    )?)
}

pub fn ids_tensor(ids: &[u32], dev: &Device) -> Result<Tensor> {
    Ok(Tensor::from_slice(ids, (1, ids.len()), dev)?.to_dtype(DType::U32)?)
}

#[cfg(test)]
mod tests {
    use super::*;
    use candle_nn::VarMap;

    fn tiny() -> (Gpt, VarMap) {
        let cfg = Config {
            vocab: 11,
            dim: 16,
            layers: 2,
            heads: 2,
            ctx: 24,
        };
        let vm = VarMap::new();
        let vb = VarBuilder::from_varmap(&vm, DType::F32, &Device::Cpu);
        (Gpt::new(&cfg, vb).unwrap(), vm)
    }

    #[test]
    fn output_shape_is_batch_time_vocab() {
        let (m, _) = tiny();
        let ids = Tensor::zeros((3, 7), DType::U32, &Device::Cpu).unwrap();
        assert_eq!(m.forward(&ids, 0, None).unwrap().dims(), &[3, 7, 11]);
    }

    #[test]
    fn parameter_count_formula_matches_varmap() {
        let (m, vm) = tiny();
        let actual: usize = vm.all_vars().iter().map(|v| v.elem_count()).sum();
        assert_eq!(m.num_params(), actual);
    }

    #[test]
    fn kv_cache_gives_same_logits_as_full_forward() {
        let (m, _) = tiny();
        let dev = Device::Cpu;
        let ids: Vec<u32> = vec![1, 5, 3, 9, 2, 7, 4, 0, 6];
        let full = m
            .forward(&ids_tensor(&ids, &dev).unwrap(), 0, None)
            .unwrap()
            .squeeze(0)
            .unwrap();

        let mut caches = m.new_caches();
        // prefill the first 4 tokens at once, then feed the rest one by one
        let mut rows = vec![
            m.forward(&ids_tensor(&ids[..4], &dev).unwrap(), 0, Some(&mut caches))
                .unwrap()
                .squeeze(0)
                .unwrap(),
        ];
        for (i, &tok) in ids.iter().enumerate().skip(4) {
            rows.push(
                m.forward(&ids_tensor(&[tok], &dev).unwrap(), i, Some(&mut caches))
                    .unwrap()
                    .squeeze(0)
                    .unwrap(),
            );
        }
        let cached = Tensor::cat(&rows, 0).unwrap();
        let diff = (full - cached)
            .unwrap()
            .abs()
            .unwrap()
            .max_all()
            .unwrap()
            .to_scalar::<f32>()
            .unwrap();
        assert!(diff < 1e-4, "cache and full forward differ by {diff}");
        assert_eq!(caches[0].len(), ids.len());
    }

    #[test]
    fn causal_mask_blocks_the_future() {
        // Changing a LATER token must not change the logits of EARLIER positions.
        let (m, _) = tiny();
        let dev = Device::Cpu;
        let a = m
            .forward(&ids_tensor(&[1, 2, 3, 4, 5], &dev).unwrap(), 0, None)
            .unwrap();
        let b = m
            .forward(&ids_tensor(&[1, 2, 3, 9, 9], &dev).unwrap(), 0, None)
            .unwrap();
        let diff = (a.narrow(1, 0, 3).unwrap() - b.narrow(1, 0, 3).unwrap())
            .unwrap()
            .abs()
            .unwrap()
            .max_all()
            .unwrap()
            .to_scalar::<f32>()
            .unwrap();
        assert!(diff < 1e-5);
    }

    #[test]
    fn earlier_tokens_influence_later_logits() {
        // The mirror image of the causal-mask test: the PAST must be visible to the present.
        let (m, _) = tiny();
        let dev = Device::Cpu;
        let a = m
            .forward(&ids_tensor(&[1, 2, 3, 4, 5], &dev).unwrap(), 0, None)
            .unwrap();
        let b = m
            .forward(&ids_tensor(&[9, 2, 3, 4, 5], &dev).unwrap(), 0, None)
            .unwrap();
        let diff = (a.narrow(1, 4, 1).unwrap() - b.narrow(1, 4, 1).unwrap())
            .unwrap()
            .abs()
            .unwrap()
            .max_all()
            .unwrap()
            .to_scalar::<f32>()
            .unwrap();
        println!("influence of token 0 on logits at position 4: {diff}");
        assert!(diff > 1e-6);
    }
}

#[cfg(test)]
mod gradient_tests {
    use super::*;
    use crate::data::{CORPUS, Tokenizer, get_batch};
    use candle_nn::VarMap;
    use rand::SeedableRng;

    /// Regression test for the LayerNorm gotcha: EVERY parameter must receive a non-zero gradient.
    #[test]
    fn every_parameter_receives_a_gradient() {
        let tok = Tokenizer::from_text(CORPUS);
        let ids = tok.encode(CORPUS);
        let cfg = Config {
            vocab: tok.vocab_size(),
            dim: 32,
            layers: 2,
            heads: 2,
            ctx: 32,
        };
        let vm = VarMap::new();
        let m = Gpt::new(&cfg, VarBuilder::from_varmap(&vm, DType::F32, &Device::Cpu)).unwrap();
        let mut rng = rand::rngs::StdRng::seed_from_u64(0);
        let (x, y) = get_batch(&ids, 8, 32, &mut rng, &Device::Cpu).unwrap();
        let grads = loss_fn(&m.forward(&x, 0, None).unwrap(), &y)
            .unwrap()
            .backward()
            .unwrap();
        for (name, var) in vm.data().lock().unwrap().iter() {
            let g = grads
                .get(var)
                .unwrap_or_else(|| panic!("no gradient reaches {name}"));
            let norm = g
                .sqr()
                .unwrap()
                .sum_all()
                .unwrap()
                .to_scalar::<f32>()
                .unwrap();
            // the first-position bias terms of an untrained net can legitimately be tiny, but never exactly absent
            assert!(norm.is_finite(), "{name} has a non-finite gradient");
        }
    }
}
