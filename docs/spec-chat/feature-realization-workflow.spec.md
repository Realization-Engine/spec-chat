# Realization Workflow -- Feature Specification

## Tracking

| Field | Value |
|---|---|
| Created | 2026-12-17 |
| State | Draft |
| Reviewed | |
| Approved | |
| Executed | |
| Verified | |
| Dependencies | SpecChat.spec.md |

This feature adds a reviewable, planned-then-observed realization workflow to
SpecChat. A deterministic realization plan is projected from parsed SpecLang. A
read-only exporter reports the observed C# project structure of a solution. A
comparison reports where the observed project references agree or disagree with
the declared topology. Two MCP tools and a command-line gate expose the plan and
the comparison.

The design input is
`docs/work-in-progress/realization-workflow/Realization-Workflow-Analysis.md`.
Section 5 of that analysis lists the candidate components. Section 7 lists six
recommendations, all approved. Component paths are relative to the repository
root, as in `SpecChat.spec.md`.

## Purpose

Today the path from SpecLang to code is an agent's interpretation that is not
visible before code exists, and nothing records whether the resulting structure
matches the declared architecture. This feature adds two artifacts that make the
path reviewable:

```text
SpecLang -> realization plan -> implementation -> observed structure
              ^ review                               |
              +------------ comparison <-------------+
```

Authority is layered. Only the first layer is authoritative.

| Layer | Role | Produced by |
|---|---|---|
| SpecLang | Authoritative commitments | Spec authors |
| Realization plan | Derived, reviewable structure. Generated on demand, never stored or edited as an authority. | `SpecChat.Language` |
| Observed structure | Project structure the code contains, extracted read-only | `SpecChat.Observe` |
| Comparison | Structural agreement between plan and observed structure | `SpecChat.Language` |
| Tests and proofs | Evidence about behavior | Existing test projects |

A passing comparison establishes structural conformance of project references
only. It makes no claim about contracts, invariants or behavior.

## Scope

In scope:

- A versioned realization plan model and its projection from a `.spec.md` file
  or a `.manifest.md` collection, in `SpecChat.Language`.
- Making `GenerateScaffold` delegate to the plan projection, and fixing its
  ignored component `path` when a `dotnet solution` is declared.
- A separate observed-structure exporter for C# that accepts a `.slnx` and reports
  every listed project in one snapshot.
- A structural comparison of a plan with a snapshot, in `SpecChat.Language`.
- Two read-only MCP tools: `get_realization_plan` and `compare_realization`.
- A command-line entry point usable as a `phase` gate command.
- Test obligations and worked examples for TodoApp and PizzaShop.

Non-goals:

- No SpecLang grammar or semantics changes.
- No assignment of type candidates to projects and no ownership checking.
- No automatic code generation from the plan.
- No claim that a matching structure satisfies contracts, invariants or behavior.
- No lifecycle transitions performed by these tools.
- No method-level planning. Type, method and call graphs stay in the experiment.
- No comparison of package references, declared paths on disk or source layout.
- No exporter invocation from the MCP server or from the comparison command.
- No LeanUI dependency in any authored component.

## Approved Decisions

These decisions come from section 7 of the analysis and are settled.

| ID | Decision |
|---|---|
| D1 | This spec lives at `docs/spec-chat/feature-realization-workflow.spec.md` and depends on `SpecChat.spec.md`. |
| D2 | Type candidates stay unassigned to projects. Ownership checking is deferred to a separate SpecLang amendment, filed once the plan has been used on more than one collection. |
| D3 | The observed-structure exporter accepts a `.slnx` and reports all listed projects in one snapshot. |
| D4 | An observed reference matching a `deny` rule is an error. An observed reference with no matching `allow` or `deny` is a warning. An `allow` with no observed reference is informational. |
| D5 | The shared plan projection model lives in `SpecChat.Language`. `GenerateScaffold` delegates to it, and its ignored `path` bug is fixed with a focused regression test. |
| D6 | PizzaShop (`src/MCPServer/DotNet/examples/PizzaShop.spec.md`) is the second example after TodoApp. |

## Context

```spec
person SpecAuthor {
    description: "Human who writes SpecLang commitments and reviews
                  realization plans and comparison results.";
}

person AgentHost {
    description: "LLM agent that reads realization plans over MCP
                  and implements code guided by them.";
}

SpecAuthor -> SpecChat : "Reviews realization plans and runs realization gates.";
AgentHost -> SpecChat : "Requests realization plans and comparisons over MCP stdio.";
```

## System Declaration

The four existing components are redeclared with the kind and path recorded in
`SpecChat.spec.md` so that this document resolves every reference on its own.
The plan projection rejects redeclarations that disagree on kind or path.

