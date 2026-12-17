import { createServer } from 'node:http';
import { spawn } from 'node:child_process';
import { readFile, open, mkdtemp, rm, stat } from 'node:fs/promises';
import { tmpdir } from 'node:os';
import { join, resolve } from 'node:path';
import { present } from './presentation.mjs';
import { readClassSnapshot } from './class-graph.mjs';
import {planRealization, compareRealization, presentRealization} from './realization.mjs';
import {compareUiRealization, observeXamlProjects} from './xaml-realization.mjs';

const here = import.meta.dirname;
const repo = resolve(here,'../..');
const port = Number(process.env.EXPLORER_PORT ?? 5187);
const graphFile = process.env.EXPLORER_CLASS_GRAPH;
let classSnapshot, observedGraph;
if (graphFile) {
  const file = await stat(graphFile);
  if (!file.isFile() || file.size > 8 * 1024 * 1024) throw Error('Class graph must be a JSON file of at most 8 MiB.');
  observedGraph = JSON.parse(await readFile(graphFile,'utf8'));
  classSnapshot = readClassSnapshot(observedGraph);
}
async function run(file,args,input='',cwd=here) {
  const directory = await mkdtemp(join(tmpdir(),'specchat-view-'));
  const handles = [];
  try {
    for (const name of ['in','out','err']) handles.push(await open(join(directory,name),'w+'));
    await handles[0].write(input,0,'utf8');
    const child = spawn(file,args,{cwd,stdio:handles.map(h=>h.fd),windowsHide:true});
    const code = await new Promise((ok,fail)=>{child.once('error',fail);child.once('close',ok);});
    if (code !== 0) throw Error((await readFile(join(directory,'err'),'utf8')).slice(0,1500));
    return JSON.parse(await readFile(join(directory,'out'),'utf8'));
  } finally {
    await Promise.all(handles.map(h=>h.close()));
    await rm(directory,{recursive:true,force:true});
  }
}
const reader = path => run('dotnet',[join(here,'reader/bin/Debug/net10.0/Reader.dll'),repo,...(path?[path]:[])],'',repo);
const designer = join(here,'artifacts/rust/debug/specchat-designer'+(process.platform==='win32'?'.exe':''));
const assets = {'/':['index.html','text/html'],'/ui.js':['ui.js','text/javascript'],'/ui.css':['ui.css','text/css'],
  '/class-graph':['class-graph.html','text/html'],'/class-graph.js':['class-graph.js','text/javascript'],
  '/realization':['realization.html','text/html'],'/realization.js':['realization.js','text/javascript']};
createServer(async (req,res)=>{
  try {
    if (req.method!=='GET' || req.headers.host!=='127.0.0.1:'+port) {res.writeHead(403).end();return;}
    const url = new URL(req.url,'http://127.0.0.1');
    res.setHeader('Cache-Control','no-store');
    res.setHeader('X-Content-Type-Options','nosniff');
    if (Object.hasOwn(assets,url.pathname)) {
      const [file,type] = assets[url.pathname];
      res.setHeader('Content-Type',type+'; charset=utf-8');
      res.end(await readFile(join(here,file)));return;
    }
    res.setHeader('Content-Type','application/json; charset=utf-8');
    if (url.pathname==='/class-graph/data') {
      if (!classSnapshot) throw Error('Set EXPLORER_CLASS_GRAPH to a Roslyn JSON file before starting the server.');
      const type = url.searchParams.get('type'), method = url.searchParams.get('method');
      if (type !== null && method !== null) throw Error('Choose either a type or a method.');
      const id = type ?? method;
      res.end(JSON.stringify(id === null ? classSnapshot.catalog : classSnapshot.neighborhood(id, method !== null)));return;
    }
    if (url.pathname==='/realization/data') {
      const path=url.searchParams.get('path');
      if (!path) throw Error('Choose a specification or manifest.');
      const {snapshot}=await reader(path);
      const plan=planRealization(snapshot);
      const observedXaml=await observeXamlProjects(repo,plan,async xaml =>
        run(designer,[],JSON.stringify({mode:'inspect',xaml})));
      res.end(JSON.stringify({
        ...presentRealization(plan),
        comparison:compareRealization(plan,observedGraph),
        uiComparison:compareUiRealization(plan,observedXaml)
      }));return;
    }
    if (url.pathname==='/catalog') {res.end(JSON.stringify(await reader()));return;}
    if (url.pathname!=='/open') {res.writeHead(404).end();return;}
    const path = url.searchParams.get('path');
    if (!path) throw Error('Choose a specification or manifest.');
    const collection = await reader(path);
    const snapshot = collection.snapshot;
    const view = collection.view;
    const docs = view.documents;
    const index = url.searchParams.has('i') ? Number(url.searchParams.get('i')) : Math.max(0,docs.findIndex(d=>d.nodes.length));
    const doc = docs[index];
    if (!doc) throw Error('Invalid inventory entry.');
    const presentation = present(doc);
    const transformed = await run(designer,[],JSON.stringify({
      mode:'presentation',
      xaml:presentation.xaml,
      xamlMarkers:presentation.xamlMarkers,
      defaultSource:presentation.defaultSource
    }));
    presentation.xaml = transformed.xaml;
    delete presentation.xamlMarkers;
    delete presentation.defaultSource;
    const inventory = docs.map(({path,type,state,missing,tier})=>({path,type,state,missing,tier}));
    res.end(JSON.stringify({
      index,
      inventory,
      title:view.title,
      diagnostics:view.diagnostics,
      references:snapshot.references,
      doc,
      view:presentation,
      tree:transformed.tree
    }));
  } catch (error) {
    res.writeHead(400,{'Content-Type':'application/json'}).end(JSON.stringify({error:error.message}));
  }
}).listen(port,'127.0.0.1',()=>console.log('Framework explorer http://127.0.0.1:'+port));
