const assert = require('node:assert/strict');
const test = require('node:test');
const fs = require('node:fs');
const path = require('node:path');
const source = fs.readFileSync(path.join(__dirname, '../workflows/ci.yml'), 'utf8').replace(/\r/g, '');
const job = source.slice(source.indexOf('\n  rust-tests:'), source.indexOf('\n  ffmpeg-tests:'));
const matrix = [...job.matchAll(/- os: ([\w-]+)\n\s+lane: ([\w-]+)\n\s+shard: (\d+)/g)]
  .map(match => ({ os: match[1], lane: match[2], shard: Number(match[3]) }));

function applies(condition, entry) {
  if (!condition) return true;
  const values = { 'matrix.os': entry.os, 'matrix.lane': entry.lane,
    'matrix.shard': entry.shard, 'runner.os': entry.os === 'windows-latest' ? 'Windows' : 'Linux' };
  return condition.split(' && ').every(part => {
    part = part.replace(/^\((.*)\)$/, '$1');
    const prefix = part.match(/^startsWith\(matrix.lane, '([^']+)'\)$/);
    if (prefix) return entry.lane.startsWith(prefix[1]);
    const comparison = part.match(/^(matrix\.\w+|runner\.os) == (?:'([^']+)'|(\d+))$/);
    assert.ok(comparison, `Unsupported qualification condition: ${part}`);
    return values[comparison[1]] === (comparison[2] === undefined ? Number(comparison[3]) : comparison[2]);
  });
}

test('both platforms retain every ordinary shard and common media qualification', () => {
  for (const os of ['ubuntu-latest', 'windows-latest']) {
    assert.deepEqual(matrix.filter(entry => entry.os === os && entry.lane === 'core').map(entry => entry.shard), [0, 1, 2]);
    assert.equal(matrix.filter(entry => entry.os === os && entry.lane === 'media').length, 1);
  }
  assert.equal(new Set(matrix.map(entry => JSON.stringify(entry))).size, matrix.length);
  assert.match(job, /timeout-minutes: 28/);
});

test('all lanes install and verify FFmpeg before compiling or running tests', () => {
  const steps = job.slice(job.indexOf('    steps:\n')).split(/(?=^      - )/m);
  const install = steps.find(step => step.includes('      - name: Install pinned GPL FFmpeg build\n'));
  assert.ok(install);
  assert.match(install, /uses: AnimMouse\/setup-ffmpeg@178e0b4/);
  const condition = (install.match(/^        if: (.+)$/m) || [])[1];
  assert.ok(matrix.every(entry => applies(condition, entry)), 'A qualification lane lacks FFmpeg');
  const preflight = steps.findIndex(step => step.includes('      - name: Verify shared media runtimes\n'));
  const tests = steps.findIndex(step => step.includes('      - name: Run ordinary test shard\n'));
  assert.ok(preflight > steps.indexOf(install) && preflight < tests);
  assert.match(steps[preflight], /\['ffmpeg', 'ffprobe'\]/);
  assert.doesNotMatch(steps[preflight], /^        if:/m);
});

test('every qualification step executes, with no accidental per-platform duplication', () => {
  const steps = job.slice(job.indexOf('    steps:\n')).split(/(?=^      - )/m);
  let checked = 0;
  for (const step of steps) {
    if (!/^(?:      - run:|        run:)/m.test(step)) continue;
    const title = (step.match(/^      - name: (.+)$/m) || [])[1] || step.split('\n')[0];
    const condition = (step.match(/^        if: (.+)$/m) || [])[1];
    const selected = matrix.filter(entry => applies(condition, entry));
    assert.ok(selected.length > 0, `Unreachable check: ${title}`);
    if (!['Run ordinary test shard', 'Build pinned Tig authoring handoff CLI', 'Verify shared media runtimes'].includes(title)) {
      for (const os of ['ubuntu-latest', 'windows-latest']) {
        assert.ok(selected.filter(entry => entry.os === os).length <= 1, `Duplicated check: ${title}`);
      }
    }
    checked++;
  }
  assert.ok(checked > 50, 'Missing qualification steps');
});

test('portable media and board checks cover all desktop runners and feed required gates', () => {
  const portable = source.slice(source.indexOf('\n  portable-workflow-tests:'));
  const board = source.slice(source.indexOf('\n  workflow-ui-tests:'), source.indexOf('\n  portable-workflow-tests:'));
  for (const os of ['ubuntu-latest', 'windows-latest', 'macos-latest']) {
    assert.ok(portable.includes(`os: ${os}`), `Missing media runner: ${os}`);
    assert.ok(board.includes(os), `Missing board runner: ${os}`);
  }
  assert.match(portable, /local_render_checks_actual_bilingual_pixels_pcm_and_independent_clocks -- --ignored --exact/);
  assert.match(portable, /Get-Command ffmpeg -ErrorAction Stop/);
  assert.match(portable, /Get-Command ffprobe -ErrorAction Stop/);
  assert.match(portable, /if: runner\.os != 'macOS'\n\s+uses: AnimMouse\/setup-ffmpeg@/);
  assert.match(portable, /if: runner\.os == 'macOS'\n\s+run: bash \.github\/scripts\/install-macos-ffmpeg\.sh/);
  assert.match(source.slice(0,source.indexOf('\n  rust-tests:')), /needs: \[[^\]]*portable-workflow-tests\]/);
});
