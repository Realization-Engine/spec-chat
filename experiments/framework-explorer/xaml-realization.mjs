import {readdir, readFile, realpath, stat} from 'node:fs/promises';
import {extname, isAbsolute, relative, resolve, sep} from 'node:path';

const projectKind = 'authoredComponent';
const maxDirectories = 2000;
const maxFiles = 500;
const maxFileBytes = 2 * 1024 * 1024;
const maxTotalBytes = 20 * 1024 * 1024;
const ignoredDirectories = new Set(['.git','bin','node_modules','obj','target']);

function isWithin(root, candidate) {
  const path = relative(root, candidate);
  return path === '' || (path !== '..' && !path.startsWith(`..${sep}`) && !isAbsolute(path));
}

function routeKey(route) {
  if (typeof route !== 'string' || !route.trim()) return null;
  const value = route.trim().replace(/\/+$/, '') || '/';
  return value.toLocaleLowerCase('en-US');
}

export async function observeXamlProjects(repositoryRoot, plan, inspect) {
  const root = await realpath(repositoryRoot);
  const declaredProjects = plan.nodes.filter(node =>
    node.role === projectKind && node.componentKind !== 'tests');
  const projects = declaredProjects.filter(node=>node.path);
  const diagnostics = declaredProjects
    .filter(node=>!node.path)
    .map(node=>`No declared source path is available for ${node.name}.`);
  if (!projects.length) return {
    complete:false,views:[],namedControls:[],
    diagnostics:diagnostics.length?diagnostics:['No declared project paths are available for XAML inspection.']
  };

  const roots = new Map();
  for (const project of projects) {
    const lexical = resolve(root, ...project.path.split(/[\\/]+/));
    if (!isWithin(root, lexical)) {
      diagnostics.push(`Project path escapes the repository: ${project.path}`);
      continue;
    }
    let path;
    try {
      path = await realpath(lexical);
      if (!isWithin(root, path) || !(await stat(path)).isDirectory()) {
        diagnostics.push(`Project path is unavailable or outside the repository: ${project.path}`);
        continue;
      }
    } catch (error) {
      diagnostics.push(`Project path is unavailable: ${project.path} (${error.message})`);
      continue;
    }
    const existing = roots.get(path);
    if (existing && existing.name !== project.name) {
      diagnostics.push(`Project path is declared by multiple components: ${project.path}`);
      continue;
    }
    roots.set(path, {path, name:project.name, declaredPath:project.path});
  }

  const views = [];
  const namedControls = [];
  let directoryCount = 0;
  let fileCount = 0;
  let byteCount = 0;
  async function walk(directory, project) {
    if (++directoryCount > maxDirectories) throw Error(`XAML scan exceeded ${maxDirectories} directories.`);
    const entries = await readdir(directory, {withFileTypes:true});
    for (const entry of entries) {
      if (entry.isSymbolicLink()) continue;
      const file = resolve(directory, entry.name);
      if (!isWithin(project.path, file)) continue;
      if (entry.isDirectory()) {
        if (ignoredDirectories.has(entry.name.toLocaleLowerCase('en-US'))) continue;
        await walk(file, project);
        continue;
      }
      if (!entry.isFile() || extname(entry.name).toLocaleLowerCase('en-US') !== '.xaml') continue;
      if (++fileCount > maxFiles) throw Error(`XAML scan exceeded ${maxFiles} files.`);
      const fileStat = await stat(file);
      if (fileStat.size > maxFileBytes || byteCount + fileStat.size > maxTotalBytes)
        throw Error('XAML scan exceeded its per-file or total size limit.');
      byteCount += fileStat.size;
      const xaml = await readFile(file, 'utf8');
      const path = relative(root, file).split(sep).join('/');
      let result;
      try {
        result = await inspect(xaml);
      } catch (error) {
        diagnostics.push(`Could not inspect ${path}: ${error.message}`);
        continue;
      }
      const observed = {
        path,
        host:project.name,
        rootType:result.rootType,
        className:result.className,
        name:result.name,
        route:result.route,
        isPage:Boolean(result.route) || result.rootType.toLocaleLowerCase('en-US')==='page'
      };
      if (result.className || result.route) views.push(observed);
      for (const name of result.namedControls ?? [])
        namedControls.push({name,host:project.name,path});
    }
  }

  try {
    for (const project of roots.values()) await walk(project.path, project);
  } catch (error) {
    diagnostics.push(error.message);
  }
  return {
    complete:diagnostics.length === 0,
    views,
    namedControls,
    diagnostics
  };
}

