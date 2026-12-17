# PizzaShop in Rust with FerroUI

An alternative realization of the PizzaShop specification collection
(`src/MCPServer/DotNet/examples/PizzaShop.manifest.md`). The choices that depart
from the .NET specification are recorded in
`src/MCPServer/DotNet/examples/decision-pizzashop-rust-realization.spec.md`.

| Crate | Spec module | Depends on |
|---|---|---|
| `domain` | PizzaShop.Domain | nothing |
| `shared` | PizzaShop.Shared | nothing in PizzaShop |
| `infrastructure` | PizzaShop.Infrastructure (SQLite, simulated PayGate, outbox) | `domain` |
| `api` | PizzaShop.Api (axum on `127.0.0.1:5100`) | `domain`, `infrastructure`, `shared` |
| `client` | PizzaShop.Client (FerroUI desktop window) | `shared` |

The client is a desktop window, not a web client. It never computes a price;
it shows quotes from the API.

## Build and run

The client consumes FerroUI from a checkout at `../../../../FerroUI` relative to
the client crate, and needs Rust 1.96 or later. The default workspace members
exclude the client, so the server crates build without FerroUI:

```
cargo +1.96.0 test
cargo +1.96.0 run -p pizzashop-api
cargo +1.96.0 run -p pizzashop-client
```

Environment variables:

| Variable | Used by | Default |
|---|---|---|
| `PIZZASHOP_DB` | api | `pizzashop.db` in the current directory |
| `PIZZASHOP_ADDR` | api | `127.0.0.1:5100` |
| `PIZZASHOP_API` | client | `http://localhost:5100` |
| `PIZZASHOP_START` | client | `/menu`; a route under `/admin` starts in Admin mode |
| `PIZZASHOP_SHOT` | client | unset; when set, writes a PNG of the window and exits |

Admin routes require the header `X-PizzaShop-Admin: true`, which the client
sends while Admin mode is on. There is no authentication.

When FerroUI is checked out somewhere other than four levels above the client
crate, run cargo through `experiments/tools/Invoke-FerroUICargo.ps1`. Build the
server crates and the client in separate runs; testing them together changes
shared dependency features and forces FerroUI to recompile:

```powershell
./experiments/tools/Invoke-FerroUICargo.ps1 -Workspace pizzashop-ferroui -FerroUI <checkout> -Members domain,shared,infrastructure,api -CargoArgs test
./experiments/tools/Invoke-FerroUICargo.ps1 -Workspace pizzashop-ferroui -FerroUI <checkout> -CargoArgs build,-p,pizzashop-client
```

Build output stays in `experiments/artifacts/`, which git ignores. Delete that
folder when you are done; a FerroUI build occupies tens of gigabytes.
