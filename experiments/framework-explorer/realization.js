const byId=id=>document.getElementById(id);
const el=(tag,text)=>Object.assign(document.createElement(tag),{textContent:text??''});
const source=p=>`${p.path}:${p.line}:${p.column}`;

function show(label,where) {
  byId('evidence').replaceChildren(el('h3',label),el('code',source(where)));
}
function list(id,rows,render) {
  const container=byId(id),items=el('ul');
  for(const row of rows) {
    const item=el('li');
    item.append(render(row));
    items.append(item);
  }
  container.replaceChildren(rows.length?items:el('p','None in this projection.'));
}
function button(label,where) {
  const control=el('button',label);
  control.onclick=()=>show(label,where);
  return control;
}
function diagram(nodes,positions,policies) {
  const map=byId('map');map.replaceChildren();
  if(!positions.length){map.append(el('p','No declared project candidates.'));return;}
  const svg=(tag,attrs={})=>{
    const shape=document.createElementNS('http://www.w3.org/2000/svg',tag);
    for(const [key,value] of Object.entries(attrs))shape.setAttribute(key,value);
    return shape;
  };
  const width=Math.max(...positions.map(p=>p.x+p.width))+50;
  const height=Math.max(...positions.map(p=>p.y+p.height))+50;
  const drawing=svg('svg',{width,height,'aria-label':'Realization candidates and dependency permissions positioned by LeanUI'});
  const byPosition=new Map(positions.map(p=>[p.id,p]));
  const byNode=new Map(nodes.map(n=>[n.id,n]));
  const fillFor=kind=>kind==='page candidate'?'#e4ebfa':
    kind==='visualization candidate'?'#f5e9d8':kind==='contract obligation'?'#f3e7ed':'#e2f0e9';
  const defs=svg('defs'),marker=svg('marker',{id:'planned-arrow',viewBox:'0 0 10 10',refX:9,refY:5,markerWidth:7,markerHeight:7,orient:'auto'});
  const arrow=svg('path',{d:'M0 0L10 5L0 10Z',fill:'#476568'});
  marker.append(arrow);defs.append(marker);drawing.append(defs);
  for(const edge of policies.filter(e=>e.resolved)) {
    const a=byPosition.get(edge.from),b=byPosition.get(edge.to);
    if(!a||!b)continue;
    const right=a.x<=b.x,x1=a.x+(right?a.width:0),x2=b.x+(right?0:b.width);
    const y1=a.y+a.height/2,y2=b.y+b.height/2,mid=(x1+x2)/2;
    const path=svg('path',{d:`M${x1} ${y1} C${mid} ${y1} ${mid} ${y2} ${x2} ${y2}`,
      fill:'none',stroke:edge.kind==='deny policy'?'#ac4b40':'#476568',
      'stroke-dasharray':edge.kind==='deny policy'?'5 4':'none','stroke-width':2,
      'marker-end':'url(#planned-arrow)'});
    path.append(Object.assign(svg('title'),{textContent:`${edge.kind}: ${source(edge.source)}`}));
    path.onclick=()=>show(edge.kind,edge.source);
    drawing.append(path);
  }
  for(const p of positions) {
    const n=byNode.get(p.id),group=svg('g',{role:'button',tabindex:0,'aria-label':n.name});
    group.append(svg('rect',{x:p.x,y:p.y,width:p.width,height:p.height,rx:7,fill:fillFor(n.kind),stroke:'#688783'}));
    for(const [y,label] of [[22,n.kind],[48,n.name.length>31?n.name.slice(0,28)+'...':n.name]]) {
      const text=svg('text',{x:p.x+10,y:p.y+y,'font-size':y===22?11:13,fill:'#203f42'});
      text.textContent=label;group.append(text);
    }
    group.onclick=()=>show(n.name,n.source);
    group.onkeydown=e=>{if(e.key==='Enter'||e.key===' '){e.preventDefault();group.onclick();}};
    drawing.append(group);
  }
  map.append(drawing);
}
try {
  const path=new URLSearchParams(location.search).get('path')??'src/MCPServer/DotNet/examples/TodoApp.manifest.md';
  const response=await fetch('/realization/data?'+new URLSearchParams({path}));
  const data=await response.json();
  if(!response.ok)throw Error(data.error);
  const {plan,positions,canvas,comparison}=data;
  byId('boundary').textContent=plan.explanation;
  diagram(plan.nodes,positions,plan.policies);
  const byName=new Map(plan.nodes.map(n=>[n.id,n.name]));
  list('projects',plan.nodes.filter(n=>n.kind==='project candidate'),n=>button(
    `${n.name} (${n.path??'path unspecified'})`,n.source));
  list('pages',plan.nodes.filter(n=>n.kind==='page candidate'),n=>button(
    `${n.name} (${n.route??'route unspecified'}; host ${n.host??'unspecified'})`,n.source));
  list('visualizations',plan.nodes.filter(n=>n.kind==='visualization candidate'),n=>button(
    `${n.name} (page ${n.page??'unspecified'}; component ${n.component??'unspecified'})`,n.source));
  list('candidates',plan.nodes.filter(n=>!['project candidate','page candidate','visualization candidate'].includes(n.kind)),n=>button(
    `${n.name} (${n.kind}; no project or code shape inferred)`,n.source));
  list('policies',plan.policies,e=>button(
    `${byName.get(e.from)??e.from} → ${byName.get(e.to)??e.to}: ${e.kind}${e.resolved?'':' (unresolved)'}`,e.source));
  const summary=byId('comparison');
  summary.append(el('p',comparison.message));
  if(comparison.state==='compared') {
    summary.prepend(el('h4',`Observed project: ${comparison.project}`));
    for(const [title,entries] of [
      ['References against deny rules',comparison.denied.map(n=>n.target)],
      ['References without an allow rule',comparison.unplanned],
      ['Allowed but not observed (not required)',comparison.allowedUnobserved.map(n=>n.target)],
      ['References outside the declared projects',comparison.external]]) {
      const heading=el('h4',title),list=el('ul');
      for(const entry of entries)list.append(el('li',entry));
      summary.append(heading,entries.length?list:el('p','None.'));
    }
  }
  const uiSummary=byId('uiComparison');
  uiSummary.append(el('p',data.uiComparison.message));
  if(data.uiComparison.state==='compared') {
    const groups=[
      ['Matched pages',data.uiComparison.pages.matched.map(item=>`${item.name} · ${item.route} · ${item.host}`)],
      ['Declared pages without an observed XAML view',data.uiComparison.pages.missing.map(item=>`${item.name} · ${item.route} · ${item.host}`)],
      ['Observed XAML views without a declared page',data.uiComparison.pages.undeclared.map(item=>`${item.name??'(unnamed)'} · ${item.route??'(no route)'} · ${item.host} · ${item.path}`)],
      ['Ambiguous page matches',data.uiComparison.pages.ambiguous.map(item=>`${item.name} · ${item.paths.join(', ')}`)],
      ['Page host mismatches',data.uiComparison.pages.hostMismatches.map(item=>`${item.name} · expected ${item.expected}, observed ${item.observed} · ${item.path}`)],
      ['Page route mismatches',data.uiComparison.pages.routeMismatches.map(item=>`${item.name} · expected ${item.expected}, observed ${item.observed} · ${item.path}`)],
      ['Visualizations identified by exact x:Name',data.uiComparison.visualizations.named.map(item=>`${item.name} · ${item.host} · ${item.path}`)],
      ['Visualizations without exact x:Name evidence (unverified)',data.uiComparison.visualizations.unobserved]
    ];
    for(const [title,entries] of groups) {
      uiSummary.append(el('h4',title));
      const list=el('ul');
      for(const entry of entries)list.append(el('li',entry));
      uiSummary.append(entries.length?list:el('p','None.'));
    }
    if(data.uiComparison.diagnostics?.length) {
      uiSummary.append(el('h4','XAML inspection diagnostics'));
      const list=el('ul');
      for(const diagnostic of data.uiComparison.diagnostics)list.append(el('li',diagnostic));
      uiSummary.append(list);
    }
  }
  const diagnostics=plan.diagnostics;
  byId('diagnosticPanel').hidden=!diagnostics.length;
  list('diagnostics',diagnostics,d=>button(`${d.severity}: ${d.message}`,d.source));
  const url=URL.createObjectURL(new Blob([JSON.stringify(canvas,null,2)],{type:'application/json'}));
  byId('download').href=url;byId('download').hidden=false;
  byId('status').textContent=`${plan.name} / ${plan.isPartial?'partial ':''}${plan.nodes.length} planning nodes, ${plan.policies.length} declared policies / ${comparison.state}`;
} catch(error){byId('status').textContent=error.message;}
