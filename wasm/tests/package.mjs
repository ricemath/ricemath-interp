// Prove the npm package @ricemath/interp: build with wasm/build-npm.sh, `npm pack`, install the tarball
// offline into a temporary folder, import it by name and call load() with no argument and load(bytes).
// Usage: node --test wasm/tests/package.mjs. Recorded results: RICEMATH_INTERP_RESULTS or
// target/wasm/fixture_results.tsv (made with the fixture_results example when missing).
import assert from 'node:assert/strict';
import { spawnSync } from 'node:child_process';
import { existsSync, mkdtempSync, readFileSync, rmSync, writeFileSync, mkdirSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { join } from 'node:path';
import { after, before, test } from 'node:test';
import { fileURLToPath, pathToFileURL } from 'node:url';

const root = fileURLToPath(new URL('../../', import.meta.url));
const js = join(root, 'wasm/js');
const WASM = 'ricemath_interp_wasm.wasm';
const COPIED = [WASM, 'LICENSE-MIT', 'LICENSE-APACHE', 'NOTICE'];
const folder = mkdtempSync(join(tmpdir(), 'ricemath-interp-npm-'));
const npmEnv = { ...process.env, npm_config_cache: join(folder, 'cache'), npm_config_update_notifier: 'false' };

const run = (command, args, options = {}) => {
  const result = spawnSync(command, args, { encoding: 'utf8', timeout: 50000, ...options });
  assert.equal(result.status, 0, `${command} ${args.join(' ')}: ${result.stderr}${result.error ?? ''}`);
  return result.stdout;
};
const pkg = JSON.parse(readFileSync(join(js, 'package.json'), 'utf8'));
let packed, m, tarball;

before(() => {
  run('bash', [join(root, 'wasm/build-npm.sh')], { cwd: root });
  packed = JSON.parse(run('npm', ['pack', '--json', '--pack-destination', folder], { cwd: js, env: npmEnv }))[0];
  tarball = join(folder, packed.filename);
  const install = join(folder, 'install');
  mkdirSync(install);
  writeFileSync(join(install, 'package.json'), '{"private": true, "type": "module"}\n');
  run('npm', ['install', '--offline', '--no-audit', '--no-fund', '--no-package-lock', tarball], { cwd: install, env: npmEnv });
  // Import by package name, resolved through node_modules and the "exports" map of the package.
  writeFileSync(join(install, 'probe.mjs'), "export * from '@ricemath/interp';\n");
});
after(() => rmSync(folder, { recursive: true, force: true }));

test('package.json is publishable and matches the crate version', () => {
  assert.equal(Object.hasOwn(pkg, 'private'), false);
  const cargo = readFileSync(join(root, 'Cargo.toml'), 'utf8');
  assert.equal(pkg.version, cargo.match(/^version\s*=\s*"([^"]+)"/m)[1]);
  assert.equal(pkg.name, '@ricemath/interp');
  for (const f of ['interp.js', 'interp.d.ts', WASM, 'README.md', 'LICENSE-MIT', 'LICENSE-APACHE', 'NOTICE']) {
    assert.ok(pkg.files.includes(f), `files lists ${f}`);
  }
  assert.deepEqual(pkg.publishConfig, { access: 'public' });
  assert.equal(pkg.repository.directory, 'wasm/js');
});

test('package.json repository, homepage, bugs and version match the root Cargo.toml', () => {
  const cargo = readFileSync(join(root, 'Cargo.toml'), 'utf8');
  const repository = cargo.match(/^repository\s*=\s*"([^"]+)"/m)[1];
  assert.equal(pkg.repository.url, `git+${repository}.git`, 'repository.url must be "git+" + Cargo.toml repository + ".git"');
  assert.ok(pkg.homepage.startsWith(repository), 'homepage must start with the Cargo.toml repository');
  assert.ok(pkg.bugs.url.startsWith(repository), 'bugs.url must start with the Cargo.toml repository');
  assert.equal(pkg.version, cargo.match(/^version\s*=\s*"([^"]+)"/m)[1], 'version must equal the Cargo.toml version');
  assert.ok(Array.isArray(pkg.keywords) && pkg.keywords.length > 0, 'keywords must be a non-empty list');
});

test('no file of the packed tarball names ricemath-interp-rust', () => {
  for (const f of packed.files) {
    const text = readFileSync(join(folder, 'install/node_modules/@ricemath/interp', f.path)).toString('latin1');
    assert.ok(!text.includes('ricemath-interp-rust'), `tarball file ${f.path} must not name ricemath-interp-rust`);
  }
});

test('build-npm.sh output is in wasm/js and git-ignored', () => {
  for (const f of COPIED) {
    assert.ok(existsSync(join(js, f)), `wasm/js/${f}`);
    run('git', ['check-ignore', '-q', `wasm/js/${f}`], { cwd: root });
  }
  assert.deepEqual(readFileSync(join(js, 'NOTICE')), readFileSync(join(root, 'NOTICE')));
  const installed = join(folder, 'install/node_modules/@ricemath/interp');
  for (const f of ['LICENSE-MIT', 'LICENSE-APACHE', 'NOTICE']) {
    assert.deepEqual(readFileSync(join(installed, f)), readFileSync(join(root, f)), `packed ${f} matches root`);
  }
});

test('the tarball holds the .wasm file and nothing outside "files"', () => {
  const names = packed.files.map((f) => f.path).sort();
  assert.ok(names.includes(WASM), 'tarball lists the .wasm file');
  // npm always adds package.json.
  assert.deepEqual(names, [...pkg.files, 'package.json'].sort());
  console.log(`npm pack ${packed.filename}: ${names.join(' ')}`);
});

test('load() with no argument and load(bytes) give the recorded result', async () => {
  const { load } = await import(pathToFileURL(join(folder, 'install', 'probe.mjs')).href);
  m = await load();
  assert.equal(m.version, pkg.version);
  let results = process.env.RICEMATH_INTERP_RESULTS ?? join(root, 'target/wasm/fixture_results.tsv');
  if (!existsSync(results)) {
    const tsv = run('cargo', ['run', '--locked', '--quiet', '-p', 'ricemath-interp-wasm', '--example', 'fixture_results'],
      { cwd: root, maxBuffer: 1 << 30 });
    results = join(folder, 'fixture_results.tsv');
    writeFileSync(results, tsv);
  }
  // First successful f64 trace: C, type, file, case, name, code, args, status, results, input.
  const line = readFileSync(results, 'utf8').split('\n')
    .map((l) => l.split('\t')).find((f) => f[0] === 'C' && f[1] === 'f64' && f[7] === '0' && f[8] !== '-');
  assert.ok(line, 'a successful f64 trace');
  const [, , , , name, code, args, , expected] = line;
  const view = new DataView(new ArrayBuffer(8));
  const number = (hex) => { view.setBigUint64(0, BigInt(`0x${hex}`)); return view.getFloat64(0); };
  const bits = (x) => { view.setFloat64(0, x); return view.getBigUint64(0).toString(16).padStart(16, '0'); };
  const input = args === '-' ? [] : args.split(',').map(number);
  assert.deepEqual(Array.from(m.f64.call(name, input, Number(code)), bits), expected.split(','), `${name} from load()`);
  const withBytes = await load(readFileSync(join(folder, 'install/node_modules/@ricemath/interp', WASM)));
  assert.deepEqual(Array.from(withBytes.f64.call(name, input, Number(code)), bits), expected.split(','),
    `${name} from load(bytes)`);
});
