// Maven workflow checks run offline with simulated publication responses.
import assert from 'node:assert/strict';
import { spawnSync } from 'node:child_process';
import { readFileSync } from 'node:fs';
import { join } from 'node:path';
import { fileURLToPath } from 'node:url';
import test from 'node:test';

const root = fileURLToPath(new URL('../..', import.meta.url));

function checkMaven(workflow) {
  assert.match(workflow, /tags: \['v\*'\]/);
  assert.match(workflow, /workflow_dispatch:/);
  assert.doesNotMatch(workflow, /uses:\s+ricemath\//);
  assert.doesNotMatch(workflow, /uses:.*\.github\/workflows\//);
  for (const line of workflow.split('\n').filter((line) => /^\s*(?:-\s*)?uses:/.test(line))) {
    assert.match(line, /@[0-9a-f]{40} # /);
  }
  const c = readFileSync(join(root, '.github/workflows/c-release.yml'), 'utf8');
  // The jar ships the baseline natives only: the C release also has level archives and Windows on ARM64.
  const rows = (text) => [...text.matchAll(/- target: ([\w-]+)\n\s+os: ([\w.-]+)(?:\n\s+shared: \w+\n\s+static: \w+\n\s+level: ([\w-]+))?/g)]
    .filter((match) => (match[3] ?? 'baseline') === 'baseline' && match[1] !== 'aarch64-pc-windows-msvc')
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

