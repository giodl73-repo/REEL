import assert from 'node:assert/strict';
import {referenceValue} from '../../src/board-references.mjs';

export async function checkFolioHandoff({browser, url}) {
  const response = await fetch(new URL('state.json', url)); assert.equal(response.status, 200);
  const data = await response.json(), language = data.languages.at(-1).id;
  const visibleSelected = v => v.designation === 'selected' && (!v.language || v.language === language);
  const unit = data.units.findLast(unit => unit.versions.some(visibleSelected)), version = unit.versions.find(visibleSelected);
  const target = referenceValue(unit, version, unit.spans.find(s => s.language === language), unit.review_spans?.find(s => s.language === language), undefined, {data, pin: data.board_pin, language});
  const envelope = {schema: 'folio.review-handoff.v1', library_id: 'fixture-library', reader: 'reel',
    edition: {item: {collection: 'fixture-items', kind: 'media', id: 'native-review-item'}, pin: 'exact-edition-pin'},
    mapping_sha256: 'a'.repeat(64), target,
    return_to: {schema: 'folio.link.v2', library_id: 'fixture-library', route: {collection: 'fixture-items', kind: 'entity', group: 'subjects', id: 'harbour'}},
    browse: {schema: 'folio.link.v1', library_id: 'fixture-library', browse: {mode: 'fixture-items', view: 'items', page: 2, scroll: 120}}};
  const link = value => url + '#folio-handoff=' + Buffer.from(JSON.stringify(value)).toString('base64url');
  const page = await browser.newPage({viewport: {width: 1440, height: 1000}}), errors = [];
  page.on('pageerror', error => errors.push(error.message));
  await page.addInitScript(() => Object.defineProperty(navigator, 'clipboard', {value: {writeText: async () => { throw new Error('test clipboard refusal'); }}}));
  try {
    const capabilities = await (await fetch(new URL('reader-capabilities.json', url))).json();
    assert.equal(capabilities.reader, 'reel'); assert.equal(capabilities.production, false);
    await page.goto(link(envelope));
    await page.locator('#inspector h2').filter({hasText: unit.display_id}).waitFor();
    assert.equal(await page.locator('#language').inputValue(), language);
    assert.equal(await page.evaluate(() => location.hash), '');
    assert.equal(await page.locator('#audio').evaluate(audio => audio.paused), true);
    assert.equal(await page.locator('#folio-return').isVisible(), true);
    await page.locator('#inspector').getByRole('button', {name: 'Copy review reference', exact: true}).click();
    assert.deepEqual(JSON.parse(await page.locator('#inspector').getByRole('textbox', {name: 'Review reference', exact: true}).inputValue()), target);
    await page.getByRole('button', {name: 'Copy return to Folio', exact: true}).click();
    assert.deepEqual(JSON.parse(await page.getByRole('textbox', {name: 'Folio return handoff', exact: true}).inputValue()), envelope);
    await page.setViewportSize({width: 360, height: 800});
    assert.equal(await page.evaluate(() => document.documentElement.scrollWidth <= innerWidth), true);

    const stale = structuredClone(envelope); stale.target.board_pin = 'f'.repeat(64);
    await page.goto(link(stale)); await page.locator('#reference-dialog[open]').waitFor();
    assert.match(await page.locator('#reference-error').innerText(), /pin/);
    assert.equal(await page.locator('#inspector h2').innerText(), unit.display_id);
    await page.goto('about:blank');
    await page.goto(link(stale)); await page.locator('#reference-dialog[open]').waitFor();
    assert.match(await page.locator('#reference-error').innerText(), /pin/);
    assert.equal(await page.locator('#folio-return').isVisible(), false);
    assert.equal(await page.locator('#inspector').getByRole('button', {name: 'Copy review reference', exact: true}).count(), 0);
    // A later poll must not pick the first board item after a refused launch.
    await page.locator('#refresh').evaluate(button => button.click());
    await page.waitForFunction(() => document.getElementById('refresh').getAttribute('aria-busy') === 'false');
    assert.equal(await page.locator('#inspector').getByRole('button', {name: 'Copy review reference', exact: true}).count(), 0);
    await page.keyboard.press('Escape');
    await page.waitForFunction(() => document.getElementById('open-reference') === document.activeElement);
    assert.equal(await page.locator('#open-reference').evaluate(button => button === document.activeElement), true);
    await page.locator('#open-reference').press('Enter');
    await page.locator('#reference-input').fill(JSON.stringify(envelope));
    await page.locator('#apply-reference').press('Enter');
    await page.locator('#inspector h2').filter({hasText: unit.display_id}).waitFor();
    assert.equal(await page.locator('#reference-dialog').isVisible(), false);
    assert.equal(await page.locator('#folio-return').isVisible(), true);
    assert.deepEqual(errors, []);
    console.log('PASS: Folio exact launch fragment, current-board resolution, v2 return copy fallback, stale refusal without substitution, keyboard retry and 360px layout');
  } finally { await page.close(); }
}