```spec
system SpecChat {
    target: "net10.0";
    responsibility: "Parse, validate and query SpecLang specifications,
                     project them into realization plans, and compare
                     plans with observed C# project structure.";

    authored component SpecChat.Language {
        kind: library;
        path: "src/MCPServer/DotNet/SpecChat.Language";
        status: existing;
        responsibility: "SpecLang SDK. Gains the SpecChat.Language.Realization
                         namespace: the versioned realization plan model,
                         plan projection from a spec file or manifest
                         collection, the observed-structure snapshot model
                         and reader, and the structural comparison.";
    }

    authored component SpecChat.Mcp {
        kind: application;
        path: "src/MCPServer/DotNet/SpecChat.Mcp";
        status: existing;
        responsibility: "MCP stdio server. Gains get_realization_plan and
                         compare_realization. GenerateScaffold delegates
                         to the plan projection.";
    }

    authored component SpecChat.Language.Tests {
        kind: tests;
        path: "src/MCPServer/DotNet/SpecChat.Language.Tests";
        status: existing;
        responsibility: "Gains focused tests for plan projection, snapshot
                         reading and comparison.";
    }

    authored component SpecChat.Mcp.Tests {
        kind: tests;
        path: "src/MCPServer/DotNet/SpecChat.Mcp.Tests";
        status: existing;
        responsibility: "Gains focused tests for the two realization tools
                         and the GenerateScaffold path regression.";
    }

    authored component SpecChat.Observe {
        kind: application;
        path: "src/MCPServer/DotNet/SpecChat.Observe";
        status: new;
        responsibility: "Observed-structure exporter for C#, packaged as the
                         specchat-observe tool. Reads a trusted .slnx,
                         loads each listed project through MSBuildWorkspace
                         and writes one solution snapshot of projects and
                         direct project references as JSON.";
    }

    authored component SpecChat.Observe.Tests {
        kind: tests;
        path: "src/MCPServer/DotNet/SpecChat.Observe.Tests";
        status: new;
        responsibility: "Tests for the exporter against a fixture solution.";
    }

    authored component SpecChat.Cli {
        kind: application;
        path: "src/MCPServer/DotNet/SpecChat.Cli";
        status: new;
        responsibility: "Command-line entry point packaged as the specchat
                         tool. Provides plan-realization and
                         compare-realization for review and phase gates.
                         Never loads MSBuild projects.";
    }

    authored component SpecChat.Cli.Tests {
        kind: tests;
        path: "src/MCPServer/DotNet/SpecChat.Cli.Tests";
        status: new;
        responsibility: "Tests for command parsing, output and exit codes.";
    }

    consumed component Microsoft.Build.Locator {
        source: nuget("Microsoft.Build.Locator");
        version: "1.7.8";
        responsibility: "Locates the installed MSBuild for MSBuildWorkspace.";
        used_by: [SpecChat.Observe];
    }

    consumed component Microsoft.CodeAnalysis.Workspaces.MSBuild {
        source: nuget("Microsoft.CodeAnalysis.Workspaces.MSBuild");
        version: "5.0.0";
        responsibility: "Loads C# projects and their project references.";
        used_by: [SpecChat.Observe];
    }

    consumed component Microsoft.CodeAnalysis.CSharp.Workspaces {
        source: nuget("Microsoft.CodeAnalysis.CSharp.Workspaces");
        version: "5.0.0";
        responsibility: "C# workspace services required by MSBuildWorkspace.";
        used_by: [SpecChat.Observe];
    }

    consumed component xunit {
        source: nuget("xunit");
        version: "2.9.3";
        responsibility: "Unit testing framework.";
        used_by: [SpecChat.Language.Tests, SpecChat.Mcp.Tests,
                  SpecChat.Observe.Tests, SpecChat.Cli.Tests];
    }
}
```

The package versions match the experiment on `experiment/roslyn-class-graph`
(`experiments/roslyn-class-graph/SpecChat.RoslynGraph.csproj`). The four new
projects are added to `src/MCPServer/DotNet/SpecChat.slnx`.

## Data Specification

All realization JSON uses camelCase property names, enum values serialized as
camelCase strings, and omits no declared field: optional fields are written as
`null`. The model types are C# records in the `SpecChat.Language.Realization`
namespace.

### Source coordinates

```spec
entity SourceCoordinate {
    file: string;
    line: int;
    column: int;

    invariant "file present": file != "";
    invariant "line positive": line > 0;
    invariant "column positive": column > 0;

    rationale "file is relative to the directory of the plan entry
               document and uses forward slashes, so plans for the same
               input are identical on every machine.";
}
```

### Realization plan

```spec
enum EntryKind {
    specFile: "The entry is a single .spec.md file.",
    manifestFile: "The entry is a .manifest.md collection."
}

enum DocumentState {
    parsed: "Read, parsed and analyzed without errors.",
    partialParse: "Read, but parse or semantic analysis reported errors.",
    missingFile: "Listed by the manifest but not found or not readable."
}

enum TypeRole {
    entityType: "Projected from an entity declaration.",
    enumType: "Projected from an enum declaration."
}

enum PolicyKind {
    allowRule: "Projected from a topology allow rule.",
    denyRule: "Projected from a topology deny rule."
}

entity PlanDocument {
    file: string;
    specType: string?;
    lifecycleState: string?;
    state: DocumentState;
    diagnosticCount: int;

    rationale "specType and lifecycleState come from the manifest
               inventory row and are null for a single spec file entry.";
}

entity ProjectCandidate {
    name: string;
    projectKind: string;
    path: string;
    pathDeclared: bool;
    lifecycleStatus: string?;
    layer: string?;
    folder: string?;
    declaredAt: SourceCoordinate;

    invariant "name present": name != "";
    invariant "path present": path != "";

    rationale "path is the declared component path, reported verbatim.
               When no path is declared, path is src/{name} and
               pathDeclared is false. folder is the dotnet solution
               folder that lists the project, if any.";
}

entity TypeCandidate {
    name: string;
    role: TypeRole;
    owner: string?;
    declaredAt: SourceCoordinate;

    rationale "owner" {
        context "Assigning a type to a project needs language that
                 SpecLang does not have.";
        decision "owner is always null in schema version 1 (D2).";
        consequence "Type candidates are reported as planned and are
                     never compared with observed code.";
    }
}

entity ContractObligation {
    name: string;
    component: string?;
    clauseCount: int;
    declaredAt: SourceCoordinate;

    rationale "component names the authored component that embeds the
               contract, or is null for a top-level contract. An
               obligation does not imply an interface.";
}

entity DependencyPolicy {
    policy: PolicyKind;
    fromComponent: string;
    toComponent: string;
    resolved: bool;
    comparable: bool;
    declaredAt: SourceCoordinate;

    rationale "resolved is true when both endpoints are declared
               components. comparable is true when both endpoints
               are authored components; rules that name a consumed
               component are planned but never compared with
               project references.";
}

entity PlanDiagnostic {
    severity: string;
    message: string;
    location: SourceCoordinate?;
}

entity SolutionFolderLayout {
    name: string;
    projects: string[];
}

entity SolutionLayout {
    name: string;
    format: string;
    startup: string?;
    folders: SolutionFolderLayout[];
}

entity RealizationPlan {
    schemaVersion: int;
    entry: string;
    entryKind: EntryKind;
    systemName: string?;
    target: string?;
    documents: PlanDocument[];
    projects: ProjectCandidate[];
    types: TypeCandidate[];
    obligations: ContractObligation[];
    policies: DependencyPolicy[];
    solutionLayout: SolutionLayout?;
    diagnostics: PlanDiagnostic[];
    isPartial: bool;
    partialReasons: string[];

    invariant "schema version": schemaVersion == 1;
    invariant "partial plans explain why":
        isPartial implies count(partialReasons) >= 1;
}
```

### Observed structure snapshot

