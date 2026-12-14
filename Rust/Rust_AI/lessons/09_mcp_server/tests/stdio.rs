//! Talks to the real server binary over stdio with hand-written JSON-RPC messages,
//! exactly what an MCP client does. Reading this test is the fastest way to learn the protocol.

use serde_json::{Value, json};
use std::io::{BufRead, BufReader, Write};
use std::process::{Child, ChildStdin, ChildStdout, Command, Stdio};

struct Client {
    child: Child,
    stdin: ChildStdin,
    stdout: BufReader<ChildStdout>,
    next_id: u64,
}

impl Client {
    fn start() -> Self {
        let mut child = Command::new(env!("CARGO_BIN_EXE_l09-mcp-server"))
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::null())
            .spawn()
            .expect("spawn server");
        let stdin = child.stdin.take().unwrap();
        let stdout = BufReader::new(child.stdout.take().unwrap());
        Self {
            child,
            stdin,
            stdout,
            next_id: 1,
        }
    }

    fn send(&mut self, msg: Value) {
        writeln!(self.stdin, "{msg}").unwrap(); // one JSON message per line
        self.stdin.flush().unwrap();
    }

    /// Send a request and wait for the response with the matching id.
    fn request(&mut self, method: &str, params: Value) -> Value {
        let id = self.next_id;
        self.next_id += 1;
        self.send(json!({"jsonrpc": "2.0", "id": id, "method": method, "params": params}));
        loop {
            let mut line = String::new();
            assert!(
                self.stdout.read_line(&mut line).unwrap() > 0,
                "server closed stdout"
            );
            let v: Value = serde_json::from_str(&line).expect("server sent invalid JSON");
            if v["id"] == json!(id) {
                return v;
            }
        }
    }

    fn handshake(&mut self) -> Value {
        let init = self.request(
            "initialize",
            json!({"protocolVersion": "2025-06-18", "capabilities": {}, "clientInfo": {"name": "test-client", "version": "0"}}),
        );
        // After the server's answer the client must confirm with a notification (no id, no reply).
        self.send(json!({"jsonrpc": "2.0", "method": "notifications/initialized"}));
        init
    }
}

impl Drop for Client {
    fn drop(&mut self) {
        let _ = self.child.kill();
    }
}

#[test]
fn initialize_list_and_call_tools() {
    let mut c = Client::start();

    let init = c.handshake();
    println!("initialize -> {init}");
    assert_eq!(init["result"]["serverInfo"]["name"], "rust-ai-lesson");
    assert!(init["result"]["capabilities"]["tools"].is_object());

    let list = c.request("tools/list", json!({}));
    println!("tools/list -> {list}");
    let names: Vec<&str> = list["result"]["tools"]
        .as_array()
        .unwrap()
        .iter()
        .map(|t| t["name"].as_str().unwrap())
        .collect();
    for expected in ["add", "word_count", "fibonacci"] {
        assert!(
            names.contains(&expected),
            "missing tool {expected}: {names:?}"
        );
    }
    // The JSON schema the model sees was generated from the Rust struct:
    let add = list["result"]["tools"]
        .as_array()
        .unwrap()
        .iter()
        .find(|t| t["name"] == "add")
        .unwrap();
    assert_eq!(add["inputSchema"]["properties"]["a"]["type"], "number");

    let sum = c.request(
        "tools/call",
        json!({"name": "add", "arguments": {"a": 19, "b": 23}}),
    );
    println!("tools/call add -> {sum}");
    assert_eq!(sum["result"]["content"][0]["text"], "42");

    let words = c.request(
        "tools/call",
        json!({"name": "word_count", "arguments": {"text": "rust makes ai servers safe"}}),
    );
    assert_eq!(words["result"]["content"][0]["text"], "5");

    let fib = c.request(
        "tools/call",
        json!({"name": "fibonacci", "arguments": {"n": 50}}),
    );
    assert_eq!(fib["result"]["content"][0]["text"], "12586269025");
}

#[test]
fn tool_errors_are_reported_to_the_model_not_as_crashes() {
    let mut c = Client::start();
    c.handshake();
    let bad = c.request(
        "tools/call",
        json!({"name": "fibonacci", "arguments": {"n": 500}}),
    );
    println!("tools/call fibonacci(500) -> {bad}");
    assert_eq!(bad["result"]["isError"], true);
    assert!(
        bad["result"]["content"][0]["text"]
            .as_str()
            .unwrap()
            .contains("too large")
    );
}

#[test]
fn unknown_tool_is_an_error() {
    let mut c = Client::start();
    c.handshake();
    let r = c.request(
        "tools/call",
        json!({"name": "does_not_exist", "arguments": {}}),
    );
    assert!(
        r.get("error").is_some() || r["result"]["isError"] == true,
        "unexpected: {r}"
    );
}
