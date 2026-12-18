// Second-format native qualification. Uses the same Folio envelope and resolver.
import assert from 'node:assert/strict';
import {spawn} from 'node:child_process';
import {readFileSync, writeFileSync} from 'node:fs';
import {createHash} from 'node:crypto';
import {createInterface} from 'node:readline';
import path from 'node:path';
import {cueReferenceValue} from '../../src/board-references.mjs';

export async function checkSpokenHandoff({browser, binary, root, template}) {
  const board = JSON.parse(template);
  board.format = 'spoken'; board.title = 'Controlled bilingual spoken handoff'; board.tasks = {};
  for (const unit of board.units) delete unit.task;
  const raw = JSON.stringify(board), filename = path.join(root, 'spoken-handoff-board.json');
  writeFileSync(filename, raw);
  const pin = createHash('sha256').update(raw).digest('hex');
  const host = spawn(binary, [process.platform === 'win32' ? 'serve' : 'serve-snapshot', filename, pin, '--max-seconds', '120'],
    {stdio: ['ignore', 'pipe', 'pipe'], windowsHide: true});
  const exited = new Promise(resolve => host.once('exit', resolve));
  let page;
  try {
    const url = await new Promise((resolve, reject) => {
      const timer = setTimeout(() => reject(new Error('Spoken host startup timeout')), 15000);
      const lines = createInterface({input: host.stdout});
      lines.once('line', line => {clearTimeout(timer); lines.close(); try {resolve(JSON.parse(line).url);} catch (error) {reject(error);}});
      host.once('error', error => {clearTimeout(timer); reject(error);});
      exited.then(() => {clearTimeout(timer); reject(new Error('Spoken host exited before startup'));});
    });
    const response = await fetch(new URL('state.json', url)); assert.equal(response.status, 200);
    const data = await response.json(); assert.equal(data.format, 'spoken');
    const before = JSON.stringify(data.cues), errors = [];
    page = await browser.newPage({viewport: {width: 390, height: 900}});
    page.on('pageerror', error => errors.push(error.message));
    await page.addInitScript(() => Object.defineProperty(navigator, 'clipboard', {value: {writeText: async () => {throw new Error('test clipboard refusal');}}}));
    for (const cue of data.cues.filter(cue => cue.id === 'cue-1')) {
      const target = cueReferenceValue(cue, undefined, {data, pin});
      const handoff = {schema: 'folio.review-handoff.v1', library_id: 'fixture-library', reader: 'reel',
        edition: {item: {collection: 'voices', kind: 'entry', id: 'native/reading'}, pin: 'synthetic-reading-edition'},
        mapping_sha256: 'b'.repeat(64), target,
        return_to: {schema: 'folio.link.v1', library_id: 'fixture-library', route: {
          collection: 'voices', kind: 'entry', id: 'native/reading', expectedPin: 'synthetic-reading-edition'}}};
      await page.goto(url + '#folio-handoff=' + Buffer.from(JSON.stringify(handoff)).toString('base64url'));
      await page.waitForFunction(language => document.getElementById('language').value === language &&
        document.getElementById('cue-tab').getAttribute('aria-selected') === 'true' &&
        document.getElementById('folio-return').hidden === false, cue.language);
      assert.equal(await page.locator('#cue-title').innerText(), cue.title);
      assert.equal(await page.locator('#audio').evaluate(audio => audio.paused && audio.currentTime === 0), true);
      await page.getByRole('button', {name: 'Copy selected take reference', exact: true}).first().press('Enter');
      assert.deepEqual(JSON.parse(await page.getByRole('textbox', {name: 'Recording reference', exact: true}).inputValue()), target);
      await page.getByRole('button', {name: 'Copy return to Folio', exact: true}).press('Enter');
      assert.deepEqual(JSON.parse(await page.getByRole('textbox', {name: 'Folio return handoff', exact: true}).inputValue()), handoff);
      const preview = await fetch(new URL(cue.preview, url)); assert.equal(preview.status, 200);
      const audio = Buffer.from(await preview.arrayBuffer());
      assert.equal(audio.length, cue.selected_take.bytes);
      assert.equal(createHash('sha256').update(audio).digest('hex'), cue.selected_take.sha256);
      assert.equal(await page.evaluate(() => document.documentElement.scrollWidth <= innerWidth), true);
    }
    const current = await (await fetch(new URL('state.json', url))).json();
    assert.equal(JSON.stringify(current.cues), before);
    assert.deepEqual(current.cue_candidates, []);
    assert.equal(readFileSync(filename, 'utf8'), raw);
    assert.deepEqual(errors, []);
    console.log('PASS: native spoken-format bilingual Folio handoffs, exact recording/clock context, verified WAV bytes, copy return, paused playback and 390px layout');
  } finally {
    await page?.close();
    if (host.pid && host.exitCode === null) {host.kill(); await exited;}
  }
}
