// =============================================================================
// Lesson 09 - An MCP server in Rust (Model Context Protocol, official `rmcp` SDK)
// =============================================================================
// MCP is an open protocol that lets an AI application (Claude Desktop, IDEs,
// agent frameworks...) discover and call *tools* (and read *resources*, use
// *prompts*) offered by a separate process. Instead of every app inventing its own
// plug-in format, you write one MCP server and every MCP-aware client can use it.
//
//   AI app (client)  <--- JSON-RPC 2.0 over stdio or HTTP --->  your Rust server
//        initialize -> tools/list -> tools/call {name, arguments} -> result
//
// With `rmcp` a tool is an ordinary method; the `#[tool]` macro generates the JSON
// schema the client shows to the model from the argument struct.
//
// IMPORTANT for stdio servers: stdout is the protocol channel. Never `println!`
// in a stdio server - print logs to stderr (`eprintln!`).
//
// Run the server by hand (it waits for JSON-RPC on stdin; Ctrl-D to quit):
//     cargo run --release -p l09-mcp-server
// Prove it works - the integration test pipes real JSON-RPC messages through the binary:
//     cargo test --release -p l09-mcp-server -- --nocapture
// Or use the standalone script:  python3 lessons/09_mcp_server/smoke_test.py
//
// Use it from an MCP client (e.g. Claude Desktop) by adding to its config - NOT verified here:
//     { "mcpServers": { "rust-lesson": { "command": "/full/path/to/target/release/l09-mcp-server" } } }
//
// Status: verified offline (stdio JSON-RPC handshake + tools/list + tools/call, via test and script).
//         Not connected to a real MCP client in this kit.
// =============================================================================

use rmcp::handler::server::wrapper::Parameters;
use rmcp::transport::stdio;
use rmcp::{ServerHandler, ServiceExt, tool, tool_handler, tool_router};
use schemars::JsonSchema;
use serde::Deserialize;

#[derive(Clone)]
struct LessonServer;

#[derive(Deserialize, JsonSchema)]
struct AddArgs {
    /// First number
    a: f64,
    /// Second number
    b: f64,
}

#[derive(Deserialize, JsonSchema)]
struct WordCountArgs {
    /// The text to analyse
    text: String,
}

#[derive(Deserialize, JsonSchema)]
struct FibArgs {
    /// Which Fibonacci number to compute (0..=90)
    n: u32,
}

#[tool_router]
impl LessonServer {
    #[tool(description = "Add two numbers and return the sum")]
    fn add(&self, Parameters(AddArgs { a, b }): Parameters<AddArgs>) -> String {
        (a + b).to_string()
    }

    #[tool(description = "Count the words in a text")]
    fn word_count(&self, Parameters(WordCountArgs { text }): Parameters<WordCountArgs>) -> String {
        text.split_whitespace().count().to_string()
    }

    /// Returning `Err(String)` becomes a tool error the *model* can read and react to.
    #[tool(description = "Compute the n-th Fibonacci number (n between 0 and 90)")]
    fn fibonacci(&self, Parameters(FibArgs { n }): Parameters<FibArgs>) -> Result<String, String> {
        if n > 90 {
            return Err(format!("n = {n} is too large (max 90, u64 would overflow)"));
        }
        let (mut a, mut b) = (0u64, 1u64);
        for _ in 0..n {
            (a, b) = (b, a + b);
        }
        Ok(a.to_string())
    }
}

#[tool_handler(
    name = "rust-ai-lesson",
    version = "0.1.0",
    instructions = "Small demo tools: add, word_count, fibonacci."
)]
impl ServerHandler for LessonServer {}

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    eprintln!("[l09-mcp-server] starting on stdio (stdout is reserved for the protocol)");
    let service = LessonServer.serve(stdio()).await?;
    service.waiting().await?;
    Ok(())
}

// -----------------------------------------------------------------------------
// TRY THIS
//   * Add a tool that reads a file - then think about what a *malicious prompt* could ask it
//     to read. MCP tools run with YOUR permissions; restrict paths, or sandbox them (lesson 10).
//   * Add a resource or prompt (see rmcp's docs) next to the tools.
//   * Switch to the streamable-HTTP transport (feature `transport-streamable-http-server`) so
//     remote clients can connect instead of a local parent process.
// -----------------------------------------------------------------------------
