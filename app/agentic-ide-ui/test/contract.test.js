import assert from 'node:assert/strict';
import { readFile } from 'node:fs/promises';
import test from 'node:test';

const read = (path) => readFile(new URL(path, import.meta.url), 'utf8');

test('IDE extension is opt-in and the editor dependency is pinned locally', async () => {
  const manifest = JSON.parse(await read('../../../extensions/bundled/agentic-ide/firecraft-extension.json'));
  const packageJson = JSON.parse(await read('../package.json'));
  assert.equal(manifest.id, 'core.agentic-ide');
  assert.equal(manifest.bundled, true);
  assert.equal(manifest.default_enabled, false);
  assert.deepEqual(manifest.targets, ['wasm']);
  assert.deepEqual(manifest.capabilities, []);
  assert.match(packageJson.dependencies['monaco-editor'], /^\d+\.\d+\.\d+$/);
  assert.equal(packageJson.dependencies['monaco-editor'], '0.58.0');
});

test('editor exposes line numbers, language completion, autosave, and a sandboxed preview', async () => {
  const editor = await read('../src/editor.js');
  const app = await read('../src/agentic-ide.js');
  const css = await read('../src/agentic-ide.css');
  const html = await read('../index.html');
  assert.match(editor, /lineNumbers:\s*'on'/);
  assert.match(editor, /registerCompletionItemProvider/);
  assert.match(app, /autosaveMinutes:\s*15/);
  assert.match(app, /setInterval\(\(\) =>/);
  assert.match(app, /document\.body\.classList\.toggle\('ide-hidden', !visible\)/);
  assert.match(app, /document\.querySelector\('#firecraft-agentic-ide'\)/);
  assert.doesNotMatch(app, /innerHTML|insertAdjacentHTML/);
  assert.doesNotMatch(app, /script-src 'unsafe-inline'/);
  assert.match(app, /script-src 'nonce-/);
  assert.doesNotMatch(app, /root\.hidden\s*=\s*true/);
  assert.doesNotMatch(css, /#ide-root\s*\{\s*display:\s*none/);
  assert.match(app, /connect-src 'none'/);
  assert.match(html, /http-equiv=/);
  assert.match(html, /<main id="ide-root">/);
  assert.doesNotMatch(editor, /cdn\.jsdelivr\.net|unpkg\.com/);
});

test('preview frame has no same-origin, network, form, or top-navigation grants', async () => {
  const app = await read('../src/agentic-ide.js');
  const html = await read('../index.html');
  assert.match(html, /<iframe id="ide-preview"[^>]+sandbox="allow-scripts"/);
  assert.match(app, /connect-src 'none'/);
  assert.match(app, /script-src 'nonce-/);
  assert.match(app, /style-src 'nonce-/);
  assert.match(app, /DOMPurify\.sanitize/);
  assert.match(app, /FORBID_ATTR: \['src', 'srcset', 'href'/);
  assert.match(app, /FORBID_TAGS: \['meta', 'iframe', 'frame', 'object', 'embed', 'form'\]/);
  assert.match(app, /form-action 'none'/);
  assert.match(app, /object-src 'none'/);
});

test('redistributed Monaco license notices are included with the local bundle', async () => {
  const license = await read('../public/licenses/Monaco-LICENSE.txt');
  const notices = await read('../public/licenses/Monaco-ThirdPartyNotices.txt');
  assert.match(license, /MIT License/);
  assert.match(notices, /TypeScript|Monaco/i);
});

test('WASM host opens and revokes the same-origin IDE frame', async () => {
  const host = await read('../../index.html');
  assert.match(host, /id="firecraft-agentic-ide-frame" title="FireCraft Agentic IDE" hidden/);
  assert.match(host, /firecraft-agentic-ide-open/);
  assert.match(host, /firecraft-agentic-ide-close-request/);
  assert.match(host, /firecraft-agentic-ide-ready/);
  assert.match(host, /event\.source !== ideFrame\?\.contentWindow/);
  assert.match(host, /\.\/ide\/index\.html/);
});
