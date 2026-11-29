import { expect, test } from '@playwright/test';

test('20 loader icons · frame intervals', async ({ page, browser }) => {
  test.setTimeout(110_000);
  const pictures = Array.from({ length: 20 }, (_, i) => {
    const src = `/icons/loader.svg?instance=${i}`;
    return `<picture><source media="(prefers-reduced-motion: reduce)" srcset="${src}&amp;still#still">
      <img src="${src}" width="24" height="24" alt=""></picture>`;
  }).join('');
  await page.route('**/frames.html', route => route.fulfill({
    contentType: 'text/html',
    body: `<!doctype html><main>${pictures}</main>`,
  }));
  const loader = await page.request.get('/icons/loader.svg');
  await expect(loader).toBeOK();
  await page.route('**/icons/loader.svg?*', route => route.fulfill({ response: loader }));
  for (const reducedMotion of ['no-preference', 'reduce']) {
    await page.goto('about:blank');
    await page.emulateMedia({ reducedMotion });
    await page.goto('/frames.html');
    const sources = await page.locator('img').evaluateAll(async images => {
      await Promise.all(images.map(image => image.decode()));
      return images.map(image => image.currentSrc);
    });
    expect(new Set(sources).size).toBe(20);
    expect(sources.every(src => src.endsWith('#still') === (reducedMotion === 'reduce'))).toBe(true);
    await page.waitForTimeout(2000);
    const p95 = [];
    for (let run = 0; run < 3; run++) {
      p95.push(await page.evaluate(() => new Promise(resolve => {
        const intervals = [];
        requestAnimationFrame(start => {
          let previous = start;
          function sample(now) {
            intervals.push(now - previous);
            previous = now;
            if (now - start < 10000) {
              requestAnimationFrame(sample);
            } else {
              intervals.sort((a, b) => a - b);
              resolve(intervals[Math.ceil(intervals.length * 0.95) - 1]);
            }
          }
          requestAnimationFrame(sample);
        });
      })));
    }
    console.log(`Chromium ${browser.version()} · ${reducedMotion} · p95 ms`, p95.map(n => n.toFixed(2)));
    expect(Math.max(...p95)).toBeLessThanOrEqual(20);
  }
});
