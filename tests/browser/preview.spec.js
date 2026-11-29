import { execFileSync } from 'node:child_process';
import { mkdtemp, readFile, rm } from 'node:fs/promises';
import { tmpdir } from 'node:os';
import { join } from 'node:path';
import { fileURLToPath, pathToFileURL } from 'node:url';
import { expect, test } from '@playwright/test';
import { PNG } from 'playwright-core/lib/utilsBundle';

const manifest = fileURLToPath(new URL('../../Cargo.toml', import.meta.url));
let directory;
let catalogueURL;
let searchSvg;

test.use({ locale: 'ja-JP', offline: true, viewport: { width: 1100, height: 760 } });

test.beforeAll(async () => {
  directory = await mkdtemp(join(tmpdir(), 'motion-icons-preview-'));
  const run = (...args) => execFileSync('cargo', [
    'run', '--quiet', '--locked', '--manifest-path', manifest, '--', ...args,
  ], { cwd: directory });
  run('preview', '--out', 'catalogue.html');
  run('generate', 'search', '--out', 'search.svg');
  run('generate', 'prism-split', '--detail', 'detailed', '--size', '320x96', '--duration-ms', '800', '--out', 'prism-detailed.svg');
  searchSvg = await readFile(join(directory, 'search.svg'), 'utf8');
  catalogueURL = pathToFileURL(join(directory, 'catalogue.html')).href;
});

test.afterAll(async () => {
  if (directory) await rm(directory, { recursive: true, force: true });
});

const openIcon = (page, name) => page.getByRole('list', { name: '아이콘 목록' }).getByText(name, { exact: true }).click();

function matchesPose(screenshot, expected) {
  const { width, height, data } = PNG.sync.read(screenshot);
  // Subpixel rasterization can change edge colors slightly when a new SVG blob replays the same pose.
  return width === expected.width && height === expected.height
    && data.every((value, index) => Math.abs(value - expected.data[index]) <= 8);
}

test('browse, filter and download from the single offline file', async ({ page }) => {
  const koreanURL = catalogueURL + '?lang=ko';
  const dependencies = [];
  page.on('request', request => {
    const url = request.url();
    if (url !== koreanURL && url !== catalogueURL && !/^(data|blob):/.test(url)) dependencies.push(url);
  });
  await page.goto(koreanURL);
  const buttons = page.getByRole('list', { name: '아이콘 목록' }).getByRole('button');
  await expect(page.getByRole('status')).toHaveText('아이콘 334개');
  await expect(buttons).toHaveCount(24);
  await page.getByRole('button', { name: '다음', exact: true }).click();
  await expect(buttons.first()).toBeFocused();
  await expect(page.getByText('2 / 14')).toBeVisible();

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
  await expect(page.getByRole('status')).toHaveText('아이콘 334개');
  expect(dependencies).toEqual([]);
});

test('browsing and closing details releases offscreen SVG resources', async ({ page }) => {
  await page.addInitScript(() => {
    const live = new Set();
    const create = URL.createObjectURL.bind(URL);
    const revoke = URL.revokeObjectURL.bind(URL);
    URL.createObjectURL = blob => {
      const url = create(blob);
      live.add(url);
      return url;
    };
    URL.revokeObjectURL = url => { live.delete(url); revoke(url); };
    window.liveSvgUrls = live;
  });
  await page.goto(catalogueURL);
  const activeUrls = () => page.evaluate(() => [...window.liveSvgUrls].sort());
  const thumbnails = () => page.locator('#grid img').evaluateAll(async images => {
    await Promise.all(images.map(image => image.decode()));
    return images.map(image => image.src).sort();
  });
  for (let pageNumber = 0; pageNumber < 3; pageNumber++) {
    if (pageNumber) await page.locator('#next').click();
    const visible = await thumbnails();
    expect(await activeUrls()).toEqual(visible);
    await page.locator('.card').first().click();
    const openCount = (await activeUrls()).length;
    for (const size of ['512x512', '320x96', '24x24']) {
      await page.locator('#output-size').selectOption(size);
      expect((await activeUrls()).length).toBe(openCount);
    }
    await page.locator('#detail img').evaluateAll(images => Promise.all(images.map(i => i.decode())));
    await page.keyboard.press('Escape');
    await expect.poll(activeUrls).toEqual(visible);
  }
  await page.locator('.card').first().click();
  const selected = await page.locator('#detail [data-mode="still"]').first().getAttribute('src');
  await page.evaluate(() => { location.hash = 'category=' + encodeURIComponent('모션그래픽'); });
  await expect(page.locator('#grid .card')).toHaveCount(24);
  expect(await activeUrls()).toContain(selected);
  await page.keyboard.press('Escape');
  await expect.poll(activeUrls).toEqual(await thumbnails());
});

