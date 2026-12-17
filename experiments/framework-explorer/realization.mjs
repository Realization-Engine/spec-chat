import {applyLayoutMode, parseAndNormalizeSolution} from '@leanui/core';

const location = p => `${p.path}:${p.line}:${p.column}`;
const projectKind = 'authoredComponent';

function declarations(items) {
  return items.flatMap(item => [item, ...declarations(item.members)]);
}

export function planRealization(collection) {
  if (!Number.isInteger(collection.schemaVersion) || collection.schemaVersion < 1)
    throw Error('Unsupported collection snapshot schema version.');
  const docs = collection.documents;
  const allDeclarations = docs.flatMap(doc => declarations(doc.declarations)
    .map(declaration => ({...declaration, documentPath: doc.path})));
  const documentPathById = new Map(allDeclarations.map(declaration =>
    [declaration.id, declaration.documentPath]));
  const projectNodes = allDeclarations.filter(n => n.kind === projectKind);
  const pageDeclarations = allDeclarations.filter(n => n.kind === 'page');
  const nodes = allDeclarations
    .filter(n => [projectKind, 'entity', 'enum', 'contract', 'page', 'visualization'].includes(n.kind))
    .map(n => {
      const pageHostMatches = n.kind === 'page' ? projectNodes.filter(project =>
        project.documentPath === n.documentPath && project.name === n.details.host) : [];
      const visualizationHostMatches = n.kind === 'visualization' ? projectNodes.filter(project =>
        project.documentPath === n.documentPath && project.name === n.details.componentRef) : [];
      const visualizationPageMatches = n.kind === 'visualization' ? pageDeclarations.filter(page =>
        page.documentPath === n.documentPath && page.name === n.details.pageRef) : [];
      const kind = n.kind === projectKind ? 'project candidate' :
        n.kind === 'contract' ? 'contract obligation' :
        n.kind === 'page' ? 'page candidate' :
        n.kind === 'visualization' ? 'visualization candidate' : 'type candidate';
      return {
        id:n.id,
        name:n.name,
        kind,
        role:n.kind,
        source:n.source,
        path:n.kind === projectKind ? n.details.path ?? null : null,
        componentKind:n.kind === projectKind ? n.details.componentKind ?? null : null,
        description:n.details.responsibility ?? n.details.role ?? n.details.description ?? '',
        host:n.kind === 'page' ? n.details.host ?? null : null,
        hostComponentId:pageHostMatches.length === 1 ? pageHostMatches[0].id : null,
        route:n.kind === 'page' ? n.details.route ?? null : null,
        concepts:n.kind === 'page' ? n.details.concepts ?? [] : [],
        crossLinks:n.kind === 'page' ? n.details.crossLinks ?? [] : [],
        page:n.kind === 'visualization' ? n.details.pageRef ?? null : null,
        pageId:visualizationPageMatches.length === 1 ? visualizationPageMatches[0].id : null,
        component:n.kind === 'visualization' ? n.details.componentRef ?? null : null,
        hostComponentForVisualizationId:
          visualizationHostMatches.length === 1 ? visualizationHostMatches[0].id : null,
        parameters:n.kind === 'visualization' ? n.members
          .filter(member=>member.kind==='visualizationParam')
          .map(member=>({name:member.name,source:member.source,value:member.details.value})) : [],
        sliders:n.kind === 'visualization' ? n.details.sliderNames ?? [] : []
      };
    });
  const ids = new Set(nodes.map(n => n.id));
  const policies = allDeclarations
    .filter(declaration => declaration.kind === 'topologyRule' &&
      ['allow', 'deny'].includes(declaration.details.kind))
    .map(rule => {
      const endpoints = name => nodes.filter(node =>
        node.role === projectKind &&
        node.name === name &&
        documentPathById.get(node.id) === rule.documentPath);
      const fromMatches = endpoints(rule.details.source);
      const toMatches = endpoints(rule.details.target);
      const from = fromMatches.length === 1 ? fromMatches[0].id : rule.details.source;
      const to = toMatches.length === 1 ? toMatches[0].id : rule.details.target;
      return {
        from, to,
        kind: `${rule.details.kind} policy`,
        source: rule.source,
        resolved: fromMatches.length === 1 && toMatches.length === 1 &&
          ids.has(from) && ids.has(to)
      };
    });
  const diagnostics = [
    ...collection.manifest.diagnostics,
    ...docs.flatMap(doc => doc.diagnostics)
  ];
  return {
    name: collection.manifest.system,
    entryPath: collection.manifest.path,
    nodes,
    policies,
    diagnostics,
    isPartial: docs.some(doc => doc.availability !== 'available' ||
      ['partial', 'failed', 'notAttempted'].includes(doc.parseStatus)) ||
      policies.some(edge => !edge.resolved) || diagnostics.some(d => d.severity.toLowerCase() === 'error'),
    explanation: 'A deterministic planning projection, not generated code. Entity and enum types have no assigned project; UI declarations retain their host, route, and source; contracts do not imply interfaces.'
  };
}

