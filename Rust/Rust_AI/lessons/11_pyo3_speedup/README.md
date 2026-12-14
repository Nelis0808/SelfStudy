# Lesson 11: Rust inside Python with PyO3 and maturin

Python is where most AI code is written; Rust is how you make the hot parts fast and safe. The
library behind Hugging Face `tokenizers`, `safetensors`, Polars and `pydantic-core` all work this way:
a Rust core with a thin Python skin built with **PyO3** and packaged with **maturin**.

This lesson builds a tiny extension, `fastvec`, and measures it honestly against pure Python and numpy.

## Run it (Linux/macOS; Windows PowerShell notes below)

```bash
cd Rust_AI/lessons/11_pyo3_speedup
python3 -m venv .venv
. .venv/bin/activate
pip install maturin numpy
maturin develop --release        # compiles the Rust crate and installs it into the venv
python bench.py
```

Windows PowerShell: replace the activate line with `.venv\Scripts\Activate.ps1`.

Quick check that the module works:

```bash
python -c "import fastvec; print(fastvec.dot([1, 2, 3], [4, 5, 6]))"     # 32.0
python -c "import fastvec; fastvec.dot([1], [1, 2])"                      # ValueError: length mismatch: 1 vs 2
```

## What you will see

- Rust is clearly faster than a pure-Python loop. On the author's run: about 3x for a plain sum of squares (the list-to-`Vec` copy eats most of the gain) and about 8x for the vector search (more work per call). The gap grows when the Rust side does more work per call.
- numpy is usually as fast as, or faster than, the Rust version **when the data is already a numpy
  array**. numpy runs C/SIMD code and needs no conversion.
- Passing Python `list`s into Rust copies them into a `Vec<f64>`. That copy is the **boundary cost**.
  Rust pays off when each call does a lot of work, or when the data stays on the Rust side
  (a Rust-owned index, a tokenizer object, a model). Taking numpy arrays with the `numpy` crate
  (`PyReadonlyArray1<f64>`) removes the copy: that is the usual next step.

## The code in 5 minutes

- `#[pyfunction]` turns a normal Rust function into a Python function; arguments are converted
  automatically (`Vec<f64>` from a list, `usize` from an int).
- A returned `PyResult<T>` with `Err(PyValueError::new_err(...))` becomes a real Python exception.
- `py.detach(|| ...)` releases the GIL while Rust computes, so other Python threads keep running.
- `#[pymodule]` registers the functions; `crate-type = ["cdylib"]` makes a shared library Python can load.
- `maturin develop` is `pip install -e` for Rust; `maturin build --release` makes a wheel you can ship.

## Try this

1. Add `fn l2_normalize(xs: Vec<f64>) -> Vec<f64>` and check it against numpy.
2. Add the `numpy` crate (`cargo add numpy`) and change `top_k_cosine` to accept a 2-D numpy array
   without copying. Re-run the benchmark.
3. Use `rayon` (`cargo add rayon`) to score the rows in parallel with `par_iter()`, inside `py.detach`.
4. Expose a `#[pyclass] struct VectorIndex` that stores the rows once and offers `.search(query, k)`.
   Now the per-call copy disappears: the real reason libraries are built this way.

## Not verified here?

See `../../VERIFICATION.md` for how this lesson was checked.
