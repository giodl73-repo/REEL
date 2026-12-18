import assert from 'node:assert/strict';
import test from 'node:test';
import {readFileSync} from 'node:fs';
import {createHash} from 'node:crypto';
import {resolveHandoff, resolveReviewInput, handoffFromFragment} from '../src/board-handoff.mjs';
import {decodeHandoff} from '../src/folio-review-handoff.mjs';
import {comparisonReferenceValue, cueReferenceValue} from '../src/board-references.mjs';

const fixtures = JSON.parse(readFileSync(new URL('./fixtures/folio-review-handoff.json', import.meta.url)));
function fixture(index = 0, format = 'comic') {
  const envelope = structuredClone(fixtures.accept[index].value), target = envelope.target;
  const data = {project: target.project, work_id: target.work_id, source_commit: target.source_commit, format,
    languages: [{id: 'en'}], units: [], cues: [], cue_candidates: [], tasks: {}};
  if (target.cue) {
    data.cues.push({...target.cue, selected_take: target.selected_context.take, sample_rate: target.selected_context.sample_rate, samples: target.selected_context.samples});
  } else {
    data.units.push({id: target.unit_id, scene_id: target.scene_id, story_id: target.story_id, display_id: target.display_id,
      semantic_id: target.semantic_id, versions: [target.version], spans: []});
  }
  const context = {data, pin: target.board_pin, language: 'en', basis: 'f'.repeat(64)};
  return {envelope, context};
}
const resolve = (envelope, context) => resolveHandoff(JSON.stringify(envelope), context);

test('consumer artifacts retain the exact Folio owner revision and byte digests', () => {
  const manifest = JSON.parse(readFileSync(new URL('../docs/contracts/folio-review-handoff.provenance.json', import.meta.url)));
  assert.equal(manifest.repository, 'giodl73-repo/folio'); assert.match(manifest.revision, /^[a-f0-9]{40}$/);
  for (const file of manifest.files) {
    const raw = readFileSync(new URL('../' + file.vendored, import.meta.url));
    assert.equal(raw.length, file.bytes); assert.equal(createHash('sha256').update(raw).digest('hex'), file.sha256);
  }
});

