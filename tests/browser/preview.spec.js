import { execFileSync } from 'node:child_process';
import { mkdtemp, rm } from 'node:fs/promises';
import { tmpdir } from 'node:os';
import { join } from 'node:path';
import { fileURLToPath, pathToFileURL } from 'node:url';
import { expect, test } from '@playwright/test';

const presets = ['loader', 'check', 'error', 'sync', 'upload', 'download'];
const oneShot = ['check', 'error', 'upload', 'download'];
const looping = ['loader', 'sync'];
const manifest = fileURLToPath(new URL('../../Cargo.toml', import.meta.url));
let directory;
let catalogueURL;

test.use({ offline: true, viewport: { width: 1240, height: 1560 } });

test.beforeAll(async () => {
  directory = await mkdtemp(join(tmpdir(), 'motion-icons-preview-'));
  execFileSync('cargo', [
    'run', '--quiet', '--locked', '--manifest-path', manifest,
    '--', 'preview', '--out', 'catalogue.html',
  ], { cwd: directory });
  catalogueURL = pathToFileURL(join(directory, 'catalogue.html')).href;
});

test.afterAll(async () => {
  if (directory) await rm(directory, { recursive: true, force: true });
});

const specimen = (page, preset, mode) =>
  page.locator(`article[data-preset="${preset}"] [data-mode="${mode}"] img[width="32"]`);

async function frames(page, names, mode) {
  const images = {};
  for (const name of names) images[name] = await specimen(page, name, mode).screenshot();
  return images;
}

for (const reducedMotion of ['no-preference', 'reduce']) {
  test(`standalone catalogue · ${reducedMotion}`, async ({ page }) => {
    const dependencies = [];
    page.on('request', request => {
      const url = request.url();
      if (url !== catalogueURL && !/^(data|blob):/.test(url)) dependencies.push(url);
    });
    await page.emulateMedia({ reducedMotion });
    await page.goto(catalogueURL);
    const cards = page.locator('article[data-preset]');
    await expect(cards).toHaveCount(6);
    for (const name of presets) {
      const card = page.locator(`article[data-preset="${name}"]`);
      await expect(card.getByRole('heading')).toContainText(name);
      for (const mode of ['animated', 'still']) {
        const images = card.locator(`[data-mode="${mode}"] img`);
        const sizes = await images.evaluateAll(nodes => Promise.all(nodes.map(async image => {
          await image.decode();
          const bounds = image.getBoundingClientRect();
          return [bounds.width, bounds.height];
        })));
        expect(sizes, `${name} · ${mode}`).toEqual([[16, 16], [24, 24], [32, 32]]);
      }
    }

    const replay = page.getByRole('button', { name: '다시 재생' });
    const still = await frames(page, presets, 'still');
    if (reducedMotion === 'reduce') {
      await expect(replay).toBeDisabled();
      const paused = await frames(page, presets, 'animated');
      await page.waitForTimeout(150);
      for (const name of presets) {
        const image = specimen(page, name, 'animated');
        expect(await image.evaluate(img => img.currentSrc.endsWith('#still'))).toBe(true);
        expect((await image.screenshot()).equals(paused[name]), name).toBe(true);
      }
    } else {
      // Capture settled frames first so a cached, already-finished image cannot pass replay.
      await page.waitForTimeout(1200);
      const settled = await frames(page, oneShot, 'animated');
      for (const name of oneShot) {
        await replay.click();
        const image = specimen(page, name, 'animated');
        await image.evaluate(img => img.decode());
        await page.waitForTimeout(95);
        expect((await image.screenshot()).equals(settled[name]), name).toBe(false);
      }
      await page.waitForTimeout(1200);
      const after = await frames(page, oneShot, 'animated');
      for (const name of oneShot) expect(after[name].equals(settled[name]), name).toBe(true);

      const first = await frames(page, looping, 'animated');
      await page.waitForTimeout(120);
      const second = await frames(page, looping, 'animated');
      for (const name of looping) expect(first[name].equals(second[name]), name).toBe(false);
    }
    const after = await frames(page, presets, 'still');
    for (const name of presets) expect(after[name].equals(still[name]), name).toBe(true);
    expect(dependencies).toEqual([]);
  });
}
