const byId = id => document.getElementById(id);
const el = (tag, text) => Object.assign(document.createElement(tag), {textContent: text ?? ''});
const mode = byId('viewMode'), picker = byId('focusNode'), filter = byId('methodFilter');
const status = byId('status'), map = byId('map');
const relationships = byId('relationships'), evidence = byId('evidence'), download = byId('downloadCanvas');
const point = p => `${p.path}:${p.line}:${p.column}`;
const count = (n, name) => `${n} ${name}${n === 1 ? '' : 's'}`;
let catalog, canvasUrl, request = 0;
const selection = new Map();

async function getData(id, kind) {
  const params = id == null ? '' : '?' + new URLSearchParams({[kind]: id});
  const response = await fetch('/class-graph/data' + params);
  const result = await response.json();
  if (!response.ok) throw Error(result.error);
  return result;
}

function inspect(label, points, reveal = false) {
  const list = el('ul');
  for (const p of points) {
    const item = el('li');
    item.append(el('code', point(p)));
    list.append(item);
  }
  evidence.replaceChildren(el('h3', label), list);
  if (reveal) evidence.scrollIntoView({block: 'nearest'});
}

function svg(tag, attrs, text) {
  const element = document.createElementNS('http://www.w3.org/2000/svg', tag);
  for (const [key, value] of Object.entries(attrs)) element.setAttribute(key, value);
  if (text) element.textContent = text;
  return element;
}

function edgeGeometry(a, b) {
  const y1 = a.y + a.height / 2, y2 = b.y + b.height / 2;
  if (a.id === b.id) {
    const x = a.x + a.width;
    return {path: `M${x} ${y1 - 14} C${x + 34} ${y1 - 34} ${x + 34} ${y1 + 34} ${x} ${y1 + 14}`, x: x + 24, y: y1 - 5};
  }
  if (a.x === b.x) {
    const down = y1 < y2, x = a.x + (down ? a.width : 0), bend = x + (down ? 36 : -36);
    return {path: `M${x} ${y1} C${bend} ${y1} ${bend} ${y2} ${x} ${y2}`,
      x: (x + 3 * bend) / 4, y: (y1 + y2) / 2 - 5};
  }
  const right = a.x < b.x, x1 = a.x + (right ? a.width : 0), x2 = b.x + (right ? 0 : b.width);
  const middle = (x1 + x2) / 2;
  return {path: `M${x1} ${y1} C${middle} ${y1} ${middle} ${y2} ${x2} ${y2}`, x: middle, y: (y1 + y2) / 2 - 5};
}

function render({id, nodes, edges, solution}, method) {
  const {cards} = solution.canvases[0];
  const byNode = new Map(nodes.map(n => [n.id, n]));
  const byCard = new Map(cards.map(c => [c.id, c]));
  const width = Math.max(...cards.map(c => c.x + c.width)) + 40;
  const height = Math.max(...cards.map(c => c.y + c.height)) + 40;
  const drawing = svg('svg', {width, height, 'aria-label': method ? 'Static method calls laid out by LeanUI' : 'Direct type relationships laid out by LeanUI'});
  const defs = svg('defs', {});
  const arrow = svg('marker', {id: 'type-arrow', viewBox: '0 0 10 10', refX: 9, refY: 5, markerWidth: 7, markerHeight: 7, orient: 'auto'});
  arrow.append(svg('path', {d: 'M0 0L10 5L0 10Z', fill: '#476568'}));
  defs.append(arrow);
  drawing.append(defs);

  const edgeLabels = svg('g', {'pointer-events': 'none'});
  relationships.replaceChildren();
  const incoming = el('ul'), outgoing = el('ul'), recursive = el('ul');
  for (const edge of edges) {
    const from = byNode.get(edge.from), to = byNode.get(edge.to);
    const label = `${from.name} ${edge.kind} ${to.name}`;
    const select = () => inspect(label, edge.evidence, true);
    const button = el('button', method ? `${from.shortName} calls ${to.shortName}` : label), item = el('li');
    button.title = label;
    button.onclick = select;
    item.append(button);
    const list = !method || edge.from !== id ? incoming : edge.to === id ? recursive : outgoing;
    list.append(item);
    const {path, x, y} = edgeGeometry(byCard.get(edge.from), byCard.get(edge.to));
    const group = svg('g', {class: 'type-edge'});
    group.append(
      svg('title', {}, label),
      svg('path', {d: path, fill: 'none', stroke: '#476568', 'stroke-width': 2, 'marker-end': 'url(#type-arrow)'}),
      svg('path', {d: path, fill: 'none', stroke: 'transparent', 'stroke-width': 16})
    );
    edgeLabels.append(svg('text', {x, y, 'text-anchor': 'middle', class: 'edge-label'}, edge.kind));
    group.onclick = select;
    drawing.append(group);
  }
  drawing.append(edgeLabels);
  if (method) {
    for (const [heading, list] of [['Callers', incoming], ['Callees', outgoing], ['Recursive calls', recursive]]) {
      if (list === recursive && !list.childElementCount) continue;
      if (!list.childElementCount) list.append(el('li', 'None in this snapshot.'));
      relationships.append(el('h4', heading), list);
    }
  } else {
    if (!incoming.childElementCount) incoming.append(el('li', 'No direct relationships in this snapshot.'));
    relationships.append(incoming);
  }
  for (const card of cards) {
    const n = byNode.get(card.id);
    const group = svg('g', {role: 'button', tabindex: 0, 'aria-label': `Focus ${n.name}`,
      'aria-pressed': String(n.id === id)});
    const name = method
      ? n.shortName.length > 34 ? n.shortName.slice(0, 31) + '...' : n.shortName
      : n.name.length > 34 ? '...' + n.name.slice(-31) : n.name;
    group.append(svg('title', {}, n.name), svg('rect', {x: card.x, y: card.y, width: card.width, height: card.height,
      rx: 7, fill: n.id === id ? '#cce7dc' : '#fff', stroke: '#476568'}),
    svg('text', {x: card.x + 12, y: card.y + 24, class: 'node-kind'}, n.kind),
    svg('text', {x: card.x + 12, y: card.y + 49}, name));
    group.onclick = () => n.id === id ? inspect(n.name, n.declarations) : focus(n.id, true);
    group.onkeydown = event => {
      if (event.key === 'Enter' || event.key === ' ') {
        event.preventDefault();
        group.onclick();
      }
    };
    if (n.id === id) group.dataset.focused = '';
    drawing.append(group);
  }
  map.replaceChildren(drawing);
  map.scrollTop = 0;
  const selected = byCard.get(id);
  map.scrollLeft = Math.max(0, selected.x + selected.width - map.clientWidth + 24);
  inspect(byNode.get(id).name, byNode.get(id).declarations);
  if (canvasUrl) URL.revokeObjectURL(canvasUrl);
  canvasUrl = URL.createObjectURL(new Blob([JSON.stringify(solution, null, 2)], {type: 'application/json'}));
  download.href = canvasUrl;
  download.download = method ? 'MethodNeighborhood.leanui-sln.json' : 'ClassNeighborhood.leanui-sln.json';
  download.hidden = false;
}

