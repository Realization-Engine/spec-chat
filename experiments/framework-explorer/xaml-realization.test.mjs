import assert from 'node:assert/strict';
import test from 'node:test';
import {mkdtemp, mkdir, rm, writeFile} from 'node:fs/promises';
import {tmpdir} from 'node:os';
import {join} from 'node:path';
import {observeXamlProjects} from './xaml-realization.mjs';

test('scans declared project roots and emits bounded source-linked XAML observations',async()=>{
  const root=await mkdtemp(join(tmpdir(),'specchat-xaml-'));
  try {
    const app=join(root,'src','App');
    await mkdir(join(app,'Pages'),{recursive:true});
    await mkdir(join(app,'obj','Debug'),{recursive:true});
    await writeFile(join(app,'Pages','Menu.xaml'),'<Page />');
    await writeFile(join(app,'Pages','Shared.xaml'),'<UserControl />');
    await writeFile(join(app,'obj','Debug','Generated.xaml'),'<Page />');
    let inspected=0;
    const result=await observeXamlProjects(root,{
      nodes:[{role:'authoredComponent',name:'App',path:'src/App',componentKind:'application'}]
    },async xaml=>{
      inspected++;
      return xaml==='<Page />'
        ? {rootType:'Page',className:'App.MenuPage',name:'MenuPage',route:'/menu',namedControls:['MenuFilter']}
        : {rootType:'UserControl',className:'App.Shared',name:'Shared',route:null,namedControls:[]};
    });

    assert.equal(result.complete,true);
    assert.equal(inspected,2);
    assert.deepEqual(result.views.map(view=>[view.name,view.route,view.host,view.isPage]),[
      ['MenuPage','/menu','App',true],
      ['Shared',null,'App',false]
    ]);
    assert.deepEqual(result.namedControls,[{name:'MenuFilter',host:'App',path:'src/App/Pages/Menu.xaml'}]);
  } finally {
    await rm(root,{recursive:true,force:true});
  }
});

test('marks missing component roots unavailable instead of reporting page drift',async()=>{
  const root=await mkdtemp(join(tmpdir(),'specchat-xaml-'));
  try {
    const result=await observeXamlProjects(root,{
      nodes:[{role:'authoredComponent',name:'Missing',path:'src/Missing',componentKind:'application'}]
    },async()=>{throw Error('must not inspect unavailable paths');});

    assert.equal(result.complete,false);
    assert.match(result.diagnostics[0],/Project path is unavailable/);
    assert.deepEqual(result.views,[]);
  } finally {
    await rm(root,{recursive:true,force:true});
  }
});
