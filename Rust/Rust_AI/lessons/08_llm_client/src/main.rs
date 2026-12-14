// =============================================================================
// Lesson 08 - Talking to an LLM: HTTP client, tool calling, the agent loop
// =============================================================================
// An "agent" is a loop around an LLM:
//
//   1. send the conversation + a list of tools (name, description, JSON schema)
//   2. the model either answers, or replies "call tool X with arguments {...}"
//   3. YOU run the tool (it is just a Rust function) and append the result
//   4. go to 1, until the model answers in plain text (or you hit a step cap)
//
// The model never executes anything. It only *asks*. That makes the loop the
// place for permissions, logging, timeouts and sandboxing (see lesson 10).
//
// Run it (offline, against the built-in mock "LLM"):
//     cargo run --release -p l08-llm-client
//
// Run it against a REAL server - NOT verified in this kit (no model/network here):
//     # Ollama:   ollama pull llama3.2 && ollama serve
//     LLM_BASE_URL=http://localhost:11434 LLM_MODEL=llama3.2 cargo run --release -p l08-llm-client
//     # OpenAI:   LLM_BASE_URL=https://api.openai.com LLM_MODEL=gpt-4o-mini LLM_API_KEY=sk-... cargo run ...
//   (PowerShell: $env:LLM_BASE_URL="http://localhost:11434"; $env:LLM_MODEL="llama3.2"; cargo run --release -p l08-llm-client)
//
// Status: verified offline against the mock server (4 tests). Real servers: not run here.
// =============================================================================

use anyhow::Result;
use l08_llm_client::{ChatClient, demo_tools, run_agent, scripted_model, start_mock_llm};

#[tokio::main]
async fn main() -> Result<()> {
    let prompt = "What is 19 + 23? Use the add tool.";

    let (client, _mock) = match std::env::var("LLM_BASE_URL") {
        Ok(url) => {
            let model = std::env::var("LLM_MODEL").unwrap_or_else(|_| "llama3.2".into());
            println!("Using REAL server {url} (model {model})\n");
            (
                ChatClient::new(&url, &model, std::env::var("LLM_API_KEY").ok()),
                None,
            )
        }
        Err(_) => {
            let mock = start_mock_llm(scripted_model).await?;
            println!(
                "No LLM_BASE_URL set -> using the in-process mock model at {}\n",
                mock.base_url
            );
            (ChatClient::new(&mock.base_url, "mock", None), Some(mock))
        }
    };

    let (answer, transcript) = run_agent(&client, &demo_tools(), prompt, 6).await?;

    println!("--- transcript ---");
    for m in &transcript {
        match (&m.content, &m.tool_calls) {
            (_, Some(calls)) => {
                for c in calls {
                    println!(
                        "{:<9} -> call {}({})",
                        m.role, c.function.name, c.function.arguments
                    );
                }
            }
            (Some(text), None) => println!("{:<9} {text}", m.role),
            _ => {}
        }
    }
    println!("\nfinal answer: {answer}");
    println!(
        "\nNEXT: lesson 08b (Rig, a higher-level agent framework) and lesson 09 (MCP: a standard way to offer tools)."
    );
    Ok(())
}

// -----------------------------------------------------------------------------
// TRY THIS
//   * Add a third tool (e.g. "reverse" a string) in `demo_tools()` and make the mock call it.
//   * Make a tool return an error and watch the model-visible "error: ..." text.
//   * Lower max_steps to 1: the agent loop stops with "did not finish".
//   * Streaming: add `"stream": true` and parse the server-sent events (`data: {...}` lines).
// -----------------------------------------------------------------------------
