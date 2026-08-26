# InventoryApi — a comment-heavy, professionally-structured C# example

This is a small **inventory management Web API** (ASP.NET Core + EF Core)
built specifically to demonstrate how a professional C# codebase tends to be
*structured*, and — more importantly — *why*, via extensive inline comments
explaining the reasoning behind each decision rather than just what the code
does.

It's intentionally over-engineered for its actual size. A real "list
products, reserve stock" app this small could be one project with a couple of
files. It's split into four layers here purely so each layer's *purpose* is
visible and commentable in isolation — this is the kind of structure that
starts paying for itself once a codebase is bigger and longer-lived than this
demo.

## Why this particular type of project?

A REST API backed by a relational database is one of the most common
"professional C#" use cases — internal line-of-business tools, backend
services for a web/mobile frontend, microservices in a larger system.
Inventory/order management specifically was chosen because it has just enough
real business logic (stock can't go negative, SKUs must be unique) to justify
showing *where that logic should live* and *why*, without needing a huge
domain to explain.

## Project layout

```
InventoryApi.sln
src/
  InventoryApi.Domain/          <- Core business entities & rules. No dependencies.
  InventoryApi.Application/     <- Orchestrates workflows. Depends only on Domain.
  InventoryApi.Infrastructure/  <- EF Core, database access. Implements Domain's interfaces.
  InventoryApi.Api/             <- ASP.NET Core controllers, startup wiring.
tests/
  InventoryApi.Tests/           <- Unit tests for Domain + Application (no database needed).
```

This is a version of **Clean / Onion Architecture**: dependencies point
*inward*. Domain knows about nothing. Application knows about Domain.
Infrastructure knows about Domain (it implements Domain's interfaces) but not
Application. Api knows about everything, because it's the "composition root"
that wires the whole app together at startup.

Read the `.csproj` files first if you want the short version of "why this
layer depends on what it depends on" — each one has comments explaining its
own reference list. Then read `Product.cs` and `ProductService.cs` for the
core business-logic reasoning, and `Program.cs` for how it all gets wired
together at runtime.

## Key decisions and their trade-offs (short version — long version is inline in the code)

| Decision | Why | Trade-off |
|---|---|---|
| Layered architecture (Domain/Application/Infrastructure/Api) | Business rules survive framework/database changes; core logic is testable with no database | More projects, more indirection than a single-project app needs |
| Rich domain model (`Product.ReserveStock()` instead of a public setter) | Business rules enforced in one place, everywhere | Slightly more ceremony than plain data classes |
| Repository + Unit of Work interfaces in Domain | Application layer testable without a real database or EF Core | Some argue this duplicates what `DbContext`/`DbSet` already do |
| DTOs instead of returning entities from the API | Decouples public API contract from internal model; avoids leaking internal fields | Manual mapping code to maintain |
| Hand-written mapping instead of AutoMapper | Simple, debuggable, no extra dependency | Doesn't scale gracefully to dozens of DTOs |
| Hand-written test fake instead of Moq/NSubstitute | No "magic," fully visible mechanism | More boilerplate if you have many interfaces to fake |
| Nullable reference types enabled everywhere | Compiler catches likely null-dereference bugs early | Some noise/friction when interoping with older, non-nullable-aware libraries |
| Migrations auto-applied on startup, but only in Development | Convenient local dev experience | Never do this in Production — migrations should be a deliberate, reviewed deployment step |

## Running it (if you have the .NET SDK installed)

```bash
dotnet restore
dotnet ef database update --project src/InventoryApi.Infrastructure --startup-project src/InventoryApi.Api
dotnet run --project src/InventoryApi.Api
```

Tests, which need no database at all:

```bash
dotnet test
```

(This sandbox doesn't have network access to the NuGet/dotnet SDK download
servers, so the code here hasn't been compiled in this environment — it's
written to be correct against .NET 8 / EF Core 8 APIs, but do a `dotnet
build` locally as a first step.)

## What C# is easily compatible with

"Compatible" splits into a few different meanings worth separating out:

### 1. Other .NET languages — compile to the same intermediate language (IL)

C#, **F#**, and **VB.NET** all compile down to the same Common Intermediate
Language and run on the same runtime (.NET / formerly "CoreCLR", or the older
.NET Framework CLR). This means:
- A C# project can reference an F# library and call it directly, and vice
  versa, with no marshalling or interop layer needed — it's just a normal
  assembly reference.
- You could, for example, write your Domain layer's algorithm-heavy pieces in
  F# (which some teams like for its strong functional/pattern-matching
  features) and consume it from a C# Application/Api layer, or the reverse.
- This is genuinely common in finance and data-heavy shops: C# for the
  application shell, F# for a calculation-heavy core.

### 2. Native code — C, C++, Rust (and anything that exposes a C ABI)

C# has two main ways to call into native, unmanaged code:
- **P/Invoke** (`[DllImport]`) — call functions in native `.dll`/`.so`/`.dylib`
  libraries directly. Very common for calling existing C libraries (image
  processing, hardware drivers, legacy code) without rewriting them.
- **C++/CLI** — a Microsoft-specific dialect that lets you write a bridge
  layer mixing managed (.NET) and unmanaged C++ in the same file. Windows-only
  in practice.
- Rust, or any language that can produce a C-ABI-compatible shared library,
  can be called from C# via P/Invoke the same way a C library would be — Rust
  is increasingly used this way for performance-critical native components
  wrapped by a C# app.

### 3. JavaScript/TypeScript — via Blazor WebAssembly or JS interop

If you're building a **Blazor** frontend, C# code can run *in the browser*
via WebAssembly, and can call into JavaScript (and be called from
JavaScript) through Blazor's `IJSRuntime` interop layer. This is a different
kind of "compatibility" — not sharing a runtime, but a defined bridge between
two runtimes (the browser's JS engine and the WASM-hosted .NET runtime).

### 4. Python — via interop libraries, not natively

There's no built-in bridge, but libraries like **Python.NET (pythonnet)**
let a C# process embed and call a Python interpreter (or vice versa — Python
code can load and call .NET assemblies). This is common when a C# app needs
to call into a data-science/ML pipeline that's realistically only going to be
written in Python (e.g. calling into a PyTorch model), without a full
separate network service in between.

### 5. Any language, over the network — language-agnostic protocols

This is the most "professional codebase" answer, and probably the one that
matters most day-to-day: C# services very commonly talk to services written
in *completely unrelated* languages (Go, Java, Python, Node, Rust...) via:
- **REST/HTTP + JSON** — as this very project exposes.
- **gRPC** — C# has first-class gRPC support (`Grpc.AspNetCore`), and gRPC's
  whole design goal is cross-language calls with strong typing via
  `.proto` files.
- **Message queues** (RabbitMQ, Kafka, Azure Service Bus) — services publish
  and consume messages without caring what language the other side is
  written in at all.

In a typical professional environment, #5 is how C# "talks to" most other
languages — not shared-runtime interop, but well-defined network contracts.
Interop mechanisms like P/Invoke or Python.NET tend to show up for narrower,
specific reasons (wrapping an existing native/Python library) rather than as
the general way services communicate.
