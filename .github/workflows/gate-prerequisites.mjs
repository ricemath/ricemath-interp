import assert from 'node:assert/strict';
import { spawnSync } from 'node:child_process';
import { existsSync, mkdtempSync, mkdirSync, readFileSync, readdirSync, rmSync, symlinkSync, writeFileSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { join, resolve } from 'node:path';
import { fileURLToPath } from 'node:url';
import test from 'node:test';

const script = fileURLToPath(import.meta.url);
const root = resolve(fileURLToPath(new URL('../..', import.meta.url)));
const tools = 'c++ cargo cc clang-tidy cppcheck g++ gcc go gofumpt goimports golangci-lint node perl perlcritic perltidy podchecker prove ruff rustup staticcheck tsc'.split(' ');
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