test('switch languages in the offline animal collection and download the same cat', async ({ page }) => {
  await page.addInitScript(() => Object.defineProperty(window, 'localStorage', {
    get() { throw new DOMException('Storage is disabled', 'SecurityError'); },
  }));
  await page.goto(catalogueURL + '#category=' + encodeURIComponent('동물'));
  await expect(page.locator('html')).toHaveAttribute('lang', 'en');
  await expect(page.getByRole('heading', { level: 1 })).toHaveText('Icon catalog');
  const category = page.getByRole('combobox', { name: 'Category' });
  await expect(category.locator('option:checked')).toHaveText('Animals');
  await expect(page.getByRole('status')).toHaveText('12 icons');
  const search = page.getByRole('searchbox');
  await search.fill('고양이');
  await expect(page.getByRole('status')).toHaveText('1 icon');
  await page.getByRole('list').getByRole('button').click();
  const detail = page.getByRole('dialog');
  await expect(detail.getByRole('heading')).toHaveText('Cat');
  await expect(detail.getByText(/\btail\b/i)).toBeVisible();
  await detail.getByRole('combobox', { name: 'Language' }).selectOption('ja');
  await expect(page.locator('html')).toHaveAttribute('lang', 'ja');
  await expect(detail.getByRole('heading')).toHaveText('猫');
  await expect(detail.getByText(/しっぽ|尻尾|尾/)).toBeVisible();
  const pending = page.waitForEvent('download');
  await detail.getByRole('link', { name: 'SVG をダウンロード' }).click();
  const download = await pending;
  expect(download.suggestedFilename()).toBe('cat.svg');
  expect(await readFile(await download.path())).toEqual(await readFile(new URL('../../references/cat.svg', import.meta.url)));
  await detail.getByRole('button', { name: '閉じる' }).click();
  await expect(search).toHaveValue('고양이');
  await expect(page.locator('#category option:checked')).toHaveText('動物');
  await search.fill('猫');
  await page.locator('#language').selectOption('ko');
  await expect(page.getByRole('status')).toHaveText('아이콘 1개');
  await expect(page.getByRole('button', { name: '고양이 cat' })).toBeVisible();
  expect(new URLSearchParams(new URL(page.url()).hash.slice(1)).get('category')).toBe('동물');
});

