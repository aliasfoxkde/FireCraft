const { test, expect } = require('@playwright/test');
const fs = require('fs');
const path = require('path');
const execFileSync = require('child_process').execFileSync;

const appBundle = path.join(__dirname, '..', 'app', 'dist', 'wasm');
const HOST_RESPONSE_TIMEOUT_MS = 30 * 1000;

const expectedVersion = execFileSync('bash', ['scripts/version.sh'], {
  cwd: path.join(__dirname, '..'),
  encoding: 'utf8',
}).trim();
const expectedAppTree = execFileSync('git', ['rev-parse', 'HEAD:app'], {
  cwd: path.join(__dirname, '..'),
  encoding: 'utf8',
}).trim();

test('Web bundle loads', async ({ page }) => {
  await page.goto('http://localhost:8999/', { waitUntil: 'domcontentloaded', timeout: 60000 });
  const canvas = page.locator('#firecraft-canvas');
  await expect(canvas).toBeAttached();
  await page.waitForTimeout(8000);
});

test('release build metadata matches this source tree', async ({ request }) => {
  const resp = await request.get('http://localhost:8999/BUILD-INFO.txt');
  expect(resp.status()).toBe(200);
  const lines = (await resp.text()).trim().split(/\r?\n/);
  expect(lines).toHaveLength(2);
  expect(lines[0]).toBe(`FireCraft ${expectedVersion}`);
  expect(lines[1]).toMatch(/^source: [0-9a-f]{40}$/);
  const sourceAppTree = execFileSync(
    'git', ['rev-parse', `${lines[1].slice('source: '.length)}:app`],
    { cwd: path.join(__dirname, '..'), encoding: 'utf8' },
  ).trim();
  expect(sourceAppTree).toBe(expectedAppTree);
});

test('release WASM bundle assets are accessible', async ({ request }) => {
  const resp = await request.get('http://localhost:8999/firecraft_bg.wasm');
  expect(resp.status()).toBe(200);
  expect((await resp.body()).byteLength).toBeGreaterThan(0);
});

// Issue #248: the deployed web bundle must answer the WebOS host bridge
// when embedded cross-origin. Two static servers on distinct ports give
// the host page and the iframe distinct origins.
const http = require('http');

const HOST_HTML = `<!doctype html><html><body>
<iframe id="fc" src="http://127.0.0.1:8997/" style="width:800px;height:600px"></iframe>
<script>
  window.__replies = [];
  window.addEventListener("message", (ev) => window.__replies.push(ev.data));
</script>
</body></html>`;

const TYPES = {
  '.html': 'text/html', '.js': 'text/javascript', '.wasm': 'application/wasm',
  '.json': 'application/json', '.png': 'image/png',
};

function serve(root) {
  return http.createServer((req, res) => {
    const rel = req.url === '/' ? 'index.html' : req.url.replace(/^\/+/, '');
    const file = path.join(root, rel);
    if (!file.startsWith(root) || !fs.existsSync(file)) {
      res.writeHead(404); res.end(); return;
    }
    res.writeHead(200, { 'Content-Type': TYPES[path.extname(file)] || 'application/octet-stream' });
    fs.createReadStream(file).pipe(res);
  });
}

