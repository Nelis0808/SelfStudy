using InventoryApi.Domain.Interfaces;

namespace InventoryApi.Infrastructure.Persistence;

// WHY is this class almost a one-line wrapper around DbContext.SaveChangesAsync?
// That's exactly the point — it's a thin adapter that lets Application depend
// on the abstract IUnitOfWork interface instead of the concrete
// InventoryDbContext. The "thinness" here is a feature, not a sign the
// pattern is pointless: it's the minimum code needed to keep Application's
// dependency graph free of EF Core, while still ultimately delegating to
// EF Core's real (and perfectly good) transaction-commit mechanism.
public class UnitOfWork : IUnitOfWork
{
    private readonly InventoryDbContext _dbContext;

    public UnitOfWork(InventoryDbContext dbContext)
    {
        _dbContext = dbContext;
    }

    public Task<int> SaveChangesAsync(CancellationToken cancellationToken = default)
    {
        return _dbContext.SaveChangesAsync(cancellationToken);
    }
}
