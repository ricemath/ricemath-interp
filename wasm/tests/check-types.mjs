// Check the hand-written declarations against the public module and loaded instance.
import assert from 'node:assert/strict';
import { readFile } from 'node:fs/promises';
import * as js from '../js/interp.js';

const source = await readFile(new URL('../js/interp.js', import.meta.url), 'utf8');
const types = await readFile(new URL('../js/interp.d.ts', import.meta.url), 'utf8');
const sorted = (xs) => [...xs].sort();
assert.doesNotMatch(source, /^export\s+(?:\{|default\b)/m);
const values = [...source.matchAll(/^export\s+(?:async\s+)?(?:function|const|let|class)\s+([A-Za-z_$][\w$]*)/gm)].map(m => m[1]);
assert.deepEqual(sorted(values), sorted(Object.keys(js)), 'JavaScript value exports');
const declarations = [...types.matchAll(/^export\s+(?:declare\s+)?(function|const|let|class|interface|type)\s+([A-Za-z_$][\w$]*)/gm)];
const declaredValues = declarations.filter(m => !['interface', 'type'].includes(m[1])).map(m => m[2]);
assert.deepEqual(sorted(declaredValues), sorted(values), 'declared value exports');
const members = (name) => {
  const body = types.match(new RegExp(`^export interface ${name} \\{([\\s\\S]*?)^\\}`, 'm'));
  assert.ok(body, `interface ${name}`);
  return [...body[1].matchAll(/^\s+([A-Za-z_$][\w$]*)\s*(?:\(|:)/gm)].map(m => m[1]);
};
const m = await js.load(await readFile(process.argv[2]));
const ratioTypes = await readFile(new URL('../js/number-forms.d.ts', import.meta.url), 'utf8');
const ratioMembers = [...ratioTypes.matchAll(/^  (\w+)\(/gm)].map(m => m[1]);
const functions = members('Functions'), interp = members('Interp');
assert.deepEqual(sorted([...functions, ...ratioMembers]), sorted(Object.keys(m.f64)), 'Functions f64');
assert.deepEqual(sorted(functions), sorted(Object.keys(m.f32)), 'Functions f32');
assert.deepEqual(sorted(interp), sorted(Object.keys(m)), 'Interp');
const pkg = JSON.parse(await readFile(new URL('../js/package.json', import.meta.url), 'utf8'));
assert.equal(Object.hasOwn(pkg, 'private'), false, 'the package is publishable');
assert.equal(pkg.name, '@ricemath/interp');
assert.equal(pkg.type, 'module');
assert.equal(Object.hasOwn(pkg, 'dependencies'), false);
console.log(`types check: ${values.length} exports, ${declarations.length} declarations, ${functions.length * 2 + interp.length} members match`);
