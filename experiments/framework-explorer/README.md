# SpecChat framework explorer

From this directory, open a manifest-backed collection through a local server with Node 24, Rust and an SDK that can build `net10.0`. Place the LeanUI and FerroUI checkouts beside this SpecChat repository, or set `LEANUI_ROOT` if LeanUI is elsewhere.

```powershell
dotnet build reader/Reader.csproj --disable-build-servers -m:1 -p:UseSharedCompilation=false
cargo build --locked --manifest-path designer/Cargo.toml --target-dir artifacts/rust
node --experimental-transform-types --import ./lean-loader.mjs server.mjs
```

Open <http://127.0.0.1:5187>. TodoApp opens by default. The selector lists manifests from the SpecChat checkout. The reader loads their versioned `SpecCollectionSnapshot` through `SpecChat.Language`; the Explorer does not parse SpecLang independently.

To run the Node tests with a LeanUI checkout elsewhere:

```powershell
$env:LEANUI_ROOT = 'C:\path\to\LeanUI'
node --experimental-transform-types --import ./lean-loader.mjs --test
```

| View | Implementation | Try it |
|---|---|---|
| Topology | LeanUI core's layered layout assigns positions. The browser draws arrows for declared relationships. A dashed red arrow denotes a deny rule. | Select a component or a rule to jump to its source. |
| LeanUI cards | LeanUI renders declaration attributes and related endpoints as text. Expandable groups show fields, invariants, rationale, contract clauses, phase gates and scenario steps. The same values appear in the downloadable graph. | Open **TodoItem** to read its three fields and two invariants. Select **Inspect TodoItem**, expand an invariant in the inspector and select its source line. |
| FerroUI controls | LeanUI's MVVM/XAML generator exports the same graph. The Rust process uses FerroUI Designer Core to structurally select the presentation from the full export, restore literal text, attach stable `x:Name` values and source coordinates, and return the parsed tree. | Select any control to see its exact XAML opening tag and source line. Generated wrappers inherit the closest declaration source. |
| Downloads | The controls tab offers the LeanUI graph and the XAML read by the designer. | Open either artifact to inspect the mapping. |

The source inspector retains the full Markdown and SDK diagnostics. The inventory shows unavailable entries and recorded lifecycle states. Cards carry declaration details including contracts, invariants and rationale. Explicit local Markdown links appear separately as **unverified** references. Source hyperlinks resolve within the selected snapshot. Documents are re-read on selection.

The exported graph contains only view containment connections. The layout receives a separate, temporary adjacency list. SpecChat policy statements become labels. The XAML adapter walks the exporter's parsed element tree to select presentation controls and exclude its app shell and proof banner. It does not depend on string offsets or fixed marker text. Designer Core accepts the final downloadable XAML; source markers are restored as XML-safe literals and controls inherit declaration coordinates where no direct source anchor exists.

## C# code graph

The [Roslyn exporter](../roslyn-class-graph/README.md) supplies a separate,
read-only view of observed code. It does not merge code facts into the SpecLang
model. From this directory in PowerShell 7:

```powershell
New-Item -ItemType Directory -Force artifacts | Out-Null
dotnet build ..\roslyn-class-graph\SpecChat.RoslynGraph.csproj
dotnet run --no-build --project ..\roslyn-class-graph\SpecChat.RoslynGraph.csproj -- ..\..\src\MCPServer\DotNet\SpecChat.Language\SpecChat.Language.csproj > artifacts\class-graph.json
$env:EXPLORER_CLASS_GRAPH = 'artifacts\class-graph.json'
# If LeanUI is not a sibling checkout, set $env:LEANUI_ROOT to its local root.
node --experimental-transform-types --import ./lean-loader.mjs server.mjs
```

