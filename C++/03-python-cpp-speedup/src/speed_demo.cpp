// ============================================================
// speed_demo.cpp — one pybind11 module with THREE versions of the
// same "double every element" operation, so you can benchmark them
// against each other and against pure Python.
//
// See README.md in this folder for the full explanation of why
// these differ so much in speed.
// ============================================================
#include <pybind11/pybind11.h>
#include <pybind11/stl.h>     // needed for std::vector <-> Python list conversion
#include <pybind11/numpy.h>   // needed for NumPy buffer access
#include <vector>
#include <cstddef>

namespace py = pybind11;

// ------------------------------------------------------------
// VERSION 1: naive — Python list in, std::vector copy, new list out.
// Every element gets boxed/unboxed and copied TWICE (in and out).
// ------------------------------------------------------------
std::vector<double> double_values_list(std::vector<double> input) {
    std::vector<double> output(input.size());
    for (size_t i = 0; i < input.size(); i++) {
        output[i] = input[i] * 2.0;
    }
    return output;
}

// ------------------------------------------------------------
// VERSION 2: NumPy, but still copying — takes a NumPy array,
// returns a BRAND NEW NumPy array. Better than version 1 (no
// Python-list boxing/unboxing), but still allocates + copies once.
// ------------------------------------------------------------
py::array_t<double> double_values_numpy_copy(py::array_t<double> input) {
    py::buffer_info in_buf = input.request();
    auto result = py::array_t<double>(in_buf.size);
    py::buffer_info out_buf = result.request();

    double* in_ptr  = static_cast<double*>(in_buf.ptr);
    double* out_ptr = static_cast<double*>(out_buf.ptr);

    for (ssize_t i = 0; i < in_buf.size; i++) {
        out_ptr[i] = in_ptr[i] * 2.0;
    }
    return result;
}

// ------------------------------------------------------------
// VERSION 3: NumPy, zero-copy, in-place — operates directly on
// NumPy's existing memory buffer. No copy in, no copy out, no new
// allocation at all. This is the fast path.
// ------------------------------------------------------------
void double_values_numpy_inplace(py::array_t<double> arr) {
    py::buffer_info buf = arr.request();
    double* ptr = static_cast<double*>(buf.ptr);

    for (ssize_t i = 0; i < buf.size; i++) {
        ptr[i] *= 2.0;
    }
}

PYBIND11_MODULE(speed_demo, m) {
    m.doc() = "Demo module: list-copy vs numpy-copy vs numpy-inplace";
    m.def("double_values_list", &double_values_list,
          "Doubles a Python list of floats (copies in and out)");
    m.def("double_values_numpy_copy", &double_values_numpy_copy,
          "Doubles a NumPy array, returns a new array (copies once)");
    m.def("double_values_numpy_inplace", &double_values_numpy_inplace,
          "Doubles a NumPy array in place (zero copy)");
}