export function compareRealization(plan, observed) {
  if (plan.isPartial) return {state: 'unavailable', message: 'The specification projection is incomplete. No implementation comparison is reported.'};
  if (!observed) return {state: 'unavailable', message: 'No Roslyn snapshot supplied. No implementation comparison is possible.'};
  const projects = plan.nodes.filter(n => n.role === projectKind);
  const matching = projects.filter(n => `${n.name}.csproj` === observed.project);
  if (matching.length !== 1) return {
    state: 'unavailable',
    message: `${observed.project} does not uniquely match a declared project candidate. No implementation comparison is possible.`
  };
  if (observed.isPartial) return {state: 'unavailable', message: 'The Roslyn snapshot is partial. No project reference comparison is reported.'};
  if (!Array.isArray(observed.projectReferences)) return {
    state: 'unavailable', message: 'The Roslyn snapshot has no project-reference inventory. Re-export it with the current adapter.'
  };
  const source = matching[0];
  const byName = new Map(projects.map(n => [n.name, n]));
  const policies = plan.policies.filter(edge => edge.resolved && edge.from === source.id);
  const observedRefs = new Set(observed.projectReferences);
  const observedInPlan = [...observedRefs].filter(name => byName.has(name));
  return {
    state: 'compared', project: source.name,
    denied: observedInPlan.flatMap(name => policies.filter(edge =>
      edge.kind === 'deny policy' && edge.to === byName.get(name).id).map(edge => ({
        target: name, source: edge.source
      }))),
    unplanned: observedInPlan.filter(name => !policies.some(edge =>
      edge.kind === 'allow policy' && edge.to === byName.get(name).id)),
    allowedUnobserved: policies.filter(edge => edge.kind === 'allow policy' &&
      !observedRefs.has(plan.nodes.find(n => n.id === edge.to)?.name)).map(edge => ({
      target: plan.nodes.find(n => n.id === edge.to).name, source: edge.source
    })),
    external: [...observedRefs].filter(name => !byName.has(name)),
    message: 'Allowed edges are permissions, not required dependencies. Unplanned references need review, not automatic rejection. External projects are outside this plan.'
  };
}

export function presentRealization(plan) {
  const positions = plan.nodes.map(n => ({
    id: n.id, category: 'view', kind: 'text', name: n.name, x: 0, y: 0, width: 248, height: 72
  }));
  const policyLinks = plan.policies.filter(edge => edge.resolved && edge.kind === 'allow policy');
  if (positions.length) applyLayoutMode(positions, policyLinks.map(edge => ({
    fromNode: edge.from, toNode: edge.to
  })), 'layered');
  const byId = new Map(plan.nodes.map(n => [n.id, n]));
  const canvas = parseAndNormalizeSolution({
    id: 'specchat-realization-plan', name: `${plan.name} realization candidates`,
    description: `${plan.explanation} Source: ${plan.entryPath}`,
    projects: [], workflows: [], canvases: [{
      id: 'planning-candidates', name: 'SpecLang realization candidates and dependency permissions',
      layoutMode: 'semantic_flow',
      cards: positions.map(p => {
        const n = byId.get(p.id);
        const denied = plan.policies.filter(e => e.resolved && e.from === n.id && e.kind === 'deny policy')
          .map(e => `Denied: ${byId.get(e.to).name} (${location(e.source)})`);
        const details = [
          n.path ? `Declared path: ${n.path}` : '',
          n.description && n.kind.startsWith('page') ? `Role: ${n.description}` : '',
          n.host ? `Host: ${n.host}` : '',
          n.route ? `Route: ${n.route}` : '',
          n.concepts?.length ? `Concepts: ${n.concepts.join(', ')}` : '',
          n.page ? `Page: ${n.page}` : '',
          n.component ? `Component: ${n.component}` : '',
          n.parameters?.length ? `Parameters: ${JSON.stringify(n.parameters)}` : '',
          n.sliders?.length ? `Sliders: ${n.sliders.join(', ')}` : ''
        ];
        return {id: p.id, x: p.x, y: p.y, width: p.width, height: p.height, kind: 'note',
          title: n.name, subtitle: n.kind, noteText: [location(n.source), ...details,
            ...denied].filter(Boolean).join('\n')};
      }),
      links: policyLinks.map(edge => ({
        id: `${edge.from}:${edge.to}`, fromCardId: edge.from, toCardId: edge.to,
        kind: 'custom', label: `Allowed dependency: ${location(edge.source)}`
      }))
    }]
  });
  return {plan, positions, canvas};
}
