//! A minimal OpenAI-compatible chat client with tool calling and an agent loop.
//!
//! "OpenAI-compatible" is the de-facto standard HTTP API: Ollama, llama.cpp's
//! `llama-server`, mistral.rs, vLLM, LM Studio, OpenAI and many others all accept
//! `POST {base_url}/v1/chat/completions`. Write the client once, swap the base URL.

use anyhow::{Context, Result, anyhow, bail};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use std::collections::HashMap;
use std::sync::{Arc, Mutex};
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::TcpListener;

// ---------------------------------------------------------------------------
// Wire types (only the fields we need)
// ---------------------------------------------------------------------------
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
pub struct Message {
    pub role: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub content: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub tool_calls: Option<Vec<ToolCall>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub tool_call_id: Option<String>,
}

impl Message {
    pub fn text(role: &str, content: &str) -> Self {
        Self {
            role: role.into(),
            content: Some(content.into()),
            tool_calls: None,
            tool_call_id: None,
        }
    }
    pub fn tool_result(id: &str, content: String) -> Self {
        Self {
            role: "tool".into(),
            content: Some(content),
            tool_calls: None,
            tool_call_id: Some(id.into()),
        }
    }
}

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
pub struct ToolCall {
    pub id: String,
    #[serde(rename = "type")]
    pub kind: String,
    pub function: FunctionCall,
}

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
pub struct FunctionCall {
    pub name: String,
    /// The model returns arguments as a JSON *string* (not an object!). Parse it yourself.
    pub arguments: String,
}

#[derive(Deserialize)]
struct ChatResponse {
    choices: Vec<Choice>,
}

#[derive(Deserialize)]
struct Choice {
    message: Message,
}

// ---------------------------------------------------------------------------
// The client
// ---------------------------------------------------------------------------
pub struct ChatClient {
    http: reqwest::Client,
    base_url: String,
    api_key: Option<String>,
    pub model: String,
}

impl ChatClient {
    pub fn new(base_url: &str, model: &str, api_key: Option<String>) -> Self {
        Self {
            http: reqwest::Client::new(),
            base_url: base_url.trim_end_matches('/').into(),
            api_key,
            model: model.into(),
        }
    }

    /// One round trip: send the conversation (+ tool schemas), get the assistant's message back.
    pub async fn chat(&self, messages: &[Message], tools: &[Value]) -> Result<Message> {
        let mut body = json!({ "model": self.model, "messages": messages });
        if !tools.is_empty() {
            body["tools"] = Value::Array(tools.to_vec());
        }
        let mut req = self
            .http
            .post(format!("{}/v1/chat/completions", self.base_url))
            .json(&body);
        if let Some(key) = &self.api_key {
            req = req.bearer_auth(key);
        }
        let resp = req
            .send()
            .await
            .context("request failed (is the server running?)")?;
        let status = resp.status();
        if !status.is_success() {
            bail!(
                "server returned {status}: {}",
                resp.text().await.unwrap_or_default()
            );
        }
        let parsed: ChatResponse = resp
            .json()
            .await
            .context("response was not a chat completion")?;
        parsed
            .choices
            .into_iter()
            .next()
            .map(|c| c.message)
            .ok_or_else(|| anyhow!("no choices in response"))
    }
}

// ---------------------------------------------------------------------------
// Tools: a name + a JSON-schema description (for the model) + a Rust function (for us)
// ---------------------------------------------------------------------------
type ToolFn = Box<dyn Fn(Value) -> Result<String> + Send + Sync>;

#[derive(Default)]
pub struct ToolBox {
    schemas: Vec<Value>,
    funcs: HashMap<String, ToolFn>,
}

