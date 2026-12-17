const byId = id => document.getElementById(id);
const el = (tag,text) => Object.assign(document.createElement(tag),{textContent:text??''});
let snapshot, version=0, activeTab='map';
const urls=[];
function button(label,fn) {
  const node=el('button',label);
  node.onclick=fn;
  return node;
}
function tab(name) {
  activeTab=name;
  for(const [panel,control] of [['map','mapTab'],['frame','leanTab'],['designer','ferroTab']]) {
    byId(panel).hidden=panel!==name;
    byId(control).setAttribute('aria-pressed',String(panel===name));
  }
}
byId('mapTab').onclick=()=>tab('map');
byId('leanTab').onclick=()=>tab('frame');
byId('ferroTab').onclick=()=>tab('designer');
function inspect(item) {
  byId('selected').textContent=item.title;
  byId('details').replaceChildren(el('p',item.source.path+' · line '+item.source.line));
  for(const detail of item.details??[]) {
    const fold=el('details');
    fold.append(el('summary',detail.kind),el('pre',detail.displayText??detail.text));
    if(detail.source && detail.source.line!==item.source.line) {
      fold.append(button('Show line '+detail.source.line,()=>inspect({title:detail.kind,source:detail.source,details:[detail]})));
    }
    byId('details').append(fold);
  }
  const source=byId('source');
  source.querySelector('.active')?.classList.remove('active');
  const line=source.children[item.source.line-1];
  if(line){line.classList.add('active');source.scrollTop+=line.getBoundingClientRect().top-source.getBoundingClientRect().top-40;}
}
function controls(node) {
  const row=el('li'), info=snapshot.view.links[node.text];
  const caption=node.type+(node.text?' · '+node.text:'');
  row.append(button(caption,()=>{
    const sourceInfo=info??{
      title:caption,
      source:node.source,
      details:[{kind:'Source mapping',text:node.sourceKind??'inherited'}]
    };
    if(sourceInfo.source) inspect(sourceInfo);
    else {byId('selected').textContent=caption;byId('details').replaceChildren();}
    const bytes=new TextEncoder().encode(snapshot.view.xaml);
    byId('details').prepend(el('pre',new TextDecoder().decode(bytes.subarray(node.start,node.end))));
  }));
  if(node.children.length) {
    const list=el('ul');
    for(const child of node.children) list.append(controls(child));
    row.append(list);
  }
  return row;
}
function topology() {
  const {doc,view}=snapshot;
  const nodes=new Map(view.positions.map(p=>[p.id,p]));
  const target=byId('map'); target.replaceChildren();
  if(!nodes.size){target.append(el('p',doc.missing?'Inventory file unavailable.':'No architectural declarations here. Open LeanUI cards or inspect the source.'));return;}
  function svg(tag,attrs) {
    const shape=document.createElementNS('http://www.w3.org/2000/svg',tag);
    for(const [key,value] of Object.entries(attrs)) shape.setAttribute(key,value);
    return shape;
  }
  const width=Math.max(...view.positions.map(p=>p.x+245)),height=Math.max(...view.positions.map(p=>p.y+83));
  const drawing=svg('svg',{viewBox:'0 0 '+width+' '+height,width:'100%','aria-label':'Declared topology, positioned by LeanUI'});
  const defs=svg('defs',{}),marker=svg('marker',{id:'arrow',viewBox:'0 0 10 10',refX:9,refY:5,markerWidth:7,markerHeight:7,orient:'auto'});
  marker.append(svg('path',{d:'M0 0L10 5L0 10Z',fill:'#476568'}));defs.append(marker);drawing.append(defs);
  for(const e of doc.edges) {
    const a=nodes.get(e.from),b=nodes.get(e.to);
    if(!a||!b)continue;
    const right=a.x<b.x,x=a.x+(right?220:0),end=b.x+(right?0:220);
    const bend=right?40:-40;
    const edge=svg('path',{d:'M'+x+' '+(a.y+36)+' C '+(x+bend)+' '+(a.y+80)+' '+(end-bend)+' '+(b.y-20)+' '+end+' '+(b.y+22),fill:'none',stroke:e.kind.startsWith('deny')?'#ac4b40':'#597b79','stroke-dasharray':e.kind.startsWith('deny')?'5 4':'none','stroke-width':2,'marker-end':'url(#arrow)'});
    const tip=svg('title',{});tip.textContent=e.kind;edge.append(tip);drawing.append(edge);
  }
  for(const p of view.positions) {
    const n=doc.nodes.find(n=>n.id===p.id);
    const group=svg('g',{role:'button',tabindex:0,'aria-label':n.name});
    group.append(svg('rect',{x:p.x,y:p.y,width:220,height:60,rx:7,fill:n.kind==='Consumed component'?'#efe5f6':'#e2f0e9',stroke:'#688783'}));
    for(const [offset,label] of [[21,n.kind],[44,n.name.length>29?n.name.slice(0,28)+'…':n.name]]) {
      const t=svg('text',{x:p.x+10,y:p.y+offset,'font-size':offset===21?12:14,fill:'#203f42'});t.textContent=label;group.append(t);
    }
    group.onclick=()=>inspect({title:n.name,...n});
    group.onkeydown=event=>{if(['Enter',' '].includes(event.key)){event.preventDefault();group.onclick();}};
    drawing.append(group);
  }
  target.append(drawing);
  for(const e of doc.edges) {
    const label=id=>nodes.get(id)?.name??id;
    target.append(button(label(e.from)+' → '+label(e.to)+' · '+e.kind+(e.resolved?'':' · unresolved'),()=>inspect({title:e.kind,source:e.source})));
  }
}
function render() {
  const {title,inventory,index,doc,view,tree}=snapshot;
  byId('realizationLink').href='/realization?'+new URLSearchParams({path:byId('catalog').value});
  byId('title').textContent=doc.path.split('/').pop();
  byId('meta').textContent=[doc.type,doc.state,doc.missing?'Unavailable':doc.parseStatus,doc.dependencies&&'Dependencies: '+doc.dependencies].filter(Boolean).join(' · ');
  const inventoryNav=byId('inventory');
  inventoryNav.replaceChildren();
  function inventoryGroup(title,entries) {
    if(!entries.length)return;
    inventoryNav.append(el('h3',title));
    for(const entry of entries) {
      const i=inventory.indexOf(entry);
      const label=[entry.path.split('/').pop(),entry.state,entry.missing?'unavailable':null]
        .filter(Boolean).join(' · ');
      const item=button(label,()=>openDoc(i));
      item.setAttribute('aria-pressed',String(i===index));
      inventoryNav.append(item);
    }
  }
  inventoryGroup('Collection manifest',inventory.filter(entry=>entry.type==='Manifest'));
  const tiers=new Map();
  for(const entry of inventory.filter(item=>item.type!=='Manifest')) {
    const key=entry.tier===null||entry.tier===undefined?'Unassigned tier':`Tier ${entry.tier}`;
    if(!tiers.has(key))tiers.set(key,[]);
    tiers.get(key).push(entry);
  }
  for(const [tier,entries] of [...tiers].sort((a,b)=>{
    const left=Number(a[0].replace('Tier ',''));
    const right=Number(b[0].replace('Tier ',''));
    if(Number.isNaN(left))return Number.isNaN(right)?0:1;
    return Number.isNaN(right)?-1:left-right;
  }))inventoryGroup(tier,entries);
  byId('details').replaceChildren();byId('selected').textContent='Source inspector';
  const source=byId('source');source.replaceChildren();
  doc.source.split(/\r\n|\n|\r/).forEach((s,i)=>{const line=el('span',(i+1)+'  '+s);line.className='line';source.append(line);});
  const frame=byId('frame');
  frame.onload=()=>{
    for(const b of frame.contentDocument.querySelectorAll('button')) {
      const link=view.links[b.textContent];if(link)b.onclick=()=>inspect(link);
    }
  };
  frame.srcdoc=view.html;
  byId('tree').replaceChildren(controls(tree));
  while(urls.length)URL.revokeObjectURL(urls.pop());
  for(const [id,value,type] of [['download',view.xaml,'application/xml'],['graph',JSON.stringify(view.graph,null,2),'application/json']]) {
    const url=URL.createObjectURL(new Blob([value],{type}));urls.push(url);byId(id).href=url;
  }
  const issues=[...snapshot.diagnostics,...doc.diagnostics];
  const references=snapshot.references??[];
  byId('references').replaceChildren(...references.map(reference=>{
    const target=reference.targetPath??'unresolved target';
    const fragment=reference.targetFragment?'#'+reference.targetFragment:'';
    const label=`${reference.source.path}:${reference.source.line} → ${target}${fragment} · ${reference.targetStatus} · ${reference.verification}`;
    return button(label,async()=>{
      const sourceIndex=inventory.findIndex(entry=>entry.path===reference.source.path);
      if(sourceIndex>=0&&sourceIndex!==index)await openDoc(sourceIndex);
      inspect({title:'Unverified Markdown reference',source:reference.source,details:[
        {kind:'Target',text:target+fragment},
        {kind:'Target status',text:reference.targetStatus},
        {kind:'Verification',text:reference.verification}
      ]});
    });
  }));
  if(!references.length)byId('references').textContent='No local specification links found.';
  byId('issues').replaceChildren(...issues.map(n=>button(n.severity+' · '+n.message,async()=>{
    const i=inventory.findIndex(d=>d.path===n.source.path);
    if(i>=0&&i!==index) await openDoc(i);
    inspect({title:n.message,source:n.source});
  })));
  if(!issues.length)byId('issues').textContent='No diagnostics reported.';
  topology();tab(activeTab);
  byId('status').textContent=title+' · '+inventory.length+' documents · '+inventory.filter(d=>d.missing).length+' unavailable';
}
async function openDoc(index) {
  const mine=++version;
  const params=new URLSearchParams({path:byId('catalog').value});
  if(index!==undefined)params.set('i',index);
  byId('status').textContent='Reading specification and loading designer controls…';
  try {
    const response=await fetch('/open?'+params);
    const data=await response.json();if(version!==mine)return;
    if(!response.ok)throw Error(data.error);
    snapshot=data;render();
  } catch(error){if(mine===version)byId('status').textContent='Open failed: '+error.message;}
}
try {
  const paths=await (await fetch('/catalog')).json();
  const catalog=byId('catalog');catalog.append(...paths.map(path=>new Option(path,path)));
  catalog.value=paths.find(path=>path.endsWith('/TodoApp.manifest.md'))??paths[0]??'';
  catalog.onchange=()=>openDoc();
  if(catalog.value)await openDoc();else byId('status').textContent='No specifications found.';
} catch(error){byId('status').textContent=error.message;}
