// Prove wasm/js/README.md: the first "Example (Node)" block runs on the built package and prints the output
// of its comments; the sections are in order; every link is absolute https; no line names the old repository.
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

const SECTIONS = ['# @ricemath/interp, for JavaScript and TypeScript', '## Install', '## Quick start', '## Functions',
  '## Errors', '## Number types', '## Accuracy', '## Release notes', '## Help', '## Technical notes'];

test('sections are in order', () => {
  const found = [];
  let fence = false;
  for (const line of lines) {
    if (line.startsWith('```')) fence = !fence;
    if (!fence && SECTIONS.includes(line)) found.push(line);
  }
  assert.deepEqual(found, SECTIONS);
});

test('links are https and none names the old repository', () => {
  lines.forEach((line, i) => {
    assert.ok(!line.includes(OLD), `line ${i + 1} names ${OLD}: ${line}`);
    for (const m of line.matchAll(/\]\(([^)]*)\)/g)) assert.ok(m[1].startsWith('https://') || m[1].startsWith('#'), `line ${i + 1}: link ${m[1]}`);
    for (const m of line.matchAll(/<([a-z]+:\/\/[^>]*)>/g)) assert.ok(m[1].startsWith('https://') || m[1].startsWith('#'), `line ${i + 1}: link ${m[1]}`);
  });
});

test('first Node example prints the output of its comments', () => {
  const start = lines.indexOf('## Quick start');
  assert.ok(start >= 0);
  const open = lines.findIndex((l, i) => i > start && l.startsWith('```js'));
  const close = lines.findIndex((l, i) => i > open && l.startsWith('```'));
  assert.ok(open > start && close > open, 'no js block');
  const code = lines.slice(open + 1, close);
  // Expected output: the text after "// " on each console.log line, in order.
  const expected = code.filter((l) => /^\s*console\.log\(/.test(l) && l.includes(' // '))
    .map((l) => l.slice(l.indexOf(' // ') + 4));
  assert.ok(expected.length >= 2, 'no expected output in comments');
  const dir = mkdtempSync(join(tmpdir(), 'ricemath-interp-readme-'));
  try {
    copyFileSync(join(root, 'wasm/js/interp.js'), join(dir, 'interp.js'));
    const wasm = [join(root, 'wasm/js', WASM), join(root, 'target/wasm', WASM)].find(existsSync);
    assert.ok(wasm, 'built .wasm file is missing');
    copyFileSync(wasm, join(dir, WASM));
    const file = join(dir, 'example.mjs');
    writeFileSync(file, code.join('\n').replace('"@ricemath/interp"', '"./interp.js"'));
    const r = spawnSync(process.execPath, [file], { encoding: 'utf8', timeout: 30000 });
    assert.equal(r.status, 0, r.stderr);
    assert.deepEqual(r.stdout.trimEnd().split('\n'), expected);
  } finally {
    rmSync(dir, { recursive: true, force: true });
  }
});

// Every function section has the parts that the page promises, in this order.
test('each function section has plain words, call, inputs, result, errors, example and method', () => {
  const text = lines.join('\n');
  const start = text.indexOf('\n## Functions');
  const end = text.indexOf('\n## Errors');
  const parts = text.slice(start, end).split(/^### /m).slice(1);
  assert.ok(parts.length >= 17, `only ${parts.length} function sections`);
  for (const part of parts) {
    let at = -1;
    for (const label of ['**In plain words:**', '**Call:**', '**Inputs:**', '**Result:**', '**Errors:**', '**Example:**', '**Method:**']) {
      const next = part.indexOf(label);
      assert.ok(next > at, `${part.split('\n')[0]}: ${label} is missing or out of order`);
      at = next;
    }
  }
});

// Every example block that is followed by a text block runs, and its output equals the text block.
test('each example prints the text block after it', () => {
  const blocks = [];
  let i = 0;
  while (i < lines.length) {
    if (lines[i].startsWith('```')) {
      const kind = lines[i].slice(3);
      const open = i;
      i += 1;
      while (!lines[i].startsWith('```')) i += 1;
      blocks.push({ kind, open, body: lines.slice(open + 1, i).join('\n') });
    }
    i += 1;
  }
  const pre = blocks.find((b) => lines[b.open - 1] === '<!-- example prelude -->' && b.kind === 'js');
  assert.ok(pre, 'no example prelude block');
  const dir = mkdtempSync(join(tmpdir(), 'ricemath-interp-examples-'));
  let ran = 0;
  try {
    copyFileSync(join(root, 'wasm/js/interp.js'), join(dir, 'interp.js'));
    const wasm = [join(root, 'wasm/js', WASM), join(root, 'target/wasm', WASM)].find(existsSync);
    assert.ok(wasm, 'built .wasm file is missing');
    copyFileSync(wasm, join(dir, WASM));
    blocks.forEach((b, k) => {
      const next = blocks[k + 1];
      if (b.kind !== 'js' || b === pre || !next || next.kind !== 'text') return;
      const code = b.body.includes('import ') ? b.body : `${pre.body}\n\n${b.body}`;
      const file = join(dir, `example${k}.mjs`);
      writeFileSync(file, code.replace('"@ricemath/interp"', '"./interp.js"'));
      const r = spawnSync(process.execPath, [file], { encoding: 'utf8', timeout: 30000 });
      assert.equal(r.status, 0, r.stderr);
      assert.equal(r.stdout.trimEnd(), next.body, `example at line ${b.open + 1}`);
      ran += 1;
    });
  } finally {
    rmSync(dir, { recursive: true, force: true });
  }
  assert.ok(ran >= 18, `only ${ran} examples ran`);
});