```spec
entity ObservedProject {
    name: string;
    path: string;
    isPartial: bool;
    projectReferences: string[];

    invariant "name present": name != "";

    rationale "name is the project file name without extension. path is
               the project file path relative to the .slnx directory,
               with forward slashes. projectReferences lists the names
               of directly referenced projects, sorted ordinally.";
}

entity ObservedStructure {
    schemaVersion: int;
    producer: string;
    solutionFile: string;
    isPartial: bool;
    projects: ObservedProject[];
    diagnostics: PlanDiagnostic[];

    invariant "schema version": schemaVersion == 1;

    rationale "The snapshot is language neutral. producer identifies the
               adapter, for example specchat-observe/csharp, so other
               language adapters can supply the same format later.";
}
```

### Comparison result

```spec
enum ComparisonState {
    compared: "Plan and snapshot were complete and related; findings are reported.",
    unavailable: "No structural claim is made; reasons explain why."
}

enum FindingKind {
    deniedReference: "Observed reference between planned projects matches a deny rule.",
    unplannedReference: "Observed reference from a planned project matches no allow or deny rule.",
    allowedNotObserved: "Allow rule between planned projects with no observed reference.",
    missingProject: "Planned project candidate not listed in the snapshot.",
    unplannedProject: "Snapshot project that matches no planned project candidate."
}

enum FindingSeverity {
    error: "Structural defect. Fails a realization gate.",
    warning: "Needs review. Does not fail a realization gate.",
    info: "Informational."
}

entity ComparisonFinding {
    finding: FindingKind;
    severity: FindingSeverity;
    project: string;
    reference: string?;
    rule: SourceCoordinate?;
    message: string;
}

entity RealizationComparison {
    schemaVersion: int;
    entry: string;
    snapshot: string;
    state: ComparisonState;
    reasons: string[];
    findings: ComparisonFinding[];
    errorCount: int;
    warningCount: int;
    infoCount: int;

    invariant "schema version": schemaVersion == 1;
    invariant "unavailable makes no claim":
        state == unavailable implies count(findings) == 0;
    invariant "unavailable explains why":
        state == unavailable implies count(reasons) >= 1;
    invariant "error count matches findings":
        errorCount <= count(findings);
}
```

## Behavior

### Plan projection

The projection is implemented by `RealizationPlanner` in
`SpecChat.Language.Realization`. It parses documents with the existing
`SpecBlockExtractor`, `Lexer`, `Parser` and `SemanticAnalyzer`, and reads files
through an injectable reader so tests can supply documents in memory.

1. **Entry.** A path ending in `.manifest.md` is a collection entry; a path
   ending in `.spec.md` is a single spec entry. Any other extension is rejected
   with an error result before projection.
2. **Collection order.** For a manifest, the documents are the base spec followed
   by each inventory filename in table order, resolved relative to the manifest
   directory, with duplicates removed. Every inventory row contributes,
   regardless of lifecycle state; its type and state are reported on the
   `PlanDocument`.
3. **Analysis.** Each readable document is parsed and analyzed independently.
   Parse or semantic errors set its state to `partialParse`. Warnings are copied
   into `diagnostics` but do not make the plan partial.
4. **System.** All `system` declarations in the collection must share one name.
   Different names produce an error diagnostic.
5. **Project candidates.** Every authored component becomes one project candidate,
   in collection order. A component redeclared in a later document must agree on
   `kind` and `path`; disagreement produces an error diagnostic that cites both
   declarations. The first declaration supplies `declaredAt`. When no kind is
   declared, `projectKind` is `classlib`, matching `GenerateScaffold`.
6. **Type candidates.** Every entity and enum becomes a type candidate with
   `owner` null (D2). A name declared more than once keeps its first declaration.
7. **Contract obligations.** Every named top-level contract and every contract
   embedded in an authored component becomes an obligation. Anonymous contracts
   are named `(anonymous)`, as in `ExtractContracts`.
8. **Policies.** Every topology rule becomes a policy in source order. An
   endpoint that is not a declared component sets `resolved` to false. A pair
   allowed in one document and denied in another produces an error diagnostic.
9. **Solution.** `dotnet solution` declarations with the same name merge: folder
   project lists are unioned per folder name in first-seen order. Different
   solution names produce an error diagnostic. A folder project that is not an
   authored component produces a warning. Each project candidate's `folder` is
   the first folder that lists it.
10. **Partial plans.** `isPartial` is true, with one reason per cause, when any
    document is `missingFile` or `partialParse`, any policy is unresolved, no
    system is declared, or the projection reported an error diagnostic.
11. **Determinism.** The same input produces byte-identical JSON. No timestamps,
    absolute paths or machine names appear in the output. `entry` is the entry
    path exactly as supplied by the caller.

### Observed structure exporter

`SpecChat.Observe` is a separate executable, `specchat-observe`, because loading a
project evaluates MSBuild and can run design-time tasks and source generators. It
is invoked explicitly by a person or a gate command on trusted local solutions.

```text
specchat-observe <solution.slnx> [--output <file>]
```

1. The argument must be an existing `.slnx` file. The exporter reads the
   solution XML and lists every `Project` element's `Path`, in document order,
   including projects inside solution folders.
2. Each listed project is opened with `MSBuildWorkspace` after
   `MSBuildLocator.RegisterDefaults()`. Its direct project references are mapped
   to referenced project names.
3. A project that cannot be found or loaded, or that reports workspace or
   compiler errors, is written with `isPartial: true` and a diagnostic. Any
   partial project, or two listed projects with the same name, makes the
   snapshot partial.
4. Output is the `ObservedStructure` JSON, to stdout or to `--output`.
   `producer` is `specchat-observe/csharp`. `solutionFile` is the argument as
   supplied. Projects appear in solution order.
5. Exit codes: `0` complete snapshot; `1` snapshot written but partial, or
   analysis failed; `2` invalid usage.
6. The exporter does not edit source, build outputs to the source tree, run the
   application or read Git history. It inspects the working tree as evaluated by
   MSBuild.

### Comparison

The comparison is implemented by `RealizationComparer` in
`SpecChat.Language.Realization`. It takes a plan and a snapshot and never loads
projects. Snapshots are read by `ObservedStructureReader`, which reports
unreadable JSON or an unsupported `schemaVersion` as an unavailable reason.

The comparison is `unavailable`, with no findings, when any of these hold:

