<script lang="ts">
  import { onMount } from 'svelte';
  import { invoke } from '@tauri-apps/api/core';
  // If using src/App.svelte instead of SvelteKit, change '$lib/' to './lib/'
  import CodeEditor from '$lib/CodeEditor.svelte';
  import AstNodeTree from '$lib/AstNodeTree.svelte';
  import type { AstNodeDto, ParseResponse, SupportedLanguage } from '$lib/types';

  const SAMPLES: Record<SupportedLanguage, string> = {
    typescript: `function fetchUsers(limit: number) {
  const endpoint = "/api/v1/users";
  return fetch(endpoint).then((res) => res.json());
}`,
    javascript: `const items = [1, 2, 3].map((x) => x * 2);
console.log("Doubled:", items);`,
    rust: `fn greet(name: &str) -> String {
    format!("Hello, {}!", name)
}`,
    python: `def square_all(nums):
    return [n * n for n in nums]`,
  };

  let language = $state<SupportedLanguage>('typescript');
  let code = $state<string>(SAMPLES.typescript);
  let includeUnnamed = $state<boolean>(false);

  let parseResult = $state<ParseResponse | null>(null);
  let parseError = $state<string | null>(null);
  let ipcTimeMs = $state<number>(0);

  let activeNodeId = $state<number | null>(null);
  let selectedRange = $state<{ from: number; to: number } | null>(null);

  let debounceTimer: ReturnType<typeof setTimeout> | undefined;

  async function runParse(source: string, lang: SupportedLanguage, unnamed: boolean) {
    const t0 = performance.now();
    try {
      const res = await invoke<ParseResponse>('parse_snippet', {
        code: source,
        language: lang,
        includeUnnamed: unnamed,
      });
      ipcTimeMs = performance.now() - t0;
      parseResult = res;
      parseError = null;
    } catch (err) {
      parseError = String(err);
    }
  }

  function handleCodeChange(newCode: string) {
    code = newCode;
    clearTimeout(debounceTimer);
    debounceTimer = setTimeout(() => {
      runParse(newCode, language, includeUnnamed);
    }, 50);
  }

  function handleLanguageChange(e: Event) {
    const nextLang = (e.target as HTMLSelectElement).value as SupportedLanguage;
    language = nextLang;
    code = SAMPLES[nextLang];
    activeNodeId = null;
    selectedRange = null;
    runParse(code, nextLang, includeUnnamed);
  }

  function handleToggleUnnamed() {
    runParse(code, language, includeUnnamed);
  }

  // Tree -> CodeMirror selection
  function handleSelectNode(node: AstNodeDto) {
    activeNodeId = node.id;
    selectedRange = { from: node.from, to: node.to };
  }

  // CodeMirror cursor -> Deepest matching AST node
  function findDeepestNode(node: AstNodeDto, offset: number): AstNodeDto | null {
    if (offset < node.from || offset > node.to) return null;
    for (const child of node.children) {
      const match = findDeepestNode(child, offset);
      if (match) return match;
    }
    return node;
  }

  function handleCursorMove(offset: number) {
    if (!parseResult) return;
    const match = findDeepestNode(parseResult.tree, offset);
    if (match) {
      activeNodeId = match.id;
    }
  }

  onMount(() => {
    runParse(code, language, includeUnnamed);
  });
</script>

<main class="workspace">
  <header class="toolbar">
    <div class="brand">
      <strong>ast-grep GUI</strong>
      <span class="subtitle">Prototype v0.1 — Active-Buffer AST Explorer</span>
    </div>

    <div class="controls">
      <label>
        Language:
        <select value={language} onchange={handleLanguageChange}>
          <option value="typescript">TypeScript</option>
          <option value="javascript">JavaScript</option>
          <option value="rust">Rust</option>
          <option value="python">Python</option>
        </select>
      </label>

      <label class="checkbox-label">
        <input type="checkbox" bind:checked={includeUnnamed} onchange={handleToggleUnnamed} />
        Show Anonymous Tokens
      </label>
    </div>

    {#if parseResult}
      <div class="metrics">
        <span>Nodes: <strong>{parseResult.nodeCount}</strong></span>
        <span>Rust Parse: <strong>{parseResult.parseTimeMs.toFixed(2)} ms</strong></span>
        <span>IPC Total: <strong>{ipcTimeMs.toFixed(2)} ms</strong></span>
      </div>
    {/if}
  </header>

  <div class="split-pane">
    <section class="pane editor-pane">
      <div class="pane-header">Source Code (CodeMirror 6)</div>
      <div class="pane-body">
        <CodeEditor
          {code}
          {language}
          {selectedRange}
          onCodeChange={handleCodeChange}
          onCursorMove={handleCursorMove}
        />
      </div>
    </section>

    <section class="pane tree-pane">
      <div class="pane-header">Syntax Tree (ast-grep-core)</div>
      <div class="pane-body tree-scroll">
        {#if parseError}
          <div class="error">{parseError}</div>
        {:else if parseResult}
          <AstNodeTree
            node={parseResult.tree}
            {activeNodeId}
            onSelectNode={handleSelectNode}
          />
        {:else}
          <p class="loading">Parsing...</p>
        {/if}
      </div>
    </section>
  </div>
</main>

<style>
  :global(body) {
    margin: 0;
    background-color: #18181b;
    color: #e4e4e7;
    font-family: system-ui, -apple-system, sans-serif;
  }

  .workspace {
    display: flex;
    flex-direction: column;
    height: 100vh;
    overflow: hidden;
  }

  .toolbar {
    display: flex;
    align-items: center;
    justify-content: space-between;
    padding: 10px 16px;
    background-color: #1f2028;
    border-bottom: 1px solid #2e303e;
    gap: 16px;
    flex-wrap: wrap;
  }

  .brand {
    display: flex;
    align-items: baseline;
    gap: 10px;
  }

  .subtitle {
    font-size: 12px;
    color: #9ca3af;
  }

  .controls {
    display: flex;
    align-items: center;
    gap: 16px;
    font-size: 13px;
  }

  select {
    background: #2a2d3a;
    color: #e4e4e7;
    border: 1px solid #3f4254;
    border-radius: 4px;
    padding: 4px 8px;
  }

  .checkbox-label {
    display: flex;
    align-items: center;
    gap: 6px;
    cursor: pointer;
  }

  .metrics {
    display: flex;
    gap: 14px;
    font-size: 12px;
    color: #a1a1aa;
  }

  .metrics strong {
    color: #6ee7b7;
  }

  .split-pane {
    display: grid;
    grid-template-columns: 1fr 1fr;
    flex: 1;
    min-height: 0;
  }

  .pane {
    display: flex;
    flex-direction: column;
    min-height: 0;
    border-right: 1px solid #2e303e;
  }

  .pane-header {
    padding: 6px 12px;
    font-size: 12px;
    font-weight: 600;
    text-transform: uppercase;
    letter-spacing: 0.05em;
    background: #1a1b23;
    border-bottom: 1px solid #2e303e;
    color: #9ca3af;
  }

  .pane-body {
    flex: 1;
    min-height: 0;
  }

  .tree-scroll {
    overflow: auto;
    padding: 8px;
    background-color: #1e1f29;
  }

  .error {
    color: #f87171;
    padding: 12px;
    font-family: monospace;
  }

  .loading {
    padding: 12px;
    color: #9ca3af;
  }
</style>
