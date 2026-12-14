# Verification: what was actually run

Built and tested in a Linux cloud container (Rust 1.97, Python 3.13, CPU only, no GPU) in December 2026.
"Run" means: compiled, executed, and the output was read and checked, not just compiled.

| Lesson | Status | How it was checked |
|---|---|---|
| 01 Candle tensors | Run | Executes, output inspected |
| 02 Candle MLP | Run | Executes, loss falls, XOR learned |
| 03 Burn MLP | Run | Executes with Burn 0.22.1 (`flex` backend) |
| 04 Attention, KV-cache, sampling | Run | Executes; the KV-cache result is compared numerically with the full computation |
| 05 Quantization | Run | Executes; error of each scheme is printed |
| 06 ONNX with tract | Run | `model.onnx` made by `make_model.py` (NumPy); Rust output matches the stored Python output to 4.7e-10. `make_model.py` (needs `pip install onnx numpy`) was re-run and regenerates `model.onnx` and `expected.json` byte for byte |
| 07 Vector search | Run | Executes (use `--release`; debug is very slow); exact vs IVF recall printed |
| 08 LLM client / agent loop | Run against a mock | 4 unit tests pass; the binary runs a full tool-calling transcript against the built-in mock. **Not run against a real LLM** |
| 08b Rig | Tests only | 2 tests pass (tool alone, and Rig agent against a mock HTTP server). Without a model server the program prints a clear error and exits. **Not run against a real model.** Pinned to `rig-core 0.44`; newer versions exist and may need code changes |
| 09 MCP server | Run | 3 integration tests (initialize, list tools, call tools, errors) and `smoke_test.py` pass. **Not tried with a real MCP client such as Claude Desktop** |
| 10 WASM sandbox | Run | Output checked: a good tool returns 42, an infinite loop runs out of fuel, a memory hog is limited, a nosy tool is refused, a 100 ms deadline interrupts a loop |
| 11 PyO3 / maturin | Run (Linux) | `maturin develop --release` builds in about 25 s; results match pure Python and numpy; measured speed-ups are in that lesson's README. Not tried on Windows or macOS |
| 12 CubeCL | **Not run** | Documentation only. No GPU here, and the crate was a pre-release |
| mini-gpt | Run (CPU) | Trained 500 steps in about 77 s (loss falls), generated text with and without KV-cache. The text is babble, as expected for a 6 KB corpus. CUDA and Metal features were **not** built or run |

## Whole-workspace checks

- `cargo fmt --all -- --check`: clean (also lesson 11).
- `cargo clippy --workspace --all-targets -- -D warnings`: 0 warnings. Lesson 11 is outside the workspace and was not linted separately.
- `cargo build` of every workspace member succeeds, including the heavy ones (wasmtime, tract, rmcp, rig, burn).

## Known limits

- `ort` (ONNX Runtime) is described in lesson 06 but not built: it downloads native binaries at build time, which was not possible here.
- `mistralrs`, Qdrant, LanceDB and the Hugging Face Hub were not used or downloaded. They appear only in text.
- Timings (for example "77 s" or the PyO3 speed-ups) depend on the machine. Yours will differ.
- Crate versions move fast. `Cargo.lock` pins what worked here. Run `cargo update` only when you are ready to fix breakage.
- The text parts (landscape table, roadmap, sources) come from web sources and crates.io metadata read in December 2026; the sources were summarised, not tested.
