using InventoryApi.Domain.Entities;
using Microsoft.EntityFrameworkCore;

namespace InventoryApi.Infrastructure.Persistence;

public class InventoryDbContext : DbContext
{
    // WHY does the constructor take DbContextOptions instead of building its
    // own connection string internally?
    // This lets ASP.NET Core's DI container decide, at startup, what
    // database this context actually points at (see Program.cs, where we
    // configure it for SQL Server in production but can just as easily swap
    // in the in-memory provider for tests). The DbContext class itself stays
    // "dumb" about where its data lives — another instance of Dependency
    // Inversion.
    public InventoryDbContext(DbContextOptions<InventoryDbContext> options) : base(options)
    {
    }

    public DbSet<Product> Products => Set<Product>();

    protected override void OnModelCreating(ModelBuilder modelBuilder)
    {
        // WHY ApplyConfigurationsFromAssembly instead of configuring each
        // entity inline right here?
        // As a codebase grows past a handful of entities, one giant
        // OnModelCreating method becomes unreadable. Splitting each entity's
        // configuration into its own IEntityTypeConfiguration<T> class (see
        // ProductConfiguration.cs) keeps each file focused and lets EF Core
        // auto-discover them via reflection — you just add a new
        // configuration class and it's picked up automatically, no need to
        // remember to register it here.
        modelBuilder.ApplyConfigurationsFromAssembly(typeof(InventoryDbContext).Assembly);

        base.OnModelCreating(modelBuilder);
    }
}
