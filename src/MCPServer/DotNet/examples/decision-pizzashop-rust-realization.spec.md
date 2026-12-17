# PizzaShop Rust and FerroUI Realization -- Decision Specification

**System:** PizzaShop (see PizzaShop.spec.md)
**Decision:** pizzashop-rust-realization
**Origin:** An alternative realization of PizzaShop is requested in Rust with a FerroUI client, while the specification names .NET 10, ASP.NET, EF Core, PostgreSQL, and Blazor WebAssembly.
**Status:** Proposed

## Tracking

| Field | Value |
|---|---|
| Created | 2026-12-17 |
| State | Draft |
| Reviewed | |
| Approved | |
| Executed | |
| Verified | |
| Dependencies | PizzaShop.spec.md, PizzaShop.Domain.spec.md, PizzaShop.Shared.spec.md, PizzaShop.Api.spec.md, PizzaShop.Client.spec.md, PizzaShop.Infrastructure.spec.md |

## Conflict

The PizzaShop collection fixes both behavior and technology. This decision
keeps the behavior (entities, invariants, contracts, topology, pages, and
visualizations) and records an alternative technology realization at
`experiments/pizzashop-ferroui`. It does not change the .NET realization the
base specification describes, and it does not amend any existing document.

| Finding | Spec says | Alternative realization does |
|---|---|---|
| Target | `net10.0` for every component | Rust 1.96 workspace; one crate per module |
| API host | ASP.NET Web API | axum HTTP server on `http://localhost:5100` |
| Persistence | EF Core with PostgreSQL | SQLite through `rusqlite` with the bundled engine |
| Client | Blazor WebAssembly with Tailwind | FerroUI desktop window, Vello CPU renderer; no browser target |
| Payment | Stripe in production; PayGate in dev/test | In-process simulated PayGate adapter |
| Email | SendGrid in production; SendGate in dev/test | Notification outbox table; no delivery |
| Client tests | bUnit | Rust unit tests of client state and API mapping |
| Size pricing | "scaled by pizza size", factors unspecified | Explicit factors, see below |
| HTTP routes | Not specified (API and Shared open items) | Concrete routes, see below |
| Admin identity | `ManageMenu requires Admin`, mechanism unspecified | Request header set by a client Admin mode toggle |

## Options

### Option A: Single-process desktop application

Port the domain and render the seven pages in one FerroUI window with an
in-process repository. Least effort. Loses the API boundary, the Shared DTO
seam, and the `deny PizzaShop.Client -> PizzaShop.Domain` rule, which cannot
be honored in one process without an internal boundary that nothing enforces.

### Option B: Client and server in Rust

Keep the five-module structure: Domain, Shared, Infrastructure, Api, and
Client as separate crates, with the client talking to the API over HTTP using
Shared DTOs only. Preserves the topology and the stateless API constraint.
More work than Option A.

### Option C: Domain only

Port and test the domain without hosts. Defers every page and visualization.

## Recommendation

Option B. Crate dependencies enforce the root topology at compile time:
`client` depends only on `shared`; `shared` depends on no PizzaShop crate;
`domain` depends on no PizzaShop crate; `infrastructure` depends on `domain`;
`api` depends on `domain`, `infrastructure`, and `shared`.

The client is a desktop window, not a web client. This departs from the
Blazor WebAssembly host that PizzaShop.Client.spec.md names, and it is
chosen deliberately. FerroUI can target the browser (`wasm32-unknown-emscripten`
with a WebGL 2 or 2D canvas), but that needs a pinned Emscripten, Rust 1.99,
and `wasm-bindgen` toolchain that is not installed and whose setup script is
verified only on Linux. A browser build would also replace the blocking HTTP
client with asynchronous `fetch`. The pages, cart, and chart geometry
do not depend on the host, so a later browser realization would reuse them
and would need its own decision spec.

SQLite replaces PostgreSQL because no PostgreSQL server or running container
is available in the target environment. The `OrderRepository` contract is
technology-neutral, so the substitution stays behind the domain boundary, as
`OrderRepositoryAdapter` requires.

## Resolution

### Crate mapping

| Spec component | Crate | Path |
|---|---|---|
| PizzaShop.Domain | `pizzashop-domain` | `experiments/pizzashop-ferroui/domain` |
| PizzaShop.Shared | `pizzashop-shared` | `experiments/pizzashop-ferroui/shared` |
| PizzaShop.Infrastructure | `pizzashop-infrastructure` | `experiments/pizzashop-ferroui/infrastructure` |
| PizzaShop.Api | `pizzashop-api` | `experiments/pizzashop-ferroui/api` |
| PizzaShop.Client | `pizzashop-client` | `experiments/pizzashop-ferroui/client` |
| *.Tests | `#[cfg(test)]` modules in each crate | same paths |

