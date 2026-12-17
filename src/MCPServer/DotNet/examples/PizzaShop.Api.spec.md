# PizzaShop API Module Specification

## Tracking

| Field | Value |
|---|---|
| Created | 2026-12-17 |
| State | Draft |
| Reviewed | |
| Approved | |
| Executed | |
| Verified | |
| Dependencies | PizzaShop.spec.md, PizzaShop.Domain.spec.md, PizzaShop.Infrastructure.spec.md, PizzaShop.Shared.spec.md |

This specification owns the API host boundary and its statelessness
requirements. PizzaShop's cross-module business operations and expected
outcomes remain authoritative in the root system specification. The API
consumes those operations and exposes them to the Shared DTO boundary.

## Module Declaration

```spec
system PizzaShop {
    target: "net10.0";
    responsibility: "Online pizza ordering system. This document specifies
                     the PizzaShop.Api host boundary.";

    authored component PizzaShop.Api {
        kind: "api-host";
        path: "src/PizzaShop.Api";
        status: new;
        responsibility: "ASP.NET Web API host. Exposes REST endpoints for
                         menu browsing, order placement, payment processing,
                         and admin operations. Wires dependency injection.";
    }
}
```

## System Contract Boundary

The API is the host for the order and menu operations in
[`PizzaShop.spec.md`](PizzaShop.spec.md#contracts): `PlaceOrder`,
`ProcessPayment`, `CancelOrder`, `UpdateOrderStatus`, `BrowseMenu`, and
`ManageMenu`. Those contracts are declared only in the root spec because they
describe outcomes across the API, Domain, Infrastructure, Shared and Client
modules.

The API references `PizzaShop.Domain`, `PizzaShop.Infrastructure`, and
`PizzaShop.Shared` as permitted by the root topology. Its public request and
response models are defined by
[`PizzaShop.Shared.spec.md`](PizzaShop.Shared.spec.md).

## Constraints

```spec
constraint ApiStateless {
    scope: [PizzaShop.Api];
    rule: "API controllers are stateless. No static mutable fields, no
           in-memory caches, no session state. All state lives in the
           database or in scoped DI services.";

    rationale "Stateless API instances enable horizontal scaling behind
               a load balancer without sticky sessions.";
}
```

## Verification Obligations

| Test obligation | Required evidence |
|---|---|
| Health endpoint | The root `ApiHost` phase health check succeeds at `http://localhost:5100/health`. |
| Order workflows | Root system integration checks exercise API workflows using Domain and Infrastructure implementations. |
| DTO boundary | API request and response types use PizzaShop.Shared DTOs and do not expose Domain entities. |
| Stateless behavior | API tests verify requests do not rely on process-local mutable state or session affinity. |
| Dependency injection | The API composition root resolves the Infrastructure adapters and Domain services required by the system workflows. |

Exact HTTP methods, paths, status codes, authentication requirements, and
field-level request and response schemas are not specified by the current
system requirements. They must be added before implementation requires those
decisions.

## Open Items

- Define concrete HTTP routes and error responses when endpoint-level
  requirements are approved.
- The current system has no dedicated API test project. System integration
  gates remain in the root specification.
