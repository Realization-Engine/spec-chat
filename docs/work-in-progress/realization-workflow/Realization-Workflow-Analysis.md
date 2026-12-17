# Realization Workflow -- Analysis

| Field | Value |
|---|---|
| Created | 2026-12-17 |
| Status | Draft analysis (input to a future feature spec) |
| Branch | `spec/realization-workflow` |
| Evidence | `experiment/roslyn-class-graph` at `7ea984d` (local, not pushed) |

This document analyzes whether and how SpecChat should adopt a planned-then-observed
realization workflow. It is not a specification. It records what an experiment
showed, how the idea relates to existing SpecChat tools, and which decisions a
feature spec must make.

## 1. Problem

Today the path from a SpecLang specification to code is an agent's interpretation:

```text
SpecLang -> LLM interpretation -> C#
```

The interpretation is not visible before code exists, and nothing records whether
the resulting structure matches the declared architecture. Reviewers see the spec
and the code, but not the structural plan that connected them.

## 2. Proposed workflow

```text
SpecLang -> realization plan -> implementation -> observed structure
              ^ review                               |
              +------------ comparison <-------------+
```

1. **Author commitments in SpecLang.** Components, entities, contracts and topology
   rules remain the only authority.
2. **Review a realization plan before implementation.** A deterministic projection
   of the parsed spec shows project candidates, type candidates, contract
   obligations and dependency permissions. Each item cites its SpecLang source
   coordinate.
3. **Implement.** An agent or person writes the code. The plan guides structure;
   it does not generate code.
4. **Compare.** A read-only analysis of the implementation reports its observed
   structure, which is compared with the plan.

Authority is layered:

| Layer | Role |
|---|---|
| SpecLang | Authoritative commitments |
| Realization plan | Derived, reviewable structure. Never edited independently. |
| Observed structure | What the code contains, extracted read-only |
| Tests and proofs | Evidence about behavior |

## 3. Evidence from the experiment

All work is on the local branch `experiment/roslyn-class-graph`.

| Commit | Content |
|---|---|
| `62e8cda` | Roslyn exporter: class and interface nodes, direct inheritance and implementation edges, source coordinates, diagnostics |
| `d5d415b` | Framework Explorer view of type neighborhoods, exported as a LeanUI Spatial Canvas |
| `e684859` | Schema version 2: method nodes and direct, statically resolved call edges |
| `a64b300` | Realization plan view and project-reference comparison |
| `7ea984d` | TodoApp implemented as a .NET 10 console solution from `TodoApp.spec.md` |

What was verified:

- The realization plan for `TodoApp.manifest.md` produced 10 nodes (4 project
  candidates, 1 type candidate, 5 contract obligations) and 7 policies (4 allow,
  3 deny), each linked to its source line.
- After TodoApp was implemented, Roslyn snapshots of all four projects were
  compared with the plan. Every observed project reference matched an allow
  rule. No deny violations, unplanned references or external references were
  reported.
- Focused tests covered plan projection, unavailable comparisons (no snapshot,
  unrelated project, partial snapshot, partial spec), and the distinction between
  denied, unplanned and allowed-but-absent references.
- Three TodoApp domain tests passed, and a scripted console session confirmed
  persistence and ID retention across restarts.

What was not verified:

- Any example other than TodoApp.
- Comparison of a whole solution in one run. The prototype compares one project
  snapshot at a time.
- Contracts, invariants or behavior. The comparison is structural only.
- The plan's sufficiency for automatic code generation. TodoApp was written by an
  agent with the plan as guidance.
- LeanUI Studio. Exported canvases were checked with LeanUI's parser, not opened
  in Studio.

## 4. Existing SpecChat capabilities

`SpecChat.Mcp/Tools/RealizationTools.cs` and `SpecValidationTools.cs` already
cover parts of this workflow. A feature spec should extend them, not duplicate
them.

| Existing tool | Relevance |
|---|---|
| `GenerateScaffold` | Already a deterministic projection of authored components into projects and solution folders. Closest existing equivalent of a realization plan. |
| `SpecToInterface` | Generates C# text for an entity, contract or enum. The plan deliberately does not decide whether a contract becomes an interface. |
| `ExtractContracts`, `ExtractEntities` | Supply type candidates and contract obligations. |
| `ExtractPhaseGates` | Phase gates are the natural place to run a structural comparison. |
| `ValidateTopology` | Checks topology rules against declared components in the spec. It does not inspect code. |

Two observations on `GenerateScaffold` that the feature spec should resolve:

1. It reads only the first `system` and first `dotnet solution` declaration in a
   file, and it operates on one file rather than a manifest collection.
2. When a `dotnet solution` is declared, its `fileTree` entries use
   `{project}/{project}.csproj`. This ignores the component's declared `path`
   and the solution folder. For TodoApp it would list
   `TodoApp.Console/TodoApp.Console.csproj`, whereas the spec declares
   `src/TodoApp.Console`. The prototype plan used the declared `path`.

## 5. Candidate components

### 5.1 Realization plan model and projection

A neutral, versioned JSON model derived from the parsed AST: project candidates
with declared paths, type candidates, contract obligations, dependency
permissions and diagnostics, each with a source coordinate. It must mark a plan
as partial when a document is missing, a parse is partial, or a policy endpoint
is unresolved.

