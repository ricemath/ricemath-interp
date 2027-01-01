// Prove wasm/js/README.md: the sections are in order; every link is absolute https or a # link; each function has a
// section with the parts of the page form; every ```js block runs on the built package and prints the output of
// its comments (the "// ..." text after a console.log call).
// Blocks of "## Quick start" run one by one. Blocks of "## Functions" run as one program (the first is the set-up).
// Usage: node --test wasm/tests/readme.mjs (needs the built .wasm: wasm/js or target/wasm).
import assert from 'node:assert/strict';
import { spawnSync } from 'node:child_process';
import { copyFileSync, existsSync, mkdtempSync, readFileSync, rmSync, writeFileSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { join } from 'node:path';
import { test } from 'node:test';
import { fileURLToPath } from 'node:url';

const root = fileURLToPath(new URL('../../', import.meta.url));
const lines = readFileSync(join(root, 'wasm/js/README.md'), 'utf8').split('\n');
const WASM = 'ricemath_interp_wasm.wasm';
const OLD = 'ricemath-interp-rust';

const SECTIONS = ['## Install', '## Quick start', '## Functions', '## Errors', '## Number types', '## Accuracy',
  '## Release notes', '## Help', '## Technical notes'];
const FUNCTIONS = ['checkGrid', 'checkValues', 'findInterval', 'linearEval', 'linearIntegral', 'cubicEval',
  'cubicIntegral', 'cubicSplineSlopes', 'periodicSplineSlopes', 'pchipSlopes', 'akimaSlopes', 'makimaSlopes',
  'linearValuesSorted', 'cubicValuesSorted', 'bilinear', 'bicubicSlopes', 'bicubic', 'linearNd', 'linearNdGrad',
  'nearestNd', 'linear3', 'tricubicSlopes', 'tricubic', 'rbfFit', 'rbfValue', 'idwValue',
  'bsplineBasis', 'bsplineBasisDerivs', 'bsplineValue', 'bsplineDerivative', 'bsplineIntegral', 'bsplineInsertKnot',
  'bsplineInterpolateKnots', 'bsplineInterpolate', 'bsplineInterpolateEnd', 'bsplineLeastSquares',
  'smoothingSplineLambda', 'smoothingSplineSse', 'smoothingSplineGcv', 'call'];
// Functions with a section that has no example and no method yet (an example needs the built module).
const NEW_FUNCTIONS = ['influenceWeightsLinear', 'influenceWeightsCubic', 'linearU', 'linearUCov', 'linearUXq', 'covarianceBetweenLinear', 'cubicU', 'cubicUCov', 'cubicUXq', 'covarianceBetweenCubic', 'pchipU', 'pchipUXq', 'akimaU', 'akimaUXq', 'aaaWorkLen', 'aaaFit', 'aaaEval', 'floaterHormannWeights', 'barycentricRationalEval', 'barycentricRationalDerivative', 'floaterHormann', 'fdWeights', 'fdWeightsAllOrders', 'fdStencilUniform', 'derivativeSampled', 'derivativeSampledU', 'derivativeAt', 'derivativeAtU', 'noiseGain'];
const PARTS = ['- **In plain words:**', '- **Call:**', '- **Inputs:**', '- **Result:**', '- **Errors:**',
  '- **Example:**', '- **Method:**'];

// The lines of a section (from its header to the next ## header), outside code fences for header search.
function section(name) {
  const start = lines.indexOf(name);
  assert.ok(start >= 0, `${name} is missing`);
  let end = lines.findIndex((l, i) => i > start && l.startsWith('## '));
  if (end < 0) end = lines.length;
  return lines.slice(start + 1, end);
}

// The ```js blocks of a list of lines, each as an array of code lines.
function jsBlocks(part) {
  const blocks = [];
  for (let i = 0; i < part.length; i++) {
    if (part[i] !== '```js') continue;
    const close = part.findIndex((l, j) => j > i && l.startsWith('```'));
    assert.ok(close > i, 'a js block is not closed');
    blocks.push(part.slice(i + 1, close));
    i = close;
  }
  return blocks;
}

// Run one program on the packaged module; return its output lines.
function run(code) {
  const dir = mkdtempSync(join(tmpdir(), 'ricemath-interp-readme-'));
  try {
    copyFileSync(join(root, 'wasm/js/interp.js'), join(dir, 'interp.js'));
    copyFileSync(join(root, 'wasm/js/number-forms.js'), join(dir, 'number-forms.js'));
    const wasm = [join(root, 'wasm/js', WASM), join(root, 'target/wasm', WASM)].find(existsSync);
    assert.ok(wasm, 'built .wasm file is missing');
    copyFileSync(wasm, join(dir, WASM));
    const file = join(dir, 'example.mjs');
    writeFileSync(file, code.join('\n').replaceAll('"@ricemath/interp"', '"./interp.js"'));
    const r = spawnSync(process.execPath, [file], { encoding: 'utf8', timeout: 30000 });
    assert.equal(r.status, 0, r.stderr);
    return r.stdout.trimEnd().split('\n');
  } finally {
    rmSync(dir, { recursive: true, force: true });
  }
}

// Expected output: the text after " // " on each console.log line, in order.
function expectedOutput(code) {
  return code.filter((l) => /^\s*console\.log\(/.test(l) && l.includes(' // '))
    .map((l) => l.slice(l.indexOf(' // ') + 4));
}

test('title, Languages line and sections are in order', () => {
  assert.equal(lines[0], '# @ricemath/interp, for JavaScript and TypeScript');
  assert.ok(lines[2].startsWith('**Languages:** '));
  const found = [];
  let fence = false;
  for (const line of lines) {
    if (line.startsWith('```')) fence = !fence;
    if (!fence && SECTIONS.includes(line)) found.push(line);
  }
  assert.deepEqual(found, SECTIONS);
  assert.ok(lines.includes('<!-- user-page -->'));
});

test('links are https or # links and none names the old repository', () => {
  let fence = false;
  lines.forEach((line, i) => {
    if (line.startsWith('```')) fence = !fence;
    if (fence) return;
    assert.ok(!line.includes(OLD), `line ${i + 1} names ${OLD}: ${line}`);
    for (const m of line.matchAll(/\]\(([^)]*)\)/g)) {
      assert.ok(m[1].startsWith('https://') || m[1].startsWith('#'), `line ${i + 1}: link ${m[1]}`);
    }
    for (const m of line.matchAll(/<([a-z]+:\/\/[^>]*)>/g)) assert.ok(m[1].startsWith('https://'), `line ${i + 1}: link ${m[1]}`);
  });
});

