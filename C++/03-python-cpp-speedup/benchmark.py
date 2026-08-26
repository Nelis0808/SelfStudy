"""
benchmark.py — compares 5 ways of doubling every element of a large array:

  1. Pure Python loop                     (baseline, slowest)
  2. C++ via Python list (copies in+out)  (pybind11, std::vector<double>)
  3. C++ via NumPy, copying               (pybind11, py::array_t, new array)
  4. C++ via NumPy, in-place / zero-copy  (pybind11, py::array_t, no copy)
  5. Plain NumPy vectorized (arr * 2)     (for reference — NumPy's C internals)

RUN:
    ./build.sh          # compile the C++ module first
    python3 benchmark.py
"""
import time
import numpy as np
import speed_demo

N = 5_000_000  # array size — big enough for the differences to be obvious


def time_it(label, fn, repeats=3):
    best = float("inf")
    for _ in range(repeats):
        start = time.perf_counter()
        fn()
        elapsed = time.perf_counter() - start
        best = min(best, elapsed)
    print(f"{label:<40} {best*1000:>9.2f} ms")
    return best


def main():
    print(f"Doubling {N:,} numbers, 5 different ways")
    print(f"(best of 3 runs shown for each)\n")

    python_list = list(range(N))
    numpy_array_source = np.arange(N, dtype=np.float64)

    # 1. Pure Python loop
    def pure_python():
        return [x * 2.0 for x in python_list]
    t_python = time_it("1. Pure Python loop", pure_python)

    # 2. C++ via Python list (copies in and out)
    def cpp_list():
        return speed_demo.double_values_list(python_list)
    t_cpp_list = time_it("2. C++ (Python list, copies)", cpp_list)

    # 3. C++ via NumPy, still copying (new array out)
    arr_for_copy = numpy_array_source.copy()
    def cpp_numpy_copy():
        return speed_demo.double_values_numpy_copy(arr_for_copy)
    t_cpp_numpy_copy = time_it("3. C++ (NumPy, copies once)", cpp_numpy_copy)

    # 4. C++ via NumPy, in-place / zero-copy
    #    (re-copy the source each timing run so every run starts from the
    #     same numbers, since this version mutates in place)
    def cpp_numpy_inplace():
        arr = numpy_array_source.copy()
        speed_demo.double_values_numpy_inplace(arr)
        return arr
    t_cpp_numpy_inplace = time_it("4. C++ (NumPy, zero-copy in-place)", cpp_numpy_inplace)

    # 5. Plain NumPy vectorized, for reference
    def plain_numpy():
        return numpy_array_source * 2.0
    t_numpy = time_it("5. Plain NumPy (arr * 2)", plain_numpy)

    print("\nSpeedup vs. pure Python:")
    print(f"  C++ (Python list, copies):        {t_python / t_cpp_list:6.1f}x")
    print(f"  C++ (NumPy, copies once):         {t_python / t_cpp_numpy_copy:6.1f}x")
    print(f"  C++ (NumPy, zero-copy in-place):  {t_python / t_cpp_numpy_inplace:6.1f}x")
    print(f"  Plain NumPy (arr * 2):             {t_python / t_numpy:6.1f}x")

    print("\nTakeaway: version 2 (C++ over a Python list) can end up NO FASTER")
    print("than pure Python, sometimes even slower -- boxing/unboxing every")
    print("float at the boundary eats the entire benefit of using C++.")
    print("Versions 3 and 4 (NumPy buffers) are 20-30x+ faster, because the")
    print("boundary crossing is just a pointer + size, not per-element work.")
    print("Exact numbers vary by machine and array size -- run it yourself.")


if __name__ == "__main__":
    main()
