import { expect, test } from '@playwright/test';

for (const [label, file] of [['맥동 아이콘', 'pulse.svg'], ['프리즘 분광', 'prism-split-800ms.svg']]) {
  test(`MCP preview plays on arrival and stops with reduced motion · ${label}`, async ({ page }) => {
    await page.emulateMedia({ reducedMotion: 'no-preference' });
    await page.goto('/');
    const preview = page.getByRole('figure').filter({ hasText: label });
    await expect(preview).toBeInViewport();
    await expect(preview).toContainText('800ms 주기');
    const image = preview.locator('img');
    const url = new URL(`icons/${file}`, page.url()).href;
    await expect(image).toHaveJSProperty('currentSrc', url);
    await image.evaluate(img => img.decode());
    const first = await image.screenshot();
    await expect.poll(async () => (await image.screenshot()).equals(first)).toBe(false);

    await page.emulateMedia({ reducedMotion: 'reduce' });
    await expect(image).toHaveJSProperty('currentSrc', url + '?still#still');
    await image.evaluate(img => img.decode());
    const still = await image.screenshot();
    await page.waitForTimeout(200);
    expect((await image.screenshot()).equals(still)).toBe(true);
  });
}

test('prism previews large images and wide logos at their size, fitting narrow screens', async ({ page }) => {
  await page.setViewportSize({ width: 1280, height: 720 });
  await page.goto('/');
  const prism = page.getByRole('figure').filter({ hasText: '프리즘 분광' });
  const picker = prism.getByRole('combobox', { name: '표시 크기 (px)' });
  const image = prism.locator('img');
  for (const [w, h] of [[64, 64], [192, 192], [512, 512], [1024, 1024], [160, 48], [320, 96]]) {
    await picker.selectOption(`${w}x${h}`);
    await expect(image).toHaveCSS('width', `${w}px`);
    await expect(image).toHaveCSS('height', `${h}px`);
    const detailed = Math.min(w, h) >= 96;
    const file = detailed ? 'prism-split-detailed-800ms.svg' : 'prism-split-800ms.svg';
    await expect(prism).toContainText(detailed ? '상세 도안' : '소형 도안');
    await expect(image).toHaveJSProperty('currentSrc', new URL('icons/' + file, page.url()).href);
  }
  const first = await image.screenshot();
  await expect.poll(async () => (await image.screenshot()).equals(first)).toBe(false);
  await page.emulateMedia({ reducedMotion: 'reduce' });
  await expect(image).toHaveJSProperty('currentSrc', new URL('icons/prism-split-detailed-800ms.svg?still#still', page.url()).href);
  await image.evaluate(img => img.decode());
  const still = await image.screenshot();
  await page.waitForTimeout(220);
  expect((await image.screenshot()).equals(still)).toBe(true);

  await page.setViewportSize({ width: 320, height: 680 });
  for (const [w, h] of [[320, 96], [1024, 1024]]) {
    await picker.selectOption(`${w}x${h}`);
    const box = await image.boundingBox();
    expect(box.width).toBeLessThan(w);
    expect(box.width).toBeGreaterThan(200);
    expect(box.width / box.height).toBeCloseTo(w / h, 2);
    expect(await page.evaluate(() => document.documentElement.scrollWidth)).toBe(320);
  }
  const pulse = page.getByRole('figure').filter({ hasText: '맥동 아이콘' }).locator('img');
  await expect(pulse).toHaveCSS('width', '80px');
  await expect(pulse).toHaveCSS('height', '60px');
});

test('storage failure, retry and a second confirmation', async ({ page }) => {
  await page.addInitScript(() => {
    const write = Storage.prototype.setItem;
    Storage.prototype.setItem = function (key, value) {
      Storage.prototype.setItem = write;
      throw new DOMException('Storage unavailable', 'QuotaExceededError');
    };
  });
  await page.goto('/');
  const note = page.getByRole('textbox');
  const save = page.getByRole('button', { name: '저장', exact: true });
  const status = page.getByRole('status');
  await note.fill('첫 번째 메모');
  await save.click();
  await expect(status).toContainText('저장 실패');
  await expect(status.locator('img')).toHaveAttribute('src', 'icons/error.svg');
  await expect(status.locator('img')).toHaveJSProperty('naturalWidth', 24);
  for (const text of ['첫 번째 메모', '수정한 메모']) {
    await note.fill(text);
    await save.click();
    await expect(status).toHaveText('저장 중');
    const check = status.locator('img[src="icons/check.svg"]');
    await check.waitFor();
    const early = await check.screenshot();
    await page.waitForTimeout(550);
    expect((await check.screenshot()).equals(early)).toBe(false);
    await expect(status).toHaveText('저장 완료');
  }
  await page.reload();
  await expect(note).toHaveValue('수정한 메모');
});

