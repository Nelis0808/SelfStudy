"""Lesson 11 benchmark: pure Python vs numpy vs the Rust extension (fastvec).

Run:  python bench.py
Expected shape of the result (numbers differ per machine):
  * Rust is MUCH faster than a pure-Python loop.
  * numpy is usually as fast or faster than Rust for whole-array maths on data that is
    ALREADY a numpy array, because numpy runs optimised C/SIMD code and needs no conversion.
  * Passing Python lists into Rust copies them (Vec<f64>): that boundary cost is real. Rust
    wins when it does a lot of work per call, or when you keep data on the Rust side.
"""
import math
import random
import time

import numpy as np

import fastvec


def timeit(label, fn, repeat=5):
    best = min(_once(fn) for _ in range(repeat))
    print(f"{label:<34}{best * 1000:10.2f} ms")
    return best


def _once(fn):
    t = time.perf_counter()
    fn()
    return time.perf_counter() - t


def py_sum_squares(xs):
    s = 0.0
    for x in xs:
        s += x * x
    return s


def py_top_k(query, rows, k):
    qn = math.sqrt(sum(x * x for x in query))
    scored = []
    for i, r in enumerate(rows):
        rn = math.sqrt(sum(x * x for x in r))
        d = sum(x * y for x, y in zip(r, query))
        scored.append((i, d / (qn * rn) if qn and rn else 0.0))
    scored.sort(key=lambda t: -t[1])
    return scored[:k]


def main():
    random.seed(0)
    n = 1_000_000
    xs = [random.random() for _ in range(n)]
    arr = np.array(xs)

    print(f"--- sum of squares, {n:,} floats")
    assert math.isclose(py_sum_squares(xs), fastvec.sum_squares(xs), rel_tol=1e-9)
    timeit("pure Python loop", lambda: py_sum_squares(xs))
    timeit("numpy (data already an array)", lambda: float(np.dot(arr, arr)))
    timeit("Rust fastvec (list -> Vec copy)", lambda: fastvec.sum_squares(xs))

    dim, count = 128, 20_000
    rows = [[random.random() for _ in range(dim)] for _ in range(count)]
    query = [random.random() for _ in range(dim)]
    mat = np.array(rows)
    q = np.array(query)

    def np_top_k():
        sims = (mat @ q) / (np.linalg.norm(mat, axis=1) * np.linalg.norm(q))
        idx = np.argsort(-sims)[:5]
        return [(int(i), float(sims[i])) for i in idx]

    print(f"\n--- top-5 cosine search over {count:,} vectors of dimension {dim}")
    a = [i for i, _ in py_top_k(query, rows, 5)]
    b = [i for i, _ in fastvec.top_k_cosine(query, rows, 5)]
    c = [i for i, _ in np_top_k()]
    assert a == b == c, (a, b, c)
    timeit("pure Python", lambda: py_top_k(query, rows, 5), repeat=2)
    timeit("numpy (matrix already built)", np_top_k)
    timeit("Rust fastvec (lists in)", lambda: fastvec.top_k_cosine(query, rows, 5))

    print("\nSame answers from all three: ok")


if __name__ == "__main__":
    main()