export function compareUiRealization(plan, observed) {
  const pages = plan.nodes.filter(node => node.kind === 'page candidate');
  const visualizations = plan.nodes.filter(node => node.kind === 'visualization candidate');
  if (!pages.length) return {
    state:'not-applicable',
    message:'No page declarations are present in this collection.',
    pages:{matched:[],missing:[],undeclared:[],ambiguous:[],hostMismatches:[],routeMismatches:[]},
    visualizations:{named:[],unobserved:visualizations.map(node => node.name)}
  };
  if (plan.isPartial || pages.some(page => !page.hostComponentId))
    return unavailable('The specification projection or a page host reference is unresolved.');
  if (!observed?.complete)
    return unavailable(observed?.diagnostics?.join(' ') || 'The declared project paths could not be inspected.');

  const observedViews = observed.views ?? [];
  const consumed = new Set();
  const matched = [];
  const missing = [];
  const ambiguous = [];
  const hostMismatches = [];
  const routeMismatches = [];
  for (const page of pages) {
    const route = routeKey(page.route);
    const byRoute = route
      ? observedViews.map((view,index)=>({view,index})).filter(item=>routeKey(item.view.route)===route)
      : [];
    const byName = observedViews.map((view,index)=>({view,index})).filter(item=>item.view.name===page.name);
    const candidates = byRoute.length ? byRoute : byName;
    if (!candidates.length) {
      missing.push({name:page.name,route:page.route,host:page.host,source:page.source});
      continue;
    }
    if (candidates.length > 1) {
      for (const candidate of candidates) consumed.add(candidate.index);
      ambiguous.push({name:page.name,route:page.route,paths:candidates.map(item=>item.view.path),source:page.source});
      continue;
    }
    const {view,index}=candidates[0];
    consumed.add(index);
    matched.push({name:page.name,route:page.route,path:view.path,host:view.host,source:page.source});
    if (view.host !== page.host)
      hostMismatches.push({name:page.name,expected:page.host,observed:view.host,path:view.path,source:page.source});
    if (view.route && route && routeKey(view.route)!==route)
      routeMismatches.push({name:page.name,expected:page.route,observed:view.route,path:view.path,source:page.source});
  }
  const undeclared = observedViews
    .map((view,index)=>({view,index}))
    .filter(({view,index})=>view.isPage&&!consumed.has(index))
    .map(({view})=>({name:view.name,route:view.route,host:view.host,path:view.path}));
  const namedControls = observed.namedControls ?? [];
  const visualizationNames = new Set(visualizations.map(node=>node.name));
  const named = namedControls.filter(control=>visualizationNames.has(control.name));
  const namedSet = new Set(named.map(control=>control.name));
  return {
    state:'compared',
    message:'XAML page identity uses an explicit Route attribute or x:Class name. Visualization evidence requires an exact x:Name match; absence of a match is unverified, not proof of missing UI.',
    pages:{matched,missing,undeclared,ambiguous,hostMismatches,routeMismatches},
    visualizations:{
      named,
      unobserved:visualizations.filter(node=>!namedSet.has(node.name)).map(node=>node.name)
    },
    diagnostics:observed.diagnostics ?? []
  };
}

function unavailable(message) {
  return {
    state:'unavailable',
    message:`${message} No UI comparison is reported.`,
    pages:{matched:[],missing:[],undeclared:[],ambiguous:[],hostMismatches:[],routeMismatches:[]},
    visualizations:{named:[],unobserved:[]}
  };
}