test('pinned Folio contract acceptance and refusal fixtures are consumed unchanged', () => {
  for (const {value} of fixtures.accept) assert.deepEqual(decodeHandoff(JSON.stringify(value), 'fixture-library'), value);
  for (const row of fixtures.reject) {
    const value = structuredClone(fixtures.accept[0].value); let target = value;
    for (const key of row.path.slice(0, -1)) target = target[key];
    if (row.remove) delete target[row.path.at(-1)]; else target[row.path.at(-1)] = row.value;
    assert.throws(() => decodeHandoff(JSON.stringify(value), 'fixture-library'), undefined, row.name);
  }
});
test('picture handoff resolves current native object and retains exact return context without mutation', () => {
  for (const index of [0, 1, 2]) {
    const {envelope, context} = fixture(index); const before = JSON.stringify(context);
    const result = resolve(envelope, context);
    assert.equal(result.selection.unit, context.data.units[0]);
    assert.equal(result.selection.left, context.data.units[0].versions[0]);
    assert.deepEqual(result.handoff, envelope); assert.equal(JSON.stringify(context), before);
    assert.equal(resolveReviewInput(JSON.stringify(envelope.target), context).handoff, null);
  }
});
test('comparison and recording use the existing resolver and common capabilities', () => {
  const {envelope, context} = fixture();
  const unit = context.data.units[0]; const right = {...unit.versions[0], id: 'history', designation: 'historical'};
  unit.versions.push(right);
  envelope.target = comparisonReferenceValue(unit, unit.versions[0], right, context);
  const result = resolve(envelope, context);
  assert.equal(result.selection.left, unit.versions[0]); assert.equal(result.selection.right, right);
  const spoken = fixture(3, 'spoken');
  assert.equal(resolve(spoken.envelope, spoken.context).selection.cue, spoken.context.data.cues[0]);
  assert.throws(() => resolve(spoken.envelope, {...spoken.context, data: {...spoken.context.data, format: 'comic'}}), /capability/);
});
test('stale, foreign, missing, ambiguous and unsupported handoffs refuse before navigation', () => {
  const {envelope, context} = fixture();
  const before = JSON.stringify(context);
  for (const [key, value] of [['reader', 'other'], ['target.source_commit', 'f'.repeat(40)], ['target.board_pin', 'f'.repeat(64)], ['target.schema', 'unknown'], ['target.unit_id', 'absent']]) {
    const changed = structuredClone(envelope); const [a, b] = key.split('.'); if (b) changed[a][b] = value; else changed[a] = value;
    assert.throws(() => resolve(changed, context));
  }
  const legacy = structuredClone(envelope); delete legacy.target.unit_id; assert.throws(() => resolve(legacy, context), /exact/);
  context.data.units.push(structuredClone(context.data.units[0])); assert.throws(() => resolve(envelope, context), /ambiguous/); context.data.units.pop();
  context.data.units[0].versions[0] = {...context.data.units[0].versions[0], asset: {...envelope.target.version.asset, bytes: 101}};
  assert.throws(() => resolve(envelope, context), /changed/); context.data.units[0].versions[0] = envelope.target.version;
  assert.equal(JSON.stringify(context), before);
  assert.throws(() => resolve(envelope, {}), /pinned board/);
});
test('candidate handoffs require the current sanitized observation, not an old declaration', () => {
  const {envelope, context} = fixture(3, 'spoken');
  const candidate = {cue: {id: envelope.target.cue.id, language: 'en'}, task: 'attempt-1', asset: {...envelope.target.recording.asset, logical_id: 'returned'}};
  envelope.target.recording = {designation: 'candidate', asset: candidate.asset, task: candidate.task};
  assert.throws(() => resolve(envelope, context), /absent/);
  context.data.cue_candidates.push(candidate); assert.equal(resolve(envelope, context).selection.candidate, candidate);
  context.data.cue_candidates.push(structuredClone(candidate)); assert.throws(() => resolve(envelope, context), /ambiguous/);
  context.data.cue_candidates.length = 0; assert.throws(() => resolve(envelope, context), /absent/);
});
test('launch fragments carry bounded data only and refuse duplicates and malformed encodings', () => {
  const raw = JSON.stringify(fixtures.accept[1].value), code = Buffer.from(raw).toString('base64url');
  assert.equal(handoffFromFragment('#folio-handoff=' + code), raw);
  assert.equal(handoffFromFragment('#other=data'), null);
  for (const fragment of ['#folio-handoff=', '#folio-handoff=%FF', '#folio-handoff=' + code + '&folio-handoff=' + code, '#folio-handoff=' + code + '%0A', '#folio-handoff=' + Buffer.from('{"x":1,"x":2}').toString('base64url'), '#' + 'x'.repeat(90000)]) assert.throws(() => handoffFromFragment(fragment));
  assert.throws(() => resolveReviewInput(' '.repeat(65537), {}));
});

test('recording format capabilities share exact references without collection dispatch or selected-clock mutation', () => {
  for (const format of ['spoken', 'film']) {
    const {envelope, context} = fixture(3, format), cue = context.data.cues[0];
    const selectedBefore = JSON.stringify(cue);
    for (const collection of ['voices', 'comic-archive', 'another-registration']) {
      envelope.edition.item.collection = collection;
      envelope.return_to.route.collection = collection;
      assert.equal(resolve(envelope, context).selection.cue, cue);
    }
    const candidate = {cue: {id: cue.id, language: cue.language}, task: 'observed-attempt',
      asset: {...cue.selected_take, logical_id: 'synthetic/audition', sha256: 'e'.repeat(64), bytes: 42}};
    const audition = {...envelope, target: cueReferenceValue(cue, candidate, context)};
    assert.throws(() => resolve(audition, context), /absent/);
    context.data.cue_candidates.push(candidate);
    assert.equal(resolve(audition, context).selection.candidate, candidate);
    assert.deepEqual(audition.target.selected_context, envelope.target.selected_context);
    assert.notDeepEqual(audition.target.recording.asset, audition.target.selected_context.take);
    const changedClock = structuredClone(audition); changedClock.target.selected_context.samples++;
    assert.throws(() => resolve(changedClock, context), /clock/);
    context.data.cue_candidates.push(structuredClone(candidate));
    assert.throws(() => resolve(audition, context), /ambiguous/);
    context.data.cue_candidates.length = 0;
    assert.equal(resolve(envelope, context).selection.candidate, undefined);
    assert.equal(JSON.stringify(cue), selectedBefore);
    assert.throws(() => resolve(envelope, {...context, data: {...context.data, format: 'comic'}}), /capability/);
  }
});
