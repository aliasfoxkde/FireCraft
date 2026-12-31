import './agentic-ide.css';
import DOMPurify from 'dompurify';

const root = document.querySelector('#firecraft-agentic-ide');

const storeKey = 'firecraft:agentic-ide:v1';
const languages = [
  ['plaintext', 'Plain text'],
  ['html', 'HTML'], ['css', 'CSS'], ['javascript', 'JavaScript'], ['typescript', 'TypeScript'],
  ['json', 'JSON'], ['python', 'Python'], ['rust', 'Rust'], ['markdown', 'Markdown'],
  ['sql', 'SQL'], ['yaml', 'YAML'],
];
const languageSelect = root.querySelector('#ide-language');
for (const [id, label] of languages) {
  const option = document.createElement('option');
  option.value = id;
  option.textContent = label;
  languageSelect.append(option);
}

const defaults = {
  version: 1,
  name: 'index.html',
  language: 'html',
  code: '<!doctype html>\n<html>\n<head>\n  <meta charset="utf-8">\n  <title>FireCraft preview</title>\n  <style>body { font: 16px system-ui; margin: 3rem; color: #202531; } .card { padding: 2rem; border-radius: 1rem; background: #f2b14d; }</style>\n</head>\n<body>\n  <main class="card">\n    <h1>Hello from FireCraft</h1>\n    <p>Start editing to build a small web preview.</p>\n  </main>\n</body>\n</html>\n',
  settings: { autosaveMinutes: 15, theme: 'vs-dark', fontSize: 14, tabSize: 2, wordWrap: false },
};

let state = loadState();
let editor = null;
let previewOpen = false;
let saveTimer = null;
let dirty = false;
let editorModule = null;

function loadState() {
  try {
    const saved = JSON.parse(localStorage.getItem(storeKey) || 'null');
    if (saved && saved.version === 1 && typeof saved.code === 'string') {
      const settings = { ...defaults.settings, ...saved.settings };
      settings.autosaveMinutes = Math.max(1, Math.min(120, Number(settings.autosaveMinutes) || 15));
      settings.fontSize = Math.max(12, Math.min(24, Number(settings.fontSize) || 14));
      settings.tabSize = Number(settings.tabSize) === 4 ? 4 : 2;
      settings.theme = settings.theme === 'vs' ? 'vs' : 'vs-dark';
      settings.wordWrap = settings.wordWrap === true;
      return { ...defaults, ...saved, settings };
    }
  } catch (_) {}
  return structuredClone(defaults);
}

function setStatus(message) {
  root.querySelector('#ide-save-state').textContent = message;
}

function saveNow() {
  if (!editor) return;
  const code = editor.getValue();
  if (code.length > 2_000_000) {
    setStatus('Save failed: editor text exceeds the 2 MB local storage limit');
    return;
  }
  state.code = code;
  state.name = root.querySelector('#ide-filename').value.trim() || 'untitled.txt';
  state.language = languageSelect.value;
  try {
    localStorage.setItem(storeKey, JSON.stringify(state));
    dirty = false;
    setStatus(`Saved ${new Date().toLocaleTimeString()}`);
  } catch (_) {
    setStatus('Save failed: browser storage is unavailable or full');
  }
}

function armAutosave() {
  if (saveTimer !== null) clearInterval(saveTimer);
  saveTimer = setInterval(() => {
    if (dirty) saveNow();
  }, state.settings.autosaveMinutes * 60_000);
}

async function ensureEditor() {
  if (editor) return;
  editorModule ||= import('./editor.js');
  const module = await editorModule;
  editor = await module.createEditor(root.querySelector('#ide-editor'), state, {
    onChange: () => { dirty = true; setStatus('Unsaved changes'); },
  });
  languageSelect.value = state.language;
  armAutosave();
}

function setVisible(visible) {
  if (!visible && dirty) saveNow();
  document.body.classList.toggle('ide-hidden', !visible);
  if (visible) void ensureEditor().then(() => editor.layout());
  else if (previewOpen) closePreview();
}