for (const reducedMotion of ['no-preference', 'reduce']) {
  test(`keyboard save and reload · ${reducedMotion}`, async ({ page, browserName }) => {
    await page.emulateMedia({ reducedMotion });
    await page.goto('/');
    const note = page.getByRole('textbox', { name: '메모 내용' });
    const save = page.getByRole('button', { name: '저장', exact: true });
    const status = page.getByRole('status');
    const image = status.locator('img');
    await expect(status).toBeEmpty();
    await note.fill('검증용 메모');
    const allControlsTab = browserName === 'webkit' && process.platform === 'darwin' ? 'Alt+Tab' : 'Tab';
    await note.press(allControlsTab);
    await expect(save).toBeFocused();
    const assets = [];
    page.on('request', request => assets.push(new URL(request.url()).pathname));
    await save.press('Enter');
    await expect(status).toHaveText('저장 중');
    await expect(save).toBeDisabled();
    await expect(image).toHaveAttribute('src', 'icons/loader.svg');
    const suffix = reducedMotion === 'reduce' ? '#still' : '';
    await expect(image).toHaveJSProperty('currentSrc', new URL('/icons/loader.svg' + suffix, page.url()).href);
    await expect(image).toHaveJSProperty('naturalWidth', 24);
    await expect(status).toHaveText('저장 완료');
    await expect(image).toHaveAttribute('src', 'icons/check.svg');
    await expect(image).toHaveJSProperty('currentSrc', new URL('/icons/check.svg' + suffix, page.url()).href);
    await expect(image).toHaveJSProperty('naturalWidth', 24);
    await expect(image).toHaveAttribute('alt', '');
    await expect(save).toBeEnabled();
    expect(assets.sort()).toEqual(['/icons/check.svg', '/icons/loader.svg']);
    await page.reload();
    await expect(note).toHaveValue('검증용 메모');
  });

  for (const preset of ['loader', 'check']) {
    test(`external SVG pixels · ${preset} · ${reducedMotion}`, async ({ page, request }) => {
      await page.emulateMedia({ reducedMotion });
      // Paint the static reference in the exact spot where the animated image will go.
      const source = await (await request.get(`/icons/${preset}.svg`)).text();
      const staticSvg = source.replace(/<style>[\s\S]*?<\/style>/, '');
      const staticURL = 'data:image/svg+xml;base64,' + Buffer.from(staticSvg).toString('base64');
      await page.route('**/sample.html', route => route.fulfill({
        contentType: 'text/html',
        body: `<body style="margin:0;background:white"><picture><source media="(prefers-reduced-motion: reduce)"><img width="96" height="96" src="${staticURL}"></picture></body>`,
      }));
      await page.goto('/sample.html');
      const shot = () => page.screenshot({ clip: { x: 0, y: 0, width: 96, height: 96 } });
      const reference = await shot();
      const img = page.locator('img');
      await img.evaluate(async (img, preset) => {
        document.querySelector('source').srcset = `/icons/${preset}.svg#still`;
        img.src = `/icons/${preset}.svg`;
        await img.decode();
      }, preset);
      const early = await shot();
      await page.waitForTimeout(155);
      const middle = await shot();
      if (reducedMotion === 'reduce') {
        expect(early.equals(reference)).toBe(true);
        expect(middle.equals(reference)).toBe(true);
      } else {
        expect(early.equals(middle)).toBe(false);
      }
      await page.waitForTimeout(625);
      const late = await shot();
      await page.waitForTimeout(180);
      const later = await shot();
      if (reducedMotion === 'no-preference' && preset === 'loader') {
        expect(late.equals(later)).toBe(false);
      } else {
        expect(late.equals(reference)).toBe(true);
        expect(later.equals(reference)).toBe(true);
      }
    });
  }
}
