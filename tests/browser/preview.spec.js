import { execFileSync } from 'node:child_process';
import { mkdtemp, readFile, rm } from 'node:fs/promises';
import { tmpdir } from 'node:os';
import { join } from 'node:path';
import { fileURLToPath, pathToFileURL } from 'node:url';
import { expect, test } from '@playwright/test';

const manifest = fileURLToPath(new URL('../../Cargo.toml', import.meta.url));
let directory;
let catalogueURL;
let searchSvg;

test.use({ offline: true, viewport: { width: 1100, height: 760 } });

test.beforeAll(async () => {
  directory = await mkdtemp(join(tmpdir(), 'motion-icons-preview-'));
  const run = (...args) => execFileSync('cargo', [
    'run', '--quiet', '--locked', '--manifest-path', manifest, '--', ...args,
  ], { cwd: directory });
  run('preview', '--out', 'catalogue.html');
  run('generate', 'search', '--out', 'search.svg');
  searchSvg = await readFile(join(directory, 'search.svg'), 'utf8');
  catalogueURL = pathToFileURL(join(directory, 'catalogue.html')).href;
});

test.afterAll(async () => {
  if (directory) await rm(directory, { recursive: true, force: true });
});

const openIcon = (page, name) => page.getByRole('list', { name: '아이콘 목록' }).getByText(name, { exact: true }).click();

test('browse, filter and download from the single offline file', async ({ page }) => {
  const dependencies = [];
  page.on('request', request => {
    const url = request.url();
    if (url !== catalogueURL && !/^(data|blob):/.test(url)) dependencies.push(url);
  });
  await page.goto(catalogueURL);
  const buttons = page.getByRole('list', { name: '아이콘 목록' }).getByRole('button');
  await expect(page.getByRole('status')).toHaveText('아이콘 212개');
  await expect(buttons).toHaveCount(24);
  await page.getByRole('button', { name: '다음', exact: true }).click();
  await expect(buttons.first()).toBeFocused();
  await expect(page.getByText('2 / 9')).toBeVisible();

  const search = page.getByRole('searchbox');
  await search.fill('검색');
  await openIcon(page, 'search');
  const detail = page.getByRole('dialog');
  await expect(detail.getByRole('heading')).toHaveText('검색');
  const promise = page.waitForEvent('download');
  await detail.getByRole('link', { name: 'SVG 다운로드' }).click();
  const download = await promise;
  expect(download.suggestedFilename()).toBe('search.svg');
  expect(await readFile(await download.path(), 'utf8')).toEqual(searchSvg);
  await page.keyboard.press('Escape');
  await expect(detail).toBeHidden();

  await search.fill('SHOPPING-CART');
  await expect(buttons).toHaveCount(1);
  await page.getByRole('combobox', { name: '분류' }).selectOption({ label: '상태' });
  await expect(page.getByText('일치하는 아이콘이 없습니다.')).toBeVisible();
  await page.getByRole('button', { name: '검색 초기화' }).click();
  await expect(search).toBeFocused();
  await expect(page.getByRole('status')).toHaveText('아이콘 212개');
  expect(dependencies).toEqual([]);
});

test('open the animal collection and download a cat', async ({ page }) => {
  await page.goto(catalogueURL + '#category=' + encodeURIComponent('동물'));
  await expect(page.getByRole('combobox')).toHaveValue('동물');
  await expect(page.getByRole('status')).toHaveText('아이콘 12개');
  await page.getByRole('button', { name: '고양이 cat' }).click();
  const detail = page.getByRole('dialog');
  await expect(detail.getByText(/반복 ·/)).toBeVisible();
  const pending = page.waitForEvent('download');
  await detail.getByRole('link', { name: 'SVG 다운로드' }).click();
  const download = await pending;
  expect(download.suggestedFilename()).toBe('cat.svg');
  expect(await readFile(await download.path())).toEqual(await readFile(new URL('../../references/cat.svg', import.meta.url)));
});

for (const reducedMotion of ['no-preference', 'reduce']) {
  test(`detail shows animated and still specimens offline · ${reducedMotion}`, async ({ page }) => {
    await page.emulateMedia({ reducedMotion });
    await page.goto(catalogueURL);
    const detail = page.getByRole('dialog');
    const replay = detail.getByRole('button', { name: '다시 재생' });
    for (const name of ['loader', 'check', 'error', 'sync', 'upload', 'download', 'search']) {
      await openIcon(page, name);
      const sizes = await detail.locator('tbody [data-mode="animated"]').evaluateAll(nodes =>
        Promise.all(nodes.map(async image => {
          await image.decode();
          const rect = image.getBoundingClientRect();
          return [rect.width, rect.height];
        })));
      expect(sizes).toEqual([[16, 16], [24, 24], [32, 32]]);
      const image = detail.locator('[data-mode="animated"][width="32"]');
      const still = detail.locator('[data-mode="still"][width="32"]');
      const reference = await still.screenshot();
      if (reducedMotion === 'reduce') {
        await expect(replay).toBeDisabled();
        expect(await image.getAttribute('src')).toBe(await still.getAttribute('src'));
        const before = await image.screenshot();
        await page.waitForTimeout(150);
        expect((await image.screenshot()).equals(before), name).toBe(true);
      } else if (name === 'loader' || name === 'sync') {
        const before = await image.screenshot();
        await expect.poll(async () => (await image.screenshot()).equals(before)).toBe(false);
      } else {
        await page.waitForTimeout(1100);
        const settled = await image.screenshot();
        await replay.click();
        await expect.poll(async () => (await image.screenshot()).equals(settled)).toBe(false);
        await expect.poll(async () => (await image.screenshot()).equals(settled)).toBe(true);
      }
      expect((await still.screenshot()).equals(reference), name).toBe(true);
      await detail.getByRole('button', { name: '닫기' }).click();
    }
  });
}