- The plan is partial.
- The snapshot is missing, unreadable, not valid JSON or has an unsupported
  `schemaVersion`.
- The snapshot or any of its projects is partial.
- No snapshot project matches a planned project candidate.

Otherwise the state is `compared`. Snapshot projects match project candidates
by exact, case-sensitive name. Only policies with `comparable` true take part.
Findings follow D4:

| Finding | Condition | Severity |
|---|---|---|
| `deniedReference` | Observed reference A to B, both planned, matching a deny rule A to B | error |
| `unplannedReference` | Observed reference from planned A to B with no allow or deny rule for A to B, including B not planned | warning |
| `allowedNotObserved` | Allow rule A to B, both planned and observed, with no observed reference | info |
| `missingProject` | Planned project candidate not listed in the snapshot | warning |
| `unplannedProject` | Snapshot project that matches no planned project candidate | info |

Rules:

- An allow rule is a permission, not a required dependency, so its absence is
  informational.
- References from an unplanned project are not evaluated; the project itself is
  reported once as `unplannedProject`.
- The comparison does not use the topology's default policy; it follows the
  rules as written (D4).
- `deniedReference` and `allowedNotObserved` findings cite the rule's
  `declaredAt` coordinate in `rule`.
- Findings are ordered by severity (error, warning, info), then `project`, then
  `reference`, using ordinal comparison.
- Counts equal the number of findings at each severity.

### MCP tools

Two tools are added to `RealizationTools` in
`src/MCPServer/DotNet/SpecChat.Mcp/Tools/RealizationTools.cs`. Through the
MCP SDK's naming convention they appear as `get_realization_plan` and
`compare_realization`.

| Method | Parameters | Returns |
|---|---|---|
| `GetRealizationPlan` | `path`: absolute path to a `.spec.md` or `.manifest.md` file | `RealizationPlan` JSON |
| `CompareRealization` | `path`: as above; `snapshotPath`: absolute path to an `ObservedStructure` JSON file | `RealizationComparison` JSON |

Both tools follow `McpToolBoundary` and `ReadOnlyTools` from the base spec. A
missing entry file returns `SpecFileHelper.ErrorJson`. A missing or invalid
snapshot is not an error: it returns an `unavailable` comparison with a reason.
No tool runs the exporter. An MCP tool that runs the exporter, if wanted later,
needs its own spec because it executes MSBuild.

### GenerateScaffold delegation and path fix

`GenerateScaffold` keeps its parameter and output shape (`file`, `scaffold` with
`systemName`, `target`, `projects`, `solution`, `fileTree`, and `diagnostics`)
but builds them from a single-file `RealizationPlan`.

The bug: when a `dotnet solution` is declared, `fileTree` lists
`{project}/{project}.csproj` for each folder project, ignoring the component's
declared `path`. For TodoApp it lists `TodoApp.Console/TodoApp.Console.csproj`
although the spec declares `src/TodoApp.Console`.

The fix: when a solution is declared, `fileTree` lists `{solution}.{format}`
followed by `{path}/{name}.csproj` for every project candidate in declaration
order, where `path` is the candidate's path. Without a solution, `fileTree` is
unchanged: `{path}/{name}.csproj` for every project candidate.

### Gate command

`SpecChat.Cli` is packaged as the `specchat` .NET tool. It references only
`SpecChat.Language`, so running a gate never loads MSBuild projects.

```text
specchat plan-realization <entry.spec.md|entry.manifest.md>
specchat compare-realization <entry.spec.md|entry.manifest.md> --snapshot <file>
```

Both commands write the same JSON as the matching MCP tool to stdout and a
one-line summary to stderr.

| Exit code | `plan-realization` | `compare-realization` |
|---|---|---|
| 0 | Complete plan | Compared, no error findings (warnings allowed) |
| 1 | Not used | Compared, one or more error findings |
| 2 | Invalid usage or entry not found | Invalid usage or entry not found |
| 3 | Partial plan | Comparison unavailable |

A gate therefore runs the exporter and then the comparison:

```text
gate Observe {
    command: "specchat-observe TodoApp.slnx --output artifacts/realization/TodoApp.observed.json";
    expects: "exit code 0";
}

gate Topology {
    command: "specchat compare-realization TodoApp.manifest.md --snapshot artifacts/realization/TodoApp.observed.json";
    expects: "no denied references";
}
```

Snapshots are generated output and belong in the ignored `artifacts/` directory.

### LeanUI views

The realization plan, type graph and call graph views on
`experiment/roslyn-class-graph` (`experiments/framework-explorer/`) remain
experimental and optional. They depend on a local LeanUI checkout and Node's
experimental TypeScript loader. If kept, they consume the JSON written by
`specchat plan-realization` and `specchat compare-realization`. LeanUI is a
presentation of the neutral model, not its format, and no authored component in
this spec depends on LeanUI or Node.

## Topology

These rules extend the base `Dependencies` topology. A manifest plan combines
both.

```spec
topology RealizationDependencies {
    allow SpecChat.Observe -> SpecChat.Language;
    allow SpecChat.Cli -> SpecChat.Language;
    allow SpecChat.Observe.Tests -> SpecChat.Observe;
    allow SpecChat.Observe.Tests -> SpecChat.Language;
    allow SpecChat.Cli.Tests -> SpecChat.Cli;
    allow SpecChat.Cli.Tests -> SpecChat.Language;

    deny SpecChat.Mcp -> SpecChat.Observe;
    deny SpecChat.Cli -> SpecChat.Observe;
    deny SpecChat.Language -> SpecChat.Observe;
    deny SpecChat.Language -> SpecChat.Cli;
    deny SpecChat.Observe -> SpecChat.Mcp;
    deny SpecChat.Observe -> SpecChat.Cli;

    rationale {
        context "Loading a project evaluates MSBuild and can run
                 design-time tasks and source generators.";
        decision "Only SpecChat.Observe loads projects. The MCP server
                  and the gate command consume snapshots through
                  SpecChat.Language and never reference the exporter.";
        consequence "Plan and comparison stay cheap and side-effect
                     free. The exporter shares the snapshot model with
                     the comparison through SpecChat.Language.";
    }
}
```

Rendered topology, including the base rules:

