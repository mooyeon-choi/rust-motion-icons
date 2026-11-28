import { createHash } from 'node:crypto';
import { expect, test } from '@playwright/test';

test('static and animated icons use identical JS and Wasm', async ({ browser, baseURL }) => {
  async function loadApp(staticIcons) {
    const context = await browser.newContext({ baseURL });
    try {
      const page = await context.newPage();
      if (staticIcons) {
        await page.route('**/icons/*.svg', async route => {
          const response = await route.fetch();
          const svg = await response.text();
          await route.fulfill({ response, body: svg.replace(/<style>[\s\S]*?<\/style>/, '') });
        });
      }

      const bodies = [];
      page.on('response', response => {
        const path = new URL(response.url()).pathname;
        if (/\.(js|wasm)$/.test(path)) {
          bodies.push(response.body().then(bytes => [path, createHash('sha256').update(bytes).digest('hex')]));
        }
      });
      await page.goto('/');
      await page.getByRole('button', { name: '저장', exact: true }).click();
      await expect(page.getByRole('status')).toHaveText('저장 완료');
      await expect(page.locator('[role=status] img')).toHaveJSProperty('naturalWidth', 24);
      const assets = await Promise.all(bodies);
      expect(assets.some(([path]) => path.endsWith('.js'))).toBe(true);
      expect(assets.some(([path]) => path.endsWith('.wasm'))).toBe(true);
      return Object.fromEntries(assets);
    } finally {
      await context.close();
    }
  }
  expect(await loadApp(false)).toEqual(await loadApp(true));
});