Placement options:

| Option | Benefit | Cost |
|---|---|---|
| A. Extend `GenerateScaffold` | One projection, existing tool surface | Changes an existing tool's output; single-file limitation remains |
| B. New library consumed by `SpecChat.Mcp` | Reusable by MCP, CLI and viewers; testable in isolation | One more project |
| C. Inside `SpecChat.Language` | Close to the AST | Mixes realization concerns into the language SDK, which `AGENTS.md` reserves for language semantics |

Option B appears to fit best. `GenerateScaffold` could then delegate to it.

### 5.2 Observed structure exporter

The Roslyn exporter loads a trusted `.csproj` through `MSBuildWorkspace`.
Loading a project evaluates MSBuild and can run design-time tasks and source
generators.

- It should remain a separate executable, invoked explicitly, rather than load
  projects inside the MCP server process by default.
- The comparison should accept its JSON output, so other language adapters could
  supply the same format later.
- Version 2 already includes types, methods, calls and direct project references.
  Only project references are used by the comparison today.

### 5.3 Comparison

The prototype's semantics:

| Result | Meaning | Treated as defect |
|---|---|---|
| Denied | Observed reference matches a deny rule | Yes |
| Unplanned | Observed reference to a declared project with no allow rule | Needs review |
| Allowed, not observed | Allow rule with no matching reference | No. An allow rule is a permission. |
| External | Reference to a project not declared in the spec | Outside the plan |
| Unavailable | No snapshot, unrelated or partial snapshot, or partial spec | No claim is made |

The feature spec should confirm whether unplanned references are warnings or
errors, and whether this depends on the topology's default policy.

### 5.4 MCP tools

Possible additions to `RealizationTools`:

- `get_realization_plan(path)`: returns the plan for a spec or manifest.
- `compare_realization(path, snapshotPath)`: compares an existing snapshot with
  the plan.

Running the exporter from MCP, if allowed at all, should be a separate, explicit
tool because it executes MSBuild.

### 5.5 Gate command

A command-line entry point that exits non-zero on denied references would let a
`phase` gate run the comparison without any SpecLang change:

```spec
gate Topology {
    command: "specchat compare-realization TodoApp.manifest.md";
    expects: "no denied references";
}
```

The command name is illustrative. Passing such a gate establishes structural
conformance only.

### 5.6 LeanUI views

The Framework Explorer's realization plan, type graph and call graph views
depend on a local LeanUI checkout and Node's experimental TypeScript loader.
They should remain experimental and optional. LeanUI is a presentation of the
neutral model, not its format.

## 6. Non-goals

- No SpecLang grammar or semantics changes in the first feature spec.
- No automatic code generation from the plan.
- No claim that a matching structure satisfies contracts, invariants or behavior.
- No lifecycle transitions performed by these tools.
- No method-level planning. Method graphs remain an inspection aid.

## 7. Open questions and recommendations

1. **Where does the feature spec live?** Resolved. SpecChat now has its own
   collection in `docs/spec-chat/`: `SpecChat.spec.md` (base spec describing the
   four existing projects, topology, constraints, boundary contract and phases)
   and `SpecChat.manifest.md`. The feature spec will be
   `docs/spec-chat/feature-realization-workflow.spec.md`.
2. **Ownership of type candidates.** The plan leaves entities unassigned to a
   project. **Recommendation:** keep types unassigned in this feature and report
   them as planned without checking ownership. Declaring ownership needs a
   SpecLang amendment; file it separately once the plan has been used on more
   than one collection.
3. **Whole-solution comparison.** **Recommendation:** yes. Accept a `.slnx` and
   report every listed project in one snapshot. Project references are a
   solution-level property, so a per-project snapshot cannot detect a missing
   or unplanned edge on its own.
4. **Severity of unplanned references.** **Recommendation:** an observed
   reference that matches a `deny` rule is an error. An observed reference with
   no matching `allow` or `deny` is a warning. An `allow` rule with no observed
   reference is informational. This follows the topology as written and does not
   need new language.
5. **Relationship to `GenerateScaffold`.** **Recommendation:** move the
   projection into a shared model in `SpecChat.Language` (or a new library if
   review prefers to keep the SDK purely linguistic), and make `GenerateScaffold`
   delegate to it. Fix the ignored `path` bug as part of that change, with a
   focused regression test.
6. **Second example.** **Recommendation:** use PizzaShop. It is an existing
   collection with more components than TodoApp, so it exercises the projection
   and comparison on a larger topology before acceptance.

## 8. Risks

| Risk | Mitigation |
|---|---|
| The plan becomes a second source of truth | Generate it on demand from SpecLang; never store or edit it as an authority |
| Structural agreement is mistaken for correctness | Label results as topology checks; keep tests and proofs separate |
| Loading untrusted projects runs code | Keep the exporter explicit and limited to trusted local projects |
| Tool surface growth | Add two MCP tools; keep viewers outside the MCP server |
| Evidence from one example | Validate on a second collection before acceptance |

## 9. Recommended next steps

1. Review the recommendations in section 7 and the new base spec in
   `docs/spec-chat/`.
2. Draft the feature spec: purpose, component additions (5.1 to 5.5), test
   obligations and an example based on TodoApp.
3. After review, implement on a separate branch, reusing the experiment's
   comparison logic and tests where they fit.
