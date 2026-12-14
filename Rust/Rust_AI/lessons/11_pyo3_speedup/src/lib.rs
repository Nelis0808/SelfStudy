//! Lesson 11 - Rust <-> Python with PyO3.
//!
//! Python is the glue language of AI, Rust is the engine room. This crate exposes three small
//! functions to Python so you can SEE where Rust helps (a tight numeric loop in plain Python) and
//! where it does not (numpy already runs C/SIMD code, and crossing the Python/Rust boundary costs).
//!
//! Build and use (see README.md):  maturin develop --release   then   python bench.py

use pyo3::exceptions::PyValueError;
use pyo3::prelude::*;

/// Sum of squares of a list of floats. Plain loop: a "hello world" for numeric extensions.
#[pyfunction]
fn sum_squares(xs: Vec<f64>) -> f64 {
    xs.iter().map(|x| x * x).sum()
}

/// Dot product of two equally long vectors.
#[pyfunction]
fn dot(a: Vec<f64>, b: Vec<f64>) -> PyResult<f64> {
    if a.len() != b.len() {
        // A Rust error becomes a normal Python exception.
        return Err(PyValueError::new_err(format!(
            "length mismatch: {} vs {}",
            a.len(),
            b.len()
        )));
    }
    Ok(a.iter().zip(&b).map(|(x, y)| x * y).sum())
}

/// Cosine similarity of `query` against every row of `rows`; returns the indices of the best `k`
/// rows (best first). This is the core of a tiny vector search, written once in Rust.
///
/// `py.detach` releases Python's global interpreter lock (GIL) while Rust computes, so other
/// Python threads can run in the meantime.
#[pyfunction]
fn top_k_cosine(
    py: Python<'_>,
    query: Vec<f64>,
    rows: Vec<Vec<f64>>,
    k: usize,
) -> PyResult<Vec<(usize, f64)>> {
    if rows.iter().any(|r| r.len() != query.len()) {
        return Err(PyValueError::new_err(
            "every row must have the same length as the query",
        ));
    }
    let result = py.detach(|| {
        let qn = query.iter().map(|x| x * x).sum::<f64>().sqrt();
        let mut scored: Vec<(usize, f64)> = rows
            .iter()
            .enumerate()
            .map(|(i, r)| {
                let rn = r.iter().map(|x| x * x).sum::<f64>().sqrt();
                let d: f64 = r.iter().zip(&query).map(|(x, y)| x * y).sum();
                (
                    i,
                    if qn == 0.0 || rn == 0.0 {
                        0.0
                    } else {
                        d / (qn * rn)
                    },
                )
            })
            .collect();
        scored.sort_by(|a, b| b.1.total_cmp(&a.1));
        scored.truncate(k);
        scored
    });
    Ok(result)
}

/// The Python module: `import fastvec`.
#[pymodule]
fn fastvec(m: &Bound<'_, PyModule>) -> PyResult<()> {
    m.add_function(wrap_pyfunction!(sum_squares, m)?)?;
    m.add_function(wrap_pyfunction!(dot, m)?)?;
    m.add_function(wrap_pyfunction!(top_k_cosine, m)?)?;
    Ok(())
}
