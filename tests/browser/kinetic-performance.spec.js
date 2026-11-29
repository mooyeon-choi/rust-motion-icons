import { fileURLToPath } from 'node:url';
import { expect, test } from '@playwright/test';

const collections = {
  original: ['squash-bounce', 'liquid-merge', 'ripple-echo', 'paper-plane-launch',
    'domino-wave', 'ribbon-fold', 'kinetic-equalizer', 'iris-shutter'],
  added: ['newton-cradle', 'yo-yo-return', 'hourglass-turn', 'card-fan',
    'prism-split', 'focus-lock', 'tape-spool', 'conveyor-step'],
};

function grid(names) {
  const tiles = Array.from({ length: 3 }, (_, copy) => names.map(name => {
    const url = `/reference/${name}.svg?instance=${copy}`;
    return `<picture><source media="(prefers-reduced-motion: reduce)" srcset="${url}&amp;still#still">
      <img src="${url}" alt="${name}" width="24" height="24"></picture>`;
  }).join('')).join('');
  return `<!doctype html><style>main{display:grid;grid-template-columns:repeat(8,24px);width:max-content}
    img,picture{display:block}</style><main>${tiles}</main>`;
}

async function show(page, collection) {
  await page.goto('/kinetic-performance.html?' + collection);
  const images = await page.locator('img').evaluateAll(async elements => {
    await Promise.all(elements.map(image => image.decode()));
    return elements.map(image => {
      const { width, height, top, left, right, bottom } = image.getBoundingClientRect();
      return {
        src: image.currentSrc,
        visible: image.naturalWidth > 0 && width === 24 && height === 24
          && top >= 0 && left >= 0 && right <= innerWidth && bottom <= innerHeight,
      };
    });
  });
  expect(new Set(images.map(image => image.src)).size).toBe(24);
  expect(images.every(image => image.visible)).toBe(true);
}

async function measure(page) {
  return page.evaluate(() => new Promise(resolve => {
    requestAnimationFrame(start => {
      let previous = start;
      const intervals = [];
      function sample(now) {
        intervals.push(now - previous);
        previous = now;
        if (now - start < 3000) return requestAnimationFrame(sample);
        intervals.sort((a, b) => a - b);
        resolve({ frames: intervals.length, p95: intervals[Math.ceil(intervals.length * 0.95) - 1] });
      }
      requestAnimationFrame(sample);
    });
  }));
}

test('24 visible motion graphics · original and added frame intervals', async ({ page, browser }) => {
  test.setTimeout(120_000);
  await page.route('**/kinetic-performance.html?*', route => {
    const collection = new URL(route.request().url()).search.slice(1);
    return route.fulfill({ contentType: 'text/html', body: grid(collections[collection]) });
  });
  await page.route('**/reference/*.svg?*', route => {
    const filename = new URL(route.request().url()).pathname.split('/').pop();
    return route.fulfill({ contentType: 'image/svg+xml',
      path: fileURLToPath(new URL('../../references/' + filename, import.meta.url)) });
  });

  for (const [collection, names] of Object.entries(collections)) {
    await page.emulateMedia({ reducedMotion: 'no-preference' });
    await show(page, collection);
    for (const name of names) {
      const tile = page.getByRole('img', { name, exact: true }).first();
      const before = await tile.screenshot();
      await expect.poll(async () => (await tile.screenshot()).equals(before), { message: name }).toBe(false);
    }
    await page.emulateMedia({ reducedMotion: 'reduce' });
    await show(page, collection);
    expect(await page.locator('img').evaluateAll(images => images.every(image => image.currentSrc.endsWith('#still')))).toBe(true);
    const tiles = page.locator('main');
    const still = await tiles.screenshot();
    for (const delay of [260, 430]) {
      await page.waitForTimeout(delay);
      expect((await tiles.screenshot()).equals(still)).toBe(true);
    }
  }

  await page.emulateMedia({ reducedMotion: 'no-preference' });
  const results = { original: [], added: [] };
  for (let run = 0; run < 5; run++) {
    for (const collection of Object.keys(collections)) {
      await show(page, collection);
      await page.waitForTimeout(1000);
      results[collection].push(await measure(page));
    }
  }
  for (const [collection, samples] of Object.entries(results)) {
    const p95 = samples.map(sample => sample.p95).sort((a, b) => a - b);
    const frames = samples.map(sample => sample.frames);
    console.log(`Chromium ${browser.version()} · ${collection} · frames [${frames}] · frame interval p95 ms`,
      `median ${p95[2].toFixed(2)}, range ${p95[0].toFixed(2)}–${p95[4].toFixed(2)}`);
    expect(Math.max(...p95), collection).toBeLessThanOrEqual(20);
  }
});
