# Specification Collection Model -- Feature Specification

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

This feature adds a read-only, versioned collection snapshot to
`SpecChat.Language`. It loads a manifest and its listed specification
documents into one neutral model that can be serialized as JSON. The
experimental Framework Explorer consumes that JSON to show the manifest
inventory, module documents, source-linked declarations, and explicit
cross-document Markdown links.

The collection model preserves document boundaries. It does not merge
declarations, infer authoritative ownership, or validate cross-document
semantics. Markdown links are presented as unverified references, not as
formal SpecLang seams. LeanUI remains an optional presentation dependency of
the experiment only.

## Purpose

When a system is decomposed into a root specification and module
specifications, the manifest describes document lifecycle and execution
dependencies, while the actual declarations and their source locations remain
distributed across files. The collection snapshot provides a single,
versioned read model for exploring those documents without changing SpecLang
or introducing a competing parser.

## Scope

In scope:

- Read a `.manifest.md` and every specification document listed in its
  inventory using `SpecChat.Language`.
- Preserve manifest inventory, lifecycle state, declared execution tier, and
  dependency information.
- Preserve per-document availability, parse status, diagnostics, declarations,
  and source coordinates.
- Extract explicit Markdown links between specification documents as
  presentation references marked unverified.
- Provide a versioned, deterministic JSON representation for non-MCP consumers.
- Use the model as input to the experimental Framework Explorer collection and
  module views.

Out of scope:

- SpecLang grammar changes or formal cross-document references.
- Cross-document semantic validation, ownership resolution, or declaration
  merging.
- Changes to the realization plan or comparison contracts.
- LeanUI or FerroUI dependencies in `SpecChat.Language`, `SpecChat.Mcp`, or
  any authored product component.
- MCP tools, lifecycle changes, code generation, or writes to specification
  files.
- Making the Framework Explorer a product component or a release gate.

## Model Ownership and Source Authority

The manifest is authoritative for collection membership, document type,
lifecycle state, declared tier, and declared dependencies. Each specification
document remains authoritative for its own declarations and commitments.

The root system specification retains system identity and system-wide
commitments. Module documents retain their module details. Repeated component
declarations are preserved in their source documents; the collection model
does not collapse them into one declaration or assert that matching names
establish ownership.

The snapshot is read-only derived data. It does not replace the Markdown
documents, change their lifecycle states, or make presentation relationships
authoritative.

## Collection Snapshot JSON

The loader accepts a repository root and a manifest path relative to that
root. The JSON contract has a required integer `schemaVersion`, initially `1`.
Paths in the snapshot are normalized repository-relative paths using `/`,
independent of the host operating system. Invalid or absolute input paths are
not emitted as paths, and no file outside the repository root is read.

```json
{
  "schemaVersion": 1,
  "manifest": {
    "path": "examples/Shop.manifest.md",
    "system": "Shop",
    "baseSpec": "examples/Shop.spec.md",
    "target": "net10.0",
    "declaredSpecCount": 2,
    "inventory": [
      {
        "path": "examples/Shop.spec.md",
        "type": "Base",
        "state": "Draft",
        "tier": null,
        "dependencies": []
      },
      {
        "path": "examples/Shop.Domain.spec.md",
        "type": "Module",
        "state": "Draft",
        "tier": 1,
        "dependencies": [
          "examples/Shop.spec.md"
        ]
      }
    ],
    "executionOrder": [
      {
        "tier": 1,
        "description": "Depends on the base spec",
        "documents": [
          "examples/Shop.Domain.spec.md"
        ]
      }
    ],
    "diagnostics": []
  },
  "documents": [
    {
      "path": "examples/Shop.spec.md",
      "availability": "available",
      "parseStatus": "complete",
      "diagnostics": [],
      "declarations": [
        {
          "id": "examples/Shop.spec.md#system:Shop",
          "kind": "system",
          "name": "Shop",
          "source": {
            "path": "examples/Shop.spec.md",
            "line": 24,
            "column": 1
          },
          "details": {
            "target": "net10.0",
            "responsibility": "Example system."
          },
          "members": []
        }
      ]
    },
    {
      "path": "examples/Shop.Domain.spec.md",
      "availability": "available",
      "parseStatus": "complete",
      "diagnostics": [],
      "declarations": [
        {
          "id": "examples/Shop.Domain.spec.md#component:Shop.Domain",
          "kind": "authoredComponent",
          "name": "Shop.Domain",
          "source": {
            "path": "examples/Shop.Domain.spec.md",
            "line": 20,
            "column": 5
          },
          "details": {
            "componentKind": "library",
            "path": "src/Shop.Domain",
            "responsibility": "Owns the example domain model."
          },
          "members": []
        }
      ]
    }
  ],
  "references": [
    {
      "kind": "markdownLink",
      "source": {
        "path": "examples/Shop.Domain.spec.md",
        "line": 12,
        "column": 1
      },
      "targetPath": "examples/Shop.spec.md",
      "targetFragment": "system-declaration",
      "targetStatus": "inCollection",
      "verification": "unverified"
    }
  ]
}
```

The example is illustrative of the shape, not an assertion that the shown
source line or declaration wording is fixed. The implementation must define
one deterministic mapping from supported AST declarations to `kind`,
`details`, and `members`, preserving nested contract clauses, fields,
invariants, rationale, gates, and scenario steps where those constructs are
present. `source` identifies the original Markdown location. Declaration IDs
are unique within a snapshot and deterministic for identical input.

The v1 status values are:

