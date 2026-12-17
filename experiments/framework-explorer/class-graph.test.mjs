import assert from 'node:assert/strict';
import test from 'node:test';
import {parseAndNormalizeSolution, serializeSolution} from '@leanui/core';
import {readClassSnapshot} from './class-graph.mjs';

const source = {path: 'Types.cs', line: 12, column: 26};
const types = ['Base', 'Child', 'Grandchild', 'IContract', 'Unrelated'].map(name => ({
  id: `T:${name}`, name, kind: name === 'IContract' ? 'interface' : 'class', declarations: [source]
}));
const edges = [
  {from: 'T:Child', to: 'T:Base', kind: 'inherits', evidence: [source, {...source, path: 'Other.cs', line: 6}]},
  {from: 'T:Grandchild', to: 'T:Child', kind: 'inherits', evidence: [source]},
  {from: 'T:Child', to: 'T:IContract', kind: 'implements', evidence: [source]}
];
const graph = {schemaVersion: 1, project: 'Example.csproj', isPartial: false, diagnostics: [], nodes: types, edges};

test('projects only direct relationships and keeps source evidence through LeanUI export', () => {
  const {catalog, neighborhood} = readClassSnapshot(graph);
  assert.equal(catalog.hasCalls, false);
  assert.deepEqual(catalog.methods, []);
  const base = neighborhood('T:Base');
  assert.deepEqual(base.nodes.map(t => t.id), ['T:Base', 'T:Child']);
  assert.equal(base.edges.length, 1);
  assert.deepEqual(base.edges[0].evidence, edges[0].evidence);

  const snapshot = neighborhood('T:Child');
  assert.deepEqual(snapshot.nodes.map(t => t.id), ['T:Child', 'T:Base', 'T:Grandchild', 'T:IContract']);
  assert.equal(snapshot.edges.length, 3);
  const canvas = parseAndNormalizeSolution(serializeSolution(snapshot.solution)).canvases[0];
  assert.equal(canvas.cards.length, 4);
  assert.equal(canvas.cards.find(c => c.id === 'T:Base').noteText, 'Types.cs:12:26');
  assert.notEqual(canvas.cards.find(c => c.id === 'T:Base').x, canvas.cards.find(c => c.id === 'T:Child').x);
  assert.deepEqual(canvas.links.map(l => [l.fromCardId, l.toCardId, l.label]), [
    ['T:Child', 'T:Base', 'inherits: Types.cs:12:26, Other.cs:6:26'],
    ['T:Grandchild', 'T:Child', 'inherits: Types.cs:12:26'],
    ['T:Child', 'T:IContract', 'implements: Types.cs:12:26']
  ]);
});

test('keeps partial diagnostics and rejects unsupported versions and dangling edges', () => {
  const diagnostic = {id: 'CS0246', severity: 'error', message: 'A type could not be resolved.', source};
  const snapshot = readClassSnapshot({...graph, isPartial: true, diagnostics: [diagnostic]});
  assert.deepEqual(snapshot.catalog.diagnostics, [diagnostic]);
  assert.equal(snapshot.catalog.isPartial, true);
  assert.match(snapshot.neighborhood('T:Unrelated').solution.description, /^Partial snapshot of/);
  assert.deepEqual(snapshot.neighborhood('T:Unrelated').edges, []);
  assert.throws(() => snapshot.neighborhood('T:Missing'), /Choose a type/);
  assert.throws(() => readClassSnapshot({...graph, schemaVersion: 3}), /schema version 1 or 2/);
  assert.throws(() => readClassSnapshot({...graph, schemaVersion: 2, methods: []}), /schema version 1 or 2/);
  assert.throws(() => readClassSnapshot({...graph, edges: [{...edges[0], to: 'T:Missing'}]}), /invalid or duplicate relationship/);
});

test('projects callers, callees and recursive evidence without transitive calls', () => {
  const declaration = {...source, path: 'Parser.cs'};
  const methods = ['Parse', 'Read', 'Match', 'Advance'].map(name => ({
    id: `M:Parser.${name}`, name: `Example.Parser.${name}()`, shortName: `Parser.${name}()`, declarations: [declaration]
  }));
  const [parse, read, match, advance] = methods.map(n => n.id);
  const matchCall = {...declaration, line: 29, column: 8};
  const recurse = {...declaration, line: 45, column: 12};
  const calls = [
    {from: parse, to: read, evidence: [declaration]},
    {from: read, to: match, evidence: [matchCall]},
    {from: match, to: advance, evidence: [{...declaration, line: 40}, {...declaration, line: 42}]},
    {from: match, to: match, evidence: [recurse]}
  ];
  const v2 = {...graph, schemaVersion: 2, methods, calls};
  const {catalog, neighborhood} = readClassSnapshot(v2);
  assert.equal(catalog.hasCalls, true);
  assert.deepEqual(catalog.methods.map(n => n.id), [parse, read, match, advance]);
  assert.equal(catalog.methods.find(n => n.id === match).shortName, 'Parser.Match()');
  assert.deepEqual(neighborhood('T:Base').nodes.map(n => n.id), ['T:Base', 'T:Child']);
  const view = neighborhood(match, true);
  assert.deepEqual(view.nodes.map(n => n.id), [match, read, advance]);
  assert.equal(view.nodes[0].shortName, 'Parser.Match()');
  assert.deepEqual(view.edges.map(({from, to, evidence}) => ({from, to, evidence})), calls.slice(1));
  const solution = parseAndNormalizeSolution(serializeSolution(view.solution));
  assert.match(solution.description, /not a runtime trace/);
  const [canvas] = solution.canvases;
  assert.deepEqual(canvas.links.map(l => [l.fromCardId, l.toCardId, l.label]), [
    [read, match, 'calls: Parser.cs:29:8'],
    [match, advance, 'calls: Parser.cs:40:26, Parser.cs:42:26']
  ]);
  assert.equal(canvas.cards.find(c => c.id === match).noteText, 'Parser.cs:12:26\nRecursive calls: Parser.cs:45:12');
  assert.throws(() => readClassSnapshot({...v2, calls: [...calls, calls[3]]}), /invalid or duplicate relationship/);
});
