# Roadmap: what to learn after this kit

This kit covers the *foundations* of running and connecting models in Rust. The topics below are where
inference infrastructure is moving. They are ordered from "small next step" to "big project".
Each entry says what it is and which lesson it builds on. None of the code for these is in the kit.

| # | Topic | In one sentence | Builds on |
|---|---|---|---|
| 1 | **Real tokenizers (BPE)** | Replace the character tokenizer with byte-pair encoding via Hugging Face `tokenizers` (a Rust library). | 04, mini-gpt |
| 2 | **Loading pretrained weights** | Load a small open model from `.safetensors` or `.gguf` in Candle and generate with it. Needs a download and a few GB of RAM. | 01, 05 |
| 3 | **Async and `tokio`** | Real servers and agents are async. Make lesson 08's client concurrent and stream tokens (Server-Sent Events). | 08 |
| 4 | **Continuous batching** | An inference server merges many requests into one forward pass, adding and removing sequences each step. This is the core idea of high-throughput serving. | 04 (KV-cache) |
| 5 | **Paged attention** | Store the KV-cache in fixed-size blocks like virtual-memory pages, so memory is not wasted on padding. | 4 |
| 6 | **Speculative decoding** | A small draft model proposes several tokens, the big model verifies them in one pass. Same output, fewer big-model steps. | 04 sampling |
| 7 | **LoRA fine-tuning** | Train two tiny low-rank matrices per layer instead of all weights. Try it on mini-gpt first. | 02, mini-gpt |
| 8 | **Flash-attention style kernels** | Fused attention that never builds the full score matrix. Read lesson 12, then CubeCL's examples. | 12 |
| 9 | **Real vector databases** | Move lesson 07's index into Qdrant or LanceDB and compare recall and latency. Both are written in Rust. | 07 |
| 10 | **Agent runtime hardening** | Combine lessons 08, 09 and 10: an agent whose tools run in a WASM sandbox, with timeouts, audit logs and prompt-injection tests. | 08, 09, 10 |
| 11 | **Edge and browser inference** | Compile a small model (tract or Burn) to WebAssembly and run it in a web page. | 06, 10 |
| 12 | **Serving with an existing engine** | Run `mistralrs` as an OpenAI-compatible server and point lesson 08's client at it. | 08 |

Suggested path for a beginner: **1, 3, 2, 12, 9**, then 10, then the rest as curiosity pulls you.

Check the current crate documentation before starting any of these: several (Burn, Rig, CubeCL, mistral.rs)
change their APIs every few months.