test('preview large artwork and download a centered horizontal logo offline', async ({ page }) => {
  await page.emulateMedia({ reducedMotion: 'reduce' });
  await page.goto(catalogueURL);
  await page.getByRole('searchbox').fill('search');
  await page.getByRole('list').getByText('search', { exact: true }).click();
  const detail = page.getByRole('dialog');
  const size = detail.getByRole('combobox', { name: 'SVG size' });
  const preview = detail.locator('#output-preview');
  await expect(detail.locator('#artwork-control')).toBeHidden();
  await size.selectOption('1024x1024');
  const geometry = () => preview.evaluate(async image => {
    await image.decode();
    const { width, height } = image.getBoundingClientRect();
    return { width, height, intrinsic: [image.naturalWidth, image.naturalHeight] };
  });
  const desktop = await geometry();
  expect(desktop.intrinsic).toEqual([1024, 1024]);
  expect(desktop.width).toBeGreaterThan(300);
  expect(desktop.width).toBeCloseTo(desktop.height, 0);

  await page.setViewportSize({ width: 320, height: 640 });
  await size.selectOption('320x96');
  const mobile = await geometry();
  expect(mobile.intrinsic).toEqual([320, 96]);
  expect(mobile.width).toBeLessThan(320);
  expect(mobile.width / mobile.height).toBeCloseTo(320 / 96, 1);
  expect(await detail.evaluate(el => el.scrollWidth <= el.clientWidth)).toBe(true);
  const bounds = await preview.evaluate(image => {
    const canvas = document.createElement('canvas');
    canvas.width = image.naturalWidth;
    canvas.height = image.naturalHeight;
    const context = canvas.getContext('2d');
    context.drawImage(image, 0, 0);
    const pixels = context.getImageData(0, 0, canvas.width, canvas.height).data;
    const xs = [], ys = [];
    for (let i = 3; i < pixels.length; i += 4) {
      if (!pixels[i]) continue;
      const pixel = (i - 3) / 4;
      xs.push(pixel % canvas.width);
      ys.push(Math.floor(pixel / canvas.width));
    }
    return [Math.min(...xs), Math.max(...xs), Math.min(...ys), Math.max(...ys)];
  });
  const [left, right, top, bottom] = bounds;
  expect(left).toBeGreaterThanOrEqual((320 - 96) / 2);
  expect(right).toBeLessThan((320 + 96) / 2);
  expect(right - left).toBeCloseTo(bottom - top, 0);

  await detail.getByRole('combobox', { name: 'Language' }).selectOption('ja');
  await expect(detail.getByRole('combobox', { name: 'SVG サイズ' })).toHaveValue('320x96');
  await expect(detail.locator('optgroup:has(option[value="320x96"])')).toHaveAttribute('label', '横長ロゴ');
  const pending = page.waitForEvent('download');
  await detail.getByRole('link', { name: 'SVG をダウンロード' }).click();
  const download = await pending;
  expect(download.suggestedFilename()).toBe('search-320x96.svg');
  expect(await readFile(await download.path(), 'utf8')).toBe(
    searchSvg.replace('width="24" height="24"', 'width="320" height="96"'),
  );
});

test('find detailed artwork, choose a variant and export the edited motion offline', async ({ page }) => {
  await page.goto(catalogueURL + '#detail=detailed');
  await expect(page.getByRole('checkbox', { name: 'Detailed artwork only' })).toBeChecked();
  await expect(page.getByRole('status')).toHaveText('18 icons');
  await page.locator('#category').selectOption('모션그래픽');
  const params = new URLSearchParams(new URL(page.url()).hash.slice(1));
  expect(params.get('detail')).toBe('detailed');
  expect(params.get('category')).toBe('모션그래픽');
  await page.getByRole('searchbox').fill('prism-split');
  await page.getByRole('list').getByRole('button').click();
  const dialog = page.getByRole('dialog');
  const variant = dialog.getByRole('combobox', { name: 'Artwork' });
  const size = dialog.getByRole('combobox', { name: 'SVG size' });
  const timing = dialog.locator('#timing');
  await expect(variant).toHaveValue('auto');
  await expect(timing).toContainText('Detailed');
  await size.selectOption('160x48');
  await expect(timing).toContainText('Compact');
  await variant.selectOption('detailed');
  await expect(timing).toContainText('Detailed');
  await variant.selectOption('auto');
  await size.selectOption('320x96');
  await expect(timing).toContainText('Detailed');
  await variant.selectOption('compact');
  await expect(timing).toContainText('Compact');
  await page.emulateMedia({ reducedMotion: 'reduce' });
  const image = dialog.locator('#output-preview');
  const capture = async () => {
    await image.evaluate(img => img.decode());
    return image.screenshot();
  };
  const compact = await capture();
  await variant.selectOption('detailed');
  const detailed = await capture();
  expect(detailed.equals(compact)).toBe(false);

  const duration = dialog.getByRole('spinbutton', { name: 'Duration (ms)' });
  await duration.fill('99');
  await expect(duration).toHaveAttribute('aria-invalid', 'true');
  await expect(dialog.locator('#download')).not.toHaveAttribute('href', /.+/);
  await duration.fill('800');
  await page.setViewportSize({ width: 320, height: 680 });
  await dialog.getByRole('combobox', { name: 'Language' }).selectOption('ko');
  await expect(dialog.getByRole('combobox', { name: '도안' })).toHaveValue('detailed');
  await expect(dialog.getByRole('spinbutton', { name: '재생 시간 (ms)' })).toHaveValue('800');
  await expect(timing).toContainText('상세형');
  await expect(dialog.locator('#compact-caption')).toBeVisible();
  expect(await dialog.evaluate(el => el.scrollWidth <= el.clientWidth)).toBe(true);
  const still = await capture();
  await page.waitForTimeout(180);
  expect((await capture()).equals(still)).toBe(true);
  const pending = page.waitForEvent('download');
  await dialog.getByRole('link', { name: 'SVG 다운로드' }).click();
  const download = await pending;
  expect(download.suggestedFilename()).toBe('prism-split-detailed-320x96-800ms.svg');
  expect(await readFile(await download.path(), 'utf8')).toBe(await readFile(join(directory, 'prism-detailed.svg'), 'utf8'));
  await page.emulateMedia({ reducedMotion: 'no-preference' });
  await expect(dialog.locator('#replay')).toBeEnabled();
  const first = await capture();
  await expect.poll(async () => (await capture()).equals(first)).toBe(false);
  await page.keyboard.press('Escape');
  await expect(page.locator('#detailed-only')).toBeChecked();
  await expect(page.getByRole('searchbox')).toHaveValue('prism-split');
});

