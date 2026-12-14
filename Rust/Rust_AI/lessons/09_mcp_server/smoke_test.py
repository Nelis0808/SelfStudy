"""Pipe real MCP JSON-RPC messages through the compiled server (no MCP client needed).

    cargo build --release -p l09-mcp-server
    python3 lessons/09_mcp_server/smoke_test.py            # Windows: python ...
    python3 lessons/09_mcp_server/smoke_test.py path/to/l09-mcp-server   # custom binary

Looks for the binary in $CARGO_TARGET_DIR/release or ./target/release.
"""
import json
import os
import subprocess
import sys

exe = "l09-mcp-server" + (".exe" if os.name == "nt" else "")
candidates = [sys.argv[1]] if len(sys.argv) > 1 else [
    os.path.join(os.environ.get("CARGO_TARGET_DIR", "target"), "release", exe)
]
binary = next((c for c in candidates if os.path.exists(c)), None)
if binary is None:
    sys.exit(f"server binary not found ({candidates}); run: cargo build --release -p l09-mcp-server")

proc = subprocess.Popen([binary], stdin=subprocess.PIPE, stdout=subprocess.PIPE, stderr=subprocess.DEVNULL, text=True)


def send(msg):
    proc.stdin.write(json.dumps(msg) + "\n")
    proc.stdin.flush()


def request(i, method, params):
    send({"jsonrpc": "2.0", "id": i, "method": method, "params": params})
    while True:
        reply = json.loads(proc.stdout.readline())
        if reply.get("id") == i:
            return reply


init = request(1, "initialize", {"protocolVersion": "2025-06-18", "capabilities": {},
                                 "clientInfo": {"name": "smoke-test", "version": "0"}})
print("server:", init["result"]["serverInfo"])
send({"jsonrpc": "2.0", "method": "notifications/initialized"})

tools = request(2, "tools/list", {})["result"]["tools"]
print("tools :", [t["name"] for t in tools])

result = request(3, "tools/call", {"name": "add", "arguments": {"a": 19, "b": 23}})
text = result["result"]["content"][0]["text"]
print("add(19, 23) =", text)
assert text == "42"
proc.kill()
print("OK")
