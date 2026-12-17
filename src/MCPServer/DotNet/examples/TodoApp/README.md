# TodoApp

Standalone .NET 10 console example for [TodoApp.spec.md](../TodoApp.spec.md).
Run from this folder:

```powershell
dotnet build TodoApp.slnx
dotnet run --project .\src\TodoApp.Console
```

Use the numbered menu to add, complete, delete or list items, or choose 5 to
quit. Each change saves immediately to `todos.json` in the working directory.
To use another file, pass its path after `--`, for example
`dotnet run --project .\src\TodoApp.Console -- .\personal.json`.
Use one app instance per file. Keep the whole file, including `LastId`, to
preserve ID history even after deleting all items. Invalid data stops startup
without replacing the file.

Domain owns the operations and repository interface. Persistence implements
JSON storage. Console connects them. The [realization plan](../../../../../experiments/framework-explorer/README.md#realization-plan)
compares direct project references with the spec's topology.