impl ToolBox {
    pub fn add(
        mut self,
        name: &str,
        description: &str,
        parameters: Value,
        f: impl Fn(Value) -> Result<String> + Send + Sync + 'static,
    ) -> Self {
        self.schemas.push(json!({
            "type": "function",
            "function": { "name": name, "description": description, "parameters": parameters }
        }));
        self.funcs.insert(name.into(), Box::new(f));
        self
    }
    pub fn schemas(&self) -> &[Value] {
        &self.schemas
    }
    /// Run a tool call requested by the model. Errors become text the MODEL can read and recover from.
    pub fn run(&self, call: &ToolCall) -> String {
        let outcome = (|| {
            let f = self
                .funcs
                .get(&call.function.name)
                .ok_or_else(|| anyhow!("unknown tool {:?}", call.function.name))?;
            let args: Value = serde_json::from_str(&call.function.arguments)
                .context("arguments were not valid JSON")?;
            f(args)
        })();
        outcome.unwrap_or_else(|e| format!("error: {e:#}"))
    }
}

/// Two example tools.
pub fn demo_tools() -> ToolBox {
    ToolBox::default()
        .add(
            "add",
            "Add two numbers and return the sum.",
            json!({"type":"object","properties":{"a":{"type":"number"},"b":{"type":"number"}},"required":["a","b"]}),
            |args| {
                let a = args["a"].as_f64().ok_or_else(|| anyhow!("a must be a number"))?;
                let b = args["b"].as_f64().ok_or_else(|| anyhow!("b must be a number"))?;
                Ok((a + b).to_string())
            },
        )
        .add(
            "word_count",
            "Count the words in a piece of text.",
            json!({"type":"object","properties":{"text":{"type":"string"}},"required":["text"]}),
            |args| Ok(args["text"].as_str().ok_or_else(|| anyhow!("text must be a string"))?.split_whitespace().count().to_string()),
        )
}

// ---------------------------------------------------------------------------
// The agent loop: ask -> (tool calls? run them, append results, ask again) -> final answer
// ---------------------------------------------------------------------------
/// Returns the final answer and the whole transcript.
pub async fn run_agent(
    client: &ChatClient,
    tools: &ToolBox,
    user_prompt: &str,
    max_steps: usize,
) -> Result<(String, Vec<Message>)> {
    let mut messages = vec![
        Message::text(
            "system",
            "You are a helpful assistant. Use tools when they help.",
        ),
        Message::text("user", user_prompt),
    ];
    for _ in 0..max_steps {
        let reply = client.chat(&messages, tools.schemas()).await?;
        let calls = reply.tool_calls.clone().unwrap_or_default();
        messages.push(reply.clone());
        if calls.is_empty() {
            return Ok((reply.content.unwrap_or_default(), messages));
        }
        for call in &calls {
            let result = tools.run(call);
            messages.push(Message::tool_result(&call.id, result));
        }
    }
    bail!("agent did not finish within {max_steps} steps (always cap your loops!)")
}

// ---------------------------------------------------------------------------
// A tiny in-process HTTP server that pretends to be an LLM, so everything runs offline.
// ---------------------------------------------------------------------------
pub struct MockLlm {
    pub base_url: String,
    /// Every request body the "model" received (handy for assertions).
    pub requests: Arc<Mutex<Vec<Value>>>,
}

/// Start a mock server. `respond` maps a request body to the assistant `message` JSON.
pub async fn start_mock_llm(
    respond: impl Fn(&Value) -> Value + Send + Sync + 'static,
) -> Result<MockLlm> {
    let listener = TcpListener::bind("127.0.0.1:0").await?;
    let base_url = format!("http://{}", listener.local_addr()?);
    let requests = Arc::new(Mutex::new(Vec::new()));
    let log = requests.clone();
    let respond = Arc::new(respond);
    tokio::spawn(async move {
        loop {
            let Ok((mut sock, _)) = listener.accept().await else {
                return;
            };
            let (log, respond) = (log.clone(), respond.clone());
            tokio::spawn(async move {
                let mut buf = Vec::new();
                let mut chunk = [0u8; 4096];
                // Read until we have the full headers and body (Content-Length).
                let body = loop {
                    let n = match sock.read(&mut chunk).await {
                        Ok(0) | Err(_) => return,
                        Ok(n) => n,
                    };
                    buf.extend_from_slice(&chunk[..n]);
                    let text = String::from_utf8_lossy(&buf).to_string();
                    if let Some(split) = text.find("\r\n\r\n") {
                        let len = text[..split]
                            .lines()
                            .find_map(|l| {
                                l.to_ascii_lowercase()
                                    .strip_prefix("content-length:")
                                    .map(|v| v.trim().parse::<usize>().unwrap_or(0))
                            })
                            .unwrap_or(0);
                        if buf.len() >= split + 4 + len {
                            break buf[split + 4..split + 4 + len].to_vec();
                        }
                    }
                };
                let request: Value = serde_json::from_slice(&body).unwrap_or(Value::Null);
                let message = respond(&request);
                log.lock().unwrap().push(request);
                let payload =
                    json!({"choices": [{"index": 0, "message": message, "finish_reason": "stop"}]})
                        .to_string();
                let http = format!(
                    "HTTP/1.1 200 OK\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{payload}",
                    payload.len()
                );
                let _ = sock.write_all(http.as_bytes()).await;
                let _ = sock.shutdown().await;
            });
        }
    });
    Ok(MockLlm { base_url, requests })
}

