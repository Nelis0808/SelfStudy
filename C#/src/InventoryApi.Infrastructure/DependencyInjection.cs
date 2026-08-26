using InventoryApi.Domain.Interfaces;
using InventoryApi.Infrastructure.Persistence;
using Microsoft.EntityFrameworkCore;
using Microsoft.Extensions.Configuration;
using Microsoft.Extensions.DependencyInjection;

namespace InventoryApi.Infrastructure;

// WHY put DI registration in an extension method here, in Infrastructure,
// instead of writing all of it inline in Program.cs?
// Program.cs would otherwise need to know EF Core connection string details,
// which provider we're using (SQL Server vs Postgres vs in-memory), etc. —
// details that are really Infrastructure's concern. This extension method
// lets Program.cs just say "builder.Services.AddInfrastructure(config)" and
// stay focused on wiring up the overall app, not the specifics of any one
// layer. Each layer gets to "advertise" how it wants to be registered.
public static class DependencyInjection
{
    public static IServiceCollection AddInfrastructure(this IServiceCollection services, IConfiguration configuration)
    {
        // WHY read the connection string from configuration instead of
        // hardcoding it?
        // Hardcoding a connection string means your Development, Staging,
        // and Production databases are either all the same (dangerous) or
        // require editing source code to switch (unmaintainable, and a good
        // way to accidentally commit a production password to source
        // control). Reading from IConfiguration lets appsettings.json,
        // environment variables, or a secrets manager supply the right value
        // per-environment without touching code.
        var connectionString = configuration.GetConnectionString("InventoryDb")
            ?? throw new InvalidOperationException("Connection string 'InventoryDb' was not found.");

        services.AddDbContext<InventoryDbContext>(options =>
            options.UseSqlServer(connectionString));

        // WHY register these as Scoped (the default lifetime here) rather
        // than Singleton or Transient?
        // "Scoped" means one instance per HTTP request. DbContext is NOT
        // thread-safe and is designed to be short-lived — using it as a
        // Singleton (one instance for the app's whole lifetime, shared
        // across concurrent requests) is a classic, hard-to-diagnose bug in
        // ASP.NET Core apps. Scoped keeps each request's database work
        // isolated from every other concurrent request. Since
        // ProductRepository and UnitOfWork both hold a DbContext, they need
        // to share that same request-scoped lifetime too.
        services.AddScoped<IProductRepository, ProductRepository>();
        services.AddScoped<IUnitOfWork, UnitOfWork>();

        return services;
    }
}
