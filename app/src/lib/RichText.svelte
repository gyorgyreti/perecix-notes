<script lang="ts">
  import { onMount, untrack } from 'svelte';
  import { Editor } from '@tiptap/core';
  import { Placeholder } from '@tiptap/extensions';
  import { api } from './api';
  import { t } from './info.svelte';
  import { canon, docOf, extensions, MAX, picture, textOf, tidy, type Rich } from './rich';

  // The formatted text of a complex note. The bar with the buttons is RichBar: where it is depends on the place.
  let {
    text,
    rich,
    size,
    editable = true,
    onChange,
    onBlur,
    onEditor,
  }: { text: string; rich?: unknown; size: number; editable?: boolean; onChange: (text: string, rich: Rich) => void; onBlur?: () => void; onEditor?: (e: Editor) => void } = $props();

  let box: HTMLElement;
  let files: HTMLInputElement;
  let editor: Editor | undefined;
  let mine = '';

  export function focus(atEnd = true) {
    editor?.commands.focus(atEnd ? 'end' : null, { scrollIntoView: false });
  }

  function changed() {
    const doc = tidy(editor!.getJSON());
    const now = canon(doc);
    if (now === mine) return;
    mine = now;
    onChange(textOf(doc), { doc, text: textOf(doc) });
  }

  // What was written elsewhere is taken over; the cursor stays about where it was.
  $effect(() => {
    const doc = docOf(text, rich as Rich | undefined);
    const now = canon(tidy(doc));
    if (!editor || now === untrack(() => mine)) return;
    mine = now;
    const { from, to } = editor.state.selection;
    editor.commands.setContent(doc, { emitUpdate: false });
    const end = editor.state.doc.content.size;
    if (editor.isFocused) editor.commands.setTextSelection({ from: Math.min(from, end), to: Math.min(to, end) });
  });
  $effect(() => editor?.setEditable(editable, false));

  /** Asks for pictures. The window loses the focus meanwhile, and the bar goes away with it, so this is here. */
  export const choose = () => files.click();

  /** The pictures among the files go into the note. */
  export function insert(files: Iterable<File> | null | undefined): boolean {
    const all = [...(files ?? [])].filter((f) => f.type.startsWith('image/'));
    (async () => {
      for (const f of all) {
        const src = await picture(f).catch(() => '');
        if (src && editor && mine.length + src.length < MAX) editor.chain().focus().setImage({ src }).run();
      }
    })();
    return all.length > 0;
  }

  // A link opens with a click; while the note is written, with Ctrl too.
  let written = false;
  function click(e: MouseEvent) {
    const a = (e.target as HTMLElement).closest('a');
    if (!a) return;
    e.preventDefault();
    if (written && !e.ctrlKey && !e.metaKey) return;
    editor?.commands.blur();
    api.openLink(a.getAttribute('href') ?? '');
  }

  onMount(() => {
    const doc = docOf(text, rich as Rich | undefined);
    mine = canon(tidy(doc));
    const e = new Editor({
      element: box,
      extensions: [...extensions, Placeholder.configure({ placeholder: () => t('richPlaceholder') })],
      content: doc,
      editable,
      injectCSS: false,
      editorProps: {
        attributes: { 'aria-label': t('notes'), role: 'textbox', 'aria-multiline': 'true' },
        handlePaste: (_, ev) => !ev.clipboardData?.getData('text/html') && insert(ev.clipboardData?.files),
        // Another program's text may bring pictures of any size with it.
        transformPastedHTML: (html) => (mine.length + html.length < MAX ? html : html.replace(/<img[^>]*>/gi, '')),
      },
      onUpdate: changed,
      onBlur: () => onBlur?.(),
    });
    editor = e;
    onEditor?.(e);
    return () => e.destroy();
  });
</script>

<!-- svelte-ignore a11y_no_static_element_interactions, a11y_click_events_have_key_events -->
<div class="rich" bind:this={box} style="font-size:{size}px" onpointerdowncapture={() => (written = !!editor?.isFocused)} onclick={click}></div>
<input hidden type="file" accept="image/*" multiple bind:this={files} onchange={() => (insert(files.files), (files.value = ''))} />