function populatePicker(selected) {
  const isMethod = mode.value === 'method';
  const search = isMethod ? filter.value.trim().toLowerCase() : '';
  const symbols = (isMethod ? catalog.methods : catalog.types).filter(n =>
    n.name.toLowerCase().includes(search) || n.shortName?.toLowerCase().includes(search));
  const placeholder = new Option(symbols.length ? `Choose a ${mode.value}` : 'No matches', '');
  placeholder.disabled = true;
  const options = document.createDocumentFragment();
  const seen = new Set(), duplicates = new Set();
  for (const {shortName} of symbols) {
    if (seen.has(shortName)) duplicates.add(shortName);
    seen.add(shortName);
  }
  for (const {id, name, shortName} of symbols) {
    const option = new Option(shortName && !duplicates.has(shortName) ? shortName : name, id);
    option.title = name;
    options.append(option);
  }
  picker.replaceChildren(placeholder, options);
  picker.value = symbols.some(n => n.id === selected) ? selected : '';
  picker.disabled = !symbols.length;
}

function clearDiagram() {
  map.replaceChildren();
  relationships.replaceChildren();
  evidence.replaceChildren();
  if (canvasUrl) URL.revokeObjectURL(canvasUrl);
  canvasUrl = undefined;
  download.removeAttribute('href');
  download.hidden = true;
}

async function selectMode(kind, initial = selection.get(kind)) {
  mode.value = kind;
  const method = kind === 'method';
  byId('methodSearch').hidden = !method;
  byId('methodNotice').hidden = !method;
  byId('focusLabel').textContent = `Focus ${kind}`;
  byId('relationshipTitle').textContent = method ? 'Direct calls' : 'Direct relationships';
  filter.value = '';
  const symbols = method ? catalog.methods : catalog.types;
  const id = symbols.find(n => n.id === initial)?.id ?? symbols[0]?.id;
  populatePicker(id);
  clearDiagram();
  if (id) await focus(id);
  else {
    request++;
    status.textContent = `${catalog.project} / ${catalog.isPartial ? 'Partial snapshot' : 'Snapshot'} / No ${method ? 'methods' : 'classes or interfaces'}.`;
  }
}

async function focus(id, restoreFocus = false) {
  const current = ++request;
  const kind = mode.value;
  if (![...picker.options].some(option => option.value === id)) {
    filter.value = '';
    populatePicker(id);
  }
  picker.value = id;
  status.textContent = 'Laying out direct relationships...';
  try {
    const view = await getData(id, kind);
    if (current !== request) return;
    render(view, kind === 'method');
    selection.set(kind, id);
    if (restoreFocus) map.querySelector('[data-focused]').focus();
    const links = kind === 'method' ? 'call edge' : 'relationship';
    status.textContent = `${catalog.project} / ${catalog.isPartial ? 'Partial Roslyn snapshot' : 'Roslyn snapshot'} / ${count(view.nodes.length, kind)}, ${count(view.edges.length, links)}`;
  } catch (error) {
    if (current !== request) return;
    clearDiagram();
    status.textContent = error.message;
  }
}

try {
  catalog = await getData();
  for (const d of catalog.diagnostics) {
    byId('diagnostics').append(el('li', `${d.severity} ${d.id}: ${d.message}${d.source ? ' (' + point(d.source) + ')' : ''}`));
  }
  byId('diagnosticPanel').hidden = !catalog.diagnostics.length;
  byId('diagnosticPanel').open = catalog.isPartial;
  mode.options[1].disabled = !catalog.hasCalls;
  mode.disabled = !catalog.hasCalls;
  mode.onchange = () => selectMode(mode.value);
  picker.onchange = () => focus(picker.value);
  filter.oninput = () => populatePicker(picker.value);
  const params = new URLSearchParams(location.search);
  const method = catalog.hasCalls && (params.has('method') || (!catalog.types.length && catalog.methods.length));
  await selectMode(method ? 'method' : 'type', params.get(method ? 'method' : 'type'));
} catch (error) {
  status.textContent = error.message;
}
