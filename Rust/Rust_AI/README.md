# Rust + AI

A hands-on kit about **AI infrastructure in Rust**: how models are run, trained, served, searched,
connected to tools and sandboxed, using the crates that are shaping the ecosystem right now
(December 2026). Every lesson is a runnable Cargo crate with the explanation in the code comments, and
the capstone is a small GPT you train yourself.

You should already know the basics of Rust (ownership, traits, `Result`, cargo). If not, do the
[`../Rust/`](../Rust/) kit first. You do **not** need to know machine learning: lessons 01 to 05 build the ideas
from zero.

> **Where Rust fits in AI.** Models are still *trained* mostly in Python (PyTorch, JAX). Rust is
> winning the layer around and under them: inference engines, tokenizers, vector databases, agent
> runtimes, tool servers, sandboxes and edge/WebAssembly deployment. This kit follows that layer.

---

## 1. The landscape (what is mature, what is up-and-coming)

Versions are the ones this kit was built and tested against (checked on crates.io, December 2026).

| Area | Crate | Version used | Status | What it is | Lesson |
|---|---|---|---|---|---|
| Tensors, inference | `candle-core`, `candle-nn` (Hugging Face) | 0.11.1 | Mature, widely used | Minimalist PyTorch-like framework, CPU, CUDA, Metal | 01, 02, mini-gpt |
| Training framework | `burn` (Tracel AI) | 0.22.1 | Up-and-coming, fast moving | Full framework; the backend became a *runtime* device in 0.22 | 03 |
| ONNX inference | `tract-onnx` | 0.23 | Mature, pure Rust | Run exported models with no native dependencies | 06 |
| ONNX inference | `ort` | 2.0.0-rc | Release candidate | Bindings to ONNX Runtime (GPU capable). **Docs only here** (see lesson 06) | 06 |
| LLM inference engine | `mistralrs` | 0.8 | Up-and-coming | Serves GGUF/Hugging Face models with an OpenAI-compatible API. **Mentioned, not built here** | ROADMAP |
| Agent framework | `rig-core` | 0.44 (kit) / newer exists | Up-and-coming, API changes often | Providers, typed tools, agent loop | 08b |
| MCP (tool protocol) | `rmcp` (official SDK) | 3.12 | Up-and-coming | Write an MCP server that Claude Desktop and IDEs can call | 09 |
| Sandboxing | `wasmtime` | 51 | Mature | Run untrusted agent tools with fuel, deadline and memory limits | 10 |
| Rust inside Python | `pyo3` + `maturin` | 0.30 / 1.x | Mature | How `tokenizers`, `safetensors`, Polars are built | 11 |
| GPU kernels | `cubecl` | 0.12 pre-release | Experimental | Write GPU kernels once in Rust. **Reading lesson, not compiled** | 12 |