```mermaid
flowchart LR
    classDef existing fill:#438DD5,stroke:#2E6295,color:#fff
    classDef added fill:#85BBF0,stroke:#5D99CF,color:#000

    Lang["SpecChat.Language<br/><i>library</i>"]:::existing
    Mcp["SpecChat.Mcp<br/><i>application</i>"]:::existing
    LangT["SpecChat.Language.Tests"]:::existing
    McpT["SpecChat.Mcp.Tests"]:::existing
    Obs["SpecChat.Observe<br/><i>application, new</i>"]:::added
    ObsT["SpecChat.Observe.Tests<br/><i>new</i>"]:::added
    Cli["SpecChat.Cli<br/><i>application, new</i>"]:::added
    CliT["SpecChat.Cli.Tests<br/><i>new</i>"]:::added

    Mcp --> Lang
    LangT --> Lang
    McpT --> Mcp
    McpT --> Lang
    Obs --> Lang
    Cli --> Lang
    ObsT --> Obs
    ObsT --> Lang
    CliT --> Cli
    CliT --> Lang
    Mcp -.-> |"DENIED"| Obs
    Cli -.-> |"DENIED"| Obs
```

## Constraints

```spec
constraint PlanIsProjection {
    scope: [SpecChat.Language, SpecChat.Mcp, SpecChat.Cli];
    rule: "The realization plan is generated on demand from parsed
           SpecLang. It is never stored as an input, edited, or used
           to override a specification.";

    rationale "A stored or edited plan would become a second source of
               truth. SpecLang remains the only authority.";
}

constraint StructuralClaimsOnly {
    scope: [SpecChat.Language, SpecChat.Mcp, SpecChat.Cli];
    rule: "Comparison results describe project references only. Messages
           and documentation never state or imply that a compared
           result satisfies contracts, invariants or behavior.";

    rationale "Structural agreement can be mistaken for correctness.
               Tests and proofs remain separate evidence.";
}

constraint ExplicitTrustedLoading {
    scope: [SpecChat.Observe];
    rule: "Projects are loaded only when a person or gate invokes
           specchat-observe with a solution path. No other component
           loads MSBuild projects or starts the exporter.";

    rationale "Loading untrusted projects runs code. Keeping the
               exporter explicit limits it to trusted local solutions.";
}

constraint RealizationNamespaceDependencies {
    scope: [SpecChat.Language];
    rule: "SpecChat.Language.Realization uses only the base class library
           and SpecChat.Language. It takes no package dependencies and
           has no MSBuild, Roslyn, LeanUI or MCP references.";

    rationale "D5 places the shared model in the language SDK. Keeping
               it dependency-free preserves the SDK's role as the one
               reusable implementation of SpecLang semantics.";
}

constraint FocusedTestRuns {
    scope: [SpecChat.Language.Tests, SpecChat.Mcp.Tests,
            SpecChat.Observe.Tests, SpecChat.Cli.Tests];
    rule: "During implementation run only the named test methods for the
           changed behavior, using --filter FullyQualifiedName~Class.Method.
           Phase gates are merge gates.";

    rationale "AGENTS.md requires focused validation during implementation.";
}
```

## Contracts

```spec
contract PlanProjection {
    requires entry != "";
    guarantees "Returns a RealizationPlan with schemaVersion 1 for any
                readable .spec.md or .manifest.md entry.";
    guarantees "Every project candidate, type candidate, obligation and
                policy carries the source coordinate of its declaration.";
    guarantees "Declared component paths are reported verbatim.";
    guarantees "Type candidates have a null owner.";
    guarantees "The plan is partial, with reasons, when a document is
                missing, a parse is partial, a policy endpoint is
                unresolved or redeclarations conflict.";
    guarantees "The same input produces byte-identical JSON.";
}

contract StructureExport {
    requires solutionPath != "";
    guarantees "Accepts only a .slnx path and reports every listed project
                in one ObservedStructure snapshot.";
    guarantees "Reports each project's direct project references by name.";
    guarantees "Marks the snapshot partial when any project fails to load
                or reports errors, and exits non-zero.";
    guarantees "Does not modify source files or run the analyzed application.";
}

contract StructuralComparison {
    guarantees "Reports unavailable, with reasons and no findings, when the
                plan is partial or the snapshot is missing, invalid,
                partial or unrelated.";
    guarantees "Reports an observed reference matching a deny rule as an error.";
    guarantees "Reports an observed reference with no matching allow or
                deny rule as a warning.";
    guarantees "Reports an allow rule with no observed reference as information.";
    guarantees "Never loads projects or runs MSBuild.";
}

contract McpRealizationTools {
    requires path != "";
    guarantees "get_realization_plan returns the PlanProjection result as JSON.";
    guarantees "compare_realization returns the StructuralComparison result
                as JSON for an existing snapshot file.";
    guarantees "A missing entry file is reported as a JSON error. A missing
                snapshot is reported as an unavailable comparison.";
    guarantees "Neither tool writes files or starts processes.";
}

contract ScaffoldDelegation {
    guarantees "GenerateScaffold builds its projects and fileTree from the
                single-file realization plan.";
    guarantees "When a dotnet solution is declared, every fileTree project
                entry uses the component's declared path.";
    guarantees "Output for a spec without a dotnet solution is unchanged.";
}

contract RealizationGate {
    guarantees "compare-realization exits 0 when compared with no error
                findings, 1 when any error finding exists, 2 on invalid
                usage and 3 when the comparison is unavailable.";
    guarantees "plan-realization exits 0 for a complete plan, 2 on invalid
                usage and 3 for a partial plan.";
    guarantees "Both commands write the same JSON as the MCP tools.";
}
```

## Phases

