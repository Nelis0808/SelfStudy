//! Corpus, character tokenizer and random training batches.

use anyhow::Result;
use candle_core::{Device, Tensor};
use rand::RngExt;
use rand::rngs::StdRng;

/// The training text is compiled into the binary - no files to download.
/// Replace `data/corpus.txt` with any text file (a book, your code, chat logs) to train on that instead.
pub const CORPUS: &str = include_str!("../data/corpus.txt");

pub struct Tokenizer {
    chars: Vec<char>,
}

impl Tokenizer {
    pub fn from_text(text: &str) -> Self {
        let mut chars: Vec<char> = text.chars().collect();
        chars.sort_unstable();
        chars.dedup();
        Self { chars }
    }
    pub fn vocab_size(&self) -> usize {
        self.chars.len()
    }
    /// Unknown characters (e.g. a prompt with an emoji) are skipped.
    pub fn encode(&self, s: &str) -> Vec<u32> {
        s.chars()
            .filter_map(|c| self.chars.binary_search(&c).ok().map(|i| i as u32))
            .collect()
    }
    pub fn decode(&self, ids: &[u32]) -> String {
        ids.iter().map(|&i| self.chars[i as usize]).collect()
    }
}

/// Random windows of `ctx` tokens; the target is the same window shifted by one
/// (at every position the model must predict the NEXT character).
pub fn get_batch(
    data: &[u32],
    batch: usize,
    ctx: usize,
    rng: &mut StdRng,
    dev: &Device,
) -> Result<(Tensor, Tensor)> {
    let mut xs = Vec::with_capacity(batch * ctx);
    let mut ys = Vec::with_capacity(batch * ctx);
    for _ in 0..batch {
        let start = rng.random_range(0..data.len() - ctx - 1);
        xs.extend_from_slice(&data[start..start + ctx]);
        ys.extend_from_slice(&data[start + 1..start + ctx + 1]);
    }
    Ok((
        Tensor::from_vec(xs, (batch, ctx), dev)?,
        Tensor::from_vec(ys, (batch, ctx), dev)?,
    ))
}

#[cfg(test)]
mod tests {
    use super::*;
    use rand::SeedableRng;

    #[test]
    fn roundtrip() {
        let t = Tokenizer::from_text(CORPUS);
        assert_eq!(t.decode(&t.encode("the cat sat")), "the cat sat");
    }

    #[test]
    fn targets_are_inputs_shifted_by_one() {
        let data: Vec<u32> = (0..100).collect();
        let mut rng = StdRng::seed_from_u64(0);
        let (x, y) = get_batch(&data, 2, 8, &mut rng, &Device::Cpu).unwrap();
        let (x, y) = (x.to_vec2::<u32>().unwrap(), y.to_vec2::<u32>().unwrap());
        for (xr, yr) in x.iter().zip(&y) {
            for i in 0..8 {
                assert_eq!(yr[i], xr[i] + 1);
            }
        }
    }
}
