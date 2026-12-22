import assert from 'node:assert/strict';
import { spawnSync } from 'node:child_process';
import { existsSync, mkdtempSync, mkdirSync, readFileSync, readdirSync, rmSync, symlinkSync, writeFileSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { join, resolve } from 'node:path';
import { fileURLToPath } from 'node:url';
import test from 'node:test';

const script = fileURLToPath(import.meta.url);
const root = resolve(fileURLToPath(new URL('../..', import.meta.url)));
const tools = 'c++ cargo cc clang-tidy cobc cppcheck g++ gcc go gofumpt goimports golangci-lint jar java javac javadoc node perl perlcritic perltidy podchecker prove ruff rustup staticcheck tsc'.split(' ');
const targets = ['thumbv7em-none-eabihf', 'wasm32-unknown-unknown'];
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
  function checkMaven(workflow) {
    assert.match(workflow, /tags: \['v\*'\]/);
    assert.match(workflow, /workflow_dispatch:/);
    assert.doesNotMatch(workflow, /uses:\s+ricemath\//);
    assert.doesNotMatch(workflow, /uses:.*\.github\/workflows\//);
    for (const line of workflow.split('\n').filter((line) => /^\s*(?:-\s*)?uses:/.test(line))) {
      assert.match(line, /@[0-9a-f]{40} # /);
    }
    const c = readFileSync(join(root, '.github/workflows/c-release.yml'), 'utf8');
    const rows = (text) => [...text.matchAll(/- target: ([\w-]+)\n\s+os: ([\w.-]+)/g)]
      .map((match) => `${match[1]}:${match[2]}`).sort();
    assert.deepEqual(rows(workflow), rows(c), 'same native targets and real runners as C release');
    const replay = workflow.split('\n  replay:\n')[1]?.split('\n  publish:\n')[0];
    assert.ok(replay, 'replay job is required');
    for (const row of rows(c)) assert.ok(replay.includes(row.split(':')[1]), `replay missing ${row}`);
    assert.match(replay, /needs: package/);
    assert.match(replay, /JarTest tests\/fixtures/);
    assert.match(replay, /-Djava.library.path=/);
    const publish = workflow.split('\n  publish:\n')[1];
    assert.ok(publish, 'publish job is required');
    assert.match(publish, /needs: \[package, replay\]/);
    assert.match(publish, /if: github.event_name == 'push' && github.ref_type == 'tag' && startsWith\(github.ref_name, 'v'\)/);
    assert.match(publish, /environment: maven-central/);
    assert.match(publish, /ERROR: maven-central secret/);
    assert.match(publish, /error.code != 404/);
    assert.match(publish, /Version already on Maven Central; no publication/);
    assert.match(publish, /name: Sign and publish to Maven Central\n\s+if: steps.central.outputs.exists == 'false'/);
    assert.match(publish, /name: java-jars/);
    assert.match(publish, /publishingType': 'AUTOMATIC'/);
    assert.match(publish, /state == 'PUBLISHED'/);
  }
  test('Given maven.yml, when checked, then tags, pins, native matrix and jar replay guard publication', () => {
    checkMaven(readFileSync(join(root, '.github/workflows/maven.yml'), 'utf8'));
  });
  for (const [label, before, after] of [
    ['manual publication', "github.event_name == 'push' &&", "github.event_name == 'workflow_dispatch' ||"],
    ['missing pin', 'actions/checkout@3d3c42e5aac5ba805825da76410c181273ba90b1', 'actions/checkout@main'],
    ['foreign workflow', 'actions/checkout@', 'ricemath/other/.github/workflows/build.yml@'],
    ['missing platform replay', 'macos-15, windows-2025]', 'macos-15]'],
    ['publication before replay', 'needs: [package, replay]', 'needs: package'],
    ['republish existing version', "if: steps.central.outputs.exists == 'false'", 'if: always()'],
  ]) {
    test(`Given ${label}, when Maven workflow is checked, then it fails`, () => {
      const workflow = readFileSync(join(root, '.github/workflows/maven.yml'), 'utf8');
      const changed = workflow.replaceAll(before, after);
      assert.notEqual(changed, workflow);
      assert.throws(() => checkMaven(changed));
    });
  }

  for (const state of ['PUBLISHED', 'FAILED', 'TIMEOUT']) {
    test(`Given Central returns ${state}, when the bundle is uploaded, then publication handles the outcome`, () => {
      const workflow = readFileSync(join(root, '.github/workflows/maven.yml'), 'utf8');
      const block = workflow.split('      - name: Sign and publish to Maven Central\n')[1];
      const code = block.split("          python3 - <<'PY'\n")[1].split('\n          PY')[0]
        .split('\n').map((line) => line.slice(10)).join('\n');
      // Exercise the actual workflow script with in-memory artifacts and HTTP responses.
      const harness = `
import io, json, os, time, urllib.request, zipfile
from pathlib import Path
os.environ['CENTRAL_USERNAME'] = 'test-user'
os.environ['CENTRAL_PASSWORD'] = 'test-password'
Path.read_bytes = lambda self: b'test artifact'
entries = {}
class Archive:
    def __init__(self, *args): pass
    def __enter__(self): return self
    def __exit__(self, *args): pass
    def writestr(self, name, content): entries[name] = content
zipfile.ZipFile = Archive
requests = []
expected_state = ${JSON.stringify(state)}
def response(request, timeout):
    requests.append(request)
    assert request.get_method() == 'POST'
    assert request.get_header('Authorization').startswith('Bearer ')
    if '/upload?' in request.full_url:
        assert 'publishingType=AUTOMATIC' in request.full_url
        assert b'name="bundle"' in request.data
        return io.BytesIO(b'test-deployment')
    assert 'id=test-deployment' in request.full_url
    return io.BytesIO(json.dumps({'deploymentState': 'PUBLISHING' if expected_state == 'TIMEOUT' else expected_state}).encode())
urllib.request.urlopen = response
time.sleep = lambda seconds: None
try:
    exec(${JSON.stringify(code)})
    assert expected_state == 'PUBLISHED'
except SystemExit as error:
    assert expected_state != 'PUBLISHED'
    assert ('validation failed' if expected_state == 'FAILED' else 'did not complete') in str(error)
assert len(entries) == 24, entries.keys()
assert len(requests) == (121 if expected_state == 'TIMEOUT' else 2)
print('Central bundle and ' + expected_state + ' handling: ok')
`;
      const result = spawnSync('python3', ['-I', '-c', harness], { cwd: root, encoding: 'utf8', timeout: 5000 });
      assert.equal(result.status, 0, result.stdout + result.stderr);
    });
  }

  test('Given Excel TypeScript tests, when Node runs, then native type stripping is available', () => {
    assert.ok(process.features.typescript, 'node must support --experimental-strip-types for Excel tests');
  });

  // Run setup with command stubs. No package manager may reach the network.
  function setupCommands(lockfiles = ['Cargo.lock', 'python/pyo3/Cargo.lock']) {
    const folder = mkdtempSync(join(tmpdir(), 'gate-setup-'));
    try {
      const bin = join(folder, 'bin');
      mkdirSync(bin);
      symlinkSync('/usr/bin/dirname', join(bin, 'dirname'));
      for (const tool of ['sudo', 'rustup', 'npm', 'python3', 'go', 'cargo']) {
        writeFileSync(join(bin, tool), `#!/bin/bash\nprintf '%s\\n' '${tool}'" $*"\n`, { mode: 0o755 });
      }
      writeFileSync(join(bin, 'git'), `#!/bin/bash\nprintf '%s\\0' ${lockfiles.map((path) => "'" + path.replaceAll("'", "'\\''") + "'").join(' ')}\n`, { mode: 0o755 });
      const result = spawnSync('/bin/bash', [join(root, '.github/workflows/gate-setup.sh')], {
        env: { HOME: folder, PATH: bin }, encoding: 'utf8', timeout: 5000,
      });
      assert.equal(result.status, 0, result.stderr);
      return result.stdout.trim().split('\n');
    } finally {
      rmSync(folder, { recursive: true, force: true });
    }
  }

  test('Given repository lockfiles, when setup runs, then each manifest is fetched locked', () => {
    const result = spawnSync('git', ['ls-files', '-z', '--', 'Cargo.lock', '**/Cargo.lock'], {
      cwd: root, encoding: 'utf8', timeout: 5000,
    });
    assert.equal(result.status, 0, result.stderr);
    const locks = [...result.stdout.split('\0').filter(Boolean), 'new crate/Cargo.lock', "quote'crate/Cargo.lock"];
    const commands = setupCommands(locks);
    for (const lock of locks) {
      const manifest = lock.replace(/Cargo.lock$/, 'Cargo.toml');
      assert.ok(commands.includes(`cargo fetch --locked --manifest-path ${manifest}`), `missing locked fetch: ${manifest}`);
    }
  });

  // These commands come with ubuntu-24.04 or the toolchain workflow steps.
  // gnatformat, gnatcheck and gnatprove are optional Alire tools: the gate prints SKIPPED without them.
  const imageTools = 'awk basename bash cat cmp cp diff dirname env find git grep mkdir mktemp nice npm printf python3 rm sed sort tail tar test gnatformat gnatcheck gnatprove'.split(' ');
  const providers = {
    'build-essential': ['c++', 'cc', 'g++', 'gcc'],
    'clang-tidy': ['clang-tidy'], cppcheck: ['cppcheck'],
    'libffi-platypus-perl': ['FFI::Platypus', 'FFI::Platypus::Record'],
    'libperl-critic-perl': ['perlcritic'], 'libtest2-suite-perl': ['Test2::V0'],
    gnat: ['gnatmake'], gprbuild: ['gprbuild'], 'libaunit-dev': ['aunit'],
    perltidy: ['perltidy'], perl: ['perl', 'podchecker', 'prove'],
    'python3-venv': ['venv'], 'python3-pip': ['pip'],
    gnucobol: ['cobc'], 'openjdk-25-jdk-headless': ['jar', 'java', 'javac', 'javadoc'], octave: ['octave'], 'liboctave-dev': ['mkoctfile'],
    'gcc-mingw-w64-x86-64': ['x86_64-w64-mingw32-gcc'], wine64: ['wine'],
    'ruff==0.17.6': ['ruff'], 'maturin==1.16.0': ['maturin'],
    'pytest==9.0.2': ['pytest'], 'miss_hit==0.9.44': ['mh_style', 'mh_lint', 'mh_metric'],
    'typescript@5.9.3': ['tsc', 'typescript'], 'eslint@9.39.5': ['eslint'],
    'typescript-eslint@8.74.0': ['typescript-eslint'], 'prettier@3.10.1': ['prettier'],
    '@types/node@22.20.7': ['@types/node'],
    'mvdan.cc/gofumpt@v0.8.0': ['gofumpt'],
    'golang.org/x/tools/cmd/goimports@v0.31.0': ['goimports'],
    'honnef.co/go/tools/cmd/staticcheck@v0.8.2': ['staticcheck'],
    'github.com/golangci/golangci-lint/v2/cmd/golangci-lint@v2.15.0': ['golangci-lint'],
  };

  function checkSetup(commands, gate = readFileSync(join(root, 'tools/gate.sh'), 'utf8')) {
    for (const [packageName, names] of Object.entries(providers)) {
      const install = commands.some((command) => /(?:install|pip install)/.test(command)
        && command.split(' ').includes(packageName));
      assert.ok(install, `setup does not install ${names.join(', ')} (${packageName})`);
    }
    const requiredTargets = [...gate.matchAll(/^require_target ([\w-]+)/gm)].map((match) => match[1]);
    const xllTarget = gate.match(/^XLL_TARGET=([\w-]+)/m)?.[1];
    for (const target of [...requiredTargets, ...(xllTarget ? [xllTarget] : [])]) {
      assert.ok(commands.some((command) => command.startsWith('rustup target add ')
        && command.split(' ').includes(target)), `setup does not install Rust target ${target}`);
    }
    for (const component of ['rustfmt', 'clippy']) {
      assert.ok(commands.some((command) => command.startsWith('rustup component add ')
        && command.split(' ').includes(component)), `setup does not install Rust component ${component}`);
    }
    assert.ok(commands.some((command) => command.startsWith('sudo npm install --global ')
      && command.split(' ').includes('typescript@5.9.3')),
    'tsc must be installed globally before the Excel tools enter PATH');
    assert.ok(commands.some((command) => /npm install --prefix .*\/.local\/share\/ricemath-js-tools /.test(command)),
      'Excel lint packages must use the prefix of excel/eslint.config.mjs');
    const required = gate.match(/for tool in (.+); do/)[1].split(' ');
    const optional = [...gate.matchAll(/command -v ([\w+-]+)/g)].map((match) => match[1]);
    const supplied = [...imageTools, 'cargo', 'rustup', 'go', 'node', ...Object.values(providers).flat()];
    for (const tool of [...required, ...optional]) {
      assert.ok(supplied.includes(tool), `gate tool ${tool} has no setup provider or image entry`);
    }
    // Keep variable-based gate checks in the inventory too.
    for (const match of gate.matchAll(/(?:XLL_CC=|for t in )([^;\n]+)/g)) {
      for (const tool of match[1].split(' ')) assert.ok(supplied.includes(tool), `missing provider for ${tool}`);
    }
    for (const match of gate.matchAll(/perl -M([\w:]+)/g)) {
      assert.ok(supplied.includes(match[1]), `missing provider for Perl module ${match[1]}`);
    }
    for (const match of gate.matchAll(/python3 -m ([\w]+)/g)) {
      assert.ok(supplied.includes(match[1]), `missing provider for Python module ${match[1]}`);
    }
  }

  test('Given Ubuntu packages, when setup runs, then apt updates and installs without recommendations', () => {
    const commands = setupCommands();
    const update = commands.indexOf('sudo apt-get update');
    const install = commands.findIndex((command) => command.startsWith('sudo apt-get install '));
    assert.ok(update >= 0 && install > update, 'apt must update before it installs packages');
    assert.ok(commands[install].split(' ').includes('--no-install-recommends'),
      'apt must use --no-install-recommends');
  });
  test('Given a new Perl module, when setup has no provider, then the module is named', () => {
    const gate = readFileSync(join(root, 'tools/gate.sh'), 'utf8');
    assert.throws(() => checkSetup(setupCommands(), `${gate}\nperl -MNew::GateModule -e1\n`),
      /missing provider for Perl module New::GateModule/);
  });
  test('Given a new Rust target, when setup has no provider, then the target is named', () => {
    const gate = readFileSync(join(root, 'tools/gate.sh'), 'utf8');
    assert.throws(() => checkSetup(setupCommands(), `${gate}\nrequire_target new-rust-target\n`),
      /setup does not install Rust target new-rust-target/);
  });

  test('Given removed global TypeScript, when setup is checked, then tsc is named', () => {
    const commands = setupCommands().filter((command) => !command.startsWith('sudo npm install --global '));
    assert.throws(() => checkSetup(commands), /tsc must be installed globally/);
  });

  test('Given all gate prerequisites, when setup runs, then it supplies each prerequisite', () => {
    checkSetup(setupCommands());
  });
  test('Given a removed setup install, when prerequisites are checked, then the tool is named', () => {
    const commands = setupCommands();
    for (const [packageName, names] of Object.entries(providers)) {
      const changed = commands.map((command) => command.split(' ').filter((arg) => arg !== packageName).join(' '));
      assert.throws(() => checkSetup(changed), (error) => error.message.includes(names[0]), names[0]);
    }
    for (const target of [...targets, 'x86_64-pc-windows-gnu']) {
      assert.throws(() => checkSetup(commands.map((command) => command.split(' ').filter((arg) => arg !== target).join(' '))),
        (error) => error.message.includes(target), target);
    }
  });

  test('Given a new gate tool, when setup has no provider, then the tool is named', () => {
    const gate = readFileSync(join(root, 'tools/gate.sh'), 'utf8');
    assert.throws(() => checkSetup(setupCommands(), gate.replace('for tool in ', 'for tool in new-gate-tool ')),
      /gate tool new-gate-tool has no setup provider/);
  });
  test('Given removed Rust components, when prerequisites are checked, then the component is named', () => {
    const commands = setupCommands();
    for (const component of ['rustfmt', 'clippy']) {
      const changed = commands.map((command) => command.split(' ').filter((arg) => arg !== component).join(' '));
      assert.throws(() => checkSetup(changed), (error) => error.message.includes(component), component);
    }
  });

  function prerequisiteCase({ missingTool, missingTarget, brokenRustup, missingModule, component }) {
    const folder = mkdtempSync(join(tmpdir(), 'gate-prerequisites-'));
    try {
      const bin = join(folder, 'bin');
      mkdirSync(bin);
      // dirname is needed to locate the gate before its prerequisite checks.
      symlinkSync('/usr/bin/dirname', join(bin, 'dirname'));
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
        env: { HOME: folder, PATH: bin }, encoding: 'utf8', timeout: 5000,
      });
    } finally {
      rmSync(folder, { recursive: true, force: true });
    }
  }

  function failsEarly(options, message) {
    const result = prerequisiteCase(options);
    assert.equal(result.status, 1, result.stderr);
    assert.ok(result.stderr.includes(`gate: ERROR: ${message}`), result.stderr);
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
  function checkRelease(workflow) {
    assert.match(workflow, /^name: release$/m);
    assert.match(workflow, /^on:\n {2}push:\n {4}tags: \["v\*"\]\npermissions:\n {2}contents: read\n/m);
    assert.doesNotMatch(workflow, /id-token/);
    assert.doesNotMatch(workflow, /crates-io-auth-action/);
    assert.equal((workflow.match(/secrets\./g) || []).length, 1);
    const [head, publish] = workflow.split(/^ {2}publish-crate:$/m);
    assert.ok(publish, 'job publish-crate must exist');
    assert.match(publish, /needs: check/);
    assert.match(publish, /environment: crates-io/);
    assert.match(publish, /permissions:\n {6}contents: read\n {4}steps:/);
    assert.match(publish, /id: exists/);
    assert.match(publish, /- run: cargo publish --locked\n {8}if: steps\.exists\.outputs\.found == 'false'\n {8}env:\n {10}CARGO_REGISTRY_TOKEN: \$\{\{ secrets\.CARGO_REGISTRY_TOKEN \}\}\n?$/);
    assert.match(head, /test "\$\{GITHUB_REF_NAME\}" = "v\$\{v\}"/);
    assert.match(head, /cargo publish --dry-run --locked/);
    const uses = workflow.match(/uses: .*/g);
    assert.ok(uses.length >= 4);
    for (const line of uses) assert.match(line, /^uses: [\w./-]+@[0-9a-f]{40} # v\S+$/);
  }
  test('release workflow publishes only from a version tag with the organisation token', () => {
    checkRelease(readFileSync(join(root, '.github/workflows/release.yml'), 'utf8'));
  });
  for (const [label, change] of [
    ['token at job level', (w) => w.replace('    environment: crates-io\n', '    environment: crates-io\n    env:\n      CARGO_REGISTRY_TOKEN: ${{ secrets.CARGO_REGISTRY_TOKEN }}\n')],
    ['token in a second step', (w) => w.trimEnd() + '\n      - run: echo again\n        env:\n          CARGO_REGISTRY_TOKEN: ${{ secrets.CARGO_REGISTRY_TOKEN }}\n'],
    ['token moved to job level only', (w) => w.replace('        env:\n          CARGO_REGISTRY_TOKEN: ${{ secrets.CARGO_REGISTRY_TOKEN }}\n', '').replace('    environment: crates-io\n', '    environment: crates-io\n    env:\n      CARGO_REGISTRY_TOKEN: ${{ secrets.CARGO_REGISTRY_TOKEN }}\n')],
  ]) test(`release workflow check rejects ${label}`, () => {
    const real = readFileSync(join(root, '.github/workflows/release.yml'), 'utf8');
    const changed = change(real);
    assert.notEqual(changed, real);
    assert.throws(() => checkRelease(changed));
  });
  test('CI runs the setup, prerequisite tests and gate on push and pull request', () => {
    const workflow = readFileSync(join(root, '.github/workflows/ci.yml'), 'utf8');
    assert.match(workflow, /^name: gate$/m);
    assert.match(workflow, /^on: \[push, pull_request\]$/m);
    assert.match(workflow, /permissions:\n  contents: read/);
    assert.match(workflow, /runs-on: ubuntu-24.04/);
    const commands = [
      'rustup toolchain install 1.100.1 --profile minimal --component clippy,rustfmt',
      'rustup default 1.100.1',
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
    failsEarly({ missingTool: tool }, `required tool ${tool} is not installed`);
  });
  for (const target of targets) test(`missing target ${target} fails before cargo`, () => {
    failsEarly({ missingTarget: target }, `required Rust target ${target} is not installed (rustup target add ${target})`);
  });
  test('rustup failure fails before cargo', () => {
    failsEarly({ brokenRustup: true }, 'cannot list installed Rust targets');
  });
  for (const module of modules) test(`missing Perl module ${module}`, () => {
    failsEarly({ missingModule: module }, `required Perl module ${module} is missing`);
  });
  for (const [component, name] of [['fmt', 'rustfmt'], ['clippy', 'clippy']]) {
    test(`missing ${name} component`, () => {
      failsEarly({ component }, `required Rust component ${name} is not installed`);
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