function closePreview() {
  previewOpen = false;
  root.querySelector('#ide-preview').hidden = true;
  root.querySelector('#ide-editor').hidden = false;
}

function showPreview() {
  if (!editor) return;
  const preview = root.querySelector('#ide-preview');
  const code = editor.getValue();
  const language = languageSelect.value;
  const nonce = crypto.randomUUID().replaceAll('-', '');
  const policyContent = `default-src 'none'; script-src 'nonce-${nonce}'; style-src 'nonce-${nonce}'; img-src data: blob:; font-src data:; connect-src 'none'; object-src 'none'; frame-src 'none'; form-action 'none'; base-uri 'none'; navigate-to 'none'`;
  if (language === 'html') {
    const sanitized = DOMPurify.sanitize(code, {
      WHOLE_DOCUMENT: true,
      ADD_TAGS: ['script'],
      FORBID_TAGS: ['meta', 'iframe', 'frame', 'object', 'embed', 'form'],
      FORBID_ATTR: ['src', 'srcset', 'href', 'xlink:href', 'action', 'formaction', 'poster', 'data', 'background'],
    });
    const parsed = new DOMParser().parseFromString(sanitized, 'text/html');
    for (const script of parsed.querySelectorAll('script')) {
      if (script.hasAttribute('src')) script.remove();
      else script.setAttribute('nonce', nonce);
    }
    for (const style of parsed.querySelectorAll('style')) style.setAttribute('nonce', nonce);
    const policy = parsed.createElement('meta');
    policy.httpEquiv = 'Content-Security-Policy';
    policy.content = policyContent;
    parsed.head.prepend(policy);
    const charset = parsed.createElement('meta');
    charset.setAttribute('charset', 'utf-8');
    parsed.head.prepend(charset);
    preview.srcdoc = `<!doctype html>${parsed.documentElement.outerHTML}`;
  }
  else if (language === 'css') preview.srcdoc = `<!doctype html><head><meta http-equiv="Content-Security-Policy" content="${policyContent}"></head><style nonce="${nonce}">${code}</style><main><h1>CSS preview</h1><p>Use CSS to style this sample content.</p><button>Button</button></main>`;
  else if (language === 'javascript') {
    const safeScript = code.replace(/<\/script/gi, '<\\/script');
    preview.srcdoc = `<!doctype html><head><meta http-equiv="Content-Security-Policy" content="${policyContent}"></head><main id="app">JavaScript preview</main><script nonce="${nonce}">${safeScript}<\/script>`;
  } else if (language === 'typescript') {
    preview.srcdoc = `<!doctype html><head><meta http-equiv="Content-Security-Policy" content="${policyContent}"></head><main><h1>TypeScript preview</h1><p>Preview currently runs JavaScript. Use the editor completion and syntax support here, or switch to JavaScript to run this preview.</p></main>`;
  } else {
    preview.srcdoc = `<!doctype html><head><meta http-equiv="Content-Security-Policy" content="${policyContent}"></head><main><h1>Preview is available for HTML, CSS, JavaScript, and TypeScript.</h1></main>`;
  }
  root.querySelector('#ide-editor').hidden = true;
  preview.hidden = false;
  previewOpen = true;
}

function applySettings() {
  state.settings.autosaveMinutes = Math.max(1, Math.min(120, Number(root.querySelector('#ide-autosave').value) || 15));
  state.settings.theme = root.querySelector('#ide-theme').value;
  state.settings.fontSize = Math.max(12, Math.min(24, Number(root.querySelector('#ide-font-size').value) || 14));
  state.settings.tabSize = Number(root.querySelector('#ide-tab-size').value) === 4 ? 4 : 2;
  state.settings.wordWrap = root.querySelector('#ide-word-wrap').checked;
  if (editor) editor.updateOptions({ fontSize: state.settings.fontSize, tabSize: state.settings.tabSize, wordWrap: state.settings.wordWrap });
  if (editorModule && editor) void editorModule.then((module) => module.setTheme(state.settings.theme));
  armAutosave();
  dirty = true;
  saveNow();
}