/// A scripted "model": if the last message is not a tool result, ask for the `add` tool; otherwise answer.
pub fn scripted_model(request: &Value) -> Value {
    let messages = request["messages"].as_array().cloned().unwrap_or_default();
    match messages.last().map(|m| m["role"].as_str().unwrap_or("")) {
        Some("tool") => {
            let result = messages.last().unwrap()["content"].as_str().unwrap_or("?");
            json!({"role": "assistant", "content": format!("The sum is {result}.")})
        }
        _ => json!({
            "role": "assistant",
            "content": null,
            "tool_calls": [{"id": "call_1", "type": "function", "function": {"name": "add", "arguments": "{\"a\": 19, \"b\": 23}"}}]
        }),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn agent_runs_tool_and_returns_final_answer() {
        let mock = start_mock_llm(scripted_model).await.unwrap();
        let client = ChatClient::new(&mock.base_url, "mock", None);
        let (answer, transcript) = run_agent(&client, &demo_tools(), "What is 19 + 23?", 5)
            .await
            .unwrap();
        assert_eq!(answer, "The sum is 42.");
        // system, user, assistant(tool call), tool result, assistant(final)
        assert_eq!(transcript.len(), 5);
        assert_eq!(transcript[3].role, "tool");
        assert_eq!(transcript[3].content.as_deref(), Some("42"));
    }

    #[tokio::test]
    async fn request_carries_tool_schemas_and_tool_results() {
        let mock = start_mock_llm(scripted_model).await.unwrap();
        let client = ChatClient::new(&mock.base_url, "mock", Some("secret".into()));
        run_agent(&client, &demo_tools(), "go", 5).await.unwrap();
        let reqs = mock.requests.lock().unwrap();
        assert_eq!(reqs.len(), 2);
        assert_eq!(reqs[0]["tools"][0]["function"]["name"], "add");
        let second = reqs[1]["messages"].as_array().unwrap();
        assert_eq!(second.last().unwrap()["tool_call_id"], "call_1");
    }

    #[tokio::test]
    async fn runaway_agent_is_stopped() {
        // A model that ALWAYS asks for a tool never finishes - the step cap must stop it.
        let mock = start_mock_llm(|_| {
            json!({"role":"assistant","content":null,"tool_calls":[{"id":"x","type":"function","function":{"name":"add","arguments":"{\"a\":1,\"b\":1}"}}]})
        })
        .await
        .unwrap();
        let client = ChatClient::new(&mock.base_url, "mock", None);
        let err = run_agent(&client, &demo_tools(), "loop", 3)
            .await
            .unwrap_err();
        assert!(err.to_string().contains("did not finish"));
    }

    #[test]
    fn bad_tool_arguments_become_error_text_for_the_model() {
        let call = ToolCall {
            id: "1".into(),
            kind: "function".into(),
            function: FunctionCall {
                name: "add".into(),
                arguments: "{\"a\": \"x\"}".into(),
            },
        };
        assert!(demo_tools().run(&call).starts_with("error:"));
        let unknown = ToolCall {
            id: "2".into(),
            kind: "function".into(),
            function: FunctionCall {
                name: "nope".into(),
                arguments: "{}".into(),
            },
        };
        assert!(demo_tools().run(&unknown).contains("unknown tool"));
    }
}