<style>
  .rich {
    position: relative;
    flex: 1;
    min-height: 0;
    display: flex;
    flex-direction: column;
    overflow: hidden auto;
    scrollbar-width: thin;
    scrollbar-color: color-mix(in srgb, var(--c, #888) 60%, #000) transparent;
  }
  .rich :global(.tiptap) {
    flex: 1 0 auto;
    min-width: 0;
    padding: 4px 12px 10px;
    outline: 0;
    line-height: 1.4;
    overflow-wrap: anywhere;
    white-space: break-spaces;
    font-variant-ligatures: none;
    user-select: text;
    -webkit-user-select: text;
  }
  .rich :global(:is(p, h1, h2, h3, ul, ol, blockquote)) {
    margin: 0;
  }
  .rich :global(.tiptap > * + *) {
    margin-top: 0.35em;
  }
  .rich :global(h1) {
    font-size: 1.7em;
    line-height: 1.2;
  }
  .rich :global(h2) {
    font-size: 1.4em;
    line-height: 1.25;
  }
  .rich :global(h3) {
    font-size: 1.15em;
  }
  .rich :global(:is(h1, h2, h3)) {
    font-weight: 600;
  }
  .rich :global(:is(ul, ol)) {
    padding-left: 1.4em;
  }
  .rich :global(ul[data-type='taskList']) {
    padding-left: 0;
    list-style: none;
  }
  .rich :global(ul[data-type='taskList'] li) {
    display: flex;
    gap: 0.45em;
  }
  .rich :global(ul[data-type='taskList'] li > label) {
    flex: none;
    height: 1.4em;
    display: flex;
    align-items: center;
  }
  .rich :global(ul[data-type='taskList'] li > label input) {
    width: 0.95em;
    height: 0.95em;
    margin: 0;
    accent-color: #4e7364;
  }
  .rich :global(ul[data-type='taskList'] li > div) {
    flex: 1;
    min-width: 0;
  }
  .rich :global(ul[data-type='taskList'] li[data-checked='true'] > div > p) {
    opacity: 0.5;
    text-decoration: line-through;
  }
  .rich :global(blockquote) {
    padding-left: 0.7em;
    border-left: 3px solid rgb(0 0 0 / 0.25);
  }
  .rich :global(:is(code, pre)) {
    font-family: Consolas, Menlo, monospace;
    font-size: 0.9em;
    background: rgb(0 0 0 / 0.07);
    border-radius: 4px;
    padding: 0 0.25em;
  }
  .rich :global(pre) {
    margin: 0;
    padding: 0.4em 0.6em;
    white-space: pre-wrap;
  }
  .rich :global(a) {
    color: #1d4f8f;
    cursor: pointer;
  }
  .rich :global(hr) {
    border: 0;
    border-top: 1.5px solid rgb(0 0 0 / 0.3);
    margin: 0.7em 0;
  }
  .rich :global(img) {
    display: block;
    max-width: 100%;
    height: auto;
    border-radius: 4px;
  }
  .rich :global(:is(img, hr).ProseMirror-selectednode) {
    outline: 2px solid #4e7364;
    outline-offset: 2px;
  }
  /* A wide table is scrolled alone, the note is not. */
  .rich :global(.tableWrapper) {
    overflow-x: auto;
    scrollbar-width: thin;
  }
  .rich :global(table) {
    width: 100%;
    border-collapse: collapse;
  }
  .rich :global(:is(td, th)) {
    position: relative;
    min-width: 4.2em;
    padding: 0.2em 0.5em;
    border: 1px solid rgb(0 0 0 / 0.28);
    background-clip: padding-box;
    text-align: left;
    vertical-align: top;
    font-weight: inherit;
    overflow-wrap: normal;
  }
  .rich :global(th) {
    background: rgb(255 255 255 / 0.4);
    font-weight: 600;
  }
  .rich :global(.selectedCell::after) {
    content: '';
    position: absolute;
    inset: 0;
    background: rgb(40 90 160 / 0.2);
    pointer-events: none;
  }
  .rich :global(.is-editor-empty:first-child::before) {
    content: attr(data-placeholder);
    float: left;
    height: 0;
    pointer-events: none;
    opacity: 0.6;
  }
  .rich :global(.ProseMirror-gapcursor) {
    position: relative;
  }
  .rich :global(.ProseMirror-gapcursor::after) {
    content: '';
    position: absolute;
    top: -2px;
    width: 18px;
    border-top: 1.5px solid #333;
  }
  .rich :global(.ProseMirror-separator) {
    display: none;
  }
</style>