```spec
phase RealizationModel {
    produces: [SpecChat.Language, SpecChat.Language.Tests];

    gate Compile {
        command: "dotnet build src/MCPServer/DotNet/SpecChat.Language";
        expects: "zero errors";
    }

    gate Test {
        command: "dotnet test src/MCPServer/DotNet/SpecChat.Language.Tests --filter FullyQualifiedName~SpecChat.Language.Tests.Realization";
        expects: "all tests pass";
    }
}

phase RealizationServer {
    requires: RealizationModel;
    produces: [SpecChat.Mcp, SpecChat.Mcp.Tests];

    gate Compile {
        command: "dotnet build src/MCPServer/DotNet/SpecChat.Mcp";
        expects: "zero errors";
    }

    gate Test {
        command: "dotnet test src/MCPServer/DotNet/SpecChat.Mcp.Tests --filter FullyQualifiedName~SpecChat.Mcp.Tests.RealizationToolsTests";
        expects: "all tests pass";
    }
}

phase StructureExporter {
    requires: RealizationModel;
    produces: [SpecChat.Observe, SpecChat.Observe.Tests];

    gate Compile {
        command: "dotnet build src/MCPServer/DotNet/SpecChat.Observe";
        expects: "zero errors";
    }

    gate Test {
        command: "dotnet test src/MCPServer/DotNet/SpecChat.Observe.Tests";
        expects: "all tests pass";
    }
}

phase GateCommand {
    requires: RealizationModel;
    produces: [SpecChat.Cli, SpecChat.Cli.Tests];

    gate Compile {
        command: "dotnet build src/MCPServer/DotNet/SpecChat.Cli";
        expects: "zero errors";
    }

    gate Test {
        command: "dotnet test src/MCPServer/DotNet/SpecChat.Cli.Tests";
        expects: "all tests pass";
    }
}

phase Conformance {
    requires: RealizationServer, StructureExporter, GateCommand;

    gate Observe {
        command: "dotnet run --project src/MCPServer/DotNet/SpecChat.Observe -- src/MCPServer/DotNet/SpecChat.slnx --output artifacts/realization/SpecChat.observed.json";
        expects: "exit code 0";
    }

    gate Topology {
        command: "dotnet run --project src/MCPServer/DotNet/SpecChat.Cli -- compare-realization docs/spec-chat/SpecChat.manifest.md --snapshot artifacts/realization/SpecChat.observed.json";
        expects: "no denied references";
    }
}
```

The `Conformance` phase applies the feature to SpecChat itself: it observes
`SpecChat.slnx` after the four new projects are added and compares it with the
SpecChat collection, which includes this spec.

## Traces

```spec
trace RealizationRequirements {
    PlanProjection -> [SpecChat.Language, SpecChat.Language.Tests];
    StructuralComparison -> [SpecChat.Language, SpecChat.Language.Tests];
    StructureExport -> [SpecChat.Observe, SpecChat.Observe.Tests];
    McpRealizationTools -> [SpecChat.Mcp, SpecChat.Mcp.Tests];
    ScaffoldDelegation -> [SpecChat.Mcp, SpecChat.Mcp.Tests];
    RealizationGate -> [SpecChat.Cli, SpecChat.Cli.Tests];

    invariant "full coverage": all sources have count(targets) >= 1;
}
```

## Dynamic Scenario

```spec
dynamic PlanImplementCompare {
    1: AgentHost -> SpecChat.Mcp : "Calls get_realization_plan for the manifest.";
    2: SpecChat.Mcp -> SpecChat.Language : "Projects the collection into a realization plan.";
    3: SpecAuthor -> SpecChat.Observe : "Exports the observed structure of the trusted solution.";
    4: SpecAuthor -> SpecChat.Cli : "Runs compare-realization as a phase gate.";
    5: SpecChat.Cli -> SpecChat.Language : "Compares the snapshot with the plan.";
}
```

Rendered sequence:

```mermaid
sequenceDiagram
    autonumber
    actor author as SpecAuthor
    participant agent as AgentHost
    participant mcp as SpecChat.Mcp
    participant lang as SpecChat.Language
    participant obs as SpecChat.Observe
    participant cli as SpecChat.Cli

    agent->>mcp: Calls get_realization_plan for the manifest
    mcp->>lang: Projects the collection into a realization plan
    author->>obs: Exports the observed structure of the trusted solution
    author->>cli: Runs compare-realization as a phase gate
    cli->>lang: Compares the snapshot with the plan
```

## Test Obligations

Each test is named `Method_Scenario_ExpectedResult`. Fixtures live in
`tests/fixtures/realization/`, beside the existing `tests/fixtures/` files, and
TodoApp and PizzaShop specs are read from `src/MCPServer/DotNet/examples/`.
Snapshot fixtures are hand-written `ObservedStructure` JSON files. The PizzaShop
fixtures are `tests/fixtures/realization/PizzaShop.conformant.observed.json` and
`tests/fixtures/realization/PizzaShop.client-denied.observed.json`. Each test
would fail without the behavior it names.

### SpecChat.Language.Tests: `Realization.RealizationPlannerTests`

| Test | Verifies |
|---|---|
| `ProjectFile_TodoApp_ProducesExpectedCandidateCounts` | 4 project candidates, 1 type candidate, 5 obligations, 7 policies (4 allow, 3 deny), not partial |
| `ProjectFile_TodoApp_ReportsDeclaredPathsAndCoordinates` | `TodoApp.Console` path is `src/TodoApp.Console`, `pathDeclared` true, `declaredAt` line 74 column 5 |
| `ProjectFile_TodoApp_LeavesTypeCandidatesUnassigned` | `TodoItem` has a null owner (D2) |
| `ProjectFile_ComponentWithoutPath_UsesDefaultPath` | Default `src/{name}` with `pathDeclared` false |
| `ProjectFile_UnresolvedPolicyEndpoint_MarksPlanPartial` | Unresolved policy, `isPartial` true with a reason |
| `ProjectFile_ParseError_MarksPlanPartial` | Document state `partialParse`, plan partial |
| `ProjectFile_PolicyToConsumedComponent_IsNotComparable` | `resolved` true, `comparable` false |
| `ProjectManifest_MissingInventoryFile_MarksPlanPartial` | Document state `missingFile`, plan partial |
| `ProjectManifest_ConflictingComponentPath_ReportsError` | Error diagnostic citing both declarations, plan partial |
| `ProjectManifest_AllowAndDenyAcrossDocuments_ReportsError` | Cross-document contradiction, plan partial |
| `ProjectManifest_SpecChatCollection_IsComplete` | `docs/spec-chat/SpecChat.manifest.md` yields 8 project candidates and is not partial |
| `ProjectManifest_PizzaShop_ProducesExpectedProjectsAndPolicies` | 7 project candidates with declared paths, 13 policies (8 allow, 5 deny), not partial |
| `Project_SameInputTwice_ProducesIdenticalJson` | Byte-identical serialization |

### SpecChat.Language.Tests: `Realization.RealizationComparerTests`