### Pricing assumption

Money is held as integer cents, satisfying the `basePrice` rationale that
price arithmetic avoids floating-point rounding.

- Custom pizza item price: `round((basePrice + sum(selected topping prices)) * sizeFactor)`.
- Specialty pizza item price: `round(basePrice * sizeFactor)`. Recipe toppings are included in the base price and cannot be changed.
- Size factors: Small 0.80, Medium 1.00, Large 1.25, ExtraLarge 1.60.
- Line total: `itemPrice * quantity`. Order total: the sum of line totals.
- The API computes every price. Client totals are quotes from the API.

### Admin mode

Admin routes require the header `X-PizzaShop-Admin: true`. The client sends
it while its Admin mode toggle is on. This is a local development affordance,
not authentication.

### HTTP routes

| Method | Route | Purpose |
|---|---|---|
| GET | `/health` | `ApiHost` health check |
| GET | `/api/menu?size=&crust=&category=` | BrowseMenu: available pizzas grouped as specialty and custom, plus available toppings |
| GET | `/api/pizzas/{id}` | One available pizza |
| POST | `/api/quote` | Item price for a size, crust, topping, and quantity selection |
| POST | `/api/orders` | PlaceOrder followed by ProcessPayment |
| GET | `/api/orders/{id}` | Order tracking |
| POST | `/api/orders/{id}/cancel` | CancelOrder |
| GET | `/api/admin/orders?status=` | Admin order list |
| POST | `/api/admin/orders/{id}/advance` | UpdateOrderStatus |
| GET | `/api/admin/analytics/volume?from=&to=` | OrderVolumeChart data |
| GET | `/api/admin/analytics/revenue?from=&to=` | RevenueBreakdownChart data |
| GET | `/api/admin/menu` | All pizzas, including disabled ones |
| POST | `/api/admin/menu/pizzas` | ManageMenu: add |
| PUT | `/api/admin/menu/pizzas/{id}` | ManageMenu: update |
| POST | `/api/admin/menu/pizzas/{id}/disable` | ManageMenu: disable |
| PUT | `/api/admin/paygate` | Select the simulated PayGate mode |
| GET | `/api/admin/paygate` | Read the simulated PayGate mode |

Errors return `{ "error": "..." }` with 400 for validation, 403 without the
admin header, 404 for unknown resources, and 409 for invalid lifecycle
transitions.

### Interpretations

- PlaceOrder and ProcessPayment run in one request: the order is saved as
  Pending (assigning its identifier), payment is attempted, and the saved
  result is Confirmed or Cancelled with the gateway error as the reason.
- CancelOrder of a Confirmed order requests a refund from the gateway before
  cancelling.
- The lifecycle sequence is Pending, Confirmed, Preparing, Baking, Ready,
  OutForDelivery, Delivered. UpdateOrderStatus advances one step; it never
  advances Pending, because only payment confirms an order.
- BrowseMenu size and crust filters match a pizza's default size and crust.
  The topping category filter keeps custom pizzas, keeps specialty pizzas
  whose recipe contains that category, and narrows the topping list.
- Analytics exclude cancelled orders and group by the UTC date of
  `createdAt`.
- The simulated PayGate supports `Stub` (always succeeds) and `FaultInject`
  (fails with `card_declined`), mirroring PayGate's `BehaviorMode`.

```spec
constraint RustTopologyByCrates {
    scope: [PizzaShop.Domain, PizzaShop.Shared, PizzaShop.Infrastructure,
            PizzaShop.Api, PizzaShop.Client];
    rule: "Each module is a separate crate whose Cargo dependencies are a
           subset of the allow rules in PizzaShop.spec.md topology
           Dependencies. The client crate depends on no PizzaShop crate
           other than the shared crate.";

    rationale {
        context "The Rust realization must keep the topology that the .NET
                 realization enforces with project references.";
        decision "Cargo crate boundaries enforce the topology at compile
                  time.";
        consequence "A denied reference fails to compile rather than relying
                     on review.";
    }
}

constraint RustServerAuthoritativePricing {
    scope: [PizzaShop.Api, PizzaShop.Client];
    rule: "Item prices and order totals are computed only by the domain
           crate behind the API. The client displays API quotes and never
           computes a price.";

    rationale "Pricing is domain logic and the client may not depend on the
               domain crate.";
}
```

## Consequences

- Infrastructure obligations that name PostgreSQL migrations, PayGate over
  HTTP, and SendGate are not met by this realization. Its conformance tests
  cover the `OrderRepository` guarantees against SQLite instead.
- The .NET realization, if built later, is unaffected; this decision applies
  only to `experiments/pizzashop-ferroui`.
