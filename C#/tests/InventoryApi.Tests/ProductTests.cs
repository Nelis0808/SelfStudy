using InventoryApi.Domain.Entities;
using Xunit;

namespace InventoryApi.Tests;

// WHY does this test class need zero mocks, zero database, zero web server?
// This is the payoff of putting business rules ON the Product entity itself
// (see the comments in Product.cs about "rich domain models"). Since
// ReserveStock/Restock don't depend on anything external, testing them is
// just "construct an object, call a method, assert on its state" — these
// tests run in milliseconds and can't flake due to database/network issues.
// Contrast this with what testing the SAME rule would look like if it lived
// in a service that queried a real database directly.
public class ProductTests
{
    [Fact]
    public void Constructor_WithValidData_CreatesProduct()
    {
        var product = new Product("SKU-001", "Widget", 9.99m, 100);

        Assert.Equal("SKU-001", product.Sku);
        Assert.Equal("Widget", product.Name);
        Assert.Equal(9.99m, product.UnitPrice);
        Assert.Equal(100, product.QuantityOnHand);
        // WHY assert Id != Guid.Empty rather than a specific value?
        // We can't predict the exact Guid (it's random by design), but we
        // CAN assert the constructor actually assigned a real one instead of
        // leaving it at its default(Guid), which is all-zeros.
        Assert.NotEqual(Guid.Empty, product.Id);
    }

    [Theory]
    [InlineData("", "Widget", 1.0, 1)]      // empty SKU
    [InlineData("SKU-1", "", 1.0, 1)]       // empty name
    [InlineData("SKU-1", "Widget", -1.0, 1)] // negative price
    [InlineData("SKU-1", "Widget", 1.0, -1)] // negative quantity
    public void Constructor_WithInvalidData_Throws(string sku, string name, double price, int quantity)
    {
        // WHY a [Theory] with [InlineData] rows instead of four separate
        // [Fact] test methods?
        // These four cases are testing "the same shape of thing" (invalid
        // constructor input => exception) with different inputs. A Theory
        // keeps that intent visible as a single table of cases rather than
        // four near-duplicate methods that differ by one line each — easier
        // to scan, and adding a fifth invalid case later is a one-line diff.
        Assert.ThrowsAny<ArgumentException>(() =>
            new Product(sku, name, (decimal)price, quantity));
    }

    [Fact]
    public void ReserveStock_WithSufficientQuantity_ReducesQuantityOnHand()
    {
        var product = new Product("SKU-001", "Widget", 9.99m, 100);

        product.ReserveStock(30);

        Assert.Equal(70, product.QuantityOnHand);
    }

    [Fact]
    public void ReserveStock_ExceedingQuantityOnHand_ThrowsInvalidOperationException()
    {
        var product = new Product("SKU-001", "Widget", 9.99m, 5);

        // WHY assert on the exception TYPE here (and use Assert.ThrowsAny
        // for the constructor tests above) rather than parsing/matching the
        // message text?
        // Message text is for humans, and can legitimately change (a typo
        // fix, a clarity improvement) without that being a real behavior
        // change worth failing a test over. The exception TYPE is the actual
        // contract: "reserving too much stock throws InvalidOperationException"
        // is the behavior other code (like ProductsController's catch block)
        // actually depends on and should be locked in by tests.
        Assert.Throws<InvalidOperationException>(() => product.ReserveStock(10));

        // And a defensive check: a failed reservation should NOT have
        // partially mutated state.
        Assert.Equal(5, product.QuantityOnHand);
    }

    [Fact]
    public void Restock_AddsToQuantityOnHand()
    {
        var product = new Product("SKU-001", "Widget", 9.99m, 10);

        product.Restock(15);

        Assert.Equal(25, product.QuantityOnHand);
    }
}