Rule of thumb: pick **mature** crates for production, and treat **up-and-coming** ones like a
moving target: pin versions and expect to touch your code on every upgrade. Lesson 03 shows a real
example (Burn's API changed between 0.19 and 0.22).

### Why Rust for AI infrastructure?

- **Predictable latency and memory**: no garbage-collector pauses and no Python GIL in the serving path.
- **One static binary**: easy to ship to a server, a Raspberry Pi or a browser (WebAssembly).
- **Safety around untrusted input**: model output and documents are untrusted. Memory safety plus WebAssembly sandboxes (lesson 10) contain the damage.
- **Fearless concurrency**: batching and streaming many requests is the core job of an inference server.
- **Python stays**: lesson 11 shows the best of both: Python on top, Rust where it is hot.

---

## 2. How this kit is organised

```
Rust_AI/
├── README.md                 This guide
├── ROADMAP.md                What to learn next (batching, LoRA, speculative decoding, ...)
├── VERIFICATION.md           Honest table: what was run here, what was not
├── Cargo.toml, Cargo.lock    One workspace for lessons 01-10 and the project
├── .gitignore
│
├── lessons/
│   ├── 01_candle_tensors/        Tensors, dtypes, devices
│   ├── 02_candle_mlp/            Autograd, training a small network (XOR)
│   ├── 03_burn_mlp/              The same network in Burn 0.22
│   ├── 04_attention_sampling/    Tokenizer, attention, KV-cache, sampling (from scratch)
│   ├── 05_quantization/          int8, 4-bit, block-wise, GGUF-style formats
│   ├── 06_tract_onnx/            Train in Python, export ONNX, serve in Rust
│   ├── 07_vector_search/         Embeddings, exact vs approximate (IVF) search = RAG engine
│   ├── 08_llm_client/            HTTP client, tool calling, the agent loop (with a mock LLM)
│   ├── 08b_rig_example/          The same agent with the Rig framework
│   ├── 09_mcp_server/            An MCP server with the official SDK
│   ├── 10_wasm_sandbox/          Run untrusted tools in wasmtime (fuel, deadline, memory)
│   ├── 11_pyo3_speedup/          Rust inside Python (standalone project, maturin)
│   └── 12_cubecl_kernel/         GPU kernels with CubeCL (reading lesson)
│
└── project-mini-gpt/         Capstone: train and sample a tiny GPT from scratch
```

Lessons 01 to 10 are `cargo` packages in one workspace, run with `-p <name>`. Lesson 11 is its
own project (different build tool). Lesson 12 is a document.

---

## 3. Setup

You need Rust (1.85 or newer is needed for edition 2024; the kit was built with 1.97, and wasmtime 51 may need a recent compiler, so just run `rustup update`). Install it as in `../Rust/README.md`:

**Linux / macOS**

```bash
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
. "$HOME/.cargo/env"
cargo --version
```

**Windows (PowerShell)**: install with `winget install Rustlang.Rustup`, then open a new terminal and run `cargo --version`. You also need the Visual Studio C++ Build Tools (the rustup installer tells you).

The first build of a heavy crate takes minutes (wasmtime about 4, tract and rmcp 2 to 3). Later runs are fast.
Use `--release` for anything that computes: debug builds of tensor code are many times slower.

```bash
git clone https://github.com/Nelis0808/SelfStudy.git
cd SelfStudy/Rust_AI
cargo build --release          # builds only the light default crates (lessons 01, 02, 04, 05, 07, mini-gpt)
```

---

## 4. Suggested order and commands

Same commands on Linux, macOS and PowerShell unless noted. Always run from the `Rust_AI/` folder.

| # | Lesson | Command | Needs |
|---|---|---|---|
| 01 | Tensors | `cargo run --release -p l01-candle-tensors` | nothing |
| 02 | Training an MLP | `cargo run --release -p l02-candle-mlp` | nothing |
| 03 | Burn | `cargo run --release -p l03-burn-mlp` | nothing |
| 04 | Attention, KV-cache, sampling | `cargo run --release -p l04-attention-sampling` | nothing |
| 05 | Quantization | `cargo run --release -p l05-quantization` | nothing |
| 06 | ONNX with tract | `cargo run --release -p l06-tract-onnx` | nothing (optional: Python to rebuild `model.onnx`) |
| 07 | Vector search | `cargo run --release -p l07-vector-search` | nothing |
| 08 | LLM client and agent loop | `cargo run --release -p l08-llm-client` | nothing (uses a built-in mock model); a real model optionally |
| 08b | Rig | `cargo test --release -p l08b-rig-example` | nothing for the test; a model server to run it live |
| 09 | MCP server | `cargo test --release -p l09-mcp-server -- --nocapture` | nothing |
| 10 | WASM sandbox | `cargo run --release -p l10-wasm-sandbox` | nothing |
| 11 | PyO3 | see `lessons/11_pyo3_speedup/README.md` | Python 3 |
| 12 | CubeCL | read `lessons/12_cubecl_kernel/README.md` | (a GPU to experiment) |
| Project | mini-gpt | `cargo run --release -p mini-gpt -- train` then `-- generate --prompt "the model said"` | nothing |

Each lesson file starts with a comment block explaining the idea; read it first, then the code, then
change a number and run it again. Most lessons end with a `NEXT:` line pointing to the following one.

### Using a real LLM in lessons 08 and 08b (optional)

The lessons work offline against a mock model. To talk to a real one, the easiest is a local
[Ollama](https://ollama.com) server:

```bash
ollama pull llama3.2
ollama serve                                   # leave running in a second terminal
LLM_BASE_URL=http://localhost:11434 LLM_MODEL=llama3.2 cargo run --release -p l08-llm-client
cargo run --release -p l08b-rig-example
```

PowerShell: `$env:LLM_BASE_URL="http://localhost:11434"; $env:LLM_MODEL="llama3.2"; cargo run --release -p l08-llm-client`

For a hosted API set `LLM_BASE_URL`, `LLM_MODEL` and `LLM_API_KEY` the same way. Never commit an API key.

### Connecting lesson 09 to a real client

After `cargo build --release -p l09-mcp-server`, point an MCP client (for example Claude Desktop) at the
binary `target/release/l09-mcp-server` as a stdio server; consult the client's current documentation for the
config file location and format, because that changes between versions.
`python3 lessons/09_mcp_server/smoke_test.py` talks to the server without any client, using real JSON-RPC messages.

---

## 5. What was tested, and what was not

Short version: everything marked "nothing" in the table above was built and run in a Linux container,
with output checked. Lessons that need a GPU, an API key, a model download or non-reachable native
binaries were **not** run. The full table is in [`VERIFICATION.md`](VERIFICATION.md). Read it before you rely on a lesson.

---

## 6. Sources and further reading

- [Rust AI in practice (JetBrains RustRover blog, Sept 2026)](https://blog.jetbrains.com/rust/2026/09/09/rust-ai-in-practice/)
- [Are We Learning Yet? Rust machine-learning timeline](http://www.arewelearningyet.com/timeline/)
- [Burn release notes: 0.21.0](https://burn.dev/blog/release-0.21.0/) and the Burn book at [burn.dev](https://burn.dev)
- [Candle on GitHub (Hugging Face)](https://github.com/huggingface/candle)
- [tract on GitHub (Sonos)](https://github.com/sonos/tract)
- [rmcp, the official Rust MCP SDK](https://github.com/modelcontextprotocol/rust-sdk) and [modelcontextprotocol.io](https://modelcontextprotocol.io)
- [Rig](https://rig.rs), [mistral.rs](https://github.com/EricLBuehler/mistral.rs), [CubeCL](https://github.com/tracel-ai/cubecl), [PyO3](https://pyo3.rs), [maturin](https://www.maturin.rs), [wasmtime](https://wasmtime.dev)
- Crate versions and API docs: [crates.io](https://crates.io) and [docs.rs](https://docs.rs)

Where the sources and the code disagree, trust the code in this kit: it was compiled and run, the articles were not.
