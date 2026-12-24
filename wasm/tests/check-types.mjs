// Check handwritten declarations against the loaded API without npm.
import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import * as wrapper from '../js/cosmo.js';
try {
  const source = readFileSync(new URL('../js/cosmo.js', import.meta.url), 'utf8');
  const types = readFileSync(new URL('../js/cosmo.d.ts', import.meta.url), 'utf8');
  assert(!/^export\s+(?:\{|default\b)/m.test(source), 'unsupported export form');
  const names = [...source.matchAll(/^export\s+(?:async\s+)?(?:function|const|let|class)\s+([A-Za-z_$][\w$]*)/gm)].map(x => x[1]);
  const declarations = [...types.matchAll(/^export\s+(?:declare\s+)?(function|const|let|class|interface|type)\s+([A-Za-z_$][\w$]*)/gm)];
  const values = declarations.filter(x => !['interface', 'type'].includes(x[1])).map(x => x[2]);
  const equal = (a, b, label) => assert.deepEqual([...a].sort(), [...b].sort(), label);
  equal(names, Object.keys(wrapper), 'JavaScript source exports');
  equal(values, names, 'declaration value exports');
  const m = await wrapper.load(readFileSync(process.argv[2]));
  const members = name => {
    const body = types.match(new RegExp(`^export interface ${name} \\{([\\s\\S]*?)^\\}`, 'm'));
    assert(body, `missing interface ${name}`);
    return [...body[1].matchAll(/^\s+([A-Za-z_$][\w$]*)\s*(?:\(|:)/gm)].map(x => x[1]);
  };
  // Each function has a plain declaration and a measured overload of the same name.
  const functions = [...new Set(members('Functions'))];
  equal(functions, Object.keys(m.f64), 'Functions members vs f64');
  equal(functions, Object.keys(m.f32), 'Functions members vs f32');
  equal(members('Cosmo'), Object.keys(m), 'Cosmo members');
  const pkg = JSON.parse(readFileSync(new URL('../js/package.json', import.meta.url), 'utf8'));
  assert(!Object.hasOwn(pkg, 'private'), 'package is publishable (no "private" key)');
  assert.equal(pkg.name, '@ricemath/cosmo', 'package name');
  assert.equal(pkg.type, 'module', 'package type');
  assert(!Object.hasOwn(pkg, 'dependencies'), 'package must have no dependencies');
  console.log(`types check: ${names.length} exports, ${declarations.length} declarations, ${functions.length + members('Cosmo').length} members match`);
} catch (error) {
  console.error(`types check: ${error.stack ?? error}`);
  process.exitCode = 1;
}
