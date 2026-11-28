import { spawn } from 'node:child_process';
import { readFile } from 'node:fs/promises';
import { createServer } from 'node:http';
import { createInterface } from 'node:readline';
import { fileURLToPath } from 'node:url';
import { expect, test } from '@playwright/test';

let web;
let origin;
const duration = 800;
const motions = ['spin', 'pulse', 'rise', 'fall'];
const roundTripPresets = ['loader', 'search', 'lighthouse', 'theater', 'domino-wave'];

test.beforeAll(async () => {
  const svg = await readFile(new URL('../fixtures/figma-icon.svg', import.meta.url), 'utf8');
  const icons = new Map([['/source.svg', svg]]);
  const manifest = fileURLToPath(new URL('../../Cargo.toml', import.meta.url));
  const server = spawn('cargo', ['run', '--quiet', '--locked', '--manifest-path', manifest, '--', 'mcp'],
    { stdio: ['pipe', 'pipe', 'inherit'] });
  const replies = createInterface({ input: server.stdout })[Symbol.asyncIterator]();
  const send = message => server.stdin.write(JSON.stringify({ jsonrpc: '2.0', ...message }) + '\n');
  let nextId = 1;
  async function request(method, params) {
    const id = nextId++;
    send({ id, method, params });
    const { value } = await replies.next();
    const reply = JSON.parse(value);
    expect(reply.id).toBe(id);
    expect(reply.error).toBeUndefined();
    return reply.result;
  }
  async function call(name, args) {
    const result = await request('tools/call', { name, arguments: args });
    expect(result.isError, JSON.stringify(result.content)).toBeFalsy();
    return result;
  }
  try {
    await request('initialize', {
      protocolVersion: '2025-11-25', capabilities: {}, clientInfo: { name: 'browser-tests', version: '1' },
    });
    send({ method: 'notifications/initialized' });
    for (const motion of motions) {
      const result = await call('animate_svg', { svg, motion, duration_ms: duration });
      icons.set(`/${motion}.svg`, result.content[0].text);
    }
    for (const preset of roundTripPresets) {
      const original = await call('generate_icon', { preset });
      const { structuredContent } = await call('get_icon_motion', { preset });
      const edited = await call('edit_icon_motion', structuredContent);
      icons.set(`/${preset}.svg`, original.content[0].text);
      icons.set(`/${preset}-roundtrip.svg`, edited.content[0].text);
    }
    const upload = await call('generate_icon', { preset: 'upload' });
    const shifted = await call('edit_icon_motion', {
      preset: 'upload', duration_ms: 300, playback: 'once', easing: 'linear',
      keyframes: [{ at: 0, transform: 'translateX(0px)' }, { at: 100, transform: 'translateX(4px)' }],
    });
    icons.set('/upload.svg', upload.content[0].text);
    icons.set('/shifted.svg', shifted.content[0].text);
    const domino = await call('generate_icon', { preset: 'domino-wave', duration_ms: 800 });
    const dominoOnce = await call('edit_icon_motion', {
      preset: 'domino-wave', duration_ms: 1600, playback: 'once',
    });
    const ripple = await call('generate_icon', { preset: 'ripple-echo' });
    icons.set('/ripple.svg', ripple.content[0].text);
    icons.set('/domino-800.svg', domino.content[0].text);
    icons.set('/domino-1600.svg', dominoOnce.content[0].text);
  } finally {
    server.stdin.end();
  }
  web = createServer((req, res) => {
    const path = new URL(req.url, origin).pathname;
    if (path === '/') {
      res.writeHead(200, { 'Content-Type': 'text/html' }).end(
        '<body style="margin:0;background:white"><picture><source media="(prefers-reduced-motion:reduce)"><img hidden width="32" height="24"></picture>',
      );
    } else if (icons.has(path)) {
      res.writeHead(200, { 'Content-Type': 'image/svg+xml' }).end(icons.get(path));
    } else {
      res.writeHead(404).end();
    }
  });
  await new Promise(resolve => web.listen(0, '127.0.0.1', resolve));
  origin = `http://127.0.0.1:${web.address().port}`;
});

