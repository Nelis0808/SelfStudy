# Speeding up Python with C++ (pybind11)

A working demo of the "Python/C++ boundary isn't free" gotcha: three
versions of the same trivial operation (double every number in an
array), compiled from C++ and called from Python, showing why *how*
you cross the boundary matters as much as using C++ at all.

## What's here

```
03-python-cpp-speedup/
├── README.md          this file
├── build.sh            compiles the C++ module
├── benchmark.py         times all 5 approaches against each other
└── src/
    └── speed_demo.cpp    the pybind11 module, 3 versions of "double_values"
```

## Setup

```
pip install pybind11 numpy
```

For the MSYS2 UCRT64 toolchain on Windows, install the matching packages from
an MSYS2/UCRT64 terminal instead:

```
pacman -S mingw-w64-ucrt-x86_64-pybind11 mingw-w64-ucrt-x86_64-python-numpy
```

You'll also need a C++ compiler (see the main kit README §3 if you don't
have one yet).

## Run it

```
./build.sh
python3 benchmark.py
```

On Windows PowerShell, use the PowerShell build script instead:

```
.\build.ps1
python benchmark.py
```

`build.sh` compiles `src/speed_demo.cpp` into a `.so` file right in this
folder — Python's `import speed_demo` finds it automatically as long as
you run from this directory.

## The three C++ versions, and why they differ so much

**1. `double_values_list`** — takes a Python `list`, pybind11 converts it
to a `std::vector<double>` (copy #1), computes, converts the result back
to a Python list (copy #2). Every float gets individually unboxed and
reboxed. This is the version people write first, and it's the trap: it
*is* C++, but the boundary overhead dominates.

**2. `double_values_numpy_copy`** — takes a NumPy array directly via
pybind11's `py::array_t<double>`, reads its raw memory buffer with
`.request()` (no per-element boxing), and allocates one new array for
the result. One real copy, but no boxing/unboxing.

**3. `double_values_numpy_inplace`** — same buffer access, but writes
back into the *same* memory NumPy already allocated. No new allocation,
no copy at all, just pointer arithmetic in a tight C++ loop.

## What I measured (5,000,000 doubles, on this machine)

```
1. Pure Python loop                         254.54 ms
2. C++ (Python list, copies)                325.36 ms   <-- SLOWER than Python!
3. C++ (NumPy, copies once)                   9.06 ms   (28x)
4. C++ (NumPy, zero-copy in-place)            9.17 ms   (28x)
5. Plain NumPy (arr * 2)                       6.03 ms   (42x, for reference)
```

**Your numbers will differ** (CPU, array size, compiler optimizations),
run `benchmark.py` yourself and see. But the *shape* of the result is the
real lesson, and it's a stronger version of the point than "2x vs 10x":

- Version 2 isn't just *less fast* than the NumPy versions — it can be
  **slower than plain Python**, because you've added compilation
  complexity and gained nothing, since the bottleneck (per-element
  Python object overhead) is still there.
- Versions 3 and 4 are 25-30x+ faster, because the boundary cost drops
  from "O(n) boxing operations" to "one pointer and a size."
- Plain NumPy (no custom C++ at all) is *also* extremely fast here,
  because this operation is exactly what NumPy's own C internals are
  built for. C++ starts to clearly win over plain NumPy once your logic
  is too custom/branchy for NumPy to vectorize on its own (the classic
  case: nested loops with data-dependent logic that can't be expressed
  as array operations).

## The takeaway

When wrapping C++ for Python:
- If you're passing **small amounts of data, occasionally** (e.g. config,
  a few numbers, called rarely) — a Python-list-based interface is fine,
  the overhead doesn't matter at that scale.
- If you're passing **large arrays, repeatedly, in a hot loop** — always
  reach for `py::array_t` / NumPy buffers, never Python lists. The
  interface you choose matters more than the fact that it's C++ at all.

## Extending this

- Try a less trivial operation (e.g. a moving average, or something with
  branching per element) where NumPy *can't* easily vectorize — that's
  where hand-written C++ starts to clearly beat plain NumPy, not just
  match it.
- Try `py::vectorize` (pybind11's decorator-like helper for turning a
  scalar C++ function into one that auto-applies over NumPy arrays).
- Look at [nanobind](https://nanobind.readthedocs.io/), pybind11's
  faster successor — same ideas, lower per-call overhead, worth knowing
  once this pattern feels familiar.
