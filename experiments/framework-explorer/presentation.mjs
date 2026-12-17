import { generateStandaloneHtml } from '@leanui/codegen-html';
import { applyLayoutMode } from '@leanui/core';
import { generateFerroUIMvvmXamlBundle } from '@leanui/codegen-ferroui';

export function present(doc) {
  const graph = { title: 'Specification', nodes: [], edges: [] };
  const links = {};
  const controlSources = {};
  const sourcesByViewId = new Map();
  const defaultSource = {path:doc.path,line:1,column:1};
  const cards = new Map();
  let linkCount = 0;
  let markerCount = 0;
  function view(parent, kind, fields) {
    const id = 'v' + graph.nodes.length;
    graph.nodes.push({ id, name:id, category:'view', kind, x:30, y:90*graph.nodes.length, ...fields });
    sourcesByViewId.set(id, parent ? sourcesByViewId.get(parent) ?? defaultSource : defaultSource);
    if (parent) graph.edges.push({id:'e'+id, fromNode:parent, fromPort:'children', toNode:id, toPort:'parent'});
    return id;
  }
  function selection(parent, title, source, details) {
    const label = title + ' · L' + source.line + ' [' + (++linkCount) + ']';
    links[label] = {title,source,details};
    const id = view(parent,'button',{label,variant:'secondary'});
    sourcesByViewId.set(id,source);
  }
  function paragraph(parent, staticText) {
    view(parent,'text',{tag:'p',staticText,prefixText:'',suffixText:''});
  }
  const names = new Map(doc.nodes.map(n=>[n.id,n.name]));
  const incident = new Map();
  for (const edge of doc.edges) {
    for (const endpoint of new Set([edge.from,edge.to])) {
      if (!incident.has(endpoint)) incident.set(endpoint,[]);
      incident.get(endpoint).push(edge);
    }
  }
  function edgeTitle(edge) {
    return (names.get(edge.from)??edge.from)+' → '+(names.get(edge.to)??edge.to)+' · '+edge.kind+(edge.resolved?'':' · unresolved');
  }
  const root = view(null,'container',{tag:'main',layout:'col',styleVariant:'plain'});
  for (const node of doc.nodes) {
    const parent = cards.get(node.parentId) ?? root;
    const card = view(parent,'card',{title:node.name,subtitle:node.kind});
    sourcesByViewId.set(card,node.source);
    cards.set(node.id,card);
    if (node.description) paragraph(card,node.description);
    const groups = new Map();
    for (const detail of node.details) {
      if ((['Name','RefinedName'].includes(detail.kind) && detail.text===node.name) ||
          (['Responsibility','Description'].includes(detail.kind) && detail.text===node.description) ||
          (detail.kind==='Disposition' && node.kind===detail.text+' component')) continue;
      if (!detail.text.trim()) continue;
      if (!groups.has(detail.kind)) groups.set(detail.kind,[]);
      groups.get(detail.kind).push(detail);
    }
    for (const [kind,details] of groups) {
      const label = kind.replace(/([a-z])([A-Z])/g,(_,before,after)=>before+' '+after.toLowerCase());
      if (details.length===1 && details[0].displayText==null) {
        paragraph(card,label+' · '+details[0].text);
      } else {
        const section = view(card,'accordion',{summary:label,defaultOpen:true});
        for (const detail of details) paragraph(section,detail.displayText??detail.text);
      }
    }
    const related = incident.get(node.id);
    if (related?.length) {
      const section = view(card,'accordion',{summary:'Relationships ('+related.length+')',defaultOpen:true});
      for (const edge of related) {
        paragraph(section,edgeTitle(edge));
        if (edge.description) paragraph(section,edge.description);
      }
    }
    selection(card,'Inspect '+node.name,node.source,node.details);
  }
  if (doc.edges.length) {
    const policy = view(root,'card',{title:'Topology and relationships',subtitle:'Declared in this specification'});
    for (const edge of doc.edges) {
      const title = edgeTitle(edge);
      selection(policy,title,edge.source,edge.description?[{kind:'Description',text:edge.description}]:[]);
    }
  }
  if (!doc.nodes.length) view(root,'card',{title:doc.missing?'Source unavailable':'Document source',subtitle:doc.parseStatus});
  // LeanUI interprets braces in text as bindings. Replace presentation text
  // with source markers before export; the Designer AST restores each literal.
  const literals = [];
  const exportGraph = {...graph, nodes: graph.nodes.map(node => {
    const copy = {...node};
    const anchor = node.kind;
    for (const key of ['staticText','label','title','subtitle','summary']) {
      if (typeof copy[key] !== 'string' || !copy[key]) continue;
      const marker = 'SPECCHAT_LITERAL_' + (++markerCount) + '_';
      literals.push({
        marker,
        replacement: escapeXamlLiteral(copy[key]),
        source: sourcesByViewId.get(node.id) ?? defaultSource,
        anchor
      });
      copy[key] = marker;
    }
    return copy;
  })};
  const {viewXaml} = generateFerroUIMvvmXamlBundle(exportGraph);
  const html = generateStandaloneHtml(graph);
  const marker = '<div class="inv-bar" id="invariantStatus">';
  const cut = html.indexOf(marker);
  if (cut < 0) throw Error('LeanUI HTML shell changed; review the static view boundary.');
  const positions = doc.nodes.filter(n => n.parentId || ['Person','System','ExternalSystem'].includes(n.kind))
    .map(n => ({id:n.id,kind:'text',category:'view',name:n.name,width:220,height:60,x:0,y:0}));
  // Layout consumes adjacency solely for placement. Never put policy edges in the exported graph.
  applyLayoutMode(positions,doc.edges.filter(e=>e.resolved).map(e=>({fromNode:e.from,toNode:e.to})), 'layered');
  const cardStyles = `<style>
    body {justify-content:flex-start; padding:clamp(6px,2vw,20px)}
    .app-root {max-width:100%; min-width:0; overflow-wrap:anywhere}
    .card-box, .gen-accordion {min-width:0; box-sizing:border-box}
    .gen-accordion summary {cursor:pointer; font-weight:600}
    .gen-accordion .txt-p {white-space:pre-line; margin:.45rem 0}
    @media(max-width:420px){.variant-card {padding:10px}}
  </style>`;
  const cardHtml = html.slice(0,cut).replace('</head>',cardStyles+'</head>')+'</div></body></html>';
  return {
    graph,
    positions,
    links,
    xaml: viewXaml,
    xamlMarkers: Object.fromEntries(literals.map(item => [item.marker, {
      replacement:item.replacement,
      source:item.source,
      anchor:item.anchor
    }])),
    defaultSource,
    html:cardHtml
  };
}

function escapeXamlLiteral(value) {
  const literal = value.startsWith('{') ? '{}' + value : value;
  return literal.replaceAll('&','&amp;').replaceAll('"','&quot;').replaceAll('<','&lt;').replaceAll('>','&gt;')
    .replaceAll('\r','&#13;').replaceAll('\n','&#10;').replaceAll('\t','&#9;');
}
