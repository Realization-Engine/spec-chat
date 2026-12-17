# SpecChat -- System Manifest

## Tracking

| Field | Value |
|---|---|
| Created | 2026-12-17 |
| State | Draft |
| Reviewed | |
| Approved | |
| Executed | |
| Verified | |
| Dependencies | None (root document) |

## System

| Field | Value |
|---|---|
| System | SpecChat |
| Base spec | SpecChat.spec.md |
| Target | net10.0 |
| Spec count | 3 |

This manifest governs the specification collection for SpecChat's own language SDK
and MCP server. The base spec records the existing components, topology, constraints,
boundary contract, phases and platform realization. Feature, bug, decision and
amendment specs for SpecChat itself belong in this folder and reference the base.

## Lifecycle States

| State | Meaning | Tracked by |
|---|---|---|
| Draft | Written, not yet reviewed for correctness | Created date |
| Reviewed | Passed consistency check and grammar audit | Reviewed date |
| Approved | Ready to execute; decisions resolved, dependencies satisfied | Approved date |
| Executed | Code implemented or amendments applied to base spec | Executed date |
| Verified | Post-execution confirmation passed | Verified date |

**Rules:**
- States are sequential: Draft, Reviewed, Approved, Executed, Verified.
- A spec cannot skip states.
- Feature and bug specs enter Executed when their code implementation is complete.
- Amendment specs enter Executed when their corrections are applied to the base spec.
- The base spec describes existing code. It enters Executed when it has been
  validated against the source.
- Verified requires an independent check (test pass, audit or review).

## Tracking Block Convention

Every spec document contains a Tracking block immediately after the title and header
metadata, before the first content section. Its fields are Created, State, Reviewed,
Approved, Executed, Verified and Dependencies. Dependencies lists spec filenames that
must reach Executed before this spec can be executed, or "None".

## Document Type Registry

| Type | Purpose | Template |
|---|---|---|
| Base system spec | System skeleton: components, topology, phases, constraints, contracts | SpecChat.spec.md |
| Feature spec | New capability: component additions, entities, constraints, tests | (none yet) |
| Bug spec | Source-gap correction: root cause, fix, regression tests | (none yet) |
| Decision spec | Architecture choice: options, recommendation, rationale | (none yet) |
| Amendment spec | Corrections to existing spec | (none yet) |

## Conventions

### Writing Style
- No em-dashes. Use commas, semicolons, colons, or separate sentences.
- No emoticons.
- Precise file paths and source references.
- Component paths are relative to the repository root.

### Filenames
- Base spec: `SpecChat.spec.md`.
- Incremental specs: `{type}-{kebab-name}.spec.md`, for example
  `feature-realization-workflow.spec.md`.

## Spec Inventory

| Filename | Type | State | Tier | Dependencies |
|---|---|---|---|---|
| SpecChat.spec.md | Base | Draft | -- | None |
| feature-realization-workflow.spec.md | Feature | Draft | 1 | SpecChat.spec.md |
| feature-spec-collection-model.spec.md | Feature | Draft | 1 | SpecChat.spec.md |

## Execution Order

Specs are grouped into tiers by dependency. All specs in a tier can be executed in
parallel. A tier cannot begin until its dependencies have reached Executed. The base
spec is not tiered; it enters Executed when it has been validated against the source.

### Tier 1: Depends on the base spec

1. feature-realization-workflow.spec.md (depends on SpecChat.spec.md)
2. feature-spec-collection-model.spec.md (depends on SpecChat.spec.md)

## Open Items

- The realization workflow feature spec is filed as
  `feature-realization-workflow.spec.md`. Its analysis is in
  `docs/work-in-progress/realization-workflow/Realization-Workflow-Analysis.md`.
- The specification collection model is filed as
  `feature-spec-collection-model.spec.md`. Its LeanUI consumer remains an
  optional experiment outside the authored product components.
- Type ownership for realization plans is deferred to a separate amendment spec.