root.addEventListener('click', async (event) => {
  const action = event.target.closest('[data-action]')?.dataset.action;
  if (!action) return;
  await ensureEditor();
  if (action === 'close') setVisible(false);
  if (action === 'save') saveNow();
  if (action === 'preview') previewOpen ? closePreview() : showPreview();
  if (action === 'settings') {
    root.querySelector('#ide-autosave').value = state.settings.autosaveMinutes;
    root.querySelector('#ide-theme').value = state.settings.theme;
    root.querySelector('#ide-font-size').value = state.settings.fontSize;
    root.querySelector('#ide-tab-size').value = state.settings.tabSize;
    root.querySelector('#ide-word-wrap').checked = state.settings.wordWrap;
    root.querySelector('#ide-settings').showModal();
  }
  if (action === 'new') {
    if (dirty) saveNow();
    state.name = 'untitled.html'; state.language = 'html'; state.code = '';
    root.querySelector('#ide-filename').value = state.name;
    languageSelect.value = state.language;
    editor.setValue(''); closePreview(); dirty = true; setStatus('New file');
  }
  if (action === 'open') {
    if (dirty) saveNow();
    root.querySelector('#ide-file-input').click();
  }
});

root.querySelector('#ide-apply-settings').addEventListener('click', applySettings);
root.querySelector('#ide-file-input').addEventListener('change', async (event) => {
  const file = event.target.files?.[0];
  if (!file) return;
  if (file.size > 2_000_000) { setStatus('Open failed: file exceeds the 2 MiB editor limit'); return; }
  state.code = await file.text();
  state.name = file.name.slice(0, 120);
  const ext = state.name.split('.').pop()?.toLowerCase();
  state.language = ({ html: 'html', htm: 'html', css: 'css', js: 'javascript', mjs: 'javascript', ts: 'typescript', json: 'json', py: 'python', rs: 'rust', md: 'markdown', sql: 'sql', yml: 'yaml', yaml: 'yaml' })[ext] || 'plaintext';
  root.querySelector('#ide-filename').value = state.name;
  languageSelect.value = state.language;
  editor.setValue(state.code); editor.setModelLanguage(state.language); closePreview(); dirty = true;
  setStatus(`Opened ${state.name}`);
});

languageSelect.addEventListener('change', () => {
  if (!editor) return;
  editor.setModelLanguage(languageSelect.value);
  dirty = true;
  setStatus('Language changed');
});
root.querySelector('#ide-filename').addEventListener('input', () => {
  dirty = true;
  setStatus('Unsaved changes');
});

root.addEventListener('keydown', (event) => {
  if ((event.ctrlKey || event.metaKey) && event.key.toLowerCase() === 's') { event.preventDefault(); saveNow(); }
  if (event.key === 'Escape' && root.querySelector('#ide-settings').open) root.querySelector('#ide-settings').close();
  else if (event.key === 'Escape') {
    setVisible(false);
    parent.postMessage({ type: 'firecraft-agentic-ide-close' }, location.origin);
  }
});

root.querySelector('[data-action="close"]').addEventListener('click', () => {
  parent.postMessage({ type: 'firecraft-agentic-ide-close' }, location.origin);
});
document.body.classList.add('ide-hidden');
window.addEventListener('message', (event) => {
  if (event.source !== parent || event.origin !== location.origin) return;
  if (event.data?.type === 'firecraft-agentic-ide-open') setVisible(true);
  if (event.data?.type === 'firecraft-agentic-ide-close-request') {
    setVisible(false);
    parent.postMessage({ type: 'firecraft-agentic-ide-close' }, location.origin);
  }
});
window.addEventListener('pagehide', saveNow);
window.addEventListener('beforeunload', saveNow);
parent.postMessage({ type: 'firecraft-agentic-ide-ready' }, location.origin);
