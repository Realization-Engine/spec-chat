# TodoApp on FerroUI (Rust)

A second realization of [TodoApp.spec.md](../../src/MCPServer/DotNet/examples/TodoApp.spec.md)
alongside the .NET console sample. It implements the same contracts
(AddItem, CompleteItem, DeleteItem, ListItems, Persistence) and the
IdNeverReused rule, with a FerroUI desktop window in place of the console.

| Crate | Spec counterpart | Responsibility |
|---|---|---|
| `domain` (`todo-domain`) | TodoApp.Domain | `TodoItem`, `TodoState`, the `TodoRepository` trait and `TodoService`. No IO, no UI, no dependencies. |
| `persistence` (`todo-persistence`) | TodoApp.Persistence | `JsonTodoRepository`: all file IO, defaulting to `todos.json` in the current directory. |
| `desktop` (`todo-desktop`) | TodoApp.Console | FerroUI host and composition root. One window: title field, Add, per-item Complete and Delete, visible errors. |

The dependency direction follows the spec topology: `desktop` uses `domain`
and `persistence`; `persistence` uses `domain`; `domain` uses neither.

## Behavior

- Titles are trimmed; a blank title is rejected and the error is shown.
- IDs come from a persisted `LastId`, so deleted IDs are never reused, even
  after a restart.
- State changes only after the file is written. A failed save leaves the
  list unchanged and shows the error.
- An unreadable or invalid `todos.json` is reported and the window stays
  read-only; the file is not overwritten.
- Writes go to a temporary file that then replaces `todos.json`.
- The JSON shape (`LastId`, `Items[{Id, Title, IsCompleted}]`) matches the
  .NET `JsonTodoRepository`, so either host can open a file the other wrote.
- CompleteItem has no inverse in the spec, so a completed item's check box is
  disabled. Completed items are shown struck through instead of with the
  console's `X` marker.

## Build and run

The desktop crate consumes FerroUI from a checkout beside this repository
(`../FerroUI`), the same convention as
[the Explorer's native preview](../framework-explorer/README.md). It uses the
Vello CPU renderer and needs Rust 1.96 or later for FerroUI's dependencies.

```powershell
cd experiments/todo-ferroui
cargo +1.96.0 test                       # domain and persistence (default members)
cargo +1.96.0 test -p todo-desktop       # window model acceptance tests
cargo +1.96.0 run -p todo-desktop        # uses ./todos.json
cargo +1.96.0 run -p todo-desktop -- C:\path\to\todos.json
```

Set `TODO_FERROUI_SHOT` to a `.png` path to have the window render itself to
that file about 1.5 seconds after opening, then close.

When FerroUI is checked out somewhere else, run cargo through
`experiments/tools/Invoke-FerroUICargo.ps1`, which stages the workspace so the
relative path resolves and removes the staging copy afterwards:

```powershell
./experiments/tools/Invoke-FerroUICargo.ps1 -Workspace todo-ferroui -FerroUI <checkout> -CargoArgs test,-p,todo-desktop
```
