namespace InventoryApi.Application.DTOs;

// WHY have separate DTOs (Data Transfer Objects) instead of just returning
// the Product entity from the API?
//
// 1. Decoupling: if you change how Product is modeled internally (e.g. split
//    "Name" into "Name" + "Description"), you don't want that to silently
//    change your public API's JSON shape and break every client overnight.
//    DTOs are the "contract" with the outside world; entities are internal.
//
// 2. Security: entities can carry fields you never want serialized to a
//    client (internal notes, soft-delete flags, audit columns). Returning
//    the entity directly means you have to remember to [JsonIgnore] every
//    sensitive field, forever, on every entity. A DTO is opt-in by nature —
//    you only put in it what you deliberately choose to expose.
//
// 3. Shape mismatch: what a client needs to CREATE something (no Id yet,
//    since it doesn't exist) is different from what they get back when
//    READING something (must have an Id). One class trying to serve both
//    purposes usually ends up with awkward nullable Id fields and comments
//    like "// null when creating".
//
// The tradeoff: more classes, and manual (or AutoMapper-assisted) mapping
// code between DTOs and entities. For very small internal tools some teams
// skip this. For any public-facing or long-lived API, it's close to a
// professional standard.

// WHY a C# "record" instead of a "class" for DTOs?
// Records give you value-based equality and a concise init-only syntax for
// free, which fits DTOs well: they're just data, not "you," and we mostly
// build-then-return them.  We are not going to mutate this once its created,
// so init-only properties documenting that.
public record ProductResponse(
    Guid Id,
    string Sku,
    string Name,
    decimal UnitPrice,
    int QuantityOnHand);

// WHY a *different* type for the "create" request than for the response?
// A create request has no Id (the server assigns it) and no QuantityOnHand
// concept yet in the same sense. Modeling this as its own type makes invalid
// states unrepresentable — a client literally cannot send an Id when
// creating a product, because the DTO has no field for one.
public record CreateProductRequest(
    string Sku,
    string Name,
    decimal UnitPrice,
    int InitialQuantity);

public record RestockRequest(int Quantity);

public record ReserveStockRequest(int Quantity);