Open [C# code graph](http://127.0.0.1:5187/class-graph). In **Types**, choose
`SpecChat.Language.Ast.Expr` and select the `AccessExpr` inheritance link. In
**Method calls**, search for `Parser.Match` and select the `Advance` call under
**Callees** to inspect `Parser.cs:57:9`. The coordinates are project-relative;
the viewer does not open or serve C# files. It reads one snapshot at startup and
requires neither the SpecChat reader nor the FerroUI designer. Restart to load
a different snapshot. Version 1 snapshots still open in **Types**.

LeanUI lays out the selected symbol and its direct neighbors. The downloadable
`.leanui-sln.json` contains Spatial Canvas cards and labeled links. Recursive
call sites are included in the exported method's card note because Spatial Canvas
does not retain self-links. Partial snapshots keep Roslyn diagnostics visible.
This view shows statically resolved calls, not runtime behavior, SpecLang
commitments, or proof.

On the SpecChat Language snapshot, `Expr` showed 10 types and 9 direct
relationships. Selecting the `AccessExpr` link showed `Ast/Expressions.cs:58:32`
in both desktop and narrow browser layouts. `Parser.Match` showed 18 methods
and 17 direct call edges. Both layouts showed the call to `Advance` at
`Parser.cs:57:9`, and the export retained that location and the `ParseImpliesExpr`
self-call at `Parser.cs:2251:26`. The standalone Studio UI was not exercised.

## Realization plan

With the same reader and LeanUI checkout, open
[Realization plan](http://127.0.0.1:5187/realization). The default TodoApp
manifest is `Executed`. The plan projects the SDK's parsed
authored components as project candidates, entities and enums as unassigned
type candidates, contracts as obligations, and topology allow/deny rules as
dependency permissions. Select a node or rule to see its SpecLang source
coordinate. Download the source-linked Spatial Canvas to review the plan in
LeanUI. It is not a generated implementation or an amendment to the spec.
It does not infer a class for each contract or choose which project owns an
entity. Page and visualization declarations remain separate UI candidates:
pages retain their route, host, concepts and source, while visualizations retain
their page/component links and interaction parameters. A partial parse leaves
its diagnostics visible.

The comparison area accepts the existing `EXPLORER_CLASS_GRAPH` snapshot if
its project filename matches one declared project candidate. New exports also
include its direct `.csproj` references. References to declared projects
are classified against deny and allow rules; an allowed but absent reference
is **not** a defect, and external projects remain outside the plan. A
missing, partial, older, or unrelated snapshot reports comparison unavailable
instead of claiming drift. To compare the [TodoApp sample](../../src/MCPServer/DotNet/examples/TodoApp/README.md),
build its solution and substitute `..\..\src\MCPServer\DotNet\examples\TodoApp\src\TodoApp.Console\TodoApp.Console.csproj`
for the Language project in the export command above. Restart the explorer
and open `/realization`. The Console project references Domain and Persistence.
Repeat with each project to inspect its outgoing references. This comparison
does not validate contracts or behavior. The XAML comparison is reported
independently and can show its own unavailable reason without a Roslyn snapshot.

The XAML comparison scans `.xaml` files only beneath the declared authored
component paths, without following symlinks, generated/output directories, or
test projects. The scan is bounded to 2,000 directories, 500 files, 2 MiB per
file, and 20 MiB total. A root
`Route` attribute or `x:Class` identifies a view; its containing component path
is the observed host. It reports declared pages with no observed view, observed
pages with no declaration, ambiguous identities, route mismatches and host
mismatches. Visualizations count as observed only when a XAML control has an
exact matching `x:Name`; absent names remain unverified. Missing component
directories, invalid XAML, partial specs or unresolved page hosts make the
comparison unavailable rather than asserting drift. This is a XAML-only
observation path: it does not parse Blazor `.razor` files or infer their routes.
PizzaShop's Client is specified as Blazor WASM, so XAML cannot verify its page
candidates; partial or unresolved collection inputs also keep comparison
unavailable rather than asserting drift.

## What ran

On 2026-12-06 the reader built against the existing SDK. Node 24.14.0 ran LeanUI checkout `9a225332`. Cargo built the Rust bridge against `ferroui-designer-core 0.7.0-preview.1` from checkout `f89dd209`. For this offline build, Cargo used an unmodified local source override for upstream roxmltree v0.20.0. The committed lock file uses its crates.io checksum.

Both focused generator regressions passed in Node's in-process test runner. One covers braces, XML-sensitive prose and inert HTML. The other checks that deny policies remain visible while exported edges express only containment. Browser inspection confirmed LeanUI and FerroUI selections opened original lines 54 and 64 in TodoApp, and that the designer's byte span recovered the selected XAML button. Checked the narrow layout and restored the desktop viewport. HTTP checks exercised the harness partial parse, an unavailable inventory document, and an unresolved endpoint in the broken-topology fixture.

The declaration-card update passed two focused projection tests and three generator tests. Desktop browser inspection confirmed the TodoItem fields, invariants and rationale, the AddItem contract clauses, and navigation from the ID invariant to Markdown line 114. At a 390-pixel viewport the Fields section collapsed and reopened with all three typed fields.

## Native preview status

The native preview loads exported XAML into a FerroUI desktop window using the
Vello CPU renderer. It built with Rust 1.96.0 against FerroUI revision
`f89dd209`; the window opened with the TodoApp export and remained running.
Cargo emitted warnings from FerroUI dependencies.

LeanUI currently emits the namespace
`https://github.com/wieslawsoltes/ferroui`, while this FerroUI revision
registers controls under `https://github.com/ferroui`. The native preview maps
that known legacy URI in memory before loading. The downloaded XAML remains
unchanged.

| Check | Result |
|---|---|
| Build | `cargo +1.96.0 build --manifest-path native/Cargo.toml --target-dir artifacts/native-target` succeeded. Rust 1.95.0 cannot compile the resolved `parlance 0.1.2` dependency. |
| Launch | The native window loaded the exported TodoApp XAML and reported the title **SpecChat architecture**. |

Build and launch the preview from this directory:

```powershell
cargo +1.96.0 build --manifest-path native/Cargo.toml --target-dir artifacts/native-target
```

Download XAML from the **FerroUI controls** tab to
`artifacts/Specification.xaml`, then run:

```powershell
& .\artifacts\native-target\debug\specchat-native-preview.exe .\artifacts\Specification.xaml
```

The browser Designer Core preview and native XAML loading exercise separate
paths.

See [DESIGN.md](DESIGN.md) for the design and acceptance criteria.
