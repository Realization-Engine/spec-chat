# PizzaShop -- System Specification

## Tracking

| Field | Value |
|---|---|
| Created | 2026-04-15 |
| State | Draft |
| Reviewed | |
| Approved | |
| Executed | |
| Verified | |
| Dependencies | PayGate.spec.md, SendGate.spec.md (test harness subsystems) |

This specification describes an online pizza ordering system built with ASP.NET 10.
Customers browse a menu, customize pizzas, and place orders through a Blazor
WebAssembly frontend. The backend is an ASP.NET Web API that manages orders,
processes payments through Stripe, and sends confirmation emails via SendGrid.
Data is stored in PostgreSQL using Entity Framework Core.

An admin interface provides order management and sales analytics.

This is the root system specification. It owns context, module boundaries and
topology, cross-module workflows, global constraints and package policy,
release phases, deployment, and solution structure. Module-owned data and
interfaces are defined once in their module specifications:
`PizzaShop.Domain.spec.md`, `PizzaShop.Infrastructure.spec.md`,
`PizzaShop.Shared.spec.md`, `PizzaShop.Api.spec.md`, and
`PizzaShop.Client.spec.md`. Domain and Infrastructure establish the order
repository seam; the other module specs own the wire DTO boundary, API host
constraints, and client pages and visualizations.

In dev and test environments, two companion test harness subsystems (PayGate
and SendGate) stand in for Stripe and SendGrid respectively, allowing
integration validation without hitting production APIs. See
PayGate.spec.md and SendGate.spec.md for their full specifications.

## Context

```spec
person Customer {
    description: "A person who browses the menu, customizes pizzas,
                  places orders, and tracks delivery status.";
    @tag("customer-facing");
}

person Admin {
    description: "Restaurant staff who manage menu items, monitor
                  incoming orders, and review sales analytics.";
    @tag("admin-only", "internal");
}

external system Stripe {
    description: "Third-party payment processor that handles credit
                  card charges and refunds.";
    technology: "REST/HTTPS";
    @tag("payment", "external");
    rationale "Stripe provides PCI-compliant payment processing,
               eliminating the need to handle card data directly.";
}

external system SendGrid {
    description: "Third-party email delivery service for transactional
                  messages such as order confirmations and status updates.";
    technology: "REST/HTTPS";
    @tag("notification", "external");
    rationale "SendGrid handles email deliverability, bounce tracking,
               and template rendering so the application does not need
               its own SMTP infrastructure.";
}

external system PayGate {
    description: "Test harness that mimics the Stripe REST API surface.
                  Used in dev and test environments so integration tests
                  can validate payment flows without hitting Stripe.
                  Supports stub, record, replay, and fault injection modes.";
    technology: "REST/HTTPS";
    @tag("payment", "test-harness");
    rationale "PayGate provides a controlled, deterministic payment
               endpoint for integration testing. See PayGate.spec.md.";
}

external system SendGate {
    description: "Test harness that mimics the SendGrid REST API surface.
                  Captures emails in an in-memory inbox for test assertion.
                  Used in dev and test environments to validate email flows
                  without delivering real messages.";
    technology: "REST/HTTPS";
    @tag("notification", "test-harness");
    rationale "SendGate provides inbox inspection so tests can assert
               email content and recipients. See SendGate.spec.md.";
}

Customer -> PizzaShop : "Browses menu, builds pizzas, places and tracks orders.";

Admin -> PizzaShop : "Manages menu items, views incoming orders, reviews analytics.";

PizzaShop -> Stripe {
    description: "Submits payment intents and processes refunds.";
    technology: "REST/HTTPS";
    @tag("production");
}

PizzaShop -> SendGrid {
    description: "Sends order confirmation and status update emails.";
    technology: "REST/HTTPS";
    @tag("production");
}

PizzaShop -> PayGate {
    description: "Submits payment intents and processes refunds
                  in dev/test environments.";
    technology: "REST/HTTPS";
    @tag("test-harness");
}

PizzaShop -> SendGate {
    description: "Sends emails in dev/test environments. SendGate
                  captures them for inbox inspection.";
    technology: "REST/HTTPS";
    @tag("test-harness");
}
```

Rendered system context:

```mermaid
C4Context
    title System Context: PizzaShop

    Person(customer, "Customer", "Browses menu, builds pizzas, places and tracks orders")
    Person(admin, "Admin", "Manages menu, monitors orders, reviews analytics")

    System(pizzashop, "PizzaShop", "Online pizza ordering with Blazor WASM frontend and ASP.NET API backend")

    System_Ext(stripe, "Stripe", "Payment processing")
    System_Ext(sendgrid, "SendGrid", "Transactional email delivery")
    System_Ext(paygate, "PayGate", "Payment test harness (dev/test)")
    System_Ext(sendgate, "SendGate", "Email test harness (dev/test)")

    Rel(customer, pizzashop, "Browses menu, places orders")
    Rel(admin, pizzashop, "Manages menu, views orders")
    Rel(pizzashop, stripe, "Submits payments (prod)", "REST/HTTPS")
    Rel(pizzashop, sendgrid, "Sends emails (prod)", "REST/HTTPS")
    Rel(pizzashop, paygate, "Submits payments (dev/test)", "REST/HTTPS")
    Rel(pizzashop, sendgate, "Sends emails (dev/test)", "REST/HTTPS")
```

## System Declaration

