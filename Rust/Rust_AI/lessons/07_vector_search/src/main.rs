// =============================================================================
// Lesson 07 - Vector search from scratch (the engine behind RAG)
// =============================================================================
// Retrieval-Augmented Generation (RAG) = before asking the LLM, look up the
// most relevant documents and paste them into the prompt. "Look up" means:
//
//   1. turn every document into an *embedding*: a vector of numbers such that
//      similar texts get similar vectors
//   2. turn the question into a vector the same way
//   3. return the documents whose vectors are closest (cosine similarity)
//
// Step 3 over millions of vectors is what vector databases (Qdrant, LanceDB,
// pgvector...) do. This lesson builds (a) a toy embedder, (b) exact search,
// (c) an approximate index (IVF) and measures the speed/recall trade-off.
//
// Run it:
//     cargo run --release -p l07-vector-search
//
// Status: verified offline in this kit. The Qdrant / LanceDB snippets in the
// comments at the bottom are documentation only - NOT compiled or run here.
// =============================================================================

use rand::rngs::StdRng;
use rand::{RngExt, SeedableRng};
use std::time::Instant;

// ----------------------------------------------------------------------------
// (a) A toy embedder: "feature hashing" of words and character trigrams.
// ----------------------------------------------------------------------------
// HONEST NOTE: this captures *word overlap*, not *meaning*. "car" and
// "automobile" look unrelated to it. Real embedding models (BERT-style, run with
// Candle/tract/ort - see ROADMAP.md) place those two words close together.
// The search machinery below is identical either way.
pub const DIM: usize = 256;

fn fnv1a(s: &str) -> u64 {
    let mut h = 0xcbf29ce484222325u64;
    for b in s.bytes() {
        h ^= u64::from(b);
        h = h.wrapping_mul(0x100000001b3);
    }
    h
}

pub fn embed(text: &str) -> Vec<f32> {
    let mut v = vec![0f32; DIM];
    let lower = text.to_lowercase();
    let mut add = |feature: &str, weight: f32| {
        let h = fnv1a(feature);
        let idx = (h % DIM as u64) as usize;
        let sign = if (h >> 32) & 1 == 0 { 1.0 } else { -1.0 }; // sign hashing reduces collision bias
        v[idx] += sign * weight;
    };
    for word in lower
        .split(|c: char| !c.is_alphanumeric())
        .filter(|w| !w.is_empty())
    {
        add(word, 1.0);
        let chars: Vec<char> = word.chars().collect();
        for tri in chars.windows(3) {
            add(&tri.iter().collect::<String>(), 0.3); // trigrams make "run"/"running" similar
        }
    }
    normalize(&mut v);
    v
}

pub fn normalize(v: &mut [f32]) {
    let n = v.iter().map(|x| x * x).sum::<f32>().sqrt();
    if n > 0.0 {
        v.iter_mut().for_each(|x| *x /= n);
    }
}

/// For unit-length vectors, cosine similarity is just the dot product.
pub fn dot(a: &[f32], b: &[f32]) -> f32 {
    a.iter().zip(b).map(|(x, y)| x * y).sum()
}

// ----------------------------------------------------------------------------
// (b) Exact search: compare against everything. O(N * dim) per query.
// ----------------------------------------------------------------------------
pub struct FlatIndex {
    pub vectors: Vec<Vec<f32>>,
}

impl FlatIndex {
    pub fn search(&self, q: &[f32], k: usize) -> Vec<(usize, f32)> {
        let mut scored: Vec<(usize, f32)> = self
            .vectors
            .iter()
            .enumerate()
            .map(|(i, v)| (i, dot(q, v)))
            .collect();
        scored.sort_by(|a, b| b.1.total_cmp(&a.1));
        scored.truncate(k);
        scored
    }
}

// ----------------------------------------------------------------------------
// (c) Approximate search: IVF ("inverted file") = cluster first, search few clusters.
// ----------------------------------------------------------------------------
// Real systems mostly use HNSW (a multi-layer proximity graph: greedy-walk from a
// coarse layer down to a fine one, O(log N) hops). IVF is simpler to build and
// shows the same trade-off: look at less data, accept that you may miss a neighbour.
pub struct IvfIndex {
    centroids: Vec<Vec<f32>>,
    lists: Vec<Vec<usize>>, // ids of the vectors belonging to each cluster
    vectors: Vec<Vec<f32>>,
}