test.afterAll(async () => {
  if (web) await new Promise(resolve => web.close(resolve));
});

for (const reducedMotion of ['no-preference', 'reduce']) {
  test(`imported SVG pixels · ${reducedMotion}`, async ({ page }) => {
    await page.emulateMedia({ reducedMotion });
    await page.goto(origin);
    const frame = () => page.screenshot({ clip: { x: 0, y: 0, width: 32, height: 24 } });
    const image = page.locator('img');
    const show = name => image.evaluate(async (img, name) => {
      const url = `${name}.svg`;
      document.querySelector('source').srcset = url + '?still#still';
      img.src = url;
      await img.decode();
      img.hidden = false;
    }, name);

    const blank = await frame();
    await show('source');
    const original = await frame();
    expect(original.equals(blank)).toBe(false);
    for (const name of motions) {
      await show(name);
      const early = await frame();
      await page.waitForTimeout(185);
      const middle = await frame();
      if (reducedMotion === 'reduce') {
        expect(early.equals(original), name).toBe(true);
        expect(middle.equals(original), name).toBe(true);
      } else {
        expect(early.equals(middle), name).toBe(false);
        await page.waitForTimeout(duration);
        const late = await frame();
        await page.waitForTimeout(165);
        const later = await frame();
        if (name === 'rise' || name === 'fall') {
          expect(late.equals(original)).toBe(true);
          expect(later.equals(original)).toBe(true);
        } else {
          expect(late.equals(later)).toBe(false);
          await page.emulateMedia({ reducedMotion: 'reduce' });
          await expect(image).toHaveJSProperty('currentSrc', `${origin}/${name}.svg?still#still`);
          await expect.poll(async () => (await frame()).equals(original)).toBe(true);
          await page.emulateMedia({ reducedMotion: 'no-preference' });
          await expect(image).toHaveJSProperty('currentSrc', `${origin}/${name}.svg`);
          await expect.poll(async () => (await frame()).equals(original)).toBe(false);
        }
      }
    }
  });
}

test('MCP recipe round trips preserve the authored poses', async ({ page }) => {
  await page.emulateMedia({ reducedMotion: 'no-preference' });
  await page.goto(origin);
  for (const preset of roundTripPresets) {
    const poses = await page.evaluate(async preset => {
      async function sample(file) {
        const host = document.createElement('div');
        document.body.append(host);
        const shadow = host.attachShadow({ mode: 'open' });
        shadow.innerHTML = await (await fetch(file)).text();
        const parts = [...shadow.querySelectorAll('*')].filter(el => el.getAnimations().length);
        const samples = [];
        for (const progress of [0, 0.23, 0.51, 0.88]) {
          for (const el of parts) {
            const [animation] = el.getAnimations();
            animation.pause();
            animation.currentTime = animation.effect.getTiming().duration * progress;
          }
          samples.push(parts.map(el => {
            const style = getComputedStyle(el);
            return [el.tagName, style.transform, style.transformOrigin, style.opacity];
          }));
        }
        host.remove();
        return samples;
      }
      return [await sample('/' + preset + '.svg'), await sample('/' + preset + '-roundtrip.svg')];
    }, preset);
    expect(poses[0][0].length, preset).toBeGreaterThan(0);
    expect(poses[1], preset).toEqual(poses[0]);
  }
});