```spec
system PizzaShop {
    target: "net10.0";
    responsibility: "Online pizza ordering system with a Blazor WebAssembly
                     frontend, ASP.NET Web API backend, and PostgreSQL
                     persistence. Supports menu browsing, pizza customization,
                     order placement, payment processing, and admin analytics.";

    authored component PizzaShop.Domain {
        kind: library;
        path: "src/PizzaShop.Domain";
        status: new;
        responsibility: "Pizza, customer and order domain module. Its data
                         model, invariants, repository contract, and
                         verification obligations are in
                         PizzaShop.Domain.spec.md.";
    }

    authored component PizzaShop.Infrastructure {
        kind: library;
        path: "src/PizzaShop.Infrastructure";
        status: new;
        responsibility: "Persistence and external-service adapter module.
                         Its IOrderRepository implementation and verification
                         obligations are in PizzaShop.Infrastructure.spec.md.";
    }

    authored component PizzaShop.Shared {
        kind: library;
        path: "src/PizzaShop.Shared";
        status: existing;
        responsibility: "DTOs and API wire models shared by the Blazor client
                         and Web API. Its boundary and verification obligations
                         are in PizzaShop.Shared.spec.md.";
    }

    authored component PizzaShop.Api {
        kind: "api-host";
        path: "src/PizzaShop.Api";
        status: new;
        responsibility: "ASP.NET Web API host. Its statelessness constraint
                         and verification obligations are in
                         PizzaShop.Api.spec.md. System operation contracts
                         remain in this root specification.";
    }

    authored component PizzaShop.Client {
        kind: "blazor-wasm-host";
        path: "src/PizzaShop.Client";
        status: new;
        responsibility: "Blazor WebAssembly frontend. Its pages,
                         visualizations, and verification obligations are in
                         PizzaShop.Client.spec.md.";
    }

    authored component PizzaShop.Domain.Tests {
        kind: tests;
        path: "tests/PizzaShop.Domain.Tests";
        status: new;
        responsibility: "Unit tests for PizzaShop.Domain. Verifies domain
                         service logic, entity invariants, pricing, and the
                         repository contract using a test adapter.";
    }

    authored component PizzaShop.Infrastructure.Tests {
        kind: tests;
        path: "tests/PizzaShop.Infrastructure.Tests";
        status: new;
        responsibility: "PostgreSQL persistence conformance and
                         PayGate/SendGate adapter integration tests for
                         PizzaShop.Infrastructure, specified in
                         PizzaShop.Infrastructure.spec.md.";
    }

    authored component PizzaShop.Client.Tests {
        kind: tests;
        path: "tests/PizzaShop.Client.Tests";
        status: new;
        responsibility: "Component tests for PizzaShop.Client. Verifies
                         Blazor component rendering and interaction using
                         bUnit, as specified in PizzaShop.Client.spec.md.";
    }

    consumed component EntityFrameworkCore {
        source: nuget("Microsoft.EntityFrameworkCore");
        version: "10.*";
        responsibility: "ORM for data access and migration management.";
        used_by: [PizzaShop.Infrastructure];
        contract {
            guarantees "Code-first migrations for schema management.";
            guarantees "LINQ-based query composition.";
        }
    }

    consumed component NpgsqlEfCore {
        source: nuget("Npgsql.EntityFrameworkCore.PostgreSQL");
        version: "10.*";
        responsibility: "PostgreSQL provider for Entity Framework Core.";
        used_by: [PizzaShop.Infrastructure];
    }

    consumed component xunit {
        source: nuget("xunit");
        version: "2.*";
        responsibility: "Unit testing framework.";
        used_by: [PizzaShop.Domain.Tests, PizzaShop.Infrastructure.Tests,
                  PizzaShop.Client.Tests];
    }

    consumed component bunit {
        source: nuget("bunit");
        version: "2.*";
        responsibility: "Blazor component testing library.";
        used_by: [PizzaShop.Client.Tests];
        contract {
            guarantees "Renders Blazor components in a test context with
                        simulated user interaction.";
        }
    }

    consumed component tailwindcss {
        source: npm("tailwindcss");
        version: "4.*";
        responsibility: "Utility-first CSS framework. The build pipeline
                         generates a production stylesheet from utility
                         classes used in Blazor components.";
        used_by: [PizzaShop.Client];
        rationale {
            context "The frontend needs a styling approach that integrates
                     with Blazor component markup.";
            decision "Tailwind CSS with a Node build step produces a single
                      optimized stylesheet.";
            consequence "The Client project includes a package.json and a
                         Tailwind config. The CSS build runs as a pre-build
                         step in the dotnet build pipeline.";
        }
    }

    consumed component postgresql {
        source: container("postgres:17");
        responsibility: "Relational database for all persistent data
                         including menu items, customers, and orders.";
        used_by: [PizzaShop.Infrastructure];
        rationale {
            context "The system needs relational storage with strong
                     consistency for order and payment data.";
            decision "PostgreSQL 17 running in a container for development
                      and as a managed service in production.";
            consequence "Migrations target PostgreSQL-specific features.
                         The development docker-compose file provisions
                         the database automatically.";
            supersedes "Early prototype used SQLite with Dapper for
                        local-only storage.";
        }
    }
}
```

## Domain Model