test('browse wide scenes offline and export the animated 4K artwork', async ({ page }) => {
  await page.goto(catalogueURL + '?lang=en#format=wide');
  await expect(page.getByRole('checkbox', { name: 'Widescreen motion graphics' })).toBeChecked();
  await expect(page.getByRole('status')).toHaveText('6 icons');
  const names = ['aurora-ribbons', 'tidal-contours', 'meteor-shower', 'folding-mosaic', 'orbital-transit', 'signal-weave'];
  const tiles = page.getByRole('list');
  expect(await tiles.locator('.slug').allTextContents()).toEqual(names);
  const dialog = page.getByRole('dialog');
  const size = dialog.getByRole('combobox', { name: 'SVG size' });
  for (const name of names) {
    await tiles.getByText(name, { exact: true }).click();
    await expect(size).toHaveValue('1920x1080');
    const reference = await readFile(new URL(`../../docs/widescreen/${name}.svg`, import.meta.url), 'utf8');
    const contents = await dialog.locator('#download').evaluate(async a => (await fetch(a.href)).text());
    expect(contents).toBe(reference);
    await dialog.getByRole('button', { name: 'Close' }).click();
  }
  await page.setViewportSize({ width: 360, height: 720 });
  await tiles.getByText('aurora-ribbons', { exact: true }).click();
  await size.selectOption('3840x2160');
  await dialog.getByRole('spinbutton', { name: 'Duration (ms)' }).fill('1200');
  const image = dialog.locator('#output-preview');
  await expect(image).toHaveJSProperty('naturalWidth', 3840);
  await expect(image).toHaveJSProperty('naturalHeight', 2160);
  const box = await image.boundingBox();
  expect(box.width / box.height).toBeCloseTo(16 / 9, 2);
  expect(await dialog.evaluate(el => el.scrollWidth <= el.clientWidth)).toBe(true);
  const pending = page.waitForEvent('download');
  await dialog.getByRole('link', { name: 'Download SVG' }).click();
  const file = await pending;
  expect(file.suggestedFilename()).toBe('aurora-ribbons-detailed-3840x2160-1200ms.svg');
  const svg = await readFile(await file.path(), 'utf8');
  expect(svg).toContain('width="3840" height="2160" viewBox="0 0 24 13.5"');
  expect(svg).toContain('1200ms');
});

