import assert from 'node:assert/strict';
import test from 'node:test';
import {present} from './presentation.mjs';

test('models declaration facts and incident relationships inside their own cards',()=>{
  const source={path:'sample.spec.md',line:7,column:1};
  const node={id:'item',name:'Item',kind:'Entity',source,details:[
    {kind:'Name',text:'Item'}, {kind:'Fields',text:'raw AST',displayText:'id: int'},
    {kind:'Invariants',text:'raw AST',displayText:'{title} < limit & count'},
    {kind:'Rationales',text:'raw AST',displayText:'Keep the original.'}
  ]};
  const other={id:'user',name:'User',kind:'Person',source,details:[{kind:'Tags',text:'operator'}]};
  const edge={from:'user',to:'item',kind:'relationship',description:'Creates items.',source,resolved:true};
  const {graph,html,xaml,xamlMarkers}=present({nodes:[node,other],edges:[edge]});
  function children(parent) {
    return graph.edges.filter(e=>e.fromNode===parent.id).map(e=>graph.nodes.find(n=>n.id===e.toNode));
  }
  const item=graph.nodes.find(n=>n.kind==='card' && n.title==='Item');
  const groups=children(item).filter(n=>n.kind==='accordion');
  assert.deepEqual(groups.map(n=>n.summary),['Fields','Invariants','Rationales','Relationships (1)']);
  assert.equal(children(groups[0])[0].staticText,'id: int');
  assert.equal(children(groups[2])[0].staticText,'Keep the original.');
  assert.equal(children(groups[3])[1].staticText,'Creates items.');
  assert.match(html,/<details[^>]* open[^>]*><summary>Fields<\/summary>/);
  assert.ok(html.includes('{title} &lt; limit &amp; count'));
  const marker = Object.entries(xamlMarkers).find(([,value]) =>
    value.source.path==='sample.spec.md' && value.source.line===7 && value.replacement==='id: int');
  assert.ok(marker);
  assert.ok(xaml.includes(marker[0]));
  assert.equal(marker[1].replacement,'id: int');
  assert.ok(!html.includes('raw AST'));
  const user=graph.nodes.find(n=>n.kind==='card' && n.title==='User');
  assert.ok(children(user).some(n=>n.staticText==='Tags · operator'));
  assert.ok(!children(user).some(n=>n.summary==='Fields'));
});

test('preserves authored markup-like prose for the XAML source mapper',()=>{
  const node={id:'system',name:'Quotes',kind:'System',parentId:null,description:'{Binding Command} <A & B> "literal"',source:{path:'quoted.spec.md',line:7,column:1},details:[]};
  const view=present({nodes:[node],edges:[]});
  const marker=Object.values(view.xamlMarkers).find(value=>value.replacement.startsWith('{}{Binding'));
  assert.ok(marker);
  assert.equal(marker.replacement,'{}{Binding Command} &lt;A &amp; B&gt; &quot;literal&quot;');
  assert.ok(view.html.includes('&lt;A &amp; B&gt;'));
  assert.ok(!view.html.includes('<script'));
  assert.ok(view.xaml.includes('SPECCHAT_LITERAL_'));
  assert.equal(Object.values(view.links)[0].source.line,7);
});

test('keeps a deny policy visible without an executable LeanUI edge',()=>{
  const src={path:'system.spec.md',line:11,column:2};
  const nodes=['Api','Storage'].map(name=>({id:name,name,kind:'Authored component',parentId:'root',description:'',source:src,details:[]}));
  const view=present({nodes,edges:[{from:'Api',to:'Storage',kind:'deny policy',source:src,resolved:true}]});
  assert.ok(view.graph.edges.every(e=>e.fromPort==='children'&&e.toPort==='parent'));
  assert.ok(Object.values(view.xamlMarkers).some(value=>value.replacement==='Api → Storage · deny policy'));
  assert.equal(view.positions.length,2);
  assert.notEqual(view.positions[0].x,view.positions[1].x);
});
