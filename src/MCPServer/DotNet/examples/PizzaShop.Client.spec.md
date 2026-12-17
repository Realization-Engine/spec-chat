# PizzaShop Client Module Specification

## Tracking

| Field | Value |
|---|---|
| Created | 2026-12-17 |
| State | Draft |
| Reviewed | |
| Approved | |
| Executed | |
| Verified | |
| Dependencies | PizzaShop.spec.md, PizzaShop.Domain.spec.md, PizzaShop.Shared.spec.md |

This specification owns the Blazor WebAssembly UI: its pages,
visualizations, and component-test obligations. Cross-module customer and
admin workflows remain in the root system specification. The Client renders
Domain concepts through the Shared network contract and communicates with the
API over HTTP/JSON.

## Module Declaration

```spec
system PizzaShop {
    target: "net10.0";
    responsibility: "Online pizza ordering system. This document specifies
                     the PizzaShop.Client experience.";

    authored component PizzaShop.Client {
        kind: "blazor-wasm-host";
        path: "src/PizzaShop.Client";
        status: new;
        responsibility: "Blazor WebAssembly frontend. Renders the menu,
                         pizza builder, cart, checkout flow, order tracking,
                         and admin dashboard. Communicates with the API
                         via HttpClient.";
    }

    authored component PizzaShop.Client.Tests {
        kind: tests;
        path: "tests/PizzaShop.Client.Tests";
        status: new;
        responsibility: "Component tests for PizzaShop.Client. Verifies
                         Blazor component rendering and interaction using
                         bUnit.";
    }
}
```

The page and visualization declarations below are moved from the root
specification without changing their routes, concepts or behavior. Domain
concepts are defined in
[`PizzaShop.Domain.spec.md`](PizzaShop.Domain.spec.md#data-specification).
The root system specification owns the dependency topology and the workflows
that span Client, API, Domain and Infrastructure.

## Client Design

## Design

### Pages

The Blazor client is organized into customer-facing ordering pages and
admin management pages. Each page maps to a route and references the
domain concepts it renders.

```spec
page MenuPage {
    host: PizzaShop.Client;
    route: "/menu";
    concepts: [Pizza, Topping, PizzaSize, CrustType, SpecialtyPizza];
    role: "Displays available pizzas with filtering by size, crust,
           and topping category. Specialty pizzas are featured at the
           top of the page.";
    cross_links: [PizzaBuilderPage, CartPage];
}

page PizzaBuilderPage {
    host: PizzaShop.Client;
    route: "/pizza/{id}";
    concepts: [Pizza, Topping, PizzaSize, CrustType, ToppingCategory];
    role: "Interactive pizza customizer where the customer selects
           size, crust, and toppings. Displays a running price total
           that updates as selections change.";
    cross_links: [MenuPage, CartPage];
}

page CartPage {
    host: PizzaShop.Client;
    route: "/cart";
    concepts: [OrderItem, Pizza, Topping];
    role: "Shows all items in the current cart with quantities, per-item
           prices, and an order total. Items can be edited or removed.";
    cross_links: [MenuPage, PizzaBuilderPage, CheckoutPage];
}

page CheckoutPage {
    host: PizzaShop.Client;
    route: "/checkout";
    concepts: [Order, Customer, Address];
    role: "Collects delivery address and payment information. Submits
           the order and displays the confirmation on success.";
    cross_links: [CartPage, OrderTrackingPage];
}

page OrderTrackingPage {
    host: PizzaShop.Client;
    route: "/orders/{id}";
    concepts: [Order, OrderStatus];
    role: "Displays the current status of an order with a visual
           progress indicator showing each lifecycle stage.";
    cross_links: [MenuPage];
}

page AdminDashboardPage {
    host: PizzaShop.Client;
    route: "/admin";
    concepts: [Order, Pizza, OrderStatus];
    role: "Sales analytics dashboard showing order volume over time,
           revenue breakdown by pizza, and popular topping combinations.";
    cross_links: [AdminOrdersPage];

    rationale {
        context "The restaurant owner needs visibility into sales
                 trends without querying the database directly.";
        decision "A dedicated admin dashboard with chart visualizations
                  driven by aggregated order data.";
        consequence "The API exposes analytics endpoints that return
                     pre-aggregated data. No raw order dumps are sent
                     to the client.";
    }
}

page AdminOrdersPage {
    host: PizzaShop.Client;
    route: "/admin/orders";
    concepts: [Order, OrderStatus, Customer];
    role: "Lists all orders with filtering by status. Admin can advance
           an order to the next status or cancel pending orders.";
    cross_links: [AdminDashboardPage];
}
```

### Visualizations

The admin dashboard includes two chart visualizations for sales analytics.

```spec
visualization OrderVolumeChart {
    page: AdminDashboardPage;
    component: PizzaShop.Client;

    parameters {
        volume: Order.CountByDate;
    }

    sliders: [startDate, endDate];

    rationale "Bar chart showing daily order counts over a selectable
               date range. Helps identify peak ordering days and
               seasonal trends.";
}

visualization RevenueBreakdownChart {
    page: AdminDashboardPage;
    component: PizzaShop.Client;

    parameters {
        revenue: Order.RevenueByPizza;
    }

    sliders: [startDate, endDate];

    rationale "Pie chart showing revenue share per pizza type over
               a selectable date range. Informs menu pricing and
               promotion decisions.";
}
```

## Verification Obligations

`PizzaShop.Client.Tests` uses bUnit to verify rendering and interaction for
the pages and widgets defined above. The root `Testing` phase retains the
system-level gate of at least 15 passing Client tests.

| Test obligation | Required evidence |
|---|---|
| Menu and pizza builder | Render menu filters and verify selected size, crust, and toppings update the displayed price. |
| Cart and checkout | Verify cart item edits and removals, delivery-address entry, and order submission through Shared DTOs. |
| Order tracking | Render each supported order status and its progress indicator. |
| Admin pages | Render order filters, status updates, analytics charts, and accessible navigation. |
| Network boundary | Client calls the API through HTTP/JSON and references Shared DTOs, never Domain or Infrastructure. |
| Tailwind build | The root `ClientShell` phase builds the production stylesheet. |

## Open Items

- The exact API routes and JSON schemas remain open in the API and Shared
  module specifications.
