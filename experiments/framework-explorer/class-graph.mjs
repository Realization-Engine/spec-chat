import {applyLayoutMode, parseAndNormalizeSolution} from '@leanui/core';

const typeKinds = new Set(['class', 'interface']);
const edgeKinds = new Set(['inherits', 'implements']);
const text = value => typeof value === 'string' && value.trim().length > 0;
const point = p => text(p?.path) && Number.isSafeInteger(p.line) && p.line > 0 &&
  Number.isSafeInteger(p.column) && p.column > 0;
const points = value => Array.isArray(value) && value.length > 0 && value.every(point);
const location = p => `${p.path}:${p.line}:${p.column}`;

function index(declarations, relationships, methods = false) {
  const nodes = new Map(), incident = new Map();
  for (const node of declarations) {
    if (!text(node?.id) || nodes.has(node.id) || !text(node.name) ||
        (methods ? !text(node.shortName) : !typeKinds.has(node.kind)) || !points(node.declarations)) {
      throw Error(`Code graph contains an invalid or duplicate ${methods ? 'method' : 'type'}.`);
    }
    nodes.set(node.id, {...node, kind: methods ? 'method' : node.kind});
    incident.set(node.id, []);
  }
  const edgeIds = new Set();
  for (const edge of relationships) {
    const kind = methods ? 'calls' : edge?.kind;
    const id = JSON.stringify([edge?.from, edge?.to, kind]);
    if (!nodes.has(edge?.from) || !nodes.has(edge?.to) || (!methods && (edge.from === edge.to || !edgeKinds.has(kind))) ||
        edgeIds.has(id) || !points(edge.evidence)) {
      throw Error('Code graph contains an invalid or duplicate relationship.');
    }
    edgeIds.add(id);
    const relationship = {...edge, id, kind};
    incident.get(edge.from).push(relationship);
    if (edge.from !== edge.to) incident.get(edge.to).push(relationship);
  }
  return {nodes, incident};
}

export function readClassSnapshot(graph) {
  if (![1, 2].includes(graph?.schemaVersion) || !text(graph.project) || typeof graph.isPartial !== 'boolean' ||
      !Array.isArray(graph.nodes) || !Array.isArray(graph.edges) || !Array.isArray(graph.diagnostics) ||
      (graph.schemaVersion === 2 && (!Array.isArray(graph.methods) || !Array.isArray(graph.calls))) ||
      (graph.projectReferences != null && (!Array.isArray(graph.projectReferences) ||
        !graph.projectReferences.every(text)))) {
    throw Error('Expected Roslyn code graph JSON (schema version 1 or 2).');
  }
  const types = index(graph.nodes, graph.edges);
  const methods = graph.schemaVersion === 2 ? index(graph.methods, graph.calls, true) : index([], [], true);
  const catalogEntries = scope => [...scope.nodes.values()].map(({id, name, kind, shortName}) =>
    shortName ? {id, name, kind, shortName} : {id, name, kind});
  for (const d of graph.diagnostics) {
    if (!text(d?.id) || !text(d.message) || !['warning', 'error'].includes(d.severity) || (d.source != null && !point(d.source))) {
      throw Error('Code graph contains an invalid diagnostic.');
    }
  }
  return {
    catalog: {
      project: graph.project, isPartial: graph.isPartial, diagnostics: graph.diagnostics,
      types: catalogEntries(types), methods: catalogEntries(methods), hasCalls: graph.schemaVersion === 2
    },
    neighborhood(id, method = false) {
      const {nodes, incident} = method ? methods : types;
      const selected = nodes.get(id);
      if (!selected) throw Error(`Choose a ${method ? 'method' : 'type'} in this code graph.`);
      const edges = incident.get(id);
      const links = edges.filter(e => e.from !== e.to);
      const recursive = edges.find(e => e.from === e.to);
      const ids = new Set([id, ...edges.flatMap(({from, to}) => [from, to])]);
      const neighbors = [...ids].map(key => nodes.get(key));
      const positions = neighbors.map(node => ({
        id: node.id, category: 'view', kind: 'text', name: node.name, x: 0, y: 0, width: 248, height: 72
      }));
      applyLayoutMode(positions, links.map(e => ({fromNode: e.from, toNode: e.to})), 'layered');
      const solution = parseAndNormalizeSolution({
        id: 'roslyn-neighborhood', name: selected.name,
        description: `${graph.isPartial ? 'Partial snapshot of' : 'Snapshot of'} ${graph.project}. ` +
          (method ? 'Direct statically resolved calls, not a runtime trace.' : 'Observed C# type relationships.'),
        projects: [], workflows: [],
        canvases: [{
          id: method ? 'methods' : 'types', name: method ? 'Static C# method calls' : 'Observed C# relationships',
          layoutMode: 'semantic_flow',
          cards: positions.map((p, index) => {
            const node = neighbors[index];
            const {id, x, y, width, height} = p;
            const note = node.declarations.map(location);
            // Spatial Canvas drops links from a card to itself.
            if (recursive?.from === id) note.push('Recursive calls: ' + recursive.evidence.map(location).join(', '));
            return {id, x, y, width, height, kind: 'note', title: node.name, subtitle: node.kind, noteText: note.join('\n')};
          }),
          links: links.map(e => ({id: e.id, fromCardId: e.from, toCardId: e.to, kind: 'custom',
            label: `${e.kind}: ${e.evidence.map(location).join(', ')}`}))
        }]
      });
      return {id, nodes: neighbors, edges, solution};
    }
  };
}
