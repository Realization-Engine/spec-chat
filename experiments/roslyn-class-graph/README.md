# Roslyn code graph experiment

Produce a viewer-independent JSON graph of observed C# declarations in one
project. The graph is not a SpecLang commitment, a behavioral model, or a proof.

Use a .NET SDK that can build `net10.0`, and restore the project you want to
inspect first if necessary.

```powershell
dotnet run -- ..\..\src\MCPServer\DotNet\SpecChat.Language\SpecChat.Language.csproj
```

Schema version 2 retains the version 1 `nodes` and `edges` for classes,
interfaces and their direct `inherits` and `implements` relationships. It adds
`methods` (`id`, `name`, `shortName`, `declarations`) and `calls` (`from`, `to`,
`evidence`). `name` is the qualified signature, and `shortName` is its compact
display form. `projectReferences` lists direct C# project-reference names from
the loaded project, for optional comparison against SpecLang topology policies.
IDs are scoped to the project. Nodes list declaration coordinates, including
partial declarations. Type edges cite explicit base-list references. Each call
edge groups the distinct call sites for a caller and callee, including self-calls.
Source paths are relative to the project where possible, with one-based lines
and columns. Output goes to stdout. Exit code `0`
means the graph loaded without project-load diagnostics or compiler errors; `1`
means analysis failed or emitted a partial graph with diagnostics; `2` means
invalid usage.

Use trusted local projects only. Loading a project evaluates MSBuild and can run
design-time tasks and source generators. This tool does not edit analyzed source
or run the application. It inspects the current working tree as evaluated by
MSBuild, not a pinned Git revision.

Method nodes come from explicit declarations in the analyzed project. Calls
record their compile-time targets, including interface declarations, not the
implementations chosen at runtime. Constructors, delegate and dynamic dispatch,
local functions and lambda bodies are outside this view. The graph does not cover
external symbols, source-generator output, fields or relationships across a
solution. The exporter has no LeanUI dependency.
