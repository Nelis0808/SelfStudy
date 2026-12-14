# Lesson 12: GPU kernels in Rust with CubeCL (reading lesson, not compiled here)

> **Status: documentation only.** This kit was built on a machine without a GPU and the CubeCL
> crate was in a pre-release (`0.12.0-pre.x`) whose kernel syntax changes between releases. Rather
> than ship code that was never run, this lesson explains the idea and points to the live docs.
> Everything else in the kit is runnable; see `../../VERIFICATION.md`.

## Why this matters

Training and fast inference live and die by **kernels**: small programs that run thousands of
threads on a GPU (matrix multiply, attention, softmax, layer norm). Today those are mostly written
in CUDA C++, Triton (Python) or vendor libraries, one per vendor.

**CubeCL** (by Tracel AI, the Burn team) lets you write a kernel once, in a Rust subset, and compile it for
NVIDIA (CUDA), AMD (ROCm/HIP), Apple and cross-platform GPUs (WGSL via wgpu, Vulkan/SPIR-V), and
also a CPU runtime. Burn uses it for its GPU backends and for **kernel fusion**: merging several
small operations (add, multiply, activation) into one kernel so data is not written to and read
from memory in between. That is the same trick FlashAttention uses for attention.

## The mental model (works for any GPU kernel language)

```text
CPU code (host)                       GPU code (kernel)
  allocate buffers on the device        every thread runs the SAME function,
  copy input data to the device         each with its own position id
  launch kernel: N cubes x M units      thread i handles element i
  copy the result back                  threads in a "cube" (block) can share fast memory
```

An element-wise kernel (illustrative pseudo-code, **not** CubeCL's exact syntax):

```text
kernel gelu(input: Array<f32>, output: Array<f32>):
    i = absolute_thread_position()
    if i < input.len():
        output[i] = 0.5 * x * (1 + tanh(0.79788456 * (x + 0.044715 * x^3)))   where x = input[i]
```

CubeCL's contribution is that the body above is ordinary Rust (`#[cube]` functions, generics over
float types, `comptime` values resolved at compile time), type-checked by `rustc`, and then compiled
by the library to the target GPU language.

## What to read and try (with a GPU or a CPU runtime)

1. The CubeCL repository README and its `examples/` folder (`github.com/tracel-ai/cubecl`): start with
   the `gelu` and `matmul` examples and run them with the `wgpu` runtime on your machine.
2. Burn's custom-kernel book chapter: how a CubeCL kernel becomes a Burn tensor operation.
3. Concepts to learn on the way: thread/cube/grid, coalesced memory access, shared memory tiling,
   `comptime` specialization, kernel fusion.
4. Compare with Candle: Candle ships hand-written CUDA/Metal kernels (`candle-kernels`), which is
   simpler to read but means one implementation per backend.

## Self-check

- Why does fusing `x * 2 + 1` into one kernel run faster than two kernels, even though the maths is identical?
- What is the difference between a kernel that is **memory-bound** and one that is **compute-bound**?
  (Element-wise ops are memory-bound; large matrix multiplies are compute-bound.)
- Why can a GPU kernel not simply use `Vec<f32>` or `println!`?
