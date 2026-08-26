using InventoryApi.Domain.Entities;
using InventoryApi.Domain.Interfaces;
using Microsoft.EntityFrameworkCore;

namespace InventoryApi.Infrastructure.Persistence;

// WHY implement IProductRepository here, in Infrastructure, rather than just
// letting the Application layer talk to InventoryDbContext directly?
// This is arguably the most "debated in real teams" choice in this whole
// project. Arguments for a repository wrapping EF Core:
//   - Application layer stays ignorant of EF Core entirely (testable with
//     zero database, easy to swap ORMs in theory).
//   - Query logic for "how do we fetch a product" is centralized instead of
//     scattered across every service that needs one.
// Arguments against (you'll hear this a lot in professional discussions):
//   - EF Core's DbContext/DbSet ALREADY implements the Repository +
//     Unit-of-Work patterns internally. Wrapping it in another repository
//     can be redundant ceremony ("repository over a repository").
//   - It's easy to accidentally leak IQueryable-specific behavior or hide
//     useful EF features (like .Include() for eager loading) behind a
//     narrow interface, forcing awkward workarounds later.
// We include an explicit repository here specifically because this project's
// goal is to demonstrate the pattern and its reasoning — in a smaller/simpler
// real project, injecting DbContext directly into services is a completely
// valid, common choice.
public class ProductRepository : IProductRepository
{
    private readonly InventoryDbContext _dbContext;

    public ProductRepository(InventoryDbContext dbContext)
    {
        _dbContext = dbContext;
    }

    public async Task<Product?> GetByIdAsync(Guid id, CancellationToken cancellationToken = default)
    {
        return await _dbContext.Products
            .FirstOrDefaultAsync(p => p.Id == id, cancellationToken);
    }

    public async Task<Product?> GetBySkuAsync(string sku, CancellationToken cancellationToken = default)
    {
        return await _dbContext.Products
            .FirstOrDefaultAsync(p => p.Sku == sku, cancellationToken);
    }

    public async Task<IReadOnlyList<Product>> GetAllAsync(CancellationToken cancellationToken = default)
    {
        // WHY .AsNoTracking() here but not in GetByIdAsync/GetBySkuAsync?
        // EF Core's "change tracking" is what lets us mutate an entity
        // (product.ReserveStock(5)) and have SaveChangesAsync() notice the
        // change automatically. That tracking has a real memory/CPU cost per
        // entity, though. For a read-only "list everything" query where we
        // know the caller (ProductService.GetAllAsync) is only going to map
        // these to DTOs and never save them back, AsNoTracking() avoids that
        // cost. It's a small but common, deliberate performance choice —
        // worth doing whenever you're SURE the result won't be mutated and
        // saved in the same request.
        return await _dbContext.Products
            .AsNoTracking()
            .ToListAsync(cancellationToken);
    }

    public async Task AddAsync(Product product, CancellationToken cancellationToken = default)
    {
        // WHY is this method still "async" if AddAsync on the underlying
        // DbSet doesn't actually touch the database yet (EF Core just stages
        // the insert in memory until SaveChangesAsync is called)?
        // We keep the async signature to match the interface's shape and
        // because EF Core's DbSet.AddAsync specifically exists to support
        // value generators that DO need to hit the database (e.g. certain
        // key-generation strategies). Since we generate the Guid ourselves in
        // the Product constructor, this call is effectively synchronous
        // under the hood — but that's an EF Core implementation detail we
        // don't want calling code to have to know about.
        await _dbContext.Products.AddAsync(product, cancellationToken);
    }

    public void Remove(Product product)
    {
        _dbContext.Products.Remove(product);
    }
}
