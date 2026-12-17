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

This module specification owns the PizzaShop domain model, its business
invariants, the order repository contract, and the Domain test obligations.
The root system specification owns cross-module workflows and dependency
direction. `PizzaShop.Infrastructure` implements the repository seam defined
here.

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
        responsibility: "Owns the pizza, customer and order domain model,
                         business invariants, domain services, and the
                         IOrderRepository contract.";
    }

    authored component PizzaShop.Domain.Tests {
        kind: tests;
        path: "tests/PizzaShop.Domain.Tests";
        status: new;
        responsibility: "Unit tests for PizzaShop.Domain entity invariants,
                         pricing, order lifecycle behavior and the
                         IOrderRepository contract using a test adapter.";
    }
}
```

## Data Specification

### Enums

The domain uses four enums to constrain status values, pizza configuration
options, and topping classification.

```spec
enum OrderStatus {
    Pending: "Order created but not yet confirmed",
    Confirmed: "Payment received, order queued for preparation",
    Preparing: "Kitchen staff are assembling the pizza",
    Baking: "Pizza is in the oven",
    Ready: "Pizza is boxed and awaiting pickup or delivery",
    OutForDelivery: "Driver has left with the order",
    Delivered: "Customer has received the order",
    Cancelled: "Order was cancelled before preparation"
}

enum PizzaSize {
    Small: "10 inch, serves 1",
    Medium: "12 inch, serves 2",
    Large: "14 inch, serves 3",
    ExtraLarge: "18 inch, serves 4"
}

enum CrustType {
    Thin: "Crispy thin crust",
    Classic: "Traditional hand-tossed",
    ThickCrust: "Deep dish style",
    Stuffed: "Cheese-stuffed crust"
}

enum ToppingCategory {
    Meat: "Animal protein toppings",
    Vegetable: "Plant-based toppings",
    Cheese: "Additional cheese varieties",
    Sauce: "Sauce drizzles and bases"
}
```

### Entities

The domain model centers on orders that reference pizzas and toppings.
Customers can be guests with minimal information or registered users
with saved addresses.

```spec
entity Customer {
    id: int;
    email: string @pattern("^[\\w.-]+@[\\w.-]+\\.\\w+$")
                  @confidence(high);
    name: string;
    phone: string? @reason("Optional because guest checkout requires
                            only an email address.");
    addresses: Address[];

    invariant "email required": email != "";
    invariant "name required": name != "";
}

entity Address {
    id: int;
    street: string;
    city: string;
    state: string;
    zipCode: string @pattern("^\\d{5}(-\\d{4})?$");

    invariant "street required": street != "";
    invariant "city required": city != "";
    invariant "zip format": zipCode != "";
}

entity Pizza {
    id: int;
    name: string @confidence(high);
    description: string;
    basePrice: double @range(5.99..49.99) @confidence(medium);
    size: PizzaSize @default(Medium);
    crust: CrustType @default(Classic);
    isAvailable: bool @default(true);

    invariant "name required": name != "";
    invariant "positive price": basePrice > 0;

    rationale "basePrice" {
        context "Each pizza has a base price before topping surcharges.
                 The final item price is base plus the sum of selected
                 topping prices, scaled by pizza size.";
        decision "Price is a double rather than a decimal type because
                  SpecLang uses double as its numeric type. The
                  implementation maps this to decimal in C#.";
        consequence "All price arithmetic in the domain service uses
                     decimal to avoid floating-point rounding issues.";
    }
}

entity Topping {
    id: int;
    name: string;
    price: double @range(0.50..4.99);
    category: ToppingCategory;
    isAvailable: bool @default(true);

    invariant "name required": name != "";
    invariant "positive price": price > 0;
}

entity OrderItem {
    id: int;
    pizzaId: int;
    size: PizzaSize;
    crust: CrustType;
    toppings: Topping[];
    quantity: int @range(1..20) @default(1);
    itemPrice: double;

    invariant "valid quantity": quantity >= 1;
    invariant "positive price": itemPrice > 0;
    invariant "pizza reference": pizzaId > 0;
}

entity Order {
    id: int;
    customerId: int;
    items: OrderItem[];
    status: OrderStatus @default(Pending);
    totalPrice: double;
    deliveryAddress: Address;
    createdAt: string;
    completedAt: string?;
    cancellationReason: string?;

    invariant "has items": count(items) >= 1;
    invariant "positive total": totalPrice > 0;
    invariant "customer reference": customerId > 0;
    invariant "delivered has timestamp":
        status == Delivered implies completedAt != null;
    invariant "cancelled has reason":
        status == Cancelled implies cancellationReason != null;

    rationale "status lifecycle" {
        context "Orders move through a fixed set of states from
                 Pending to Delivered or Cancelled.";
        decision "OrderStatus enum enforces the allowed values.
                  The domain service validates that transitions
                  follow the allowed sequence.";
        consequence "Invalid transitions (e.g., Delivered to Preparing)
                     are rejected by the domain service before
                     reaching the database.";
    }
}
```

### Refinements

Specialty pizzas are pre-configured recipes with fixed toppings.
Customers can still adjust the size and crust, but the topping list
is predetermined.

```spec
refines Pizza as SpecialtyPizza {
    recipeToppings: Topping[];
    isSignature: bool @default(false);

    invariant "has recipe": count(recipeToppings) >= 2;
    invariant "signature requires four":
        isSignature == true implies count(recipeToppings) >= 4;
}
```

## Order Repository Boundary

`Order` and `OrderItem` are defined in the preceding Data Specification
section. The repository contract allows the domain to persist and retrieve
that aggregate without depending on Entity Framework, PostgreSQL, or another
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
| Entity invariants | Tests reject invalid values for every invariant declared in the Data Specification. |
| Price calculation | Domain tests verify base prices, topping surcharges and size scaling as declared for `Pizza.basePrice`. |
| Order lifecycle | Domain tests reject invalid status transitions and enforce the declared completion and cancellation requirements. |

The production adapter's persistence conformance tests are specified in
[`PizzaShop.Infrastructure.spec.md`](PizzaShop.Infrastructure.spec.md).

## Open Items

- The interface shape and behavioral guarantees remain a design contract;
  source conformance has not been verified.
- Cross-module order, payment and menu workflows remain in
  `PizzaShop.spec.md`; this module owns the data and persistence contract they
  use.
