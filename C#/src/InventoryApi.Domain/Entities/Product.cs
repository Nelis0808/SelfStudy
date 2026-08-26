namespace InventoryApi.Domain.Entities;

// WHY a "Domain" project at all?
// In professional C# codebases you'll very often see the codebase split into
// layers (Domain / Application / Infrastructure / Api). The Domain layer holds
// the core business objects and rules, and *nothing else*. It doesn't reference
// Entity Framework, ASP.NET, or any other framework. This is sometimes called
// "Clean Architecture" or "Onion Architecture".
//
// The payoff: your core business rules don't rot when you swap out a database,
// a web framework, or a UI. You could reuse this Domain project in a console
// app, a background worker, or a totally different API with zero changes.
//
// The cost: more files/projects, more indirection. For a tiny CRUD app this is
// overkill. It earns its keep once a codebase has real business logic and is
// expected to live for years and be touched by many developers.
public class Product
{
    // WHY a private setter + constructor instead of public auto-properties?
    // This is "encapsulation over convenience." If every property has a public
    // setter, ANY code anywhere can put the object into an invalid state
    // (e.g. negative stock, empty name) and the compiler won't stop them.
    // By forcing construction/mutation through methods, the class can enforce
    // its own invariants ("a Product always has a non-empty name") in one place.
    public Guid Id { get; private set; }
    public string Sku { get; private set; }
    public string Name { get; private set; }
    public decimal UnitPrice { get; private set; }
    public int QuantityOnHand { get; private set; }

    // WHY a private parameterless constructor?
    // Entity Framework Core needs *some* way to materialize objects from the
    // database without necessarily calling your "real" constructor. EF Core 6+
    // can use private constructors for this, which lets us keep the public API
    // strict (no "new Product()" from application code) while still letting
    // the ORM do its job. This is a common compromise: purists dislike giving
    // the ORM any special access, but rewriting your whole persistence strategy
    // to avoid it usually isn't worth it professionally.
    private Product() { }

    // WHY validate in the constructor rather than trusting callers?
    // Because "trust the caller" is how you end up with a database full of
    // products that have negative prices six months later. Validating at the
    // one true entry point means every Product that exists anywhere in memory
    // is guaranteed valid the moment it's created. Callers get fast, clear
    // feedback (an exception) instead of a confusing failure days later.
    public Product(string sku, string name, decimal unitPrice, int initialQuantity)
    {
        if (string.IsNullOrWhiteSpace(sku))
            throw new ArgumentException("SKU is required.", nameof(sku));
        if (string.IsNullOrWhiteSpace(name))
            throw new ArgumentException("Name is required.", nameof(name));
        if (unitPrice < 0)
            throw new ArgumentOutOfRangeException(nameof(unitPrice), "Price cannot be negative.");
        if (initialQuantity < 0)
            throw new ArgumentOutOfRangeException(nameof(initialQuantity), "Quantity cannot be negative.");

        // WHY Guid.NewGuid() here instead of letting the database assign an
        // int identity column?
        // Assigning the ID in the domain (rather than waiting for the DB to
        // hand one back after INSERT) means a brand-new, unsaved Product
        // already has a real, permanent identity. That matters if you need to
        // reference it (e.g. queue a message about it, log it) before it's
        // been persisted. The tradeoff is GUIDs are bigger than ints and can
        // fragment certain database index types — a well-known, debated
        // tradeoff you'll see argued about in real teams.
        Id = Guid.NewGuid();
        Sku = sku;
        Name = name;
        UnitPrice = unitPrice;
        QuantityOnHand = initialQuantity;
    }

    // WHY a method like this instead of "product.QuantityOnHand -= amount"
    // from calling code?
    // Because "reduce stock" is a business operation with a business rule
    // attached to it (you can't go below zero, and a reservation of a
    // discontinued/zero-priced item might mean something is wrong upstream).
    // Putting the rule here means it's enforced EVERYWHERE this entity is
    // used — a web API, a batch import job, a test — instead of relying on
    // every call site to remember to check first. This pattern is often
    // called a "rich domain model" as opposed to an "anemic" one where
    // entities are just property bags and all logic lives in services.
    public void ReserveStock(int quantity)
    {
        if (quantity <= 0)
            throw new ArgumentOutOfRangeException(nameof(quantity), "Reservation quantity must be positive.");
        if (quantity > QuantityOnHand)
            throw new InvalidOperationException(
                $"Cannot reserve {quantity} units of '{Sku}'; only {QuantityOnHand} on hand.");

        QuantityOnHand -= quantity;
    }

    public void Restock(int quantity)
    {
        if (quantity <= 0)
            throw new ArgumentOutOfRangeException(nameof(quantity), "Restock quantity must be positive.");

        QuantityOnHand += quantity;
    }
}
