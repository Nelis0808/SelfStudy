namespace InventoryApi.Domain.Interfaces;

// WHY separate "Unit of Work" from the repository?
// A single business operation (e.g. "process an order") might touch multiple
// repositories: reduce Product stock AND create an Order record. You want
// BOTH of those writes to succeed or BOTH to fail together — that's a
// transaction. If SaveChangesAsync() lived on each repository individually,
// you'd have no way to group multiple repository changes into one atomic
// commit. The Unit of Work pattern gives the Application layer one place to
// say "I'm done making changes, commit them all now."
//
// In an EF-Core-only codebase, some teams skip this and just inject
// DbContext directly since DbContext already *is* a unit of work. We include
// it here mainly to show the pattern explicitly and to keep the Application
// layer from depending on EF Core types at all (matching the Dependency
// Inversion approach used for IProductRepository).
public interface IUnitOfWork
{
    Task<int> SaveChangesAsync(CancellationToken cancellationToken = default);
}
