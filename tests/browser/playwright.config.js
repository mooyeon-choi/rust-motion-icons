import { defineConfig } from '@playwright/test';

export default defineConfig({
  testDir: '.',
  workers: 1,
  use: { baseURL: 'http://127.0.0.1:4173', viewport: { width: 960, height: 680 } },
  webServer: {
    command: 'python3 -m http.server 4173 --bind 127.0.0.1 --directory ../../examples/leptos-save/dist',
    url: 'http://127.0.0.1:4173',
    timeout: 15000,
  },
  projects: ['chromium', 'firefox', 'webkit'].map(browserName => ({
    name: browserName,
    use: { browserName },
    testMatch: browserName === 'chromium' ? '**/*.spec.js' : ['**/icons.spec.js', '**/imported.spec.js', '**/preview.spec.js'],
  })),
});