impl IvfIndex {
    pub fn build(vectors: Vec<Vec<f32>>, clusters: usize, seed: u64) -> Self {
        let mut rng = StdRng::seed_from_u64(seed);
        let mut centroids: Vec<Vec<f32>> = (0..clusters)
            .map(|_| vectors[rng.random_range(0..vectors.len())].clone())
            .collect();
        let mut assign = vec![0usize; vectors.len()];
        for _ in 0..8 {
            // k-means (Lloyd): assign each vector to nearest centroid, then move centroids to the mean.
            for (i, v) in vectors.iter().enumerate() {
                assign[i] = nearest(&centroids, v, 1)[0];
            }
            let dim = vectors[0].len();
            let mut sums = vec![vec![0f32; dim]; clusters];
            let mut counts = vec![0usize; clusters];
            for (v, &a) in vectors.iter().zip(&assign) {
                counts[a] += 1;
                sums[a].iter_mut().zip(v).for_each(|(s, x)| *s += x);
            }
            for c in 0..clusters {
                if counts[c] > 0 {
                    centroids[c] = sums[c].iter().map(|s| s / counts[c] as f32).collect();
                    normalize(&mut centroids[c]);
                }
            }
        }
        let mut lists = vec![Vec::new(); clusters];
        for (i, &a) in assign.iter().enumerate() {
            lists[a].push(i);
        }
        Self {
            centroids,
            lists,
            vectors,
        }
    }

    /// `nprobe` = how many of the nearest clusters to scan. More = slower, better recall.
    pub fn search(&self, q: &[f32], k: usize, nprobe: usize) -> Vec<(usize, f32)> {
        let mut scored = Vec::new();
        for c in nearest(&self.centroids, q, nprobe) {
            scored.extend(self.lists[c].iter().map(|&i| (i, dot(q, &self.vectors[i]))));
        }
        scored.sort_by(|a, b| b.1.total_cmp(&a.1));
        scored.truncate(k);
        scored
    }
}

/// Indices of the `n` centroids most similar to `v`.
fn nearest(centroids: &[Vec<f32>], v: &[f32], n: usize) -> Vec<usize> {
    let mut s: Vec<(usize, f32)> = centroids
        .iter()
        .enumerate()
        .map(|(i, c)| (i, dot(c, v)))
        .collect();
    s.sort_by(|a, b| b.1.total_cmp(&a.1));
    s.into_iter().take(n).map(|(i, _)| i).collect()
}

pub fn recall_at_k(exact: &[(usize, f32)], approx: &[(usize, f32)]) -> f32 {
    let hits = approx
        .iter()
        .filter(|(i, _)| exact.iter().any(|(j, _)| j == i))
        .count();
    hits as f32 / exact.len() as f32
}

// ----------------------------------------------------------------------------
fn main() {
    println!("=== 1. Search a small document collection ===");
    let docs = [
        "Rust is a systems programming language focused on safety and speed",
        "The borrow checker enforces memory safety without a garbage collector",
        "Python is popular for machine learning and data science",
        "Neural networks learn by gradient descent and backpropagation",
        "Transformers use attention to model relationships between tokens",
        "Quantization reduces model size by storing weights with fewer bits",
        "A vector database stores embeddings for similarity search",
        "Sourdough bread needs flour, water, salt and a long fermentation",
        "The recipe calls for two cups of flour and a pinch of salt",
        "Tokio is an asynchronous runtime for writing network services in Rust",
    ];
    let index = FlatIndex {
        vectors: docs.iter().map(|d| embed(d)).collect(),
    };
    for query in [
        "memory safety in Rust",
        "how do models learn",
        "baking bread with flour",
    ] {
        println!("\nquery: {query:?}");
        for (i, score) in index.search(&embed(query), 3) {
            println!("  {score:+.3}  {}", docs[i]);
        }
    }

    println!("\n=== 2. Exact vs approximate search on 20 000 vectors ===");
    let (n, dim, clusters_in_data) = (20_000, 64, 100);
    let mut rng = StdRng::seed_from_u64(7);
    let centers: Vec<Vec<f32>> = (0..clusters_in_data)
        .map(|_| random_unit(&mut rng, dim))
        .collect();
    let mut data: Vec<Vec<f32>> = (0..n)
        .map(|i| noisy(&mut rng, &centers[i % clusters_in_data], 0.35))
        .collect();
    let queries: Vec<Vec<f32>> = (0..200)
        .map(|i| noisy(&mut rng, &centers[(i * 7) % clusters_in_data], 0.35))
        .collect();
    data.iter_mut().for_each(|v| normalize(v));

    let flat = FlatIndex {
        vectors: data.clone(),
    };
    let t = Instant::now();
    let exact: Vec<_> = queries.iter().map(|q| flat.search(q, 10)).collect();
    let flat_time = t.elapsed();
    println!(
        "exact (flat)       : {:>8.1} ms for {} queries",
        flat_time.as_secs_f64() * 1e3,
        queries.len()
    );

    let t = Instant::now();
    let ivf = IvfIndex::build(data, 100, 1);
    println!(
        "IVF build (k-means): {:>8.1} ms (one-off cost)",
        t.elapsed().as_secs_f64() * 1e3
    );
    for nprobe in [1, 3, 10] {
        let t = Instant::now();
        let approx: Vec<_> = queries.iter().map(|q| ivf.search(q, 10, nprobe)).collect();
        let dt = t.elapsed();
        let recall: f32 = exact
            .iter()
            .zip(&approx)
            .map(|(e, a)| recall_at_k(e, a))
            .sum::<f32>()
            / queries.len() as f32;
        println!(
            "IVF nprobe={nprobe:<2}      : {:>8.1} ms  ({:>4.1}x faster)  recall@10 = {:.1}%",
            dt.as_secs_f64() * 1e3,
            flat_time.as_secs_f64() / dt.as_secs_f64(),
            recall * 100.0
        );
    }
    println!("\n-> the classic trade-off: scan less, go faster, risk missing a true neighbour.");
    println!(
        "   Tune `nprobe` (IVF) or `ef_search` (HNSW) until recall is high enough for your product."
    );
    println!("\nNEXT: lesson 08 - talking to an LLM: HTTP client, tool calling, agent loop.");
}

