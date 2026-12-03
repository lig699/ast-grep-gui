<script lang="ts">
  import { onMount } from 'svelte';
  import { basicSetup, EditorView } from 'codemirror';
  import { Compartment, EditorState } from '@codemirror/state';
  import { javascript } from '@codemirror/lang-javascript';
  import { rust } from '@codemirror/lang-rust';
  import { python } from '@codemirror/lang-python';
  import { oneDark } from '@codemirror/theme-one-dark';
  import type { SupportedLanguage } from './types';

  interface Props {
    code: string;
    language: SupportedLanguage;
    selectedRange?: { from: number; to: number } | null;
    onCodeChange?: (newCode: string) => void;
    onCursorMove?: (offset: number) => void;
  }

  let {
    code,
    language,
    selectedRange = null,
    onCodeChange,
    onCursorMove,
  }: Props = $props();

  let editorContainer: HTMLDivElement;
  let view: EditorView | undefined;
  const langCompartment = new Compartment();

  // Prevents feedback loops when the AST tree updates CodeMirror's selection
  let ignoreNextSelectionEvent = false;

  function getLangExtension(lang: SupportedLanguage) {
    switch (lang) {
      case 'typescript':
        return javascript({ typescript: true, jsx: true });
      case 'javascript':
        return javascript({ jsx: true });
      case 'rust':
        return rust();
      case 'python':
        return python();
    }
  }

  onMount(() => {
    const startState = EditorState.create({
      doc: code,
      extensions: [
        basicSetup,
        oneDark,
        langCompartment.of(getLangExtension(language)),
        EditorView.theme({
          '&': { height: '100%', fontSize: '14px' },
          '.cm-scroller': { overflow: 'auto', fontFamily: 'monospace' },
        }),
        EditorView.updateListener.of((update) => {
          if (update.docChanged) {
            onCodeChange?.(update.state.doc.toString());
          }
          if (update.selectionSet) {
            if (ignoreNextSelectionEvent) {
              ignoreNextSelectionEvent = false;
              return;
            }
            const head = update.state.selection.main.head;
            onCursorMove?.(head);
          }
        }),
      ],
    });

    view = new EditorView({
      state: startState,
      parent: editorContainer,
    });

    return () => {
      view?.destroy();
    };
  });

  // Dynamically reconfigure CodeMirror syntax highlighting when language changes
  $effect(() => {
    const currentLang = language;
    if (view) {
      view.dispatch({
        effects: langCompartment.reconfigure(getLangExtension(currentLang)),
      });
    }
  });

  // Update document text if parent swaps sample code
  $effect(() => {
    if (view && code !== view.state.doc.toString()) {
      view.dispatch({
        changes: { from: 0, to: view.state.doc.length, insert: code },
      });
    }
  });

  // Highlight text range when user clicks a node in the AST Tree
  $effect(() => {
    if (view && selectedRange) {
      const docLen = view.state.doc.length;
      const from = Math.min(selectedRange.from, docLen);
      const to = Math.min(selectedRange.to, docLen);

      ignoreNextSelectionEvent = true;
      view.dispatch({
        selection: { anchor: from, head: to },
        effects: EditorView.scrollIntoView(from, { y: 'center' }),
      });
    }
  });
</script>

<div bind:this={editorContainer} class="editor-wrapper"></div>

<style>
  .editor-wrapper {
    width: 100%;
    height: 100%;
    overflow: hidden;
  }
</style>