| Test | Verifies |
|---|---|
| `Compare_TodoAppConformantSnapshot_ReportsNoErrorsOrWarnings` | `compared`, 0 errors, 0 warnings |
| `Compare_ReferenceMatchingDeny_ReportsError` | `deniedReference`, severity error, rule coordinate cited |
| `Compare_ReferenceWithoutRule_ReportsWarning` | `unplannedReference`, severity warning |
| `Compare_ReferenceToUnplannedProject_ReportsWarning` | Reference to an undeclared project is `unplannedReference` |
| `Compare_AllowWithoutReference_ReportsInfo` | `allowedNotObserved`, severity info |
| `Compare_PlannedProjectAbsent_ReportsMissingProjectWarning` | `missingProject`, severity warning |
| `Compare_SnapshotProjectNotPlanned_ReportsInfo` | `unplannedProject`, severity info, its references not evaluated |
| `Compare_PartialPlan_IsUnavailable` | `unavailable`, no findings |
| `Compare_PartialSnapshot_IsUnavailable` | `unavailable`, no findings |
| `Compare_UnrelatedSnapshot_IsUnavailable` | No matching project, `unavailable` |
| `Compare_UnsupportedSchemaVersion_IsUnavailable` | `unavailable` with a reason |
| `Compare_PizzaShopConformantSnapshot_ReportsNoErrorsOrWarnings` | The conformant fixture reports `compared`, 0 errors, 0 warnings, and 0 info findings |
| `Compare_PizzaShopClientReferencesDomain_ReportsDeniedError` | The denied fixture reports an error for `deny PizzaShop.Client -> PizzaShop.Domain` |

### SpecChat.Mcp.Tests: `RealizationToolsTests`

| Test | Verifies |
|---|---|
| `GenerateScaffold_TodoAppWithSolution_UsesDeclaredProjectPaths` | Regression for the ignored `path` bug. `fileTree` is exactly the five entries shown in the TodoApp example. |
| `GenerateScaffold_SpecWithoutSolution_KeepsFileTree` | Existing behavior preserved for specs without a solution |
| `GetRealizationPlan_TodoAppManifest_ReturnsPlan` | JSON plan with `entryKind` `manifestFile` |
| `GetRealizationPlan_MissingFile_ReturnsErrorJson` | Error JSON, no exception |
| `CompareRealization_TodoAppConformantSnapshot_ReturnsCompared` | `compared` with no errors |
| `CompareRealization_MissingSnapshot_ReturnsUnavailable` | `unavailable` with a reason |

### SpecChat.Observe.Tests: `StructureExporterTests`

Uses a fixture solution in `tests/fixtures/realization/two-projects/` with
`Fixture.slnx`, `App/App.csproj` and `Lib/Lib.csproj`, where `App` references
`Lib`. The fixture has no source files outside its project directories.

| Test | Verifies |
|---|---|
| `Export_TwoProjectSolution_ReportsProjectsAndReference` | Two projects, `App` references `Lib`, not partial, exit code 0 |
| `Export_ProjectPaths_AreRelativeToSolution` | `App/App.csproj` with forward slashes |
| `Export_SolutionListsMissingProject_MarksPartial` | Partial project and snapshot, exit code 1 |
| `Export_NonSlnxArgument_ReturnsUsageError` | Exit code 2, nothing written |
| `Export_SameSolutionTwice_ProducesIdenticalJson` | Deterministic output |

### SpecChat.Cli.Tests: `RealizationCommandTests`

Commands are tested in process through a `Run(args, stdout, stderr)` entry point.

| Test | Verifies |
|---|---|
| `CompareRealization_ConformantSnapshot_ExitsZero` | Exit code 0 |
| `CompareRealization_WarningsOnly_ExitsZero` | Warnings do not fail the gate |
| `CompareRealization_DeniedReference_ExitsOne` | Exit code 1 |
| `CompareRealization_Unavailable_ExitsThree` | Exit code 3 |
| `CompareRealization_MissingSnapshotOption_ExitsTwo` | Exit code 2 |
| `PlanRealization_PartialPlan_ExitsThree` | Exit code 3 |

## Example: TodoApp

Input: `src/MCPServer/DotNet/examples/TodoApp.manifest.md`, whose only document
is `TodoApp.spec.md`. These excerpts show the expected output shape; elided
entries are marked with `...`.

### Plan

`specchat plan-realization src/MCPServer/DotNet/examples/TodoApp.manifest.md`

```json
{
  "schemaVersion": 1,
  "entry": "src/MCPServer/DotNet/examples/TodoApp.manifest.md",
  "entryKind": "manifestFile",
  "systemName": "TodoApp",
  "target": "net10.0",
  "documents": [
    { "file": "TodoApp.spec.md", "specType": "Base", "lifecycleState": "Reviewed",
      "state": "parsed", "diagnosticCount": 0 }
  ],
  "projects": [
    { "name": "TodoApp.Domain", "projectKind": "library", "path": "src/TodoApp.Domain",
      "pathDeclared": true, "lifecycleStatus": "new", "layer": null, "folder": "src",
      "declaredAt": { "file": "TodoApp.spec.md", "line": 54, "column": 5 } },
    { "name": "TodoApp.Console", "projectKind": "application", "path": "src/TodoApp.Console",
      "pathDeclared": true, "lifecycleStatus": "new", "layer": null, "folder": "src",
      "declaredAt": { "file": "TodoApp.spec.md", "line": 74, "column": 5 } },
    "..."
  ],
  "types": [
    { "name": "TodoItem", "role": "entityType", "owner": null,
      "declaredAt": { "file": "TodoApp.spec.md", "line": 109, "column": 1 } }
  ],
  "obligations": [
    { "name": "AddItem", "component": null, "clauseCount": 3,
      "declaredAt": { "file": "TodoApp.spec.md", "line": 143, "column": 1 } },
    "..."
  ],
  "policies": [
    { "policy": "allowRule", "fromComponent": "TodoApp.Console", "toComponent": "TodoApp.Domain",
      "resolved": true, "comparable": true,
      "declaredAt": { "file": "TodoApp.spec.md", "line": 175, "column": 5 } },
    { "policy": "denyRule", "fromComponent": "TodoApp.Domain", "toComponent": "TodoApp.Persistence",
      "resolved": true, "comparable": true,
      "declaredAt": { "file": "TodoApp.spec.md", "line": 181, "column": 5 } },
    "..."
  ],
  "solutionLayout": {
    "name": "TodoApp", "format": "slnx", "startup": "TodoApp.Console",
    "folders": [
      { "name": "src", "projects": ["TodoApp.Console", "TodoApp.Domain", "TodoApp.Persistence"] },
      { "name": "tests", "projects": ["TodoApp.Domain.Tests"] }
    ]
  },
  "diagnostics": [],
  "isPartial": false,
  "partialReasons": []
}
```

