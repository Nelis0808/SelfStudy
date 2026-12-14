# mini-gpt: a tiny GPT, trained from scratch in Rust

The capstone of the Rust + AI kit. It trains a **character-level GPT** (the same architecture as GPT-2,
just very small) on a 6 KB text file, saves a checkpoint, and generates text with a KV-cache and
the sampling methods from lesson 04. It uses only `candle-core` and `candle-nn`, and it runs on a normal CPU.

> **Honest expectation:** with a 6 KB corpus and about 100k parameters the model learns spelling,
> word shapes and a bit of phrase structure, then babbles. It does *not* write meaningful text.
> The point is that every part of a real LLM is here and readable; only the scale is missing.

## Run it (always with `--release`, debug builds are very slow for tensor code)

Linux / macOS / Windows PowerShell (same commands):

```bash
cd Rust_AI
cargo run --release -p mini-gpt -- train
cargo run --release -p mini-gpt -- generate --prompt "the model said" --temperature 0.8 --top-k 10 --seed 3
```

Training 500 steps took about 77 seconds on the author's CPU. The loss should fall steadily
(it prints the train and validation loss every 50 steps).

## Where the parts are

| File | What it does | Lesson |
|---|---|---|
| `src/data.rs` | Character tokenizer, corpus, random batches (next-character targets) | 04 |
| `src/model.rs` | Embeddings, N x (LayerNorm, causal self-attention, LayerNorm, MLP), KV-cache | 04 |
| `src/train.rs` | AdamW loop, train/validation loss, saves `.safetensors` | 02 |
| `src/sampling.rs` | greedy, temperature, top-k, top-p | 04 |
| `src/generate.rs` | Generation loop, with and without KV-cache | 04 |
| `data/corpus.txt` | The training text. Replace it with your own text | |

## Things to try

1. **Change the data.** Edit `data/corpus.txt` (keep a few KB or more) and retrain.
2. **Scale up.** `train --dim 128 --layers 4 --heads 8 --ctx 128 --steps 2000`. Watch the validation loss: when it stops falling while the train loss keeps falling you are overfitting, which is expected on a tiny corpus.
3. **Sampling.** Run `generate` with `--temperature 0` (greedy), `0.5`, `1.2`, and with `--top-p 0.9`. Same model, very different text.
4. **KV-cache.** Add `--no-cache` and compare speed. For a given seed the output is the same while the text fits in the context window.
5. **GPU.** With an NVIDIA or Apple GPU: `cargo run --release -p mini-gpt --features cuda -- train --device cuda` (or `--features metal ... --device metal`). *Not verified in this kit: no GPU was available.*

## Next steps beyond this kit

A byte-pair tokenizer, a much larger corpus, mixed precision, and loading real pretrained weights.
See `../ROADMAP.md`.
