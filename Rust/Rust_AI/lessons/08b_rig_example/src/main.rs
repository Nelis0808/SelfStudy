// =============================================================================
// Lesson 08b - The same agent with Rig, a Rust agent framework
// =============================================================================
// In lesson 08 we wrote the HTTP client, the tool registry and the agent loop by
// hand. Frameworks package exactly that. Rig (crate `rig-core` + `rig-agent`):
//
//   * one `Model` interface over 20+ providers (OpenAI, Anthropic, Gemini, Ollama,
//     llama.cpp, Mistral, ...) - switch provider by changing one line
//   * typed tools: implement the `Tool` trait for a struct with typed arguments;
//     Rig generates the call to the model, parses the JSON arguments for you, loops
//   * vector stores, embeddings, structured extraction, streaming, memory ...
//
// Run it (needs a model server - NOT run here; the tests below use a mock server instead):
//     ollama pull llama3.2 && ollama serve          # separate terminal
//     cargo run --release -p l08b-rig-example
//   Other server:  OLLAMA_API_BASE_URL=http://host:11434 cargo run --release -p l08b-rig-example
//   (PowerShell:   $env:OLLAMA_API_BASE_URL="http://host:11434"; cargo run --release -p l08b-rig-example)
//
// Test it (offline, mock server):
//     cargo test --release -p l08b-rig-example
//
// Status: COMPILES and passes its offline test against a mock server (lesson 08's).
//         NOT run against a real model here. Pinned to rig 0.44 - see Cargo.toml and README "API churn".
// =============================================================================

use anyhow::Result;
use rig_agent::prelude::*;
use rig_core::providers::ollama::OllamaConfig;
use rig_core::tool::{Tool, ToolContext};
use serde::Deserialize;
use serde_json::json;
use std::convert::Infallible;

/// A tool is a struct implementing `Tool`. The `Args` type is what the model must send.
pub struct Add;

#[derive(Deserialize)]
pub struct AddArgs {
    a: f64,
    b: f64,
}

impl Tool for Add {
    const NAME: &'static str = "add";
    type Args = AddArgs;
    type Output = f64;
    type Error = Infallible;

    fn description(&self) -> String {
        "Add two numbers and return the sum.".into()
    }

    fn parameters(&self) -> serde_json::Value {
        // JSON Schema: this is what the model reads to learn how to call the tool.
        json!({
            "type": "object",
            "properties": { "a": {"type": "number"}, "b": {"type": "number"} },
            "required": ["a", "b"]
        })
    }

    async fn call(&self, _ctx: &mut ToolContext, args: AddArgs) -> Result<f64, Infallible> {
        Ok(args.a + args.b)
    }
}

/// Build a Rig agent for any Ollama-compatible (OpenAI-style) server and ask it one question.
/// `base_url` is e.g. "http://localhost:11434". Swap `OllamaConfig` for an OpenAI/Anthropic/...
/// config to use another provider; the agent code stays the same.
pub async fn ask(base_url: &str, model: &str, question: &str) -> Result<String> {
    let client = OllamaConfig::new().with_base_url(base_url).client();
    let agent = AgentBuilder::new(client.completion(model))
        .preamble("You are a concise assistant. Use the add tool for arithmetic.")
        .tool(Add)
        // By default Rig allows ONE model turn. A tool call needs two (ask -> result -> answer),
        // so raise the cap - and keep a cap: it is your guard against runaway loops.
        .default_max_turns(5)
        .build();
    let response = agent.prompt(question).await?;
    Ok(response.to_string()) // PromptResponse also carries usage, the transcript and completion calls
}

#[tokio::main]
async fn main() -> Result<()> {
    let base =
        std::env::var("OLLAMA_API_BASE_URL").unwrap_or_else(|_| "http://localhost:11434".into());
    let model = std::env::var("LLM_MODEL").unwrap_or_else(|_| "llama3.2".into());
    println!("Asking {model} at {base} ...");
    match ask(&base, &model, "What is 19 + 23? Use the add tool.").await {
        Ok(answer) => println!("{answer}"),
        Err(e) => {
            eprintln!("Could not get an answer: {e:#}");
            eprintln!(
                "Is a server running? Try `ollama serve`, or see the offline test: cargo test -p l08b-rig-example"
            );
        }
    }
    Ok(())
}

// -----------------------------------------------------------------------------
// TRY THIS
//   * Add a second tool (e.g. `WordCount`) and `.tool(WordCount)` it onto the builder.
//   * Replace OllamaConfig with the OpenAI config (see rig_core::providers::openai) and an API key.
//   * Read the Tool trait in rig-core: `annotations()` lets you mark a tool read-only so a host can
//     approve or parallelise calls - the kind of policy hook lesson 08's hand-written loop lacks.
// -----------------------------------------------------------------------------

#[cfg(test)]
mod tests {
    use super::*;
    use l08_llm_client::{scripted_model, start_mock_llm};

    #[tokio::test]
    async fn rig_agent_calls_the_add_tool_through_a_mock_server() {
        let mock = start_mock_llm(scripted_model).await.unwrap();
        let answer = ask(&mock.base_url, "mock", "What is 19 + 23?")
            .await
            .unwrap();
        assert!(answer.contains("42"), "unexpected answer: {answer}");
        // The mock saw two requests: the question, then the tool result.
        let reqs = mock.requests.lock().unwrap();
        assert_eq!(reqs.len(), 2);
        assert_eq!(reqs[0]["tools"][0]["function"]["name"], "add");
    }

    #[tokio::test]
    async fn the_tool_works_on_its_own() {
        // Typed tools are plain Rust: unit-test them without any model.
        let mut ctx = ToolContext::default();
        let out = Add
            .call(&mut ctx, AddArgs { a: 1.5, b: 2.0 })
            .await
            .unwrap();
        assert_eq!(out, 3.5);
        assert_eq!(Add.parameters()["required"][0], "a");
    }
}
