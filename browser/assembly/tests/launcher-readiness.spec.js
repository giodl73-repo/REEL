import {test, expect} from '@playwright/test';
import {readFile} from 'node:fs/promises';

test('embedded assembly readiness survives graph rejection and recovery', async ({page, baseURL}) => {
  await page.setViewportSize({width: 390, height: 844});
  const parent = new URL('/readiness-test', baseURL);
  await page.route(parent.href, route => route.fulfill({
    contentType: 'text/html',
    body: `<script>
      window.states = [];
      addEventListener('message', event => {
        if (event.origin === location.origin && event.source === document.querySelector('iframe').contentWindow &&
            event.data?.type === 'portfolio.workbench.status.v1' && event.data.project === 'REEL') {
          window.states.push(event.data.state);
        }
      });
    </script><iframe title="REEL" src="${new URL(baseURL).pathname}"></iframe>`
  }));
  const wasm = '**/*.wasm';
  await page.route(wasm, route => route.fulfill({status: 503, body: 'unavailable'}));
  await page.goto(parent.href);
  const frame = page.frameLocator('iframe');
  const states = () => page.evaluate(() => window.states);
  await expect.poll(states).toEqual(['error']);
  await page.unroute(wasm);
  await frame.locator('#restart').press('Enter');
  await expect.poll(states).toEqual(['error', 'ready']);
  await expect(frame.locator('#download')).toBeDisabled();
  const input = frame.locator('#input');
  await frame.locator('#example').press('Enter');
  await expect(input).toHaveValue(/reel\.semantic-assembly\.v1/);
  const source = await input.inputValue();
  const download = async () => {
    const pending = page.waitForEvent('download');
    await frame.locator('#download:enabled').press('Enter');
    return readFile(await (await pending).path(), 'utf8');
  };
  await frame.locator('#inspect').press('Enter');
  const original = await download();
  expect(JSON.parse(original).ok).toBe(true);
  await input.fill('{');
  await expect(frame.locator('#download')).toBeDisabled();
  await frame.locator('#inspect').press('Enter');
  expect(JSON.parse(await download()).stage).toBe('workbench admission');
  await input.fill(source);
  await frame.locator('#inspect').press('Enter');
  expect(await download()).toBe(original);
  expect(await states()).toEqual(['error', 'ready']);
});