test('cross-origin WebOS embed gets ready, openDocument and ping replies', async ({ page, context }) => {
  // The dev wasm bundle is ~70 MB; boot plus the 90 s ready poll needs headroom.
  test.setTimeout(240_000);
  const app = serve(appBundle);
  const host = http.createServer((req, res) => {
    res.writeHead(200, { 'Content-Type': 'text/html' });
    res.end(HOST_HTML);
  });
  const appReady = Promise.withResolvers();
  const hostReady = Promise.withResolvers();
  app.listen(8997, appReady.resolve);
  host.listen(8996, hostReady.resolve);
  await Promise.all([appReady.promise, hostReady.promise]);
  try {
    await page.goto('http://127.0.0.1:8996/', { waitUntil: 'domcontentloaded' });
  // Headless Chromium without a GPU blocks synchronously inside
  // getContext("webgl2") (issue #248 diagnosis, 2026-12-12): the call never
  // returns, so no in-page timeout can fire. Race the synchronous probe from
  // Node on a throwaway page; a wedged probe resolves as 'timeout' and the
  // bridge test skips with a reason instead of failing where the feature is
  // not testable.
  const probePage = await context.newPage();
  const webgl = await Promise.race([
    probePage
      .goto('http://127.0.0.1:8997/', { waitUntil: 'domcontentloaded' })
      .then(() =>
        probePage.evaluate(() => {
          const canvas = document.createElement('canvas');
          return !!canvas.getContext('webgl2');
        }),
      ),
    new Promise((resolve) => setTimeout(() => resolve('timeout'), 8000)),
  ]);
  await probePage.close();
  if (webgl !== true) {
    test.skip(
      true,
      `WebGL2 unavailable in this browser (${webgl}); the WebOS bridge needs a GPU-capable environment`,
    );
  }
    const replies = () =>
      page.evaluate(() =>
        window.__replies.map((r) => ({
          type: r && r.type,
          requestId: r && r.requestId,
          ok: r && r.ok,
          byteLength: r && r.bytes && r.bytes.byteLength,
          signature: r && r.bytes && Array.from(new Uint8Array(r.bytes).slice(0, 8)),
        })),
      );
    // Startup ready notification.
    await expect
      .poll(async () => (await replies()).some((r) => r.type === 'ready'), { timeout: 90000 })
      .toBe(true);
    // Correlated request/reply: a ping sent after ready must answer with
    // its request id (replies carry no `type`; notifications do).
    await page.evaluate(() => {
      document.getElementById('fc').contentWindow.postMessage(
        { source: 'webos-host', requestId: 'req-1', type: 'ping' }, '*');
    });
    await expect
      .poll(async () =>
        (await replies()).some((r) => r.requestId === 'req-1' && r.ok === true),
        { timeout: HOST_RESPONSE_TIMEOUT_MS })
      .toBe(true);
    // openDocument through the bridge.
    await page.evaluate(() => {
      const bytes = new TextEncoder().encode(
        '<svg xmlns="http://www.w3.org/2000/svg" width="10" height="10">' +
        '<rect width="10" height="10" fill="red"/></svg>');
      document.getElementById('fc').contentWindow.postMessage(
        { source: 'webos-host', type: 'openDocument', bytes: bytes.buffer }, '*');
    });
    await expect
      .poll(async () => (await replies()).some((r) => r.type === 'opened'), { timeout: HOST_RESPONSE_TIMEOUT_MS })
      .toBe(true);

    // Exercise a real edit through the canonical host command registry, then
    // save the editable layered document and verify the returned PNG container.
    await page.evaluate(() => {
      document.getElementById('fc').contentWindow.postMessage({
        source: 'webos-host', requestId: 'req-apply', type: 'apply',
        name: 'object.createPath',
        payload: { kind: 'rect', x: 10, y: 10, width: 40, height: 20, page: 0, layer: 0, cell: 0 },
      }, '*');
    });
    await expect
      .poll(async () => (await replies()).some((r) => r.type === 'applied' && r.ok === true), { timeout: HOST_RESPONSE_TIMEOUT_MS })
      .toBe(true);
    await expect
      .poll(async () => (await replies()).some((r) => r.requestId === 'req-apply' && r.ok === true), { timeout: HOST_RESPONSE_TIMEOUT_MS })
      .toBe(true);

    for (const [requestId, name] of [['req-undo', 'edit.undo'], ['req-redo', 'edit.redo']]) {
      await page.evaluate(({ requestId, name }) => {
        document.getElementById('fc').contentWindow.postMessage({
          source: 'webos-host', requestId, type: 'apply', name,
        }, '*');
      }, { requestId, name });
      await expect
        .poll(async () => (await replies()).some((r) => r.requestId === requestId && r.ok === true), { timeout: HOST_RESPONSE_TIMEOUT_MS })
        .toBe(true);
    }

    await page.evaluate(() => {
      document.getElementById('fc').contentWindow.postMessage({
        source: 'webos-host', requestId: 'req-export', type: 'exportDocument',
      }, '*');
    });
    await expect.poll(async () => {
      const reply = (await replies()).find((r) => r.requestId === 'req-export');
      return reply && reply.ok === true && reply.byteLength > 100 &&
        JSON.stringify(reply.signature) === JSON.stringify([137, 80, 78, 71, 13, 10, 26, 10]);
    }, { timeout: HOST_RESPONSE_TIMEOUT_MS }).toBe(true);
  } finally {
    app.close();
    host.close();
  }
});
