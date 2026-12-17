# PizzaShop Shared Module Specification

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

This specification owns the wire-level model shared by the API and Blazor
client. The system specification owns the overall workflows and dependency
topology. This module owns only the DTO boundary, not the domain entities or
business rules.

## Module Declaration

```spec
system PizzaShop {
    target: "net10.0";
    responsibility: "Online pizza ordering system. This document specifies
                     the PizzaShop.Shared network contract boundary.";

    authored component PizzaShop.Shared {
        kind: library;
        path: "src/PizzaShop.Shared";
        status: existing;
        responsibility: "DTOs and API contracts shared between the Blazor
                         client and Web API: request and response models,
                         validation attributes, and route constants.";
    }
}
```

## DTO Boundary

The base system specification's customer and admin workflows are defined in
[`PizzaShop.spec.md`](PizzaShop.spec.md#contracts). The shared project carries
the wire representations consumed by both hosts. It does not own those
workflows or the domain types they represent.

```spec
contract SharedDtoBoundary {
    guarantees "Shared types crossing HTTP/JSON are request or response DTOs,
                validation attributes, route constants, or enums.";
    guarantees "No PizzaShop.Domain entity is exposed directly to either host.";
    guarantees "Every DTO is suitable for JSON serialization.";
    guarantees "PizzaShop.Api and PizzaShop.Client reference PizzaShop.Shared,
                and PizzaShop.Shared references neither host nor Domain.";
}
```

## Constraints

```spec
constraint SharedDtoOnly {
    scope: [PizzaShop.Shared];
    rule: "Contains only DTOs, enums, constants, and validation attributes.
           No business logic, no service interfaces, no entity types.";

    rationale "The Shared library crosses the network boundary. Keeping it
               limited to serializable types prevents accidental coupling
               between client and server internals.";
}
```

## Verification Obligations

There is no dedicated Shared test project. Verification is split between
Client component tests and root system integration checks for API payloads.
The API test-project question remains open in the API module specification.

| Test obligation | Required evidence |
|---|---|
| DTO serialization | Client component tests round-trip shared DTOs; root system integration checks verify API JSON payload compatibility. |
| Domain isolation | Public Shared types do not reference PizzaShop.Domain entity types. |
| Host compatibility | API and Client compile against the same Shared DTO and route definitions. |

Exact field-level DTO schemas and HTTP route templates remain unspecified by
the existing system requirements; this spec does not invent them.

## Open Items

- Add field-level DTO schemas when the HTTP endpoint contract is detailed.
- Add a dedicated Shared test project only if consumer tests do not provide
  adequate coverage.
