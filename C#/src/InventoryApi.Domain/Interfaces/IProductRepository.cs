using InventoryApi.Domain.Entities;

namespace InventoryApi.Domain.Interfaces;

// WHY does the Domain layer define this interface, when Infrastructure is the
// one that implements it (with EF Core)?
// This is the "Dependency Inversion Principle" in practice — the 'D' in
// SOLID. Normally you'd think "Domain uses Infrastructure to save data," so
// Domain should depend on Infrastructure. We flip that: Infrastructure
// depends on Domain (it implements Domain's interface), and Domain depends on
// nothing. This is why it's called Clean/Onion architecture — dependencies
// point inward, toward the domain, not outward toward frameworks.
//
// The practical benefit: you can unit test anything that uses
// IProductRepository with a fake/in-memory implementation, no real database,
// no EF Core, no network calls. Tests run in milliseconds instead of seconds.
public interface IProductRepository
{
    Task<Product?> GetByIdAsync(Guid id, CancellationToken cancellationToken = default);

    Task<Product?> GetBySkuAsync(string sku, CancellationToken cancellationToken = default);

    Task<IReadOnlyList<Product>> GetAllAsync(CancellationToken cancellationToken = default);

    // WHY "Add" but no explicit "Update"?
    // Because EF Core tracks changes to entities it has already loaded from
    // the database. If you fetch a Product, call product.ReserveStock(5), and
    // then call SaveChangesAsync(), EF Core detects the change automatically —
    // no explicit "Update" call needed. Having an Update() method here would
    // be misleading, since it implies you need to call it, when really you
    // just need to call SaveChangesAsync() at the right time (see
    // IUnitOfWork below).
    Task AddAsync(Product product, CancellationToken cancellationToken = default);

    void Remove(Product product);
}
