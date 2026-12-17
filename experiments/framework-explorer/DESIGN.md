# Framework explorer

A reader opens a manifest, chooses a specification, and follows an
architecture declaration to its responsibilities and original Markdown. The
same selected document has two inspectable presentations.

| Stage | Owner | Evidence of integration |
|---|---|---|
| Read the inventory, declarations and diagnostics | SpecChat.Language and the existing projection | A new console entry point emits the same source coordinates and recorded lifecycle. |
| Produce architecture cards | LeanUI core and HTML generator | A card shows the SDK declaration's populated attributes, grouped members and incident relationships. Systems contain component cards. Fields, invariants, contract clauses, rationale, gates and scenario steps are readable in the card. LeanUI child/parent edges describe presentation containment. |
| Inspect designer controls | FerroUI Designer Core | A Rust process structurally selects the generated presentation from LeanUI's full XAML, attaches stable `x:Name` values and source coordinates, and traverses the accepted document AST. |
| Inspect commitments | Browser host | A declaration selected from either presentation opens its detail and original source. |

Generate ordinary panels and text controls from the same presentation model.
Keep source text in literal fields. Host the LeanUI-generated markup with
scripting disabled in its frame. Represent unavailable documents, unresolvable
endpoints and partial parses explicitly. Creating a view has no lifecycle
effects.

Acceptance requires opening TodoApp, selecting a component in both
presentations, inspecting its original line, downloading the XAML accepted by
the Rust engine, and exercising a partial collection. Record separately which
stages ran and whether native control rendering was tested.

Every XAML control in the rendered presentation has an `x:Name` and a source
coordinate in the returned control tree. Declaration cards, buttons, text and
expanders anchor to their parsed SpecLang source; generated wrapper controls
inherit the closest declaration source. XAML literal markers are restored from
the Designer AST pass, and the final downloadable document is the same one
accepted by Designer Core. The application shell and demonstration proof banner
are excluded by walking the generated document structure, not by searching for
fixed text offsets.

The C# code graph is a separate inspection view. Its input is a local Roslyn
snapshot; it neither runs analysis nor treats observed relationships as
architecture policy. Acceptance uses the SpecChat Language snapshot: focus
`Expr` to inspect `AccessExpr` inheritance and focus `Parser.Match` to inspect
its direct call to `Advance`. The source coordinates must survive the LeanUI
Spatial Canvas export, including recursive call sites in the relevant card
note. Changing the focus or view must not change the snapshot or show transitive
relationships. Static calls make no claim about runtime dispatch or SpecLang
semantics.

The realization plan is a separate, pre-code projection of parsed SpecLang
declarations. Project candidates, unassigned type candidates and contract
obligations carry specification coordinates. Allow/deny edges are policy,
not observed calls or generated project references. Its downloadable LeanUI
canvas preserves node provenance and allowed links; deny rules remain in
card notes. A matching complete Roslyn snapshot can classify its direct
project references, but absence of an implementation or an allowed reference
does not establish a violation.

UI realization adds page and visualization candidates without changing the
SpecChat SDK or MCP contracts. A page candidate retains its declared route,
host, concepts and source coordinate. XAML under authored component paths is
the observed input: `Route` and the simple name from `x:Class` identify views,
and the containing component path identifies the observed host. Comparison
reports missing, undeclared, ambiguous, route-mismatched and wrong-host pages.
Visualization evidence is positive only for an exact matching `x:Name`;
without that explicit name it is unverified. Missing source paths, invalid
XAML, partial specs or unresolved page hosts make comparison unavailable
instead of implying drift. This reader does not interpret `.razor`, infer
Blazor routes, or treat XAML observations as SpecLang commitments.

The native preview is an optional visual check of the final exported XAML. It
does not validate behavior, bindings, routes or conformance. Its build and
launch result is recorded separately from the Designer Core parser tests and
the browser's control-tree inspection.
