// Resolve a local LeanUI TypeScript checkout without installing or editing it.
import { registerHooks } from 'node:module';
import { existsSync } from 'node:fs';
import { resolve, join } from 'node:path';
import { pathToFileURL } from 'node:url';

const packages = resolve(process.env.LEANUI_ROOT ?? resolve(import.meta.dirname, '../../../LeanUI'), 'packages');
registerHooks({
  resolve(specifier, context, next) {
    if (specifier.startsWith('@leanui/')) {
      const name = specifier.slice('@leanui/'.length);
      const url = pathToFileURL(join(packages, name, 'src/index.ts')).href;
      return { url, shortCircuit: true };
    }
    if (specifier.startsWith('.') && context.parentURL?.endsWith('.ts')) {
      const url = new URL(specifier.replace(/\.js$/, '.ts'), context.parentURL);
      if (existsSync(url)) return {url: url.href, shortCircuit: true};
    }
    return next(specifier, context);
  }
});
