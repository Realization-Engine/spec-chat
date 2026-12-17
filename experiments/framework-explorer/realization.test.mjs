import assert from 'node:assert/strict';
import test from 'node:test';
import {parseAndNormalizeSolution, serializeSolution} from '@leanui/core';
import {compareRealization, planRealization, presentRealization} from './realization.mjs';
import {compareUiRealization} from './xaml-realization.mjs';

const source={path:'TodoApp.spec.md',line:9,column:2};
const declaration=(id,name,kind,details={},members=[])=>({id,kind,name,source,details,members});
const domain=declaration('domain','TodoApp.Domain','authoredComponent',{componentKind:'library',path:'src/TodoApp.Domain'});
const consoleProject=declaration('console','TodoApp.Console','authoredComponent',{componentKind:'application',path:'src/TodoApp.Console'});
const docs=[{
  path:'TodoApp.spec.md',availability:'available',parseStatus:'complete',diagnostics:[],
  declarations:[
    declaration('system','TodoApp','system',{},[domain,consoleProject]),
    declaration('item','TodoItem','entity'),
    declaration('operation','AddItem','contract'),
    declaration('actor','User','person'),
    declaration('topology','TodoAppTopology','topology',{},[
      declaration('allow','TodoApp.Console -> TodoApp.Domain','topologyRule',
        {kind:'allow',source:'TodoApp.Console',target:'TodoApp.Domain'}),
      declaration('deny','TodoApp.Domain -> TodoApp.Console','topologyRule',
        {kind:'deny',source:'TodoApp.Domain',target:'TodoApp.Console'})
    ])
  ]
}];
const collection={
  schemaVersion:1,
  manifest:{path:'TodoApp.manifest.md',system:'TodoApp',diagnostics:[]},
  documents:docs,
  references:[]
};
const plan=planRealization(collection);

test('projects only declared candidates and permissions with source-linked LeanUI output',()=>{
  assert.deepEqual(plan.nodes.map(n=>[n.name,n.kind]),[
    ['TodoApp.Domain','project candidate'],['TodoApp.Console','project candidate'],
    ['TodoItem','type candidate'],['AddItem','contract obligation']
  ]);
  assert.deepEqual(plan.policies.map(e=>e.kind),['allow policy','deny policy']);
  const {canvas,positions}=presentRealization(plan);
  assert.equal(positions.length,4);
  const exported=parseAndNormalizeSolution(serializeSolution(canvas)).canvases[0];
  assert.equal(exported.cards.length,4);
  assert.equal(exported.cards.find(c=>c.id==='item').noteText,'TodoApp.spec.md:9:2');
  assert.deepEqual(exported.links.map(e=>[e.fromCardId,e.toCardId,e.label]),[
    ['console','domain','Allowed dependency: TodoApp.spec.md:9:2']
  ]);
  assert.match(exported.cards.find(c=>c.id==='domain').noteText,/Denied: TodoApp.Console \(TodoApp.spec.md:9:2\)/);
});

test('reports absent or unrelated code as unavailable rather than drift',()=>{
  assert.equal(compareRealization(plan,null).state,'unavailable');
  assert.equal(compareRealization(plan,{project:'Other.csproj',projectReferences:[]}).state,'unavailable');
  assert.equal(compareRealization(plan,{project:'TodoApp.Domain.csproj'}).state,'unavailable');
  assert.equal(compareRealization(plan,{project:'TodoApp.Domain.csproj',isPartial:true,projectReferences:[]}).state,'unavailable');
});

test('preserves missing documents and unresolved policies without claiming a comparison',()=>{
  const partial=planRealization({
    ...collection,
    documents:[
      docs[0],
      {path:'Missing.spec.md',availability:'missing',parseStatus:'notAttempted',declarations:[],diagnostics:[
        {severity:'error',message:'Missing inventory file',source}
      ]}
    ]
  });
  assert.equal(partial.isPartial,true);
  assert.equal(partial.diagnostics[0].message,'Missing inventory file');
  assert.equal(compareRealization(partial,{project:'TodoApp.Console.csproj',projectReferences:[]}).state,'unavailable');
  const unresolved=planRealization({
    ...collection,
    documents:[{...docs[0],declarations:[
      ...docs[0].declarations.slice(0,-1),
      declaration('topology','TodoAppTopology','topology',{},[
        declaration('allow','TodoApp.Console -> Missing.Project','topologyRule',
          {kind:'allow',source:'TodoApp.Console',target:'Missing.Project'})
      ])
    ]}]
  });
  assert.equal(unresolved.isPartial,true);
  assert.equal(unresolved.policies[0].resolved,false);
});

test('handles a parsed specification without realization candidates',()=>{
  const empty=planRealization({
    schemaVersion:1,
    manifest:{path:'empty.manifest.md',system:'No projects',diagnostics:[]},
    documents:[{path:'empty.spec.md',availability:'available',parseStatus:'complete',declarations:[],diagnostics:[]}],
    references:[]
  });
  const view=presentRealization(empty);
  assert.deepEqual(view.positions,[]);
  assert.deepEqual(view.canvas.canvases[0].cards,[]);
  assert.equal(compareRealization(empty,null).state,'unavailable');
});

