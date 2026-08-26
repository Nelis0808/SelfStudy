using InventoryApi.Domain.Entities;
using Microsoft.EntityFrameworkCore;
using Microsoft.EntityFrameworkCore.Metadata.Builders;

namespace InventoryApi.Infrastructure.Persistence;

// WHY use IEntityTypeConfiguration<T> (the "Fluent API") instead of putting
// [Attribute]s like [Required] or [MaxLength] directly on the Product class?
//
// We deliberately kept the Domain project free of ANY reference to EF Core
// (see InventoryApi.Domain.csproj). Data annotation attributes like
// [Required] live in a Microsoft.EntityFrameworkCore or
// System.ComponentModel.DataAnnotations namespace — putting them on Product
// would mean Domain has to reference those packages, breaking our "Domain
// depends on nothing" rule. The Fluent API lets all EF-specific configuration
// live here, in Infrastructure, where it belongs, while Product itself stays
// a plain C# class.
public class ProductConfiguration : IEntityTypeConfiguration<Product>
{
    public void Configure(EntityTypeBuilder<Product> builder)
    {
        builder.HasKey(p => p.Id);

        builder.Property(p => p.Sku)
            .IsRequired()
            .HasMaxLength(64);

        // WHY a unique index on Sku?
        // This is the real enforcement of "no duplicate SKUs" mentioned in
        // ProductService's comments — the database is the final authority,
        // immune to race conditions between concurrent requests, unlike an
        // application-level check-then-insert.
        builder.HasIndex(p => p.Sku).IsUnique();

        builder.Property(p => p.Name)
            .IsRequired()
            .HasMaxLength(256);

        // WHY explicitly set the SQL column type/precision for a decimal?
        // decimal has no default precision/scale in most databases, and
        // different providers pick different (sometimes silently lossy)
        // defaults. Being explicit here avoids "prices getting truncated"
        // bugs that only show up once you're on a real SQL Server/Postgres
        // instance rather than the in-memory provider used in tests.
        builder.Property(p => p.UnitPrice)
            .HasColumnType("decimal(18,2)");

        // WHY does EF Core need to be told how to read/write a property that
        // only has a private setter (see Product.cs)?
        // By default EF Core can still use private setters via reflection —
        // no special configuration is required for that part. We call this
        // out here just to note *why* Product was allowed to have private
        // setters in the first place without breaking persistence: EF Core
        // 6+ is specifically designed to support "rich domain models" like
        // this one, which wasn't always true of older ORMs.
    }
}
