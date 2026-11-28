import { expect, test } from '@playwright/test';

test('20 loader icons · frame intervals', async ({ page, browser }) => {
  test.setTimeout(110_000);
  await page.route('**/frames.html', route => route.fulfill({
    contentType: 'text/html',
    body: '<main></main>',
  }));
  for (const reducedMotion of ['no-preference', 'reduce']) {
    await page.emulateMedia({ reducedMotion });
    await page.goto('/frames.html');
    await page.evaluate(async () => {
      await Promise.all(Array.from({ length: 20 }, async (_, i) => {
        const src = `/icons/loader.svg?instance=${i}`;
        const picture = document.createElement('picture');
        const source = document.createElement('source');
        source.media = '(prefers-reduced-motion: reduce)';
        source.srcset = src + '#still';
        const image = new Image(24, 24);
        picture.append(source, image);
        image.src = src;
        document.querySelector('main').append(picture);
        await image.decode();
      }));
    });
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