The complete domain data model, including its enums, entities, and refinement, is owned by [PizzaShop.Domain.spec.md](PizzaShop.Domain.spec.md#data-specification). The root specification retains only system-level contracts and cross-module references to these concepts.

## Contracts

### Order Operations

These contracts define the boundary commitments for the order lifecycle.

```spec
contract PlaceOrder {
    requires count(order.items) >= 1;
    requires order.status == Pending;
    requires order.totalPrice > 0;
    ensures order.id > 0;
    ensures order.status == Confirmed;
    guarantees "Order is persisted with a unique ID, all item prices
                are calculated, and the total reflects the sum of
                item prices including topping surcharges.";
}

contract ProcessPayment {
    requires order.id > 0;
    requires order.status == Pending;
    requires order.totalPrice > 0;
    ensures order.status in [Confirmed, Cancelled];
    guarantees "Payment is submitted to Stripe. On success the order
                moves to Confirmed. On failure the order is Cancelled
                with the Stripe error as the cancellation reason.";
}

contract CancelOrder {
    requires order.id > 0;
    requires order.status in [Pending, Confirmed];
    ensures order.status == Cancelled;
    ensures order.cancellationReason != null;
    guarantees "Only orders not yet in preparation can be cancelled.
                If payment was processed, a refund is initiated through
                Stripe.";
}

contract UpdateOrderStatus {
    requires order.id > 0;
    requires order.status != Delivered;
    requires order.status != Cancelled;
    ensures order.status != Pending;
    guarantees "Status advances one step in the lifecycle sequence.
                Delivered orders receive a completedAt timestamp.
                Cancelled orders cannot be updated.";
}
```

### Menu Operations

```spec
contract BrowseMenu {
    guarantees "Returns all pizzas where isAvailable is true, grouped
                by specialty and custom. Each pizza includes its base
                price and available toppings.";
    guarantees "Results are filterable by size, crust type, and
                topping category.";
}

contract ManageMenu {
    requires Admin;
    guarantees "Admin can add, update, and disable menu items.
                Disabling a pizza sets isAvailable to false without
                deleting the record, preserving order history.";
}
```

## Topology

```spec
topology Dependencies {
    allow PizzaShop.Api -> PizzaShop.Domain;
    allow PizzaShop.Api -> PizzaShop.Infrastructure;
    allow PizzaShop.Api -> PizzaShop.Shared;
    allow PizzaShop.Client -> PizzaShop.Shared;
    allow PizzaShop.Infrastructure -> PizzaShop.Domain;
    allow PizzaShop.Domain.Tests -> PizzaShop.Domain;
    allow PizzaShop.Infrastructure.Tests -> PizzaShop.Infrastructure;
    allow PizzaShop.Infrastructure.Tests -> PizzaShop.Domain;
    allow PizzaShop.Client.Tests -> PizzaShop.Client;
    allow PizzaShop.Client.Tests -> PizzaShop.Shared;

    deny PizzaShop.Domain -> PizzaShop.Infrastructure;
    deny PizzaShop.Domain -> PizzaShop.Api;
    deny PizzaShop.Domain.Tests -> PizzaShop.Infrastructure;
    deny PizzaShop.Client -> PizzaShop.Domain;
    deny PizzaShop.Client -> PizzaShop.Infrastructure;
    deny PizzaShop.Client.Tests -> PizzaShop.Domain;
    deny PizzaShop.Client.Tests -> PizzaShop.Infrastructure;
    deny PizzaShop.Shared -> PizzaShop.Domain;
    deny PizzaShop.Shared -> PizzaShop.Api;
    deny PizzaShop.Shared -> PizzaShop.Client;

    invariant "domain is a pure library":
        PizzaShop.Domain.kind == library;

    rationale "deny PizzaShop.Client -> PizzaShop.Domain" {
        context "The Blazor client runs in the browser and communicates
                 with the API over HTTP.";
        decision "Client references only PizzaShop.Shared for DTOs.
                  Domain entities never cross the network boundary.";
        consequence "The domain model can evolve independently of the
                     client contract. Breaking changes require explicit
                     DTO updates in Shared.";
    }

    rationale {
        context "The system separates concerns across four layers:
                 Domain (entities and logic), Infrastructure (data
                 access and external services), Shared (DTOs), and
                 hosts (Api and Client).";
        decision "Domain has no upward dependencies. The Client
                  communicates with the API via Shared DTOs over
                  HTTP. Infrastructure implements domain interfaces
                  and owns all external service integration.";
        consequence "Domain logic can be tested in isolation. The
                     Blazor client can be replaced with a mobile
                     app by targeting the same API. External service
                     providers (Stripe, SendGrid) can be swapped by
                     changing only Infrastructure.";
    }
}
```

Rendered topology:

```mermaid
flowchart LR
    classDef authored fill:#438DD5,stroke:#2E6295,color:#fff
    classDef tests fill:#85BBF0,stroke:#5D99CF,color:#000
    classDef external fill:#999999,stroke:#6B6B6B,color:#fff
    classDef harness fill:#F5A623,stroke:#D4891C,color:#fff

    Api["PizzaShop.Api<br/><i>api-host</i>"]:::authored
    Client["PizzaShop.Client<br/><i>blazor-wasm-host</i>"]:::authored
    Domain["PizzaShop.Domain<br/><i>library</i>"]:::authored
    Infra["PizzaShop.Infrastructure<br/><i>library</i>"]:::authored
    Shared["PizzaShop.Shared<br/><i>library</i>"]:::authored
    DTests["PizzaShop.Domain.Tests<br/><i>tests</i>"]:::tests
    ITests["PizzaShop.Infrastructure.Tests<br/><i>tests</i>"]:::tests
    CTests["PizzaShop.Client.Tests<br/><i>tests</i>"]:::tests
    Stripe["Stripe"]:::external
    SendGrid["SendGrid"]:::external
    PayGate["PayGate<br/><i>test harness</i>"]:::harness
    SendGate["SendGate<br/><i>test harness</i>"]:::harness

    Api --> Domain
    Api --> Infra
    Api --> Shared
    Client --> Shared
    Infra --> Domain
    Infra -->|"REST/HTTPS (prod)"| Stripe
    Infra -->|"REST/HTTPS (prod)"| SendGrid
    Infra -.->|"REST/HTTPS (dev/test)"| PayGate
    Infra -.->|"REST/HTTPS (dev/test)"| SendGate
    DTests --> Domain
    ITests --> Infra
    ITests --> Domain
    CTests --> Client
    CTests --> Shared

    Domain -..->|"DENIED"| Infra
    Domain -..->|"DENIED"| Api
    DTests -..->|"DENIED"| Infra
    Client -..->|"DENIED"| Domain
    Client -..->|"DENIED"| Infra
    CTests -..->|"DENIED"| Domain
    CTests -..->|"DENIED"| Infra
    Shared -..->|"DENIED"| Domain
    Shared -..->|"DENIED"| Api
    Shared -..->|"DENIED"| Client

    linkStyle 14 stroke:#FF0000,stroke-dasharray:5
    linkStyle 15 stroke:#FF0000,stroke-dasharray:5
    linkStyle 16 stroke:#FF0000,stroke-dasharray:5
    linkStyle 17 stroke:#FF0000,stroke-dasharray:5
    linkStyle 18 stroke:#FF0000,stroke-dasharray:5
    linkStyle 19 stroke:#FF0000,stroke-dasharray:5
    linkStyle 20 stroke:#FF0000,stroke-dasharray:5
    linkStyle 21 stroke:#FF0000,stroke-dasharray:5
    linkStyle 22 stroke:#FF0000,stroke-dasharray:5
    linkStyle 23 stroke:#FF0000,stroke-dasharray:5
```

## Phases

```spec
phase DomainModel {
    produces: [PizzaShop.Domain, PizzaShop.Shared];

    gate Compile {
        command: "dotnet build src/PizzaShop.Domain";
        expects: "zero errors";
    }

    gate SharedCompile {
        command: "dotnet build src/PizzaShop.Shared";
        expects: "zero errors";
    }
}

phase DataAccess {
    requires: DomainModel;
    produces: [PizzaShop.Infrastructure];

    gate Compile {
        command: "dotnet build src/PizzaShop.Infrastructure";
        expects: "zero errors";
    }

    gate MigrationsApply {
        command: "dotnet ef database update --project src/PizzaShop.Infrastructure";
        expects: "zero errors";
    }
}

phase ApiHost {
    requires: DomainModel, DataAccess;
    produces: [PizzaShop.Api];

    gate Compile {
        command: "dotnet build src/PizzaShop.Api";
        expects: "zero errors";
    }

    gate HealthCheck {
        command: "curl -f http://localhost:5100/health";
        expects: "exit_code == 0";
    }
}

phase ClientShell {
    requires: DomainModel;
    produces: [PizzaShop.Client];

    gate Compile {
        command: "dotnet build src/PizzaShop.Client";
        expects: "zero errors";
    }

    gate TailwindBuild {
        command: "npm run build:css --prefix src/PizzaShop.Client";
        expects: "zero errors";
    }
}

phase Testing {
    requires: DomainModel, DataAccess, ClientShell;
    produces: [PizzaShop.Domain.Tests, PizzaShop.Infrastructure.Tests,
               PizzaShop.Client.Tests];

    gate DomainTests {
        command: "dotnet test tests/PizzaShop.Domain.Tests";
        expects: "all tests pass", pass >= 30;
    }

    gate InfrastructureTests {
        command: "dotnet test tests/PizzaShop.Infrastructure.Tests";
        expects: "all tests pass";
    }

    gate ClientTests {
        command: "dotnet test tests/PizzaShop.Client.Tests";
        expects: "all tests pass", pass >= 15;
    }
}

phase Integration {
    requires: ApiHost, ClientShell, Testing;

    gate FullBuild {
        command: "dotnet build PizzaShop.slnx";
        expects: "zero errors";
    }

    gate AllTests {
        command: "dotnet test PizzaShop.slnx";
        expects: "all tests pass", fail == 0;
    }

    rationale "Final gate confirms the complete solution builds and
               all tests pass before the spec can advance to Verified.";
}
```

Rendered phase ordering:

```mermaid
flowchart TB
    classDef phase fill:#438DD5,stroke:#2E6295,color:#fff

    DM["DomainModel<br/><i>Domain + Shared compile</i>"]:::phase
    DA["DataAccess<br/><i>Infrastructure + migrations</i>"]:::phase
    AH["ApiHost<br/><i>API compiles + health check</i>"]:::phase
    CS["ClientShell<br/><i>Client + Tailwind build</i>"]:::phase
    T["Testing<br/><i>30+ domain, 15+ client tests</i>"]:::phase
    I["Integration<br/><i>full build, zero failures</i>"]:::phase

    DM --> DA
    DM --> CS
    DA --> AH
    DM --> T
    DA --> T
    CS --> T
    AH --> I
    CS --> I
    T --> I
```

## Traces

```spec
trace OrderLifecycle {
    PlaceOrder -> [PizzaShop.Api, PizzaShop.Domain,
                   PizzaShop.Infrastructure, PizzaShop.Client];
    ProcessPayment -> [PizzaShop.Api, PizzaShop.Infrastructure];
    CancelOrder -> [PizzaShop.Api, PizzaShop.Domain,
                    PizzaShop.Infrastructure];
    UpdateOrderStatus -> [PizzaShop.Api, PizzaShop.Domain,
                          PizzaShop.Infrastructure];
    BrowseMenu -> [PizzaShop.Api, PizzaShop.Domain,
                   PizzaShop.Infrastructure, PizzaShop.Client];
    ManageMenu -> [PizzaShop.Api, PizzaShop.Domain,
                   PizzaShop.Infrastructure, PizzaShop.Client];

    invariant "full coverage":
        all sources have count(targets) >= 1;
    invariant "api always involved":
        all sources have targets contains PizzaShop.Api;
}

trace DataModel {
    Customer -> [PizzaShop.Domain, PizzaShop.Infrastructure];
    Pizza -> [PizzaShop.Domain, PizzaShop.Infrastructure,
              PizzaShop.Client];
    Topping -> [PizzaShop.Domain, PizzaShop.Infrastructure,
                PizzaShop.Client];
    Order -> [PizzaShop.Domain, PizzaShop.Infrastructure];
    OrderItem -> [PizzaShop.Domain, PizzaShop.Infrastructure];
    SpecialtyPizza -> [PizzaShop.Domain, PizzaShop.Client];

    invariant "all entities persisted":
        all sources have targets contains PizzaShop.Infrastructure;
}
```

## System-Level Constraints

```spec
constraint NullableEnabled {
    scope: all authored components;
    rule: "Nullable reference types are enabled in every project file.
           No suppression operators (!) outside of test setup code.";

    rationale "Catches null-reference bugs at compile time. The suppression
               operator is allowed only in test arrange sections where mock
               setup requires it.";
}

constraint TestNaming {
    scope: [PizzaShop.Domain.Tests, PizzaShop.Infrastructure.Tests,
            PizzaShop.Client.Tests];
    rule: "Test methods follow MethodName_Scenario_ExpectedResult naming.
           Test classes mirror the source class name with a Tests suffix.";

    rationale "Consistent naming makes test failures immediately
               interpretable from CI output alone.";
}
```

## Package Policy

```spec
package_policy PizzaShopPolicy {
    source: nuget("https://api.nuget.org/v3/index.json");

    allow category("platform")
        includes ["System.*", "Microsoft.Extensions.*",
                  "Microsoft.AspNetCore.*"];

    allow category("data-access")
        includes ["Microsoft.EntityFrameworkCore",
                  "Microsoft.EntityFrameworkCore.*",
                  "Npgsql", "Npgsql.*"];

    allow category("testing")
        includes ["xunit", "xunit.*", "bunit", "bunit.*",
                  "Microsoft.NET.Test.Sdk", "coverlet.collector"];

    allow category("blazor")
        includes ["Microsoft.AspNetCore.Components.*"];

    deny category("orm-alternatives")
        includes ["Dapper", "Dapper.*", "NHibernate", "NHibernate.*"];

    deny category("css-framework-alternatives")
        includes ["Bootstrap", "MudBlazor", "Radzen.*", "Blazorise.*"];

    default: require_rationale;

    rationale {
        context "The system standardizes on Entity Framework Core for
                 data access and Tailwind CSS for styling.";
        decision "Platform, EF Core, Blazor, and test packages are
                  pre-approved. Alternative ORMs and CSS component
                  libraries are denied to prevent fragmentation.
                  Anything else requires an explicit rationale.";
        consequence "Adding a new dependency outside the approved
                     categories triggers a review. This keeps the
                     dependency tree focused and auditable.";
        supersedes "Prototype used Dapper for data access and Bootstrap
                    for styling. Both were replaced during architecture
                    review to better support the domain model complexity
                    and component isolation goals.";
    }
}
```

## Platform Realization

```spec
dotnet solution PizzaShop {
    format: slnx;
    startup: PizzaShop.Api;

    folder "src" {
        projects: [PizzaShop.Domain, PizzaShop.Infrastructure,
                   PizzaShop.Shared, PizzaShop.Api, PizzaShop.Client];
    }

    folder "tests" {
        projects: [PizzaShop.Domain.Tests, PizzaShop.Infrastructure.Tests,
                   PizzaShop.Client.Tests];
    }

    rationale {
        context ".NET 10 defaults to .slnx format. The solution groups
                 source and test projects into separate folders.";
        decision "PizzaShop.Api is the startup project. During
                  development, the Blazor WASM client is served by
                  the API host via UseBlazorFrameworkFiles.";
        consequence "Running dotnet run from the Api project serves
                     both the API and the Blazor client on a single
                     port in development.";
    }
}
```

Rendered solution structure:

```mermaid
flowchart TB
    classDef sln fill:#2E6295,stroke:#1A3D5C,color:#fff
    classDef folder fill:#438DD5,stroke:#2E6295,color:#fff
    classDef proj fill:#85BBF0,stroke:#5D99CF,color:#000

    SLN["PizzaShop.slnx"]:::sln

    SRC["src/"]:::folder
    TESTS["tests/"]:::folder

    DOM["PizzaShop.Domain"]:::proj
    INFRA["PizzaShop.Infrastructure"]:::proj
    SHARED["PizzaShop.Shared<br/><i>existing</i>"]:::proj
    API["PizzaShop.Api<br/><i>startup</i>"]:::proj
    CLIENT["PizzaShop.Client"]:::proj
    DT["PizzaShop.Domain.Tests"]:::proj
    IT["PizzaShop.Infrastructure.Tests"]:::proj
    CT["PizzaShop.Client.Tests"]:::proj

    SLN --> SRC
    SLN --> TESTS
    SRC --> DOM & INFRA & SHARED & API & CLIENT
    TESTS --> DT & IT & CT
```

## Deployment

```spec
deployment Development {
    node "Developer Workstation" {
        technology: "Docker Desktop";

        node "API Container" {
            technology: ".NET 10 SDK";
            instance: PizzaShop.Api;
        }

        node "Blazor Dev Server" {
            technology: "Blazor WebAssembly";
            instance: PizzaShop.Client;
        }

        node "PostgreSQL Container" {
            technology: "PostgreSQL 17";
            instance: postgresql;
            @tag("infrastructure");
        }

        node "PayGate Container" {
            technology: ".NET 10, ASP.NET Minimal API";
            instance: PayGate;
            @tag("test-harness");
        }

        node "SendGate Container" {
            technology: ".NET 10, ASP.NET Minimal API";
            instance: SendGate;
            @tag("test-harness");
        }
    }

    rationale {
        context "Development uses Docker Compose to provision infrastructure
                 alongside the .NET projects. The API and client run via
                 dotnet watch for hot reload.";
        decision "PayGate and SendGate run as sidecar containers in the
                  Docker Compose stack. PizzaShop.Infrastructure reads
                  the payment and email base URLs from configuration,
                  pointing to the gate containers instead of the
                  production Stripe and SendGrid endpoints.";
        consequence "Integration tests run locally against deterministic
                     test doubles. No Stripe or SendGrid credentials are
                     needed for development.";
    }
}

deployment Production {
    node "Azure App Service" {
        technology: "Linux P2v3";
        instance: PizzaShop.Api;

        node "Static Web Assets" {
            technology: "Blazor WebAssembly CDN";
            instance: PizzaShop.Client;
        }
    }

    node "Azure Database for PostgreSQL" {
        technology: "Flexible Server, General Purpose D2ds_v5";
        instance: postgresql;
        @tag("infrastructure", "managed");
    }

    rationale {
        context "Production needs managed infrastructure with automatic
                 backups, scaling, and TLS termination.";
        decision "Azure App Service hosts the API and serves the Blazor
                  WASM assets as static files. Azure Database for
                  PostgreSQL provides managed relational storage.";
        consequence "Deployments target Azure via GitHub Actions. The
                     API container image is built in CI and pushed to
                     Azure Container Registry.";
    }
}
```

## Views

```spec
view systemLandscape LandscapeView {
    include: all;
    autoLayout: top-down;
    description: "All actors, the PizzaShop system, and external
                  service dependencies in the ordering ecosystem.";
}

view systemContext of PizzaShop ContextView {
    include: all;
    autoLayout: top-down;
    description: "The PizzaShop system with its two user roles and
                  two external service integrations.";
}

view container of PizzaShop ContainerView {
    include: all;
    autoLayout: left-right;
    description: "Internal structure showing all authored and consumed
                  components with their dependency relationships.";
}

view container of PizzaShop CustomerFacingView {
    include: [PizzaShop.Api, PizzaShop.Client, PizzaShop.Shared,
              PizzaShop.Domain, PizzaShop.Infrastructure];
    exclude: tagged "admin-only";
    autoLayout: left-right;
    description: "Components involved in the customer ordering flow,
                  excluding admin-only elements.";
    @tag("customer-facing");
}

view component of PizzaShop.Api ApiComponentView {
    include: all;
    exclude: tagged "infrastructure";
    autoLayout: top-down;
    description: "Internal structure of the API host showing
                  controllers, services, and middleware.";
}

view deployment of Production ProductionDeploymentView {
    include: all;
    autoLayout: top-down;
    description: "Production infrastructure on Azure showing the App
                  Service, static web assets, and managed PostgreSQL.";
    @tag("ops");
}

view deployment of Development DevelopmentDeploymentView {
    include: all;
    autoLayout: top-down;
    description: "Development environment with Docker Compose including
                  PayGate and SendGate test harness containers alongside
                  PostgreSQL.";
    @tag("dev", "test-harness");
}
```

Rendered system landscape:

```mermaid
C4Context
    title System Landscape: PizzaShop Ecosystem

    Person(customer, "Customer", "Browses menu, places and tracks orders")
    Person(admin, "Admin", "Manages menu, monitors orders, reviews analytics")

    System(pizzashop, "PizzaShop", "Online pizza ordering system")

    System_Ext(stripe, "Stripe", "Payment processing")
    System_Ext(sendgrid, "SendGrid", "Transactional email delivery")
    System_Ext(paygate, "PayGate", "Payment test harness (dev/test)")
    System_Ext(sendgate, "SendGate", "Email test harness (dev/test)")

    Rel(customer, pizzashop, "Browses menu, places orders")
    Rel(admin, pizzashop, "Manages menu, views orders")
    Rel(pizzashop, stripe, "Submits payments (prod)", "REST/HTTPS")
    Rel(pizzashop, sendgrid, "Sends emails (prod)", "REST/HTTPS")
    Rel(pizzashop, paygate, "Submits payments (dev/test)", "REST/HTTPS")
    Rel(pizzashop, sendgate, "Sends emails (dev/test)", "REST/HTTPS")
```

Rendered container view:

```mermaid
flowchart LR
    classDef authored fill:#438DD5,stroke:#2E6295,color:#fff
    classDef consumed fill:#999999,stroke:#6B6B6B,color:#fff
    classDef tests fill:#85BBF0,stroke:#5D99CF,color:#000
    classDef harness fill:#F5A623,stroke:#D4891C,color:#fff

    subgraph PizzaShop["PizzaShop"]
        Api["PizzaShop.Api<br/><i>api-host</i>"]:::authored
        Client["PizzaShop.Client<br/><i>blazor-wasm-host</i>"]:::authored
        Domain["PizzaShop.Domain<br/><i>library</i>"]:::authored
        Infra["PizzaShop.Infrastructure<br/><i>library</i>"]:::authored
        Shared["PizzaShop.Shared<br/><i>library, existing</i>"]:::authored
        DTests["PizzaShop.Domain.Tests<br/><i>tests</i>"]:::tests
        ITests["PizzaShop.Infrastructure.Tests<br/><i>tests</i>"]:::tests
        CTests["PizzaShop.Client.Tests<br/><i>tests</i>"]:::tests
    end

    subgraph External["External Dependencies"]
        EF["EntityFrameworkCore<br/><i>nuget</i>"]:::consumed
        Npgsql["NpgsqlEfCore<br/><i>nuget</i>"]:::consumed
        XUnit["xunit<br/><i>nuget</i>"]:::consumed
        BUnit["bunit<br/><i>nuget</i>"]:::consumed
        TW["tailwindcss<br/><i>npm</i>"]:::consumed
        PG["postgresql<br/><i>container</i>"]:::consumed
    end

    subgraph ExtSvc["External Services (prod)"]
        Stripe["Stripe"]:::consumed
        SendGrid["SendGrid"]:::consumed
    end

    subgraph TestSvc["Test Harnesses (dev/test)"]
        PayGate["PayGate"]:::harness
        SendGate["SendGate"]:::harness
    end

    Api --> Domain
    Api --> Infra
    Api --> Shared
    Client --> Shared
    Client --> TW
    Infra --> Domain
    Infra --> EF
    Infra --> Npgsql
    Infra --> PG
    Infra -->|"REST/HTTPS (prod)"| Stripe
    Infra -->|"REST/HTTPS (prod)"| SendGrid
    Infra -.->|"REST/HTTPS (dev/test)"| PayGate
    Infra -.->|"REST/HTTPS (dev/test)"| SendGate
    DTests --> Domain
    DTests --> XUnit
    ITests --> Infra
    ITests --> Domain
    ITests --> XUnit
    CTests --> Client
    CTests --> BUnit
    CTests --> Shared
```

Rendered customer-facing view (excludes admin-only elements):

```mermaid
flowchart LR
    classDef authored fill:#438DD5,stroke:#2E6295,color:#fff
    classDef external fill:#999999,stroke:#6B6B6B,color:#fff
    classDef harness fill:#F5A623,stroke:#D4891C,color:#fff

    Client["PizzaShop.Client<br/><i>blazor-wasm-host</i>"]:::authored
    Shared["PizzaShop.Shared<br/><i>library</i>"]:::authored
    Api["PizzaShop.Api<br/><i>api-host</i>"]:::authored
    Domain["PizzaShop.Domain<br/><i>library</i>"]:::authored
    Infra["PizzaShop.Infrastructure<br/><i>library</i>"]:::authored
    Stripe["Stripe"]:::external
    SendGrid["SendGrid"]:::external
    PayGate["PayGate"]:::harness
    SendGate["SendGate"]:::harness

    Client --> Shared
    Api --> Shared
    Api --> Domain
    Api --> Infra
    Infra --> Domain
    Infra -->|"REST/HTTPS (prod)"| Stripe
    Infra -->|"REST/HTTPS (prod)"| SendGrid
    Infra -.->|"REST/HTTPS (dev/test)"| PayGate
    Infra -.->|"REST/HTTPS (dev/test)"| SendGate
```

Rendered API component view:

```mermaid
flowchart TB
    classDef controller fill:#438DD5,stroke:#2E6295,color:#fff
    classDef service fill:#85BBF0,stroke:#5D99CF,color:#000
    classDef middleware fill:#FFD700,stroke:#B8860B,color:#000

    subgraph PizzaShop.Api["PizzaShop.Api"]
        MW["Middleware<br/><i>auth, error handling</i>"]:::middleware
        OC["OrderController"]:::controller
        MC["MenuController"]:::controller
        AC["AdminController"]:::controller
        OS["OrderService"]:::service
        MS["MenuService"]:::service
        AS["AnalyticsService"]:::service
    end

    MW --> OC
    MW --> MC
    MW --> AC
    OC --> OS
    MC --> MS
    AC --> AS
```

Rendered production deployment:

```mermaid
C4Deployment
    title Deployment: PizzaShop (Production)

    Deployment_Node(azure, "Azure", "Cloud Platform") {
        Deployment_Node(appservice, "Azure App Service", "Linux P2v3") {
            Container(api, "PizzaShop.Api", ".NET 10", "Web API host")
            Deployment_Node(static, "Static Web Assets", "Blazor WebAssembly CDN") {
                Container(client, "PizzaShop.Client", "Blazor WASM", "Frontend SPA")
            }
        }
        Deployment_Node(pgdb, "Azure Database for PostgreSQL", "Flexible Server D2ds_v5") {
            ContainerDb(pg, "postgresql", "PostgreSQL 17", "Relational storage")
        }
    }
```

Rendered development deployment:

```mermaid
C4Deployment
    title Deployment: PizzaShop (Development)

    Deployment_Node(workstation, "Developer Workstation", "Docker Desktop") {
        Deployment_Node(apinode, "API Container", ".NET 10 SDK") {
            Container(api, "PizzaShop.Api", ".NET 10", "Web API host")
        }
        Deployment_Node(clientnode, "Blazor Dev Server", "Blazor WebAssembly") {
            Container(client, "PizzaShop.Client", "Blazor WASM", "Frontend SPA")
        }
        Deployment_Node(pgnode, "PostgreSQL Container", "PostgreSQL 17") {
            ContainerDb(pg, "postgresql", "PostgreSQL 17", "Relational storage")
        }
        Deployment_Node(paynode, "PayGate Container", ".NET 10 Minimal API") {
            Container(paygate, "PayGate", ".NET 10", "Payment test harness")
        }
        Deployment_Node(sendnode, "SendGate Container", ".NET 10 Minimal API") {
            Container(sendgate, "SendGate", ".NET 10", "Email test harness")
        }
    }
```

## Dynamic Scenarios

### Place Order

The primary customer flow from menu browsing through order confirmation.

```spec
dynamic PlaceOrder {
    1: Customer -> PizzaShop.Client
        : "Browses menu and adds customized pizzas to cart.";
    2: PizzaShop.Client -> PizzaShop.Api {
        description: "Submits order with items and delivery address.";
        technology: "HTTP/JSON";
    };
    3: PizzaShop.Api -> PizzaShop.Domain
        : "Validates order, calculates item prices and total.";
    4: PizzaShop.Api -> PizzaShop.Infrastructure
        : "Persists order to PostgreSQL via repository.";
    5: PizzaShop.Api -> PizzaShop.Infrastructure
        : "Initiates payment through Stripe client.";
    6: PizzaShop.Infrastructure -> Stripe {
        description: "Creates payment intent for order total.";
        technology: "REST/HTTPS";
    };
    7: Stripe -> PizzaShop.Infrastructure
        : "Returns payment confirmation.";
    8: PizzaShop.Infrastructure -> SendGrid {
        description: "Sends order confirmation email to customer.";
        technology: "REST/HTTPS";
    };
    9: PizzaShop.Api -> PizzaShop.Client {
        description: "Returns order confirmation with tracking ID.";
        technology: "HTTP/JSON";
    };
    10: PizzaShop.Client -> Customer
        : "Displays confirmation with order tracking link.";
}
```

Rendered interaction sequence:

```mermaid
sequenceDiagram
    autonumber
    actor cust as Customer
    participant client as PizzaShop.Client
    participant api as PizzaShop.Api
    participant domain as PizzaShop.Domain
    participant infra as PizzaShop.Infrastructure
    participant stripe as Stripe
    participant email as SendGrid

    cust->>client: Browses menu, adds pizzas to cart
    client->>api: Submits order (HTTP/JSON)
    api->>domain: Validates order, calculates prices
    api->>infra: Persists order to PostgreSQL
    api->>infra: Initiates payment
    infra->>stripe: Creates payment intent (REST/HTTPS)
    stripe-->>infra: Payment confirmation
    infra->>email: Sends confirmation email (REST/HTTPS)
    api-->>client: Order confirmation with tracking ID (HTTP/JSON)
    client-->>cust: Displays confirmation page
```

### Track Order

```spec
dynamic TrackOrder {
    1: Customer -> PizzaShop.Client
        : "Opens order tracking page with order ID.";
    2: PizzaShop.Client -> PizzaShop.Api {
        description: "Requests current order status.";
        technology: "HTTP/JSON";
    };
    3: PizzaShop.Api -> PizzaShop.Infrastructure
        : "Queries order from PostgreSQL.";
    4: PizzaShop.Infrastructure -> PizzaShop.Api
        : "Returns order with current status.";
    5: PizzaShop.Api -> PizzaShop.Client {
        description: "Returns order status and estimated time.";
        technology: "HTTP/JSON";
    };
    6: PizzaShop.Client -> Customer
        : "Displays order status with progress indicator.";
}
```

Rendered interaction sequence:

```mermaid
sequenceDiagram
    autonumber
    actor cust as Customer
    participant client as PizzaShop.Client
    participant api as PizzaShop.Api
    participant infra as PizzaShop.Infrastructure

    cust->>client: Opens order tracking page
    client->>api: Requests order status (HTTP/JSON)
    api->>infra: Queries order from PostgreSQL
    infra-->>api: Returns order with current status
    api-->>client: Returns status and estimated time (HTTP/JSON)
    client-->>cust: Displays status with progress indicator
```

### Admin Order Management

```spec
dynamic AdminUpdateOrder {
    1: Admin -> PizzaShop.Client
        : "Opens admin order management page.";
    2: PizzaShop.Client -> PizzaShop.Api {
        description: "Advances order to next status.";
        technology: "HTTP/JSON";
    };
    3: PizzaShop.Api -> PizzaShop.Domain
        : "Validates status transition is allowed.";
    4: PizzaShop.Api -> PizzaShop.Infrastructure
        : "Updates order status in database.";
    5: PizzaShop.Infrastructure -> SendGrid {
        description: "Sends status update email to customer.";
        technology: "REST/HTTPS";
    };
    6: PizzaShop.Api -> PizzaShop.Client {
        description: "Confirms status update.";
        technology: "HTTP/JSON";
    };
    7: PizzaShop.Client -> Admin
        : "Refreshes order list with updated status.";
}
```

Rendered interaction sequence:

```mermaid
sequenceDiagram
    autonumber
    actor admin as Admin
    participant client as PizzaShop.Client
    participant api as PizzaShop.Api
    participant domain as PizzaShop.Domain
    participant infra as PizzaShop.Infrastructure
    participant email as SendGrid

    admin->>client: Opens admin order management page
    client->>api: Advances order to next status (HTTP/JSON)
    api->>domain: Validates status transition is allowed
    api->>infra: Updates order status in database
    infra->>email: Sends status update email (REST/HTTPS)
    api-->>client: Confirms status update (HTTP/JSON)
    client-->>admin: Refreshes order list with updated status
```

## Client Design

All page and visualization declarations are owned by [PizzaShop.Client.spec.md](PizzaShop.Client.spec.md#client-design). The root specification retains the end-to-end scenarios that cross module boundaries.

## Open Items

- PizzaShop.Infrastructure integration tests should add a phase gate that
  requires PayGate and SendGate containers to be running. This gate belongs
  in the Integration phase once the gate specs reach Executed state.
- Docker Compose file for the Development deployment should be authored to
  include PayGate and SendGate as sidecar services alongside PostgreSQL.
