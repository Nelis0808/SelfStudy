//! Turning logits into the next token. Same ideas as lesson 04.

use rand::RngExt;
use rand::rngs::StdRng;

#[derive(Clone, Copy, Debug)]
pub struct Sampler {
    /// 0.0 = greedy. <1 sharper, >1 flatter.
    pub temperature: f32,
    /// Keep only the k most likely tokens (0 = off).
    pub top_k: usize,
    /// Keep the smallest set of tokens with cumulative probability >= p (1.0 = off).
    pub top_p: f32,
}

impl Sampler {
    pub fn sample(&self, logits: &[f32], rng: &mut StdRng) -> usize {
        if self.temperature <= 0.0 {
            return logits
                .iter()
                .enumerate()
                .max_by(|a, b| a.1.total_cmp(b.1))
                .map(|(i, _)| i)
                .unwrap();
        }
        let max = logits.iter().copied().fold(f32::NEG_INFINITY, f32::max);
        let mut probs: Vec<(usize, f32)> = logits
            .iter()
            .enumerate()
            .map(|(i, &l)| (i, ((l - max) / self.temperature).exp()))
            .collect();
        probs.sort_by(|a, b| b.1.total_cmp(&a.1));
        if self.top_k > 0 && self.top_k < probs.len() {
            probs.truncate(self.top_k);
        }
        let total: f32 = probs.iter().map(|p| p.1).sum();
        if self.top_p < 1.0 {
            let (mut cum, mut keep) = (0.0, probs.len());
            for (i, (_, p)) in probs.iter().enumerate() {
                cum += p / total;
                if cum >= self.top_p {
                    keep = i + 1;
                    break;
                }
            }
            probs.truncate(keep);
        }
        let total: f32 = probs.iter().map(|p| p.1).sum();
        let mut r = rng.random_range(0.0..total);
        for (i, p) in &probs {
            if r < *p {
                return *i;
            }
            r -= p;
        }
        probs.last().unwrap().0
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use rand::SeedableRng;

    #[test]
    fn zero_temperature_is_greedy() {
        let s = Sampler {
            temperature: 0.0,
            top_k: 0,
            top_p: 1.0,
        };
        let mut rng = StdRng::seed_from_u64(1);
        assert_eq!(s.sample(&[0.1, 2.0, 1.0], &mut rng), 1);
    }

    #[test]
    fn top_k_one_is_greedy() {
        let s = Sampler {
            temperature: 1.5,
            top_k: 1,
            top_p: 1.0,
        };
        let mut rng = StdRng::seed_from_u64(1);
        for _ in 0..50 {
            assert_eq!(s.sample(&[0.1, 2.0, 1.0], &mut rng), 1);
        }
    }
}
