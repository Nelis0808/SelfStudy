using InventoryApi.Application.DTOs;
using InventoryApi.Application.Services;
using InventoryApi.Domain.Entities;
using InventoryApi.Domain.Interfaces;
using Xunit;

namespace InventoryApi.Tests;

// WHY hand-write a fake repository instead of using a mocking library like
// Moq or NSubstitute?
// Both are completely valid, common professional choices — this project uses
// a hand-written fake mainly to make the mechanism fully visible in a "why"
// heavy example, with no library "magic" obscuring what's happening. In a
// larger codebase with many interfaces to fake, a mocking library usually
// wins on convenience (you don't hand-write a fake class per interface).
// For a single small interface like this one, a fake is arguably just as
// readable and has zero extra dependencies.
internal class FakeProductRepository : IProductRepository
{
    // WHY a Dictionary keyed by Id, instead of a List<Product>?
    // We want O(1) lookups by Id (matching what a real indexed database
    // column would give us) rather than O(n) scans, so the fake's
    // performance characteristics don't mislead anyone about what's
    // "cheap" vs "expensive" here.
    private readonly Dictionary<Guid, Product> _products = new();

    public Task<Product?> GetByIdAsync(Guid id, CancellationToken cancellationToken = default)
    {
        _products.TryGetValue(id, out var product);
        return Task.FromResult(product);
    }

    public Task<Product?> GetBySkuAsync(string sku, CancellationToken cancellationToken = default)
    {
        var product = _products.Values.FirstOrDefault(p => p.Sku == sku);
        return Task.FromResult(product);
    }

    public Task<IReadOnlyList<Product>> GetAllAsync(CancellationToken cancellationToken = default)
    {
        return Task.FromResult((IReadOnlyList<Product>)_products.Values.ToList());
    }

    public Task AddAsync(Product product, CancellationToken cancellationToken = default)
    {
        _products[product.Id] = product;
        return Task.CompletedTask;
    }

    public void Remove(Product product)
    {
        _products.Remove(product.Id);
    }
}

// WHY a fake IUnitOfWork whose SaveChangesAsync literally does nothing?
// Because our FakeProductRepository already mutates its Dictionary
// immediately (no separate "staged changes" concept the way EF Core's
// change tracker has), there's nothing real to "commit" here. We still
// implement the interface so ProductService's constructor is satisfied —
// this is a normal, common shape for a fake/no-op test double.
internal class FakeUnitOfWork : IUnitOfWork
{
    public Task<int> SaveChangesAsync(CancellationToken cancellationToken = default) => Task.FromResult(0);
}

public class ProductServiceTests
{
    // WHY a small private factory method instead of repeating this setup in
    // every test?
    // Keeps each [Fact] focused on the ONE behavior it's testing, rather
    // than being cluttered with repeated setup boilerplate. This is a very
    // common, lightweight alternative to a full test-framework "fixture"
    // for cases this simple.
    private static ProductService CreateService() =>
        new(new FakeProductRepository(), new FakeUnitOfWork());

    [Fact]
    public async Task CreateAsync_WithNewSku_CreatesProduct()
    {
        var service = CreateService();
        var request = new CreateProductRequest("SKU-001", "Widget", 9.99m, 50);

        var result = await service.CreateAsync(request);

        Assert.Equal("SKU-001", result.Sku);
        Assert.Equal(50, result.QuantityOnHand);
    }

    [Fact]
    public async Task CreateAsync_WithDuplicateSku_ThrowsInvalidOperationException()
    {
        var service = CreateService();
        var request = new CreateProductRequest("SKU-001", "Widget", 9.99m, 50);
        await service.CreateAsync(request);

        // WHY does this test matter, given Product's own constructor doesn't
        // know anything about "duplicates" (that's the repository's job to
        // check, per ProductService.CreateAsync's comments)?
        // This test specifically locks in the SERVICE-level behavior — that
        // ProductService checks for an existing SKU before creating a new
        // Product — separately from Product's own constructor validation
        // tests in ProductTests.cs. Different layer, different
        // responsibility, different test.
        await Assert.ThrowsAsync<InvalidOperationException>(() => service.CreateAsync(request));
    }

    [Fact]
    public async Task ReserveStockAsync_ForUnknownProduct_ThrowsKeyNotFoundException()
    {
        var service = CreateService();

        await Assert.ThrowsAsync<KeyNotFoundException>(() =>
            service.ReserveStockAsync(Guid.NewGuid(), new ReserveStockRequest(1)));
    }

    [Fact]
    public async Task ReserveStockAsync_WithSufficientStock_ReturnsUpdatedQuantity()
    {
        var service = CreateService();
        var created = await service.CreateAsync(new CreateProductRequest("SKU-001", "Widget", 9.99m, 50));

        var result = await service.ReserveStockAsync(created.Id, new ReserveStockRequest(20));

        Assert.Equal(30, result.QuantityOnHand);
    }
}