test('distinguishes denied and unplanned references from allowed but unobserved permissions',()=>{
  const observed={project:'TodoApp.Domain.csproj',isPartial:false,projectReferences:['TodoApp.Console','Other.Project']};
  const result=compareRealization(plan,observed);
  assert.equal(result.state,'compared');
  assert.deepEqual(result.denied.map(x=>x.target),['TodoApp.Console']);
  assert.deepEqual(result.unplanned,['TodoApp.Console']);
  assert.deepEqual(result.external,['Other.Project']);
  assert.deepEqual(result.allowedUnobserved,[]);
  const consoleResult=compareRealization(plan,{...observed,project:'TodoApp.Console.csproj',projectReferences:[]});
  assert.deepEqual(consoleResult.allowedUnobserved.map(x=>x.target),['TodoApp.Domain']);
  assert.deepEqual(consoleResult.denied,[]);
});

test('projects page and visualization declarations with source-linked host and route data',()=>{
  const menu=declaration('menu-page','MenuPage','page',{
    host:'TodoApp.Console',route:'/menu',concepts:['TodoItem'],role:'Lists available tasks.',crossLinks:['DashboardPage']
  });
  const dashboard=declaration('dashboard-page','DashboardPage','page',{
    host:'TodoApp.Console',route:'/dashboard',concepts:['TodoItem'],role:'Summarizes activity.'
  });
  const chart=declaration('task-count','TaskCountChart','visualization',{
    pageRef:'DashboardPage',componentRef:'TodoApp.Console',sliderNames:['period']
  },[declaration('count-param','count','visualizationParam',{value:'Order.CountByDate'})]);
  const uiPlan=planRealization({
    ...collection,
    documents:[{...docs[0],declarations:[...docs[0].declarations,menu,dashboard,chart]}]
  });
  const menuNode=uiPlan.nodes.find(node=>node.name==='MenuPage');
  const chartNode=uiPlan.nodes.find(node=>node.name==='TaskCountChart');
  assert.equal(menuNode.kind,'page candidate');
  assert.equal(menuNode.hostComponentId,'console');
  assert.equal(menuNode.route,'/menu');
  assert.deepEqual(menuNode.concepts,['TodoItem']);
  assert.equal(chartNode.kind,'visualization candidate');
  assert.equal(chartNode.pageId,'dashboard-page');
  assert.equal(chartNode.hostComponentForVisualizationId,'console');
  assert.deepEqual(chartNode.parameters.map(parameter=>parameter.name),['count']);
  const canvas=presentRealization(uiPlan).canvas.canvases[0];
  assert.match(canvas.cards.find(card=>card.id==='menu-page').noteText,/Route: \/menu/);
  assert.match(canvas.cards.find(card=>card.id==='task-count').noteText,/Page: DashboardPage/);
});

test('compares XAML pages by route or class and reports missing, undeclared, and wrong-host views',()=>{
  const pages=[
    declaration('menu-page','MenuPage','page',{host:'TodoApp.Console',route:'/menu'}),
    declaration('dashboard-page','DashboardPage','page',{host:'TodoApp.Console',route:'/dashboard'})
  ];
  const chart=declaration('task-count','TaskCountChart','visualization',{
    pageRef:'DashboardPage',componentRef:'TodoApp.Console'
  });
  const uiPlan=planRealization({
    ...collection,
    documents:[{...docs[0],declarations:[...docs[0].declarations,...pages,chart]}]
  });
  const result=compareUiRealization(uiPlan,{
    complete:true,
    views:[
      {name:'MenuPage',route:'/MENU/',host:'TodoApp.Console',path:'src/Menu.xaml'},
      {name:'DashboardPage',route:'/dashboard-old',host:'TodoApp.Domain',path:'src/Dashboard.xaml'},
      {name:'HelpPage',route:'/help',host:'TodoApp.Console',path:'src/Help.xaml',isPage:true}
    ],
    namedControls:[{name:'TaskCountChart',host:'TodoApp.Console',path:'src/Dashboard.xaml'}]
  });
  assert.equal(result.state,'compared');
  assert.deepEqual(result.pages.matched.map(page=>page.name),['MenuPage','DashboardPage']);
  assert.deepEqual(result.pages.missing,[]);
  assert.deepEqual(result.pages.undeclared.map(page=>page.name),['HelpPage']);
  assert.equal(result.pages.hostMismatches[0].expected,'TodoApp.Console');
  assert.equal(result.pages.hostMismatches[0].observed,'TodoApp.Domain');
  assert.equal(result.pages.routeMismatches[0].observed,'/dashboard-old');
  assert.deepEqual(result.visualizations.named.map(item=>item.name),['TaskCountChart']);
  assert.deepEqual(result.visualizations.unobserved,[]);
});

test('does not report UI drift when the source tree is unavailable or page identity is ambiguous',()=>{
  const page=declaration('menu-page','MenuPage','page',{host:'TodoApp.Console',route:'/menu'});
  const uiPlan=planRealization({...collection,documents:[{...docs[0],declarations:[...docs[0].declarations,page]}]});
  assert.equal(compareUiRealization(uiPlan,{complete:false,views:[],diagnostics:['No source directory']}).state,'unavailable');
  const ambiguous=compareUiRealization(uiPlan,{
    complete:true,
    views:[
      {name:'MenuPage',route:'/menu',host:'TodoApp.Console',path:'src/A.xaml'},
      {name:'OtherPage',route:'/menu',host:'TodoApp.Console',path:'src/B.xaml'}
    ],
    namedControls:[]
  });
  assert.equal(ambiguous.state,'compared');
  assert.equal(ambiguous.pages.ambiguous.length,1);
  assert.deepEqual(ambiguous.pages.missing,[]);
  assert.deepEqual(ambiguous.pages.undeclared,[]);
});
