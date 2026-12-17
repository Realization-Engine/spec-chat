# PizzaShop Domain Module Specification

## Tracking

| Field | Value |
|---|---|
| Created | 2026-12-17 |
| State | Draft |
| Reviewed | |
| Approved | |
| Executed | |
| Verified | |
| Dependencies | PizzaShop.spec.md |

This module specification sharpens one boundary in the PizzaShop system: the
order repository contract owned by `PizzaShop.Domain`. The system specification
remains authoritative for the `Order` and `OrderItem` entities, domain
operations, and system-wide dependency direction. This document is the single
source of truth for the repository seam consumed by
`PizzaShop.Infrastructure`.

The interface shape below is a design contract, not generated code. Both a
test implementation and the production adapter must satisfy the same behavior.

## Module Declaration

```spec
system PizzaShop {
    target: "net10.0";
    responsibility: "Online pizza ordering system. This document specifies
                     the PizzaShop.Domain order persistence boundary.";

    authored component PizzaShop.Domain {
        kind: library;
        path: "src/PizzaShop.Domain";
        status: new;
        responsibility: "Domain model and business rules. Owns the
                         IOrderRepository contract declared in this module
                         specification.";
    }
}
```

## Order Repository Boundary

`Order` and `OrderItem` are defined in
[`PizzaShop.spec.md`](PizzaShop.spec.md#entities). This module owns the
repository contract that allows the domain to persist and retrieve that
aggregate without depending on Entity Framework, PostgreSQL, or another
storage implementation.

The C# interface shape is:

```csharp
namespace PizzaShop.Domain.Repositories;

public interface IOrderRepository
{
    Task<Order> SaveAsync(Order order, CancellationToken cancellationToken);
    Task<Order?> GetByIdAsync(int id, CancellationToken cancellationToken);
}
```

```spec
contract OrderRepository {
    guarantees "The C# interface name is IOrderRepository in
                PizzaShop.Domain.Repositories.";
    guarantees "SaveAsync persists a new or changed Order and its complete
                OrderItem collection as one aggregate.";
    guarantees "SaveAsync assigns a positive, unique identifier to a new
                Order and returns the saved aggregate with that identifier.";
    guarantees "SaveAsync returns only after the aggregate is durably stored.";
    guarantees "GetByIdAsync returns the matching persisted Order with its
                OrderItems, or null when no Order has that identifier.";
    guarantees "A saved Order and its OrderItems remain retrievable with the
                same values after the process restarts.";
    guarantees "The interface exposes no Entity Framework, database-provider,
                HTTP, or UI-specific types.";
}
```

The contract name is `OrderRepository`; the C# symbol is `IOrderRepository`.
References to this contract use this document and anchor, for example
`PizzaShop.Domain.spec.md#order-repository-boundary`. The system topology in
`PizzaShop.spec.md` owns the permitted project-reference direction:
`PizzaShop.Infrastructure` may depend on `PizzaShop.Domain`; the reverse is
denied.

## Constraints

```spec
constraint DomainPersistenceIsolation {
    scope: [PizzaShop.Domain];
    rule: "PizzaShop.Domain defines IOrderRepository and has no references
           to Entity Framework, database providers, HttpClient, Blazor, or
           infrastructure namespaces.";

    rationale "The domain contract must remain implementable by a fake in
               unit tests and by different persistence adapters without
               changing domain behavior.";
}
```

## Verification Obligations

`PizzaShop.Domain.Tests` verifies domain behavior against a test
`IOrderRepository` implementation. It must not depend on
`PizzaShop.Infrastructure` or PostgreSQL.

| Test obligation | Required evidence |
|---|---|
| New order persistence | Saving a new order returns a positive identifier and preserves its complete item collection. |
| Order lookup | The repository returns the matching order and items, or null for an unknown identifier. |
| Stable identity | Saving distinct new orders yields distinct identifiers. |
| Domain isolation | The Domain project references no Entity Framework, provider, HTTP, or Blazor package. |

The production adapter's persistence conformance tests are specified in
[`PizzaShop.Infrastructure.spec.md`](PizzaShop.Infrastructure.spec.md).

## Open Items

- The interface is a proposed seam for the pilot. Its concrete implementation
  and behavior have not been verified against source code.
- The system specification currently owns the domain entities and order
  operation contracts. Moving those declarations into this module spec is
  outside this pilot.