test('search illustrated collections by Japanese name in the English catalog', async ({ page }) => {
  for (const [category, english, japanese, count, search, name] of [
    ['식물', 'Plants', '植物', 12, 'ヒマワリ', 'Sunflower'],
    ['날씨', 'Weather', '天気', 6, '吹き流し', 'Windsock'],
    ['생활용품', 'Everyday objects', '日用品', 6, '風鈴', 'Glass wind chime'],
    ['건물', 'Buildings', '建物', 12, '灯台', 'Lighthouse'],
    ['학용품', 'School supplies', '学用品', 12, '製図用コンパス', 'Drawing compass'],
    ['교통수단', 'Transport', '乗り物', 8, 'ロープウェイ', 'Cable car'],
    ['요리', 'Cooking', '料理', 8, '煮込み鍋', 'Simmering pot'],
    ['스포츠', 'Sports', 'スポーツ', 8, 'ボウリング', 'Bowling'],
    ['악기', 'Musical instruments', '楽器', 8, 'アコーディオン', 'Accordion'],
    ['캠핑', 'Camping', 'キャンプ', 8, 'ハンモック', 'Hammock'],
    ['모션그래픽', 'Motion graphics', 'モーショングラフィックス', 26, 'スカッシュ＆バウンス', 'Squash and bounce'],
    ['우주·천문', 'Space & astronomy', '宇宙・天文', 8, '月面探査車', 'Lunar rover'],
  ]) {
    await page.goto(catalogueURL + '?lang=en#category=' + encodeURIComponent(category));
    const query = page.getByRole('searchbox');
    await query.fill('');
    await expect(page.locator('#category option:checked')).toHaveText(english);
    await expect(page.getByRole('status')).toHaveText(count + ' icons');
    await query.fill(search);
    await page.getByRole('list').getByRole('button').click();
    await expect(page.getByRole('dialog').getByRole('heading')).toHaveText(name);
    await page.keyboard.press('Escape');
    await page.locator('#language').selectOption('ja');
    await expect(page.locator('#category option:checked')).toHaveText(japanese);
    await page.locator('#language').selectOption('en');
  }
});

test('remember the chosen language and honor explicit language links', async ({ page, baseURL }) => {
  const url = new URL('/rust-motion-icons/', baseURL).href;
  await page.context().setOffline(false);
  await page.route(url + '**', route => route.fulfill({
    contentType: 'text/html; charset=utf-8', path: join(directory, 'catalogue.html'),
  }));
  await page.goto(url);
  await expect(page.locator('#language')).toHaveValue('en');
  await page.getByRole('button', { name: 'Next', exact: true }).click();
  const firstSlug = page.getByRole('list').locator('.slug').first();
  const onPageTwo = await firstSlug.textContent();
  await page.locator('#language').selectOption('ko');
  await expect(page.getByText('2 / 14')).toBeVisible();
  await expect(firstSlug).toHaveText(onPageTwo);
  expect(new URL(page.url()).searchParams.get('lang')).toBe('ko');
  await page.goto(url);
  await expect(page.getByRole('heading', { level: 1 })).toHaveText('아이콘 미리보기');
  await page.goto(url + '?lang=ja');
  await expect(page.getByRole('heading', { level: 1 })).toHaveText('アイコンカタログ');
  await page.goto(url + '?lang=en');
  await expect(page.getByRole('heading', { level: 1 })).toHaveText('Icon catalog');
});

for (const reducedMotion of ['no-preference', 'reduce']) {
  test(`detail shows animated and still specimens offline · ${reducedMotion}`, async ({ page }) => {
    await page.emulateMedia({ reducedMotion });
    await page.goto(catalogueURL + '?lang=ko');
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
        const settled = PNG.sync.read(await image.screenshot());
        await replay.click();
        const hasSettled = () => image.screenshot().then(frame => matchesPose(frame, settled));
        await expect.poll(hasSettled, { message: name }).toBe(false);
        await expect.poll(hasSettled, { message: name }).toBe(true);
      }
      expect((await still.screenshot()).equals(reference), name).toBe(true);
      await detail.getByRole('button', { name: '닫기' }).click();
    }
  });
}
