import * as monaco from 'monaco-editor/editor/editor.api';
import 'monaco-editor/features/register.all';
import 'monaco-editor/languages/definitions/html/register';
import 'monaco-editor/languages/definitions/css/register';
import 'monaco-editor/languages/definitions/javascript/register';
import 'monaco-editor/languages/definitions/typescript/register';
import 'monaco-editor/languages/definitions/python/register';
import 'monaco-editor/languages/definitions/rust/register';
import 'monaco-editor/languages/definitions/markdown/register';
import 'monaco-editor/languages/definitions/sql/register';
import 'monaco-editor/languages/definitions/yaml/register';
import 'monaco-editor/languages/features/html/register';
import 'monaco-editor/languages/features/css/register';
import 'monaco-editor/languages/features/json/register';
import 'monaco-editor/languages/features/typescript/register';
import EditorWorker from 'monaco-editor/editor/editor.worker?worker';
import JsonWorker from 'monaco-editor/language/json/json.worker?worker';
import CssWorker from 'monaco-editor/language/css/css.worker?worker';
import HtmlWorker from 'monaco-editor/language/html/html.worker?worker';
import TsWorker from 'monaco-editor/language/typescript/ts.worker?worker';
import '../node_modules/monaco-editor/min/vs/editor/editor.main.css';

self.MonacoEnvironment = {
  getWorker(_moduleId, label) {
    if (label === 'json') return new JsonWorker();
    if (label === 'css' || label === 'scss' || label === 'less') return new CssWorker();
    if (label === 'html' || label === 'handlebars' || label === 'razor') return new HtmlWorker();
    if (label === 'typescript' || label === 'javascript') return new TsWorker();
    return new EditorWorker();
  },
};

const snippets = {
  html: [
    { label: 'html5', insertText: '<!doctype html>\n<html lang="en">\n<head>\n  <meta charset="utf-8">\n  <meta name="viewport" content="width=device-width, initial-scale=1">\n  <title>${1:Page title}</title>\n</head>\n<body>\n  $0\n</body>\n</html>', documentation: 'HTML5 document shell' },
    { label: 'section', insertText: '<section class="${1:section}">\n  <h2>${2:Heading}</h2>\n  $0\n</section>', documentation: 'Accessible section with heading' },
  ],
  css: [
    { label: 'flex-center', insertText: 'display: flex;\n  align-items: center;\n  justify-content: center;', documentation: 'Center content with flexbox' },
    { label: 'grid', insertText: 'display: grid;\n  grid-template-columns: repeat(${1:2}, minmax(0, 1fr));\n  gap: ${2:1rem};', documentation: 'Responsive grid starter' },
  ],
  javascript: [
    { label: 'log', insertText: 'console.log(${1:value});', documentation: 'Log a value' },
    { label: 'function', insertText: 'function ${1:name}(${2:args}) {\n  $0\n}', documentation: 'Function declaration' },
  ],
};

for (const [language, items] of Object.entries(snippets)) {
  monaco.languages.registerCompletionItemProvider(language, {
    provideCompletionItems(model, position) {
      const word = model.getWordUntilPosition(position);
      const range = new monaco.Range(position.lineNumber, word.startColumn, position.lineNumber, word.endColumn);
      return { suggestions: items.map((item) => ({
        label: item.label,
        kind: monaco.languages.CompletionItemKind.Snippet,
        insertText: item.insertText,
        insertTextRules: monaco.languages.CompletionItemInsertTextRule.InsertAsSnippet,
        documentation: item.documentation,
        range,
      })) };
    },
  });
}

export async function createEditor(container, state, { onChange }) {
  monaco.editor.setTheme(state.settings.theme);
  const model = monaco.editor.createModel(state.code, state.language, monaco.Uri.parse(`file:///workspace/${encodeURIComponent(state.name)}`));
  const editor = monaco.editor.create(container, {
    model,
    automaticLayout: true,
    minimap: { enabled: false },
    lineNumbers: 'on',
    glyphMargin: true,
    folding: true,
    bracketPairColorization: { enabled: true },
    suggestOnTriggerCharacters: true,
    quickSuggestions: { other: true, comments: false, strings: true },
    tabCompletion: 'on',
    fontSize: state.settings.fontSize,
    tabSize: state.settings.tabSize,
    wordWrap: state.settings.wordWrap ? 'on' : 'off',
    scrollBeyondLastLine: false,
    ariaLabel: 'FireCraft Agentic IDE code editor',
  });
  editor.onDidChangeModelContent(onChange);
  return {
    getValue: () => editor.getValue(),
    setValue: (value) => editor.setValue(value),
    setModelLanguage: (language) => monaco.editor.setModelLanguage(editor.getModel(), language),
    updateOptions: (options) => editor.updateOptions(options),
    layout: () => editor.layout(),
  };
}

export function setTheme(theme) { monaco.editor.setTheme(theme); }