| Field | Values |
|---|---|
| `availability` | `available`, `missing`, `unreadable`, `invalidPath` |
| `parseStatus` | `complete`, `partial`, `failed`, `notAttempted` |
| `targetStatus` | `inCollection`, `missing`, `outsideCollection` |
| `verification` | `unverified` |

Inventory entries, declarations, diagnostics, and references retain source
order. Dependencies and document references resolve relative to the manifest
directory, then serialize as repository-relative paths. `path` is null only
when the input path cannot safely be represented within the repository root.

`availability` distinguishes an available document from a missing inventory
entry. `parseStatus` distinguishes a complete parse from a partial parse.
Diagnostics remain attached to the document that produced them, with severity
and source location when available. A missing or partially parsed document
must not prevent the rest of the collection from being represented.

The `references` array includes explicit local Markdown links found in the
loaded documents. Each reference records its target status and is always
marked `unverified`. A link may retain its fragment, but v1 does not assert
that the fragment names a declaration or valid heading. Manifest dependencies
are represented separately as manifest data and are not duplicated as
Markdown references. External URLs are not collection references.

## Contracts

```spec
contract ReadSpecCollection {
    requires repositoryRoot != "";
    requires manifestRelativePath != "";
    ensures result.schemaVersion >= 1;
    guarantees "The collection is derived from the manifest and listed
                specification files using SpecChat.Language.";
    guarantees "Every manifest inventory entry is represented, including
                entries whose document is missing or cannot be fully parsed.";
    guarantees "Each available document retains its own declarations,
                diagnostics, and source coordinates.";
    guarantees "Explicit Markdown links between collection documents are
                represented as unverified references.";
    guarantees "The result contains no absolute filesystem paths and does not
                write files or change lifecycle state.";
    guarantees "Resolved inventory paths and local Markdown references remain
                within the supplied repository root.";
}

contract SerializeSpecCollection {
    requires collection.schemaVersion >= 1;
    guarantees "The JSON representation follows the versioned collection
                snapshot shape declared in this specification.";
    guarantees "Identical manifest and document inputs produce structurally
                identical JSON independent of host operating system.";
}
```

## Experimental Framework Explorer Consumer

The Framework Explorer in
`experiments/framework-explorer/` is an optional consumer, not an authored
component. It reads the collection snapshot JSON and uses LeanUI for
presentation. It does not parse SpecLang independently and does not send
LeanUI types or serialized LeanUI artifacts back into `SpecChat.Language`.

The initial experiment presents:

- A collection map grouped by manifest tier, including lifecycle state and
  unavailable documents.
- A module view with declaration cards and source navigation.
- Explicit cross-document Markdown links, visually identified as unverified
  references rather than formal contract seams.

The viewer may open the source document at a selected coordinate. It must
display missing documents, parse diagnostics, and unresolved targets without
silently dropping them. Viewing is read-only and has no lifecycle effects.
The experiment is not an SDK validation gate and is not required to run when
building or testing SpecChat.

## Component Changes

The feature extends the existing SDK and its test project. It adds no product
component and no package dependency.

```spec
system SpecChat {
    target: "net10.0";
    responsibility: "Parse, validate and query SpecLang specifications,
                     including manifest-backed specification collections.";

    authored component SpecChat.Language {
        kind: library;
        path: "src/MCPServer/DotNet/SpecChat.Language";
        status: existing;
        responsibility: "Adds the read-only collection snapshot model and
                         loader using existing manifest and SpecLang parsing.";
        contract {
            guarantees "Collection loading reuses SpecChat.Language parsing
                        and reports diagnostics per document.";
            guarantees "Collection types have no LeanUI, FerroUI, filesystem
                        process, or MCP dependencies.";
        }
    }

    authored component SpecChat.Language.Tests {
        kind: tests;
        path: "src/MCPServer/DotNet/SpecChat.Language.Tests";
        status: existing;
        responsibility: "Tests collection inventory fidelity, partial and
                         missing documents, source coordinates, references,
                         and deterministic JSON serialization.";
    }
}
```

## Test Obligations

| Test obligation | Required evidence |
|---|---|
| Manifest fidelity | The snapshot preserves every inventory item, state, tier, dependency, and execution-order entry from a valid manifest. |
| Complete collection | A fixture collection produces one document entry per inventory item and retains declaration source coordinates. |
| Missing document | A listed but missing document remains in the snapshot with unavailable status and a diagnostic; other documents remain usable. |
| Partial parse | A document with parse diagnostics remains represented, with diagnostics attached to that document and successfully parsed declarations retained. |
| Markdown references | An explicit cross-document Markdown link retains source location, target path, and fragment, and is marked unverified. |
| No inferred seams | Matching component names or links do not create verified ownership or formal contract relationships. |
| Portable paths | Snapshot paths use normalized repository-relative `/` paths and contain no absolute paths. |
| Deterministic JSON | Repeated serialization of the same snapshot produces structurally identical JSON with the same schema version. |
| Read-only behavior | Loading and serializing a collection does not modify input documents or lifecycle fields. |
| Dependency boundary | The SDK collection model introduces no package references to LeanUI, FerroUI, or the MCP server. |

The Framework Explorer experiment separately demonstrates the collection map,
module drill-in, source navigation, and explicit unverified links using the
JSON contract. Its result is recorded independently from the SDK test gates.

## Open Items

- The exact public C# type names and the kind-specific `details` mapping are
  implementation design choices constrained by the JSON contract above.
- Formal cross-document ownership and contract references require a separate
  SpecLang amendment; v1 must not infer them.
- A realization-comparison overlay can be added after the collection snapshot
  and realization comparison outputs have stable identifiers. It is not
  required for the initial collection model.