test('each function has its own section with every part, and the index links to it', () => {
  const text = lines.join('\n');
  const names = lines.filter((l) => l.startsWith('### ')).map((l) => l.slice(4).replaceAll('`', ''));
  assert.deepEqual(names, [...FUNCTIONS, ...NEW_FUNCTIONS]);
  for (const f of [...FUNCTIONS, ...NEW_FUNCTIONS]) {
    assert.ok(text.includes(`](#${f.toLowerCase()})`), `no index link to ${f}`);
    const start = lines.indexOf(`### \`${f}\``);
    let end = lines.findIndex((l, i) => i > start && /^##+ /.test(l));
    if (end < 0) end = lines.length;
    const body = lines.slice(start, end);
    let at = 0;
    for (const part of NEW_FUNCTIONS.includes(f) ? PARTS.slice(0, 5) : PARTS) {
      const next = body.findIndex((l, i) => i >= at && l.startsWith(part));
      assert.ok(next >= 0, `${f}: part ${part} is missing or out of order`);
      at = next + 1;
    }
  }
});

test('the quick start programs print the output of their comments', () => {
  const blocks = jsBlocks(section('## Quick start'));
  assert.equal(blocks.length, 2, 'one program for a result and one for an error');
  for (const code of blocks) {
    const expected = expectedOutput(code);
    assert.ok(expected.length >= 1, 'no expected output in comments');
    assert.deepEqual(run(code), expected);
  }
});

test('the examples of every function print the output of their comments', () => {
  const blocks = jsBlocks(section('## Functions'));
  assert.ok(blocks.length >= FUNCTIONS.length, 'a function has no example');
  const code = blocks.flat();
  const expected = expectedOutput(code);
  assert.ok(expected.length >= FUNCTIONS.length, 'too few expected outputs');
  assert.deepEqual(run(code), expected);
});


test('the number type examples print the output of their comments', () => {
  const code = jsBlocks(section('## Number types')).flat();
  const expected = expectedOutput(code);
  assert.equal(expected.length, 4);
  assert.deepEqual(run(code), expected);
});
