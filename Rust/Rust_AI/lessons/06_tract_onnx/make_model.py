"""Creates model.onnx (a tiny XOR classifier) and expected.json.

    python3 -m venv .venv && . .venv/bin/activate      # Windows: .venv\\Scripts\\Activate.ps1
    pip install onnx numpy
    python make_model.py

What it does: trains a 2 -> 16 -> 2 MLP with plain NumPy (same task as lessons 02/03),
then writes it as an ONNX graph: Gemm -> Relu -> Gemm -> Softmax. The Rust lesson loads
model.onnx with `tract` and must reproduce the probabilities stored in expected.json.
The generated model.onnx is committed so you can skip this step.
"""
import json
import numpy as np
import onnx
from onnx import TensorProto, helper, numpy_helper

rng = np.random.default_rng(0)

# ---- data: label = 1 when x and y have the same sign -------------------------------------
X = rng.uniform(-1, 1, size=(512, 2)).astype(np.float32)
y = (X[:, 0] * X[:, 1] > 0).astype(np.int64)

# ---- tiny NumPy MLP trained with full-batch gradient descent -----------------------------
H = 16
W1 = rng.normal(0, 0.8, (2, H)).astype(np.float32)
b1 = np.zeros(H, np.float32)
W2 = rng.normal(0, 0.8, (H, 2)).astype(np.float32)
b2 = np.zeros(2, np.float32)


def forward(x):
    h = np.maximum(x @ W1 + b1, 0)
    z = h @ W2 + b2
    z = z - z.max(1, keepdims=True)
    p = np.exp(z)
    return h, p / p.sum(1, keepdims=True)


lr = 0.3
for step in range(250):
    h, p = forward(X)
    g = p.copy()
    g[np.arange(len(y)), y] -= 1
    g /= len(y)
    gW2, gb2 = h.T @ g, g.sum(0)
    gh = g @ W2.T
    gh[h <= 0] = 0
    gW1, gb1 = X.T @ gh, gh.sum(0)
    W1 -= lr * gW1
    b1 -= lr * gb1
    W2 -= lr * gW2
    b2 -= lr * gb2

acc = (forward(X)[1].argmax(1) == y).mean()
print(f"numpy training accuracy: {acc:.3f}")

# ---- export to ONNX --------------------------------------------------------------------
graph = helper.make_graph(
    nodes=[
        helper.make_node("Gemm", ["input", "W1", "b1"], ["h_pre"]),
        helper.make_node("Relu", ["h_pre"], ["h"]),
        helper.make_node("Gemm", ["h", "W2", "b2"], ["logits"]),
        helper.make_node("Softmax", ["logits"], ["probs"], axis=1),
    ],
    name="xor_mlp",
    inputs=[helper.make_tensor_value_info("input", TensorProto.FLOAT, ["batch", 2])],
    outputs=[helper.make_tensor_value_info("probs", TensorProto.FLOAT, ["batch", 2])],
    initializer=[
        numpy_helper.from_array(W1, "W1"),
        numpy_helper.from_array(b1, "b1"),
        numpy_helper.from_array(W2, "W2"),
        numpy_helper.from_array(b2, "b2"),
    ],
)
model = helper.make_model(graph, opset_imports=[helper.make_opsetid("", 13)])
model.ir_version = 8
onnx.checker.check_model(model)
onnx.save(model, "model.onnx")

probe = np.array([[0.8, 0.9], [-0.7, -0.6], [0.8, -0.9], [-0.5, 0.4]], np.float32)
json.dump({"input": probe.tolist(), "probs": forward(probe)[1].tolist()}, open("expected.json", "w"))
print("wrote model.onnx and expected.json")
