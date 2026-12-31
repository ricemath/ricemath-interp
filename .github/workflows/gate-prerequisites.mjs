import assert from 'node:assert/strict';
import { spawnSync } from 'node:child_process';
import { existsSync, mkdtempSync, mkdirSync, readFileSync, readdirSync, rmSync, symlinkSync, writeFileSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { join, resolve } from 'node:path';
import { fileURLToPath } from 'node:url';
import test from 'node:test';

const script = fileURLToPath(import.meta.url);
const root = resolve(fileURLToPath(new URL('../..', import.meta.url)));
const tools = 'c++ cargo cc clang-tidy cobc cppcheck g++ gcc go gofumpt goimports golangci-lint java javac javadoc node perl perlcritic perltidy podchecker prove ruff rustup staticcheck tsc jar dotnet eslint prettier python3 git gfortran fpm R Rscript maturin gprbuild gnatmake gnatformat gnatcheck gnatprove mh_style mh_lint mh_metric octave mkoctfile qemu-aarch64 aarch64-linux-gnu-gcc x86_64-w64-mingw32-gcc wine'.split(' ');
const targets = ['thumbv7em-none-eabihf', 'wasm32-unknown-unknown', 'aarch64-unknown-linux-gnu', 'x86_64-pc-windows-gnu'];
const modules = ['FFI::Platypus', 'FFI::Platypus::Record', 'Test2::V0'];

function checkWorkflows(folder) {
  if (!existsSync(folder)) return;
  const pinned = /^\s*(?:-\s*)?uses:\s+[A-Za-z0-9_.-]+\/[A-Za-z0-9_.-]+(?:\/[A-Za-z0-9_./-]+)?@[a-fA-F0-9]{40} # .+$/;
  for (const name of readdirSync(folder).filter((name) => name.endsWith('.yml'))) {
    for (const line of readFileSync(join(folder, name), 'utf8').split('\n')) {
      if (/^\s*(?:-\s*)?uses:/.test(line) && !pinned.test(line)) {
        throw new Error(`${name}: workflow action must be pinned by full commit hash: ${line.trim()}`);
      }
    }
  }
}

if (process.argv[2] === '--check-workflows') {
  try {
    checkWorkflows(process.argv[3]);
  } catch (error) {
    console.error(`gate: ERROR: ${error.message}`);
    process.exitCode = 1;
  }
} else {
  test('Given Excel TypeScript tests, when Node runs, then native type stripping is available', () => {
    assert.ok(process.features.typescript, 'node must support --experimental-strip-types for Excel tests');
  });

  // Run the setup with a stubbed cargo and git. No package manager may reach the network.
  function setupCommands(lockfiles = ['Cargo.lock', 'python/pyo3/Cargo.lock']) {
    const folder = mkdtempSync(join(tmpdir(), 'gate-setup-'));
    try {
      const bin = join(folder, 'bin');
      mkdirSync(bin);
      symlinkSync('/usr/bin/dirname', join(bin, 'dirname'));
      // The gate also wants two folders of the JavaScript tools; /usr/aarch64-linux-gnu is the host's.
      const jsTools = join(folder, 'js');
      for (const sub of ['@types/node', 'typescript-eslint']) mkdirSync(join(jsTools, 'node_modules', sub), { recursive: true });
      writeFileSync(join(bin, 'cargo'), `#!/bin/bash\nprintf '%s\\n' "cargo $*"\n`, { mode: 0o755 });
      writeFileSync(join(bin, 'git'), `#!/bin/bash\nprintf '%s\\n' ${lockfiles.map((path) => "'" + path.replaceAll("'", "'\\''") + "'").join(' ')}\n`, { mode: 0o755 });
      const result = spawnSync('/bin/bash', [join(root, '.github/workflows/gate-setup.sh')], {
        env: { HOME: folder, PATH: bin, RICEMATH_JS_TOOLS: jsTools }, encoding: 'utf8', timeout: 5000,
      });
      assert.equal(result.status, 0, result.stderr);
      return result.stdout.trim().split('\n');
    } finally {
      rmSync(folder, { recursive: true, force: true });
    }
  }

  test('Given repository lockfiles, when setup runs, then each manifest is fetched locked', () => {
    const result = spawnSync('git', ['ls-files', '*Cargo.lock'], {
      cwd: root, encoding: 'utf8', timeout: 5000,
    });
    assert.equal(result.status, 0, result.stderr);
    const locks = result.stdout.split('\n').filter(Boolean);
    assert.ok(locks.length > 0, 'the repository must track at least one Cargo.lock');
    const commands = setupCommands(locks);
    for (const lock of locks) {
      const folder = lock.includes('/') ? lock.slice(0, lock.lastIndexOf('/')) : '.';
      assert.ok(commands.includes(`cargo fetch --locked --manifest-path ${folder}/Cargo.toml`), `missing locked fetch: ${lock}`);
    }
  });

  function prerequisiteCase({ missingTool, missingTarget, brokenRustup, missingModule, component }) {
    const folder = mkdtempSync(join(tmpdir(), 'gate-prerequisites-'));
    try {
      const bin = join(folder, 'bin');
      mkdirSync(bin);
      // dirname is needed to locate the gate before its prerequisite checks.
      symlinkSync('/usr/bin/dirname', join(bin, 'dirname'));
      // The gate also wants two folders of the JavaScript tools; /usr/aarch64-linux-gnu is the host's.
      const jsTools = join(folder, 'js');
      for (const sub of ['@types/node', 'typescript-eslint']) mkdirSync(join(jsTools, 'node_modules', sub), { recursive: true });
      for (const tool of tools.filter((tool) => tool !== missingTool)) {
        let body = 'exit 0';
        if (tool === 'cargo') {
          body = "echo 'unexpected cargo invocation' >&2\nexit 73";
          if (component) body = `
if [ "$1" = '${component}' ]; then exit 9; fi
if [ "$1" = fmt ] && [ "$2" = --version ]; then exit 0; fi
echo 'unexpected cargo invocation' >&2
exit 73`;
        }
        if (tool === 'rustup') body = brokenRustup ? 'exit 9'
          : `printf '%s\\n' ${targets.filter((target) => target !== missingTarget).join(' ')}`;
        if (tool === 'perl' && missingModule) body = `if [ "$1" = '-M${missingModule}' ]; then exit 9; fi`;
        writeFileSync(join(bin, tool), `#!/bin/bash\n${body}\n`, { mode: 0o755 });
      }
      return spawnSync('/bin/bash', [join(root, 'tools/gate.sh')], {
        env: { HOME: folder, PATH: bin, RICEMATH_JS_TOOLS: jsTools }, encoding: 'utf8', timeout: 5000,
      });
    } finally {
      rmSync(folder, { recursive: true, force: true });
    }
  }

  function failsEarly(options, message) {
    const result = prerequisiteCase(options);
    assert.equal(result.status, 1, result.stderr);
    assert.ok(result.stderr.includes(message), result.stderr);
    assert.doesNotMatch(result.stdout + result.stderr, /SKIPPED|GATE GREEN|unexpected cargo invocation/);
  }

  function releaseCase(change = () => {}) {
    const gate = readFileSync(join(root, 'tools/gate.sh'), 'utf8');
    const marker = 'step "release files: CITATION.cff and .zenodo.json"\n';
    const start = gate.indexOf(marker);
    assert.notEqual(start, -1, 'release file gate step must exist');
    const body = gate.slice(start + marker.length).split('\nstep "')[0];
    const folder = mkdtempSync(join(tmpdir(), 'gate-release-'));
    try {
      const citation = readFileSync(join(root, 'CITATION.cff'), 'utf8');
      const zenodo = JSON.parse(readFileSync(join(root, '.zenodo.json'), 'utf8'));
      const files = { citation, zenodo };
      change(files);
      writeFileSync(join(folder, 'CITATION.cff'), files.citation);
      writeFileSync(join(folder, '.zenodo.json'), JSON.stringify(files.zenodo));
      return spawnSync('/bin/bash', ['-eu', '-c', body], {
        cwd: folder, encoding: 'utf8', timeout: 5000,
      });
    } finally {
      rmSync(folder, { recursive: true, force: true });
    }
  }

  test('real release files pass the release gate step', () => {
    const result = releaseCase();
    assert.equal(result.status, 0, result.stderr);
  });
  for (const [label, change] of [
    ['Zenodo doi', ({ zenodo }) => { zenodo.doi = 'filled'; }],
    ['citation doi', (files) => { files.citation += 'doi: "filled"\n'; }],
    ['Zenodo publication date', ({ zenodo }) => { zenodo.publication_date = 'filled'; }],
    ['creator orcid', ({ zenodo }) => { zenodo.creators.push({ name: 'Rice, Kevin J.', orcid: 'filled' }); }],
    ['citation orcid', (files) => { files.citation += '  orcid: "filled"\n'; }],
    ['citation release date', (files) => { files.citation += 'date-released: "filled"\n'; }],
    ['title mismatch', ({ zenodo }) => { zenodo.title = 'other'; }],
    ['Zenodo license', ({ zenodo }) => { zenodo.license = 'other'; }],
    ['citation license', (files) => { files.citation = files.citation.replace('license: "MIT OR Apache-2.0"', 'license: "other"'); }],
    ['citation version', (files) => { files.citation = files.citation.replace('cff-version: 1.2.0', 'cff-version: 1.1.0'); }],
  ]) test(`release gate rejects filled or invalid ${label}`, () => {
    const result = releaseCase(change);
    assert.equal(result.status, 1, result.stderr);
    assert.match(result.stderr, /release files:/);
  });
  function packageCase(listing, status = 0) {
    const gate = readFileSync(join(root, 'tools/gate.sh'), 'utf8');
    const marker = 'step "crates.io package: file list and size"\n';
    const start = gate.indexOf(marker);
    assert.notEqual(start, -1, 'crates.io package gate step must exist');
    const body = gate.slice(start + marker.length).split('\nstep "')[0];
    const folder = mkdtempSync(join(tmpdir(), 'gate-package-'));
    try {
      const bin = join(folder, 'bin');
      mkdirSync(bin);
      writeFileSync(join(folder, 'listing.txt'), `${listing.join('\n')}\n`);
      writeFileSync(join(bin, 'cargo'), `#!/bin/sh\ncat "${join(folder, 'listing.txt')}"\nexit ${status}\n`, { mode: 0o755 });
      return spawnSync('/bin/bash', ['-eu', '-c', body], {
        cwd: folder, encoding: 'utf8', timeout: 20000,
        env: { ...process.env, PATH: `${bin}:${process.env.PATH}` },
      });
    } finally {
      rmSync(folder, { recursive: true, force: true });
    }
  }

  function realPackageList() {
    const result = spawnSync('cargo', ['package', '--list', '--allow-dirty', '--offline'], {
      cwd: root, encoding: 'utf8', timeout: 20000,
    });
    assert.equal(result.status, 0, result.stderr);
    return result.stdout.split('\n').filter(Boolean);
  }

  test('package list of this repository passes the crates.io gate step', () => {
    const result = packageCase(realPackageList());
    assert.equal(result.status, 0, result.stderr);
    assert.match(result.stdout, /^crates\.io package: \d+ files, archive \d+ bytes$/m);
  });
  test('package list with an extra path fails and names it', () => {
    const result = packageCase([...realPackageList(), 'tools/gate.sh']);
    assert.equal(result.status, 1, result.stderr);
    assert.match(result.stderr, /path not allowed in the package: tools\/gate\.sh/);
  });
  test('package list without LICENSE-MIT fails', () => {
    const result = packageCase(realPackageList().filter((path) => path !== 'LICENSE-MIT'));
    assert.equal(result.status, 1, result.stderr);
    assert.match(result.stderr, /required path missing from the package: LICENSE-MIT/);
  });
  test('failing cargo package fails the crates.io gate step', () => {
    const result = packageCase(realPackageList(), 1);
    assert.equal(result.status, 1, result.stderr);
    assert.match(result.stderr, /cargo package --list failed/);
  });
  // Contract: trusted publishing with OpenID Connect. No stored secret; the token comes from steps.auth.
  function checkRelease(workflow) {
    assert.match(workflow, /^name: release$/m);
    assert.match(workflow, /^on:\n {2}push:\n {4}tags: \["v\*"\]\n {2}workflow_dispatch:\n\npermissions:\n {2}contents: read\n/m);
    assert.doesNotMatch(workflow, /secrets\./);
    assert.doesNotMatch(workflow, /tools\/gate\.sh/);
    assert.equal((workflow.match(/id-token: write/g) || []).length, 1);
    const [head, publish] = workflow.split(/^ {2}publish-crate:$/m);
    assert.ok(publish, 'job publish-crate must exist');
    assert.doesNotMatch(head, /id-token/);
    assert.doesNotMatch(head, /CARGO_REGISTRY_TOKEN/);
    assert.match(head, /^ {2}check:\n {4}runs-on: ubuntu-24\.04\n/m);
    assert.match(publish, /^ {4}if: startsWith\(github\.ref, 'refs\/tags\/v'\)$/m);
    assert.match(publish, /needs: check/);
    assert.match(publish, /environment: crates-io/);
    assert.match(publish, /permissions:\n {6}contents: read\n {6}id-token: write\n {6}attestations: write\n {4}steps:/);
    assert.match(publish, /id: exists/);
    assert.match(publish, /uses: rust-lang\/crates-io-auth-action@3268eb413133e2960fa4ae0e963ca76380c54cd9 # v1\.0\.6/);
    assert.match(publish, /- run: cargo publish --locked\n {8}if: steps\.exists\.outputs\.found == 'false'\n {8}env:\n {10}CARGO_REGISTRY_TOKEN: \$\{\{ steps\.auth\.outputs\.token \}\}\n?$/);
    assert.match(head, /test "\$\{GITHUB_REF_NAME\}" = "v\$\{v\}"/);
    assert.match(head, /- run: cargo package --locked/);
    const uses = workflow.match(/uses: .*/g);
    assert.ok(uses.length >= 4);
    for (const line of uses) assert.match(line, /^uses: [\w./-]+@[0-9a-f]{40} # \S+$/);
  }
  test('release workflow publishes only from a version tag through trusted publishing with no stored secret', () => {
    checkRelease(readFileSync(join(root, '.github/workflows/release.yml'), 'utf8'));
  });
  for (const [label, change] of [
    ['a secrets token in the publish step', (w) => w.replace('${{ steps.auth.outputs.token }}', '${{ secrets.CARGO_REGISTRY_TOKEN }}')],
    ['id-token in the check job', (w) => w.replace('  check:\n    runs-on: ubuntu-24.04\n', '  check:\n    runs-on: ubuntu-24.04\n    permissions:\n      id-token: write\n')],
    ['a missing environment', (w) => w.replace('    environment: crates-io\n', '')],
    ['tools/gate.sh in the check job', (w) => w.replace('      - run: cargo package --locked\n', '      - run: tools/gate.sh\n      - run: cargo package --locked\n')],
  ]) test(`release workflow check rejects ${label}`, () => {
    const real = readFileSync(join(root, '.github/workflows/release.yml'), 'utf8');
    const changed = change(real);
    assert.notEqual(changed, real);
    assert.throws(() => checkRelease(changed));
  });
  test('CI gate job runs in the shared image by its sha256 digest', () => {
    const workflow = readFileSync(join(root, '.github/workflows/ci.yml'), 'utf8');
    assert.match(workflow, /^ {4}container:\n {6}image: ghcr\.io\/ricemath\/ricemath-gate@sha256:ad930e5e98f76171649eafdd00cad7a1fdb547d96f7a3e5f65a85d20c2404bc9$/m);
    assert.doesNotMatch(workflow, /ricemath-gate:(?!.*@sha256)/);
  });
  test('CI gate checkout keeps full history with fetch-depth 0', () => {
    const workflow = readFileSync(join(root, '.github/workflows/ci.yml'), 'utf8');
    assert.match(workflow, /uses: actions\/checkout@3d3c42e5aac5ba805825da76410c181273ba90b1 # v7\.0\.1\n {8}with:\n {10}fetch-depth: 0\n/);
  });
  test('CI gate job adds the safe.directory line for the workspace', () => {
    const workflow = readFileSync(join(root, '.github/workflows/ci.yml'), 'utf8');
    assert.match(workflow, /^ {6}- run: git config --global --add safe\.directory "\$GITHUB_WORKSPACE"$/m);
  });
  test('CI gate job installs no tool or language itself', () => {
    const workflow = readFileSync(join(root, '.github/workflows/ci.yml'), 'utf8');
    assert.doesNotMatch(workflow, /setup-node|setup-go|rustup|apt-get|npm install|pip install|go install/);
  });
  test('CI runs the setup, prerequisite tests and gate in order on push and pull request', () => {
    const workflow = readFileSync(join(root, '.github/workflows/ci.yml'), 'utf8');
    assert.match(workflow, /^name: gate$/m);
    assert.match(workflow, /^on:\n  push:\n    branches: \[main, 'dev-\*', 'release\/\*\*'\]\n    tags: \['\*\*'\]\n  pull_request:$/m);
    assert.match(workflow, /permissions:\n  contents: read/);
    assert.match(workflow, /runs-on: ubuntu-24.04/);
    const commands = [
      'uses: actions/checkout@',
      'bash .github/workflows/gate-setup.sh',
      'node --test .github/workflows/gate-prerequisites.mjs',
      'nice -n 10 tools/gate.sh',
    ];
    let previous = -1;
    for (const command of commands) {
      const index = workflow.indexOf(command);
      assert.ok(index > previous, `missing or out-of-order CI command: ${command}`);
      previous = index;
    }
    checkWorkflows(join(root, '.github/workflows'));
  });

  test('gate-setup.sh installs no tool and fetches only the locked crates', () => {
    const setup = readFileSync(join(root, '.github/workflows/gate-setup.sh'), 'utf8');
    assert.doesNotMatch(setup, /\b(apt-get|apt|rustup|npm|pip|pip3|sudo|go install|cargo install|python3 -m pip)\b/);
    assert.match(setup, /cargo fetch --locked --manifest-path/);
  });

  function wheelsCase(change = () => {}) {
    const gate = readFileSync(join(root, 'tools/gate.sh'), 'utf8');
    const marker = 'step "PyPI: wheels.yml publishes only on a py-v tag, with trusted publishing and pinned actions"\n';
    const start = gate.indexOf(marker);
    assert.notEqual(start, -1, 'wheels publish gate step must exist');
    const body = gate.slice(start + marker.length).split('\nstep "')[0];
    const folder = mkdtempSync(join(tmpdir(), 'gate-wheels-'));
    try {
      const workflow = { text: readFileSync(join(root, '.github/workflows/wheels.yml'), 'utf8') };
      change(workflow);
      mkdirSync(join(folder, '.github/workflows'), { recursive: true });
      writeFileSync(join(folder, '.github/workflows/wheels.yml'), workflow.text);
      return spawnSync('/bin/bash', ['-eu', '-c', body], { cwd: folder, encoding: 'utf8', timeout: 5000 });
    } finally {
      rmSync(folder, { recursive: true, force: true });
    }
  }
  test('real wheels.yml passes the PyPI publish gate step', () => {
    const result = wheelsCase();
    assert.equal(result.status, 0, result.stderr);
  });
  for (const [label, change] of [
    ['v* tag trigger', (w) => { w.text = w.text.replace('tags: ["py-v*"]', 'tags: ["v*"]'); }],
    ['missing publish job', (w) => { w.text = w.text.replace(/^  publish:$/m, '  other:'); }],
    ['id-token outside publish', (w) => { w.text = w.text.replace('permissions:\n  contents: read', 'permissions:\n  id-token: write\n  contents: read'); }],
    ['unpinned action', (w) => { w.text = w.text.replace('actions/download-artifact@9000827ccba6bdab643e8b6fd33ac0654aef8333', 'actions/download-artifact@v8'); }],
  ]) test(`PyPI publish gate rejects ${label}`, () => {
    const result = wheelsCase(change);
    assert.equal(result.status, 1, result.stderr);
    assert.match(result.stderr, /wheels\.yml:/);
  });
  for (const tool of tools) test(`missing tool ${tool} fails before cargo`, () => {
    failsEarly({ missingTool: tool }, `MISSING TOOL: ${tool}`);
  });
  for (const target of targets) test(`missing target ${target} fails before cargo`, () => {
    failsEarly({ missingTarget: target }, `MISSING TOOL: target:${target}`);
  });
  test('rustup failure fails before cargo', () => {
    failsEarly({ brokenRustup: true }, 'MISSING TOOL: target:thumbv7em-none-eabihf');
  });
  for (const module of modules) test(`missing Perl module ${module}`, () => {
    failsEarly({ missingModule: module }, `MISSING TOOL: perl:${module}`);
  });
  for (const [component, name] of [['fmt', 'rustfmt'], ['clippy', 'clippy']]) {
    test(`missing ${name} component`, () => {
      failsEarly({ component }, `MISSING TOOL: ${name}`);
    });
  }
  for (const [label, content, status] of [
    ['unpinned', '      - uses: actions/checkout@v4', 1],
    ['pinned', '      - uses: actions/checkout@11bd71901bbe5b1630ceea73d27597364c9af683 # v4.2.2', 0],
    ['missing tag comment', 'uses: actions/checkout@11bd71901bbe5b1630ceea73d27597364c9af683', 1],
    ['short hash', 'uses: actions/checkout@11bd719 # v4.2.2', 1],
    ['nested action', 'uses: owner/repo/path@11bd71901bbe5b1630ceea73d27597364c9af683 # v1', 0],
    ['empty', '', 0],
    ['absent folder', null, 0],
  ]) test(`${label} workflow actions`, () => {
    const folder = mkdtempSync(join(tmpdir(), 'gate-workflows-'));
    try {
      if (content !== null) writeFileSync(join(folder, 'test.yml'), `${content}\n`);
      const directory = content === null ? join(folder, 'absent') : folder;
      const result = spawnSync(process.execPath, [script, '--check-workflows', directory], { encoding: 'utf8', timeout: 5000 });
      assert.equal(result.status, status, result.stderr);
      if (status) assert.match(result.stderr, /workflow action must be pinned by full commit hash/);
    } finally {
      rmSync(folder, { recursive: true, force: true });
    }
  });
}
