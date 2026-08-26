using InventoryApi.Application.DTOs;
using InventoryApi.Domain.Entities;
using InventoryApi.Domain.Interfaces;

namespace InventoryApi.Application.Services;

// WHY an "Application" layer / service class between Controllers and Domain?
// The controller's job should be limited to HTTP concerns: parsing the
// request, picking a status code, returning a response. Business workflow
// ("look up the product, reserve stock, save, map to a DTO") doesn't belong
// in a controller because:
//   - It becomes untestable without spinning up ASP.NET Core.
//   - It can't be reused if you later add a background job, a gRPC endpoint,
//     or a CLI tool that needs the same workflow.
// This class is that "workflow" layer, sitting between the thin controller
// and the rich Domain entities.
public class ProductService
{
    private readonly IProductRepository _productRepository;
    private readonly IUnitOfWork _unitOfWork;

    // WHY constructor injection instead of, say, a static service locator or
    // "new-ing up" a repository inside this class?
    // Constructor injection makes dependencies explicit and swappable. In
    // tests, you can pass in a fake IProductRepository with no database at
    // all. It also makes this class's dependencies visible just by reading
    // its constructor signature — no hidden coupling to buried in method
    // bodies. This is standard practice in essentially all modern C# server
    // code and is wired up automatically by ASP.NET Core's built-in DI
    // container (see Program.cs).
    public ProductService(IProductRepository productRepository, IUnitOfWork unitOfWork)
    {
        _productRepository = productRepository;
        _unitOfWork = unitOfWork;
    }

    public async Task<ProductResponse> CreateAsync(CreateProductRequest request, CancellationToken ct = default)
    {
        // WHY check for an existing SKU here, in the service, rather than
        // relying only on a unique database constraint?
        // We actually want BOTH:
        //   - This check gives a fast, friendly error message before we even
        //     talk to the database in the common case.
        //   - The database's unique constraint (see ProductConfiguration)
        //     is the real safety net, because two concurrent requests could
        //     both pass this check before either one commits ("race
        //     condition"). The app-level check is a UX nicety, not a
        //     substitute for the DB constraint.
        var existing = await _productRepository.GetBySkuAsync(request.Sku, ct);
        if (existing is not null)
            throw new InvalidOperationException($"A product with SKU '{request.Sku}' already exists.");

        // Domain constructor validates and throws if invalid — we don't
        // duplicate that validation logic here. One source of truth.
        var product = new Product(request.Sku, request.Name, request.UnitPrice, request.InitialQuantity);

        await _productRepository.AddAsync(product, ct);

        // WHY is SaveChangesAsync a separate call from AddAsync?
        // This separation is what makes the Unit of Work pattern useful: you
        // could call AddAsync (and other repository methods) several times
        // for several different entities, and only commit them all together
        // with one final SaveChangesAsync call. It keeps "stage a change"
        // and "commit all staged changes" as distinct steps.
        await _unitOfWork.SaveChangesAsync(ct);

        return ToResponse(product);
    }

    public async Task<ProductResponse?> GetByIdAsync(Guid id, CancellationToken ct = default)
    {
        var product = await _productRepository.GetByIdAsync(id, ct);
        // WHY return null here instead of throwing a "NotFoundException"?
        // Both are legitimate, debated choices. We use null + let the
        // controller decide the HTTP status (404) because "not found" is an
        // expected, ordinary outcome for a GetById lookup — not an
        // exceptional/unexpected condition. Reserving exceptions for
        // "unexpected" situations keeps stack traces meaningful and avoids
        // paying exception-throwing performance cost for a routine case.
        return product is null ? null : ToResponse(product);
    }

    public async Task<IReadOnlyList<ProductResponse>> GetAllAsync(CancellationToken ct = default)
    {
        var products = await _productRepository.GetAllAsync(ct);
        return products.Select(ToResponse).ToList();
    }

    public async Task<ProductResponse> ReserveStockAsync(Guid id, ReserveStockRequest request, CancellationToken ct = default)
    {
        var product = await _productRepository.GetByIdAsync(id, ct)
            ?? throw new KeyNotFoundException($"Product '{id}' was not found.");

        // The actual business rule (can't reserve more than on hand) lives on
        // the entity itself (see Product.ReserveStock). This service's job
        // is just to fetch, delegate, and persist — it deliberately does NOT
        // re-implement the stock-checking logic.
        product.ReserveStock(request.Quantity);

        await _unitOfWork.SaveChangesAsync(ct);
        return ToResponse(product);
    }

    public async Task<ProductResponse> RestockAsync(Guid id, RestockRequest request, CancellationToken ct = default)
    {
        var product = await _productRepository.GetByIdAsync(id, ct)
            ?? throw new KeyNotFoundException($"Product '{id}' was not found.");

        product.Restock(request.Quantity);

        await _unitOfWork.SaveChangesAsync(ct);
        return ToResponse(product);
    }

    // WHY a private static mapping method instead of a mapping library like
    // AutoMapper?
    // For a handful of simple DTOs, hand-written mapping is easier to read,
    // easier to debug (you can put a breakpoint directly in it), and avoids
    // pulling in a dependency + its "magic" reflection-based conventions.
    // AutoMapper earns its keep on large codebases with dozens of similar
    // DTOs where the boilerplate becomes real maintenance pain — a tradeoff
    // worth reconsidering as a project grows, not a default to reach for
    // immediately.
    private static ProductResponse ToResponse(Product product) => new(
        product.Id,
        product.Sku,
        product.Name,
        product.UnitPrice,
        product.QuantityOnHand);
}