fn random_unit(rng: &mut StdRng, dim: usize) -> Vec<f32> {
    let mut v: Vec<f32> = (0..dim).map(|_| rng.random_range(-1.0..1.0)).collect();
    normalize(&mut v);
    v
}

fn noisy(rng: &mut StdRng, base: &[f32], noise: f32) -> Vec<f32> {
    let mut v: Vec<f32> = base
        .iter()
        .map(|x| x + rng.random_range(-noise..noise))
        .collect();
    normalize(&mut v);
    v
}

// -----------------------------------------------------------------------------
// DOCUMENTATION ONLY - production vector databases (NOT compiled or run in this kit)
// -----------------------------------------------------------------------------
// Qdrant (Rust-native server; `cargo add qdrant-client`; server: `docker run -p 6334:6334 qdrant/qdrant`):
//     let client = Qdrant::from_url("http://localhost:6334").build()?;
//     client.create_collection(CreateCollectionBuilder::new("docs")
//         .vectors_config(VectorParamsBuilder::new(256, Distance::Cosine))).await?;
//     client.upsert_points(UpsertPointsBuilder::new("docs", points)).await?;
//     client.query(QueryPointsBuilder::new("docs").query(query_vec).limit(3)).await?;
//
// LanceDB (embedded, like SQLite for vectors; `cargo add lancedb`): open a directory,
//     create a table from Arrow record batches, then `table.query().nearest_to(&query_vec)?.limit(3)`.
// API details change between releases - read docs.rs/qdrant-client and docs.rs/lancedb for the version you pin.
//
// TRY THIS
//   * Add your own sentences to `docs` and look at the scores. Where does word-overlap embedding fail?
//   * Raise the noise (0.35) in section 2: clusters overlap, recall at low nprobe drops.
//   * Replace `embed` with a real model: lesson 06's tract or Candle's BERT example would both work.

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn embeddings_are_unit_length() {
        let v = embed("hello vector world");
        assert!((dot(&v, &v) - 1.0).abs() < 1e-5);
    }

    #[test]
    fn related_text_scores_higher() {
        let q = embed("memory safety in Rust");
        let a = embed("The borrow checker enforces memory safety in Rust");
        let b = embed("Sourdough bread needs flour and salt");
        assert!(dot(&q, &a) > dot(&q, &b));
    }

    #[test]
    fn ivf_with_all_probes_equals_exact() {
        let mut rng = StdRng::seed_from_u64(3);
        let data: Vec<Vec<f32>> = (0..500).map(|_| random_unit(&mut rng, 16)).collect();
        let flat = FlatIndex {
            vectors: data.clone(),
        };
        let ivf = IvfIndex::build(data, 10, 1);
        let q = random_unit(&mut rng, 16);
        let exact = flat.search(&q, 5);
        let approx = ivf.search(&q, 5, 10); // probe every cluster
        assert_eq!(recall_at_k(&exact, &approx), 1.0);
    }
}
