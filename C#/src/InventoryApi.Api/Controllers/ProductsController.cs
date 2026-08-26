using InventoryApi.Application.DTOs;
using InventoryApi.Application.Services;
using Microsoft.AspNetCore.Mvc;

namespace InventoryApi.Api.Controllers;

[ApiController]
[Route("api/[controller]")]
public class ProductsController : ControllerBase
{
    private readonly ProductService _productService;

    public ProductsController(ProductService productService)
    {
        _productService = productService;
    }

    // WHY is every method here so short — basically "call the service, map
    // the result to a status code"?
    // That's deliberate, per the "thin controller" idea mentioned in
    // ProductService.cs. If you find yourself wanting to add an if/else
    // chain, a loop, or any real decision-making inside a controller action,
    // that's usually a sign the logic belongs in the Application layer
    // instead, where it can be unit tested without spinning up a web server.
    [HttpPost]
    [ProducesResponseType(typeof(ProductResponse), StatusCodes.Status201Created)]
    [ProducesResponseType(StatusCodes.Status409Conflict)]
    public async Task<ActionResult<ProductResponse>> Create(CreateProductRequest request, CancellationToken ct)
    {
        try
        {
            var result = await _productService.CreateAsync(request, ct);

            // WHY CreatedAtAction instead of just "return Ok(result)"?
            // REST convention: a successful POST that creates a resource
            // should return 201 Created, with a Location header pointing at
            // where the new resource can be fetched (GET /api/products/{id}).
            // CreatedAtAction builds that Location header for you by
            // referencing the GetById action below, rather than hand-typing
            // a URL string that could drift out of sync with the real route.
            return CreatedAtAction(nameof(GetById), new { id = result.Id }, result);
        }
        catch (InvalidOperationException ex)
        {
            // WHY catch InvalidOperationException here specifically, rather
            // than a generic catch-all?
            // We know exactly which exception ProductService.CreateAsync
            // throws for "duplicate SKU," and we want to translate THAT
            // specific, expected business error into a 409 Conflict. A
            // broad catch would risk swallowing genuinely unexpected bugs
            // (a NullReferenceException, say) and returning a misleading
            // 409 for them instead of letting them surface as 500s (which is
            // what unhandled/unexpected errors should do).
            return Conflict(new { message = ex.Message });
        }
    }

    [HttpGet("{id:guid}")]
    [ProducesResponseType(typeof(ProductResponse), StatusCodes.Status200OK)]
    [ProducesResponseType(StatusCodes.Status404NotFound)]
    public async Task<ActionResult<ProductResponse>> GetById(Guid id, CancellationToken ct)
    {
        var result = await _productService.GetByIdAsync(id, ct);
        // WHY "result is null ? NotFound() : Ok(result)" instead of throwing
        // from the service and catching here?
        // Consistent with the reasoning in ProductService: "not found" is a
        // routine, expected outcome for a lookup-by-id endpoint, not an
        // exceptional one, so we model it with a nullable return value
        // rather than exception-based control flow.
        return result is null ? NotFound() : Ok(result);
    }

    [HttpGet]
    [ProducesResponseType(typeof(IReadOnlyList<ProductResponse>), StatusCodes.Status200OK)]
    public async Task<ActionResult<IReadOnlyList<ProductResponse>>> GetAll(CancellationToken ct)
    {
        var results = await _productService.GetAllAsync(ct);
        return Ok(results);
    }

    [HttpPost("{id:guid}/reserve")]
    [ProducesResponseType(typeof(ProductResponse), StatusCodes.Status200OK)]
    [ProducesResponseType(StatusCodes.Status404NotFound)]
    [ProducesResponseType(StatusCodes.Status400BadRequest)]
    public async Task<ActionResult<ProductResponse>> ReserveStock(Guid id, ReserveStockRequest request, CancellationToken ct)
    {
        try
        {
            var result = await _productService.ReserveStockAsync(id, request, ct);
            return Ok(result);
        }
        catch (KeyNotFoundException)
        {
            return NotFound();
        }
        catch (InvalidOperationException ex)
        {
            // "Not enough stock" is a client error (they asked for something
            // that isn't possible right now) — 400, not 500. Note we're
            // deliberately returning ex.Message to the client here since
            // it's a safe, business-rule message with no sensitive internals
            // in it ("Cannot reserve 10 units of 'SKU123'; only 3 on hand.").
            // Not every exception message is safe to expose this way — this
            // is a judgment call you make per-exception-type, not a blanket
            // policy.
            return BadRequest(new { message = ex.Message });
        }
    }

    [HttpPost("{id:guid}/restock")]
    [ProducesResponseType(typeof(ProductResponse), StatusCodes.Status200OK)]
    [ProducesResponseType(StatusCodes.Status404NotFound)]
    public async Task<ActionResult<ProductResponse>> Restock(Guid id, RestockRequest request, CancellationToken ct)
    {
        try
        {
            var result = await _productService.RestockAsync(id, request, ct);
            return Ok(result);
        }
        catch (KeyNotFoundException)
        {
            return NotFound();
        }
    }
}