test('MCP one-shot edit moves the arrow, leaves its tray still and respects reduced motion', async ({ page }) => {
  await page.emulateMedia({ reducedMotion: 'no-preference' });
  await page.goto(origin);
  const expected = await page.evaluate(async () => {
    const text = await (await fetch('/upload.svg')).text();
    const doc = new DOMParser().parseFromString(text, 'image/svg+xml');
    doc.querySelector('style').remove();
    function imageURL() {
      return URL.createObjectURL(new Blob([new XMLSerializer().serializeToString(doc)], { type: 'image/svg+xml' }));
    }
    const still = imageURL();
    doc.getElementById('still').setAttribute('transform', 'translate(4 0)');
    return { still, shifted: imageURL() };
  });
  const img = page.locator('img');
  const frame = () => page.screenshot({ clip: { x: 0, y: 0, width: 72, height: 72 } });
  async function show(src) {
    await img.evaluate(async (el, src) => {
      el.width = el.height = 72;
      document.querySelector('source').srcset = '/shifted.svg?still#still';
      el.src = src;
      await el.decode();
      el.hidden = false;
    }, src);
  }
  await show(expected.still);
  const staticFrame = await frame();
  await show(expected.shifted);
  const shiftedFrame = await frame();
  expect(shiftedFrame.equals(staticFrame)).toBe(false);
  await show('/shifted.svg');
  await expect.poll(async () => (await frame()).equals(shiftedFrame)).toBe(true);
  await page.waitForTimeout(400);
  expect((await frame()).equals(shiftedFrame)).toBe(true);

  await page.emulateMedia({ reducedMotion: 'reduce' });
  await expect(img).toHaveJSProperty('currentSrc', origin + '/shifted.svg?still#still');
  await expect.poll(async () => (await frame()).equals(staticFrame)).toBe(true);
  await page.emulateMedia({ reducedMotion: 'no-preference' });
  await page.goto(origin + '/shifted.svg#still');
  const targeted = page.locator('path:target');
  await expect(targeted).toHaveCSS('animation-name', 'none');
  await expect(targeted).toHaveCSS('transform', 'none');
});

test('domino tiles keep their stagger at both speeds and respect reduced motion', async ({ page }) => {
  for (const ms of [800, 1600]) {
    const url = `${origin}/domino-${ms}.svg`;
    await page.emulateMedia({ reducedMotion: 'no-preference' });
    await page.goto(url);
    const parts = page.locator('.part');
    const timings = await parts.evaluateAll(elements => elements.map(el => {
      const [animation] = el.getAnimations();
      const { duration, delay, iterations } = animation.effect.getTiming();
      return { duration, delay, once: iterations === 1, phase: Number(el.style.getPropertyValue('--phase')) };
    }));
    expect(new Set(timings.map(t => t.phase)).size).toBeGreaterThan(1);
    for (const timing of timings) {
      expect(timing.duration).toBe(ms);
      expect(timing.delay).toBeCloseTo(timing.phase * ms);
      expect(timing.once).toBe(ms === 1600);
    }
    const differentPoses = await parts.evaluateAll((elements, ms) => {
      const animations = elements.map(el => el.getAnimations()[0]);
      animations.forEach(animation => animation.pause());
      return [0.2, 0.4, 0.6, 0.8].some(progress => {
        animations.forEach(animation => { animation.currentTime = ms * progress; });
        return new Set(elements.map(el => getComputedStyle(el).transform)).size > 1;
      });
    }, ms);
    expect(differentPoses).toBe(true);

    const staticPoses = () => parts.evaluateAll(elements => elements.map(el =>
      [el.getAnimations().length, getComputedStyle(el).transform]));
    await page.emulateMedia({ reducedMotion: 'reduce' });
    const still = await staticPoses();
    expect(still.map(([animationCount]) => animationCount)).toEqual(timings.map(() => 0));
    await page.goto(url + '#still');
    await page.emulateMedia({ reducedMotion: 'no-preference' });
    expect(await staticPoses()).toEqual(still);
    await page.locator('style').evaluate(style => style.remove());
    expect(await staticPoses()).toEqual(still);
  }
});

test('delayed ripples hold their first pose until their turn', async ({ page }) => {
  await page.emulateMedia({ reducedMotion: 'no-preference' });
  await page.goto(origin + '/ripple.svg');
  const poses = await page.locator('.part[style]').evaluateAll(rings => rings.map(ring => {
    const [animation] = ring.getAnimations();
    const { delay } = animation.effect.getTiming();
    animation.pause();
    const poseAt = time => {
      animation.currentTime = time;
      const style = getComputedStyle(ring);
      return [style.opacity, style.transform];
    };
    return [poseAt(0), poseAt(delay), poseAt(delay + 200)];
  }));
  expect(poses.length).toBeGreaterThan(0);
  for (const [waiting, start, moving] of poses) {
    expect(waiting).toEqual(start);
    expect(moving).not.toEqual(start);
  }
});