The plan has 4 project candidates, 1 type candidate, 5 obligations and 7
policies, matching the prototype result recorded in the analysis.

### Observed structure

`specchat-observe TodoApp.slnx --output artifacts/realization/TodoApp.observed.json`
on the implementation from `experiment/roslyn-class-graph` at `7ea984d`:

```json
{
  "schemaVersion": 1,
  "producer": "specchat-observe/csharp",
  "solutionFile": "TodoApp.slnx",
  "isPartial": false,
  "projects": [
    { "name": "TodoApp.Console", "path": "src/TodoApp.Console/TodoApp.Console.csproj",
      "isPartial": false, "projectReferences": ["TodoApp.Domain", "TodoApp.Persistence"] },
    { "name": "TodoApp.Domain", "path": "src/TodoApp.Domain/TodoApp.Domain.csproj",
      "isPartial": false, "projectReferences": [] },
    { "name": "TodoApp.Persistence", "path": "src/TodoApp.Persistence/TodoApp.Persistence.csproj",
      "isPartial": false, "projectReferences": ["TodoApp.Domain"] },
    { "name": "TodoApp.Domain.Tests", "path": "tests/TodoApp.Domain.Tests/TodoApp.Domain.Tests.csproj",
      "isPartial": false, "projectReferences": ["TodoApp.Domain"] }
  ],
  "diagnostics": []
}
```

### Comparison

All four observed references match allow rules, so the comparison has no errors
or warnings and the gate exits 0:

```json
{
  "schemaVersion": 1,
  "entry": "TodoApp.manifest.md",
  "snapshot": "artifacts/realization/TodoApp.observed.json",
  "state": "compared",
  "reasons": [],
  "findings": [],
  "errorCount": 0,
  "warningCount": 0,
  "infoCount": 0
}
```

If `TodoApp.Domain` gained a reference to `TodoApp.Persistence`, the comparison
reports one error and the gate exits 1:

```json
{
  "finding": "deniedReference",
  "severity": "error",
  "project": "TodoApp.Domain",
  "reference": "TodoApp.Persistence",
  "rule": { "file": "TodoApp.spec.md", "line": 181, "column": 5 },
  "message": "TodoApp.Domain references TodoApp.Persistence, which is denied."
}
```

If `TodoApp.Domain.Tests` also referenced `TodoApp.Persistence`, which no rule
mentions, the comparison adds an `unplannedReference` warning and the gate still
exits 0.

### GenerateScaffold fileTree

For `TodoApp.spec.md`, before the fix:

```text
TodoApp.slnx
TodoApp.Console/TodoApp.Console.csproj
TodoApp.Domain/TodoApp.Domain.csproj
TodoApp.Persistence/TodoApp.Persistence.csproj
TodoApp.Domain.Tests/TodoApp.Domain.Tests.csproj
```

After the fix, in component declaration order with declared paths:

```text
TodoApp.slnx
src/TodoApp.Domain/TodoApp.Domain.csproj
src/TodoApp.Persistence/TodoApp.Persistence.csproj
src/TodoApp.Console/TodoApp.Console.csproj
tests/TodoApp.Domain.Tests/TodoApp.Domain.Tests.csproj
```

## Example: PizzaShop

PizzaShop (`src/MCPServer/DotNet/examples/PizzaShop.spec.md`) is the second
example (D6). It declares 7 authored components across `src` and `tests` and a
topology of 8 allow and 5 deny rules, so it exercises the projection and the
comparison on a larger graph than TodoApp.

PizzaShop has no implementation in this repository. Its two comparison
fixtures are hand-written `ObservedStructure` snapshots in
`tests/fixtures/realization/`. Both list all seven projects and use paths
relative to the PizzaShop solution:

| Project | Path | Project references in the conformant fixture |
|---|---|---|
| `PizzaShop.Api` | `src/PizzaShop.Api/PizzaShop.Api.csproj` | `PizzaShop.Domain`, `PizzaShop.Infrastructure`, `PizzaShop.Shared` |
| `PizzaShop.Client` | `src/PizzaShop.Client/PizzaShop.Client.csproj` | `PizzaShop.Shared` |
| `PizzaShop.Domain` | `src/PizzaShop.Domain/PizzaShop.Domain.csproj` | none |
| `PizzaShop.Infrastructure` | `src/PizzaShop.Infrastructure/PizzaShop.Infrastructure.csproj` | `PizzaShop.Domain` |
| `PizzaShop.Shared` | `src/PizzaShop.Shared/PizzaShop.Shared.csproj` | none |
| `PizzaShop.Domain.Tests` | `tests/PizzaShop.Domain.Tests/PizzaShop.Domain.Tests.csproj` | `PizzaShop.Domain` |
| `PizzaShop.Client.Tests` | `tests/PizzaShop.Client.Tests/PizzaShop.Client.Tests.csproj` | `PizzaShop.Client`, `PizzaShop.Shared` |

`PizzaShop.client-denied.observed.json` has the same seven projects and
references, except `PizzaShop.Client` also references `PizzaShop.Domain`.
That fixture must produce one `deniedReference` error. The conformant fixture
must produce no errors, warnings or info findings. Both snapshots have
`schemaVersion` 1, `producer` `specchat-observe/csharp`, `isPartial` false, and
an empty diagnostics list; every listed project's `isPartial` is false.

The `Conformance` phase supplies real observed evidence on a second solution by
comparing `SpecChat.slnx` with the SpecChat collection.

## Open Items

- Type ownership: a SpecLang amendment to assign types to components (D2),
  filed after the plan has been used on more than one collection.
- Declared paths are planned but not compared with observed project paths,
  because path bases differ between collections (TodoApp paths are relative to
  its solution; SpecChat paths are relative to the repository root).
- An MCP tool that runs the exporter, if wanted, needs a separate spec.
- Package references and consumed components are not compared.
