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

test.beforeAll(async () => {
  const svg = await readFile(new URL('../fixtures/figma-icon.svg', import.meta.url), 'utf8');
  const icons = new Map([['/source.svg', svg]]);
  const manifest = fileURLToPath(new URL('../../Cargo.toml', import.meta.url));
  const server = spawn('cargo', ['run', '--quiet', '--locked', '--manifest-path', manifest, '--', 'mcp'],
    { stdio: ['pipe', 'pipe', 'inherit'] });
  const replies = createInterface({ input: server.stdout })[Symbol.asyncIterator]();
  const send = message => server.stdin.write(JSON.stringify({ jsonrpc: '2.0', ...message }) + '\n');
  async function request(id, method, params) {
    send({ id, method, params });
    const { value } = await replies.next();
    const reply = JSON.parse(value);
    expect(reply.id).toBe(id);
    expect(reply.error).toBeUndefined();
    return reply.result;
  }
  try {
    await request(1, 'initialize', {
      protocolVersion: '2025-11-25', capabilities: {}, clientInfo: { name: 'browser-tests', version: '1' },
    });
    send({ method: 'notifications/initialized' });
    for (const [index, motion] of motions.entries()) {
      const result = await request(index + 2, 'tools/call', {
        name: 'animate_svg', arguments: { svg, motion, duration_ms: duration },
      });
      expect(result.isError, JSON.stringify(result.content)).toBeFalsy();
      icons.set(`/${motion}.svg`, result.content[0].text);
    }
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
