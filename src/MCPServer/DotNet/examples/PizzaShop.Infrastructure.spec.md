# PizzaShop Infrastructure Module Specification

## Tracking

| Field | Value |
|---|---|
| Created | 2026-12-17 |
| State | Draft |
| Reviewed | |
| Approved | |
| Executed | |
| Verified | |
| Dependencies | PizzaShop.spec.md, PizzaShop.Domain.spec.md |

This module specification defines the persistence and external-service
adapters owned by `PizzaShop.Infrastructure`. The system specification owns
module wiring, the allowed project-reference graph, consumed package
inventory, deployment, and system-wide gates. The Domain module specification
is the sole authority for the `IOrderRepository` contract; this document
references it and defines adapter verification obligations without copying
its guarantees. Stripe and SendGrid production integrations, and the PayGate
and SendGate test substitutions, follow the external-system relationships in
the root specification.

## Module Declaration

```spec
system PizzaShop {
    target: "net10.0";
    responsibility: "Online pizza ordering system. This document specifies
                     the PizzaShop.Infrastructure persistence and external
                     service adapters.";

    authored component PizzaShop.Infrastructure {
        kind: library;
        path: "src/PizzaShop.Infrastructure";
        status: new;
        responsibility: "Production adapters implementing the
                         Domain-owned IOrderRepository contract and
                         integrating with payment and email services.";
    }

    authored component PizzaShop.Infrastructure.Tests {
        kind: tests;
        path: "tests/PizzaShop.Infrastructure.Tests";
        status: new;
        responsibility: "PostgreSQL persistence conformance and test-harness
                         integration tests for PizzaShop.Infrastructure and
                         the Domain-owned IOrderRepository contract.";
    }
}
```

## Domain Contract Reference

The adapter implements
[`OrderRepository`](PizzaShop.Domain.spec.md#order-repository-boundary), whose
C# interface is `PizzaShop.Domain.Repositories.IOrderRepository`. The interface
and its behavior are defined only in `PizzaShop.Domain.spec.md`. This document
does not redefine its method signatures or guarantees.

The system topology in `PizzaShop.spec.md` permits
`PizzaShop.Infrastructure -> PizzaShop.Domain` and denies the reverse
dependency. The implementation uses Entity Framework Core and the PostgreSQL
provider already listed in the system specification's consumed components and
package policy.

## Adapter Constraints

```spec
constraint OrderRepositoryAdapter {
    scope: [PizzaShop.Infrastructure];
    rule: "Implements PizzaShop.Domain.Repositories.IOrderRepository
           without changing the OrderRepository contract.";

    rationale "Persistence technology is an adapter behind the domain-owned
               contract. A provider change must not require changes to the
               domain project.";
}

constraint OrderAggregateAtomicity {
    scope: [PizzaShop.Infrastructure];
    rule: "Saving an Order and its OrderItems is atomic. A failed save does
           not leave a partially persisted aggregate.";

    rationale "Order and item data form one aggregate and must not become
               inconsistent when persistence fails.";
}

constraint PersistenceTechnologyBoundary {
    scope: [PizzaShop.Infrastructure];
    rule: "Entity Framework Core DbContext is the sole data access mechanism.
           Raw SQL is used only in database migrations. External service
           calls are isolated behind interfaces defined in PizzaShop.Domain.";

    rationale "The system standardizes on EF Core for persistence and keeps
               infrastructure access behind domain-owned interfaces.";
}
```

## Verification Obligations

`PizzaShop.Infrastructure.Tests` is owned by this module specification and is
included in the root system inventory, solution, topology, package policy and
test phase. It hosts persistence conformance tests against a real PostgreSQL
instance and integration tests for the payment and email adapters using
PayGate and SendGate in dev/test environments. It verifies every
`OrderRepository` guarantee from the Domain module spec and the external
behavior required by the root system contracts.

| Test obligation | Required evidence |
|---|---|
| `SaveAsync_NewOrder_PersistsAggregate` | Save an order with multiple items, reload it, and verify all persisted fields and items. |
| `SaveAsync_NewOrder_AssignsUniqueIdentifier` | Two new orders receive distinct positive identifiers. |
| `GetByIdAsync_UnknownIdentifier_ReturnsNull` | Lookup of an absent identifier returns null. |
| `SaveAsync_Failure_RollsBackAggregate` | A failed write leaves neither a partial order nor partial items. |
| `SaveAsync_AfterRestart_PreservesAggregate` | A fresh context/process can reload the same order and items. |
| `Migrations_EmptyDatabase_CreatesSchema` | Applying migrations to an empty PostgreSQL database creates the required schema. |
| Payment adapter behavior | PayGate-backed tests verify the payment outcomes required by the root `ProcessPayment` and `CancelOrder` contracts without contacting Stripe. |
| Email adapter behavior | SendGate-backed tests verify the order and status notifications required by the root system workflows without delivering real email. |

The conformance tests exercise the production adapter, not an in-memory
substitute. The test environment must use a disposable PostgreSQL instance and
must not use production credentials or data.

## Open Items

- These obligations are unverified until the adapters and their database and
  service-integration tests exist.
- The Domain module must define the payment and email abstractions consumed by
  these adapters before their interface names and method-level contracts can
  be specified.
