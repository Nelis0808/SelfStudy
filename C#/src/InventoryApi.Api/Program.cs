using InventoryApi.Application.Services;
using InventoryApi.Infrastructure;
using InventoryApi.Infrastructure.Persistence;
using Microsoft.EntityFrameworkCore;

// WHY does this file use "top-level statements" (no Main method, no explicit
// class) instead of the older Program-with-Main-method style?
// This is the default template since .NET 6. It removes a lot of ceremony
// (no "class Program { static void Main(string[] args) { ... } }" wrapper)
// for what is fundamentally a startup script. Some teams still prefer the
// explicit Main method for discoverability/familiarity — this is a stylistic
// choice more than a functional one, and both compile to essentially the
// same thing.
var builder = WebApplication.CreateBuilder(args);

// WHY register ProductService directly, but Infrastructure's services via an
// extension method (AddInfrastructure)?
// ProductService has no complicated setup — it's Scoped by default and just
// needs its two constructor dependencies resolved, which the DI container
// does automatically once those dependencies (IProductRepository,
// IUnitOfWork) are registered. Infrastructure's registrations, by contrast,
// need a connection string and provider-specific setup, which is why that
// logic was worth extracting into its own method (see
// InventoryApi.Infrastructure/DependencyInjection.cs) instead of inlining it
// here too.
builder.Services.AddScoped<ProductService>();
builder.Services.AddInfrastructure(builder.Configuration);

builder.Services.AddControllers();

// WHY register Swagger/OpenAPI unconditionally here, but only ever enable
// its UI in Development (see app.Environment.IsDevelopment() below)?
// Generating the OpenAPI document itself is cheap and occasionally useful
// even outside local development (e.g. some deployment pipelines fetch it to
// generate client SDKs). Exposing the interactive Swagger UI in Production,
// though, is a common "oops" — it can leak your entire API surface,
// including internal-only endpoints, to anyone who finds the URL. Keeping it
// Development-only by default is the safer choice; teams that DO want it in
// Production make that an explicit, deliberate decision instead of an
// accident.
builder.Services.AddEndpointsApiExplorer();
builder.Services.AddSwaggerGen();

var app = builder.Build();

if (app.Environment.IsDevelopment())
{
    app.UseSwagger();
    app.UseSwaggerUI();

    // WHY run migrations automatically here, but ONLY in Development?
    // Auto-applying EF Core migrations on startup is convenient for local
    // dev and demos — clone the repo, hit F5, the database just exists.
    // In Production, automatic migrations on every app restart are risky:
    // multiple instances of the app might start simultaneously and race to
    // apply the same migration, or a bad migration could take down a live
    // database with no chance for a human to review it first. Production
    // migrations are typically run as a deliberate, separate deployment
    // step (a CI/CD pipeline stage, or "dotnet ef database update" run by a
    // human/pipeline) — never silently on every app boot.
    using var scope = app.Services.CreateScope();
    var dbContext = scope.ServiceProvider.GetRequiredService<InventoryDbContext>();
    dbContext.Database.Migrate();
}

// WHY UseHttpsRedirection unconditionally, not just in Production?
// Getting into the habit of always running over HTTPS, even locally, avoids
// a class of "works on my machine over HTTP, breaks in Production which
// enforces HTTPS" surprises. It costs nothing locally (the dev cert is
// auto-trusted by the .NET SDK) and matches Production's real behavior.
app.UseHttpsRedirection();

app.UseAuthorization();

app.MapControllers();

app.Run();
