<script lang="ts" module>
  /** Its size on a computer: with everything open, and how high its parts are. */
  export const BAR = { w: 508, h: 181, rows: 70, table: 31, panel: 80 };
</script>

<script lang="ts">
  import type { Editor } from '@tiptap/core';
  import { api } from './api';
  import { t } from './info.svelte';
  import { address } from './rich';
  import { acts, tableAt } from './table';

  // The two rows of buttons of a complex note, and a third one while the cursor is in a table: that is on the side away from
  // the note, so the others stay where they are. What has choices opens a panel on the side away from the note, inside the
  // bar's own window: a list of the system would take the cursor from the note.
  let {
    editor,
    size,
    below = false,
    touch = false,
    onImage,
    onHeight,
  }: { editor: Editor; size: number; below?: boolean; touch?: boolean; onImage: () => void; onHeight?: (h: number) => void } = $props();

  type Panel = '' | 'font' | 'size' | 'color' | 'mark' | 'style' | 'table' | 'cell' | 'link';
  type Key = Parameters<typeof t>[0];
  let panel = $state<Panel>('');
  let link = $state('');
  let over = $state([0, 0]);

  // What is on at the cursor.
  let rev = $state(0);
  $effect(() => {
    const seen = () => rev++;
    editor.on('transaction', seen);
    return () => void editor.off('transaction', seen);
  });
  const now = $derived.by(() => {
    void rev;
    const style = editor.getAttributes('textStyle');
    return {
      style,
      font: FONTS.find((f) => f[1] === (style.fontFamily ?? '')) ?? FONTS[0],
      size: SIZES.find((s) => `${s}em` === style.fontSize) ?? 1,
      heading: ([1, 2, 3] as const).find((level) => editor.isActive('heading', { level })) ?? 0,
      table: tableAt(editor),
      href: (editor.getAttributes('link').href as string | undefined) ?? '',
      undo: editor.can().undo(),
      redo: editor.can().redo(),
      is: (name: string | Record<string, unknown>) => editor.isActive(name as string),
    };
  });

  $effect(() => onHeight?.(BAR.rows + (now.table ? BAR.table : 0) + (panel ? BAR.panel : 0)));
  // The panel of something that is not there any more.
  $effect(() => {
    if (now.table ? panel === 'table' : panel === 'cell') panel = '';
  });

  const FONTS: [string, string][] = [
    ['', ''],
    ['Sans', "Inter, 'Segoe UI', Roboto, system-ui, sans-serif"],
    ['Arial', 'Arial, Helvetica, sans-serif'],
    ['Verdana', 'Verdana, Geneva, sans-serif'],
    ['Georgia', 'Georgia, serif'],
    ['Times', "'Times New Roman', Times, serif"],
    ['Courier', "'Courier New', Courier, monospace"],
    ['Comic', "'Comic Sans MS', 'Chalkboard SE', cursive"],
  ];
  const SIZES = [0.7, 0.85, 1, 1.25, 1.5, 2, 2.5, 3];
  const COLORS = ['', '#26282b', '#6b7280', '#b91c1c', '#c2410c', '#a16207', '#15803d', '#0e7490', '#1d4ed8', '#7e22ce', '#be185d'];
  const MARKS = ['', '#fde047', '#fdba74', '#fca5a5', '#f9a8d4', '#d8b4fe', '#93c5fd', '#67e8f9', '#86efac', '#d1d5db', '#ffffff'];
  const HEADS: Key[] = ['styleText', 'styleH1', 'styleH2', 'styleH3'];
  const P = {
    clear: 'M6 5h12M12 5l-3 14M15 15l5 5M20 15l-5 5',
    undo: 'M9 14L4 9l5-5M4 9h10a6 6 0 0 1 0 12h-3',
    redo: 'M15 14l5-5-5-5M20 9H10a6 6 0 0 0 0 12h3',
    left: 'M4 6h16M4 12h10M4 18h13',
    center: 'M4 6h16M7 12h10M5 18h14',
    right: 'M4 6h16M10 12h10M7 18h13',
    bullets: 'M9 6h11M9 12h11M9 18h11M4.5 6h.01M4.5 12h.01M4.5 18h.01',
    numbers: 'M10 6h10M10 12h10M10 18h10M4 5l1.5-1v5M4 14.5c0-2 3-2 3 0 0 1.500-3 2-3 3.500h3',
    checks: 'M11 6h9M11 12h9M11 18h9M4 6l1.300 1.300L8 4.500M4 12l1.300 1.300L8 10.500M4 18l1.300 1.300L8 16.500',
    more: 'M4 6h16M11 12h9M11 18h9M4 10l3.500 3L4 16',
    less: 'M4 6h16M11 12h9M11 18h9M7.500 10L4 13l3.500 3',
    table: 'M4 5h16v14H4zM4 10h16M4 14.500h16M10 10v9M15 10v9',
    image: 'M4 5h16v14H4zM4 16l5-5 4 4 2.500-2.500L20 17M15.500 9h.01',
    link: 'M10 14a4 4 0 0 0 6 .5l3-3a4 4 0 0 0-5.700-5.700L12 7M14 10a4 4 0 0 0-6-.5l-3 3a4 4 0 0 0 5.700 5.700L12 17',
    line: 'M4 12h16',
    rowAbove: 'M4 14h16v6H4zM12 3v7M8.500 6.500h7',
    rowBelow: 'M4 4h16v6H4zM12 14v7M8.500 17.500h7',
    colLeft: 'M14 4h6v16h-6zM6.500 8.500v7M3 12h7',
    colRight: 'M4 4h6v16H4zM17.500 8.500v7M14 12h7',
    rowUp: 'M4 15h16v5H4zM12 11V3M8.500 6.500L12 3l3.500 3.500',
    rowDown: 'M4 4h16v5H4zM12 13v8M8.500 17.500L12 21l3.500-3.500',
    colBack: 'M15 4h5v16h-5zM11 12H3M6.500 8.500L3 12l3.500 3.500',
    colOn: 'M4 4h5v16H4zM13 12h8M17.500 8.500L21 12l-3.500 3.500',
    rowDel: 'M4 4h16v6H4zM9 14.500l6 6M15 14.500l-6 6',
    colDel: 'M4 4h6v16H4zM14.500 9l6 6M20.500 9l-6 6',
    head: 'M4 5h16v14H4zM4 11h16M5 8h14',
    merge: 'M3 5h18v14H3zM6 12h4M8.500 9.500L11 12l-2.500 2.500M18 12h-4M15.500 9.500L13 12l2.500 2.500',
    split: 'M3 5h18v14H3zM12 5v14M8.500 9.500L6 12l2.500 2.500M15.500 9.500L18 12l-2.500 2.500',
    bucket: 'M5 10l7-7 7 7-6.500 6.500h-1zM5.500 10h13M9 6L7 4',
    tableDel: 'M4 7h16M9 7V4h6v3M6 7l1 13h10l1-13M10 11v5M14 11v5',
    down: 'm7 10 5 5 5-5',
  };

  const run = () => editor.chain().focus(null, { scrollIntoView: false });
  const open = (p: Panel) => {
    panel = panel === p ? '' : p;
    if (panel === 'link') link = now.href;
  };
  const chosen = (f: () => void) => {
    f();
    panel = '';
  };
  const list = $derived(now.is('taskList') ? 'taskItem' : 'listItem');

  function setLink() {
    const href = address(link);
    if (!href) return;
    if (editor.state.selection.empty && !now.href) run().insertContent({ type: 'text', text: link.trim(), marks: [{ type: 'link', attrs: { href } }] }).run();
    else run().extendMarkRange('link').setLink({ href }).run();
    panel = '';
  }
  const take = (el: HTMLInputElement) => (el.focus({ preventScroll: true }), el.select());
  // The buttons leave the cursor in the note.
  function hold(e: MouseEvent) {
    if (!(e.target as HTMLElement).closest('input')) e.preventDefault();
    e.stopPropagation();
  }
</script>

{#snippet svg(d: string)}<svg width="17" height="17" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true"><path {d} /></svg>{/snippet}
{#snippet tool(key: Key, on: boolean, act: () => void, d: string, off = false)}
  <button class="i" title={t(key)} aria-label={t(key)} aria-pressed={on} disabled={off} onclick={act}>{@render svg(d)}</button>
{/snippet}
{#snippet letter(key: Key, name: string, act: () => void, css: string, text: string)}
  <button class="i" title={t(key)} aria-label={t(key)} aria-pressed={now.is(name)} onclick={act}><span style={css}>{text}</span></button>
{/snippet}

<!-- svelte-ignore a11y_no_static_element_interactions -->
<div class="bar" class:below class:touch onmousedown={hold} onpointerdown={(e) => e.stopPropagation()}>
  {#if panel}
    <div class="panel" role="group">
      {#if panel === 'font'}
        {#each FONTS as [name, css]}<button class="w" aria-pressed={now.font[1] === css} style="font-family:{css || 'inherit'}" onclick={() => chosen(() => (css ? run().setFontFamily(css) : run().unsetFontFamily()).run())}>{name || t('fontDefault')}</button>{/each}
      {:else if panel === 'size'}
        {#each SIZES as s}<button class="w" aria-pressed={now.size === s} onclick={() => chosen(() => (s === 1 ? run().unsetFontSize() : run().setFontSize(`${s}em`)).run())}>{Math.round(size * s)}</button>{/each}
      {:else if panel === 'color'}
        {#each COLORS as c}<button class="c" title={c ? undefined : t('noColor')} aria-label={c || t('noColor')} aria-pressed={(now.style.color ?? '') === c} onclick={() => chosen(() => (c ? run().setColor(c) : run().unsetColor()).run())}><span style="background:{c || 'none'}">{c ? '' : '×'}</span></button>{/each}
      {:else if panel === 'mark'}
        {#each MARKS as c}<button class="c" title={c ? undefined : t('noColor')} aria-label={c || t('noColor')} aria-pressed={(now.style.backgroundColor ?? '') === c} onclick={() => chosen(() => (c ? run().setBackgroundColor(c) : run().unsetBackgroundColor()).run())}><span style="background:{c || 'none'}">{c ? '' : '×'}</span></button>{/each}
      {:else if panel === 'style'}
        {#each HEADS as key, n}<button class="w" aria-pressed={now.heading === n} style="font-size:{[13, 19, 16, 14][n]}px;{n ? 'font-weight:600' : ''}" onclick={() => chosen(() => (n ? run().setHeading({ level: n as 1 }) : run().setParagraph()).run())}>{t(key)}</button>{/each}
      {:else if panel === 'link'}
        <form onsubmit={(e) => (e.preventDefault(), setLink())}>
          <input use:take bind:value={link} placeholder={t('linkHint')} aria-label={t('linkHint')} spellcheck="false" autocapitalize="none" onkeydown={(e) => e.key === 'Escape' && (e.stopPropagation(), (panel = ''), run().run())} />
          <button class="w" disabled={!address(link)}>{t('linkSet')}</button>
        </form>
        {#if now.href}
          <button class="w" onclick={() => api.openLink(now.href)}>{t('linkOpen')}</button>
          <button class="w" onclick={() => chosen(() => run().extendMarkRange('link').unsetLink().run())}>{t('linkRemove')}</button>
        {/if}
      {:else if panel === 'cell'}
        {#each MARKS as c}<button class="c" title={c ? undefined : t('noColor')} aria-label={c || t('noColor')} aria-pressed={now.table?.color === c} onclick={() => chosen(() => run().setCellAttribute('background', c || null).run())}><span style="background:{c || 'none'}">{c ? '' : '×'}</span></button>{/each}
      {:else}
        <div class="grid" role="group" onpointerleave={() => (over = [0, 0])}>
          {#each [1, 2, 3, 4] as r}
            {#each [1, 2, 3, 4, 5, 6, 7, 8] as c}
              {@const name = t('tableSize').replace('{c}', `${c}`).replace('{r}', `${r}`)}
              <button class:sel={r <= over[1] && c <= over[0]} title={name} aria-label={name} onpointerenter={() => (over = [c, r])} onclick={() => chosen(() => run().insertTable({ rows: r, cols: c, withHeaderRow: r > 1 }).run())}></button>
            {/each}
          {/each}
        </div>
        <span class="of">{over[0] ? `${over[0]} × ${over[1]}` : ''}</span>
      {/if}
    </div>
  {/if}
  <div class="rows" role="toolbar" aria-label={t('format')}>
    <div>
      <button class="s wide" title={t('fontFamily')} aria-expanded={panel === 'font'} onclick={() => open('font')}><span>{now.font[0] || t('fontDefault')}</span>{@render svg(P.down)}</button>
      <button class="s" title={t('fontSize')} aria-label={t('fontSize')} aria-expanded={panel === 'size'} onclick={() => open('size')}><span>{Math.round(size * now.size)}</span>{@render svg(P.down)}</button>
      {@render letter('bold', 'bold', () => run().toggleBold().run(), 'font-weight:700', 'B')}
      {@render letter('italic', 'italic', () => run().toggleItalic().run(), 'font-style:italic;font-family:Georgia,serif', 'I')}
      {@render letter('underline', 'underline', () => run().toggleUnderline().run(), 'text-decoration:underline', 'U')}
      {@render letter('strike', 'strike', () => run().toggleStrike().run(), 'text-decoration:line-through', 'S')}
      <button class="i" title={t('textColor')} aria-label={t('textColor')} aria-expanded={panel === 'color'} onclick={() => open('color')}><span class="ink" style="border-color:{now.style.color ?? '#fff'}">A</span></button>
      <button class="i" title={t('highlight')} aria-label={t('highlight')} aria-expanded={panel === 'mark'} onclick={() => open('mark')}><span class="ink mark" style="background:{now.style.backgroundColor ?? '#fde047'}">A</span></button>
      {@render tool('clearFormat', false, () => run().unsetAllMarks().clearNodes().run(), P.clear)}
      <i></i>
      {@render tool('undoEdit', false, () => run().undo().run(), P.undo, !now.undo)}
      {@render tool('redoEdit', false, () => run().redo().run(), P.redo, !now.redo)}
    </div>
    <div>
      <button class="s wide" title={t('style')} aria-expanded={panel === 'style'} onclick={() => open('style')}><span>{t(HEADS[now.heading])}</span>{@render svg(P.down)}</button>
      {@render tool('alignLeft', !now.is({ textAlign: 'center' }) && !now.is({ textAlign: 'right' }), () => run().unsetTextAlign().run(), P.left)}
      {@render tool('alignCenter', now.is({ textAlign: 'center' }), () => run().setTextAlign('center').run(), P.center)}
      {@render tool('alignRight', now.is({ textAlign: 'right' }), () => run().setTextAlign('right').run(), P.right)}
      <i></i>
      {@render tool('bullets', now.is('bulletList'), () => run().toggleBulletList().run(), P.bullets)}
      {@render tool('numbers', now.is('orderedList'), () => run().toggleOrderedList().run(), P.numbers)}
      {@render tool('checks', now.is('taskList'), () => run().toggleTaskList().run(), P.checks)}
      {@render tool('indentLess', false, () => run().liftListItem(list).run(), P.less, !now.is(list))}
      {@render tool('indentMore', false, () => run().sinkListItem(list).run(), P.more, !now.is(list))}
      <i></i>
      <button class="i" title={t('table')} aria-label={t('table')} aria-pressed={!!now.table} disabled={!!now.table} aria-expanded={panel === 'table'} onclick={() => open('table')}>{@render svg(P.table)}</button>
      {@render tool('image', false, onImage, P.image)}
      <button class="i" title={t('link')} aria-label={t('link')} aria-pressed={!!now.href} aria-expanded={panel === 'link'} onclick={() => open('link')}>{@render svg(P.link)}</button>
      {@render tool('line', false, () => run().setHorizontalRule().run(), P.line)}
    </div>
    {#if now.table}
      {@const can = now.table}
      <div class="table" role="group" aria-label={t('table')}>
        {@render tool('rowAbove', false, () => run().addRowBefore().run(), P.rowAbove, !can.above)}
        {@render tool('rowBelow', false, () => run().addRowAfter().run(), P.rowBelow)}
        {@render tool('colLeft', false, () => run().addColumnBefore().run(), P.colLeft)}
        {@render tool('colRight', false, () => run().addColumnAfter().run(), P.colRight)}
        <i></i>
        {@render tool('rowUp', false, () => run().command(acts.rowUp).run(), P.rowUp, !can.rowUp)}
        {@render tool('rowDown', false, () => run().command(acts.rowDown).run(), P.rowDown, !can.rowDown)}
        {@render tool('colBack', false, () => run().command(acts.colBack).run(), P.colBack, !can.colBack)}
        {@render tool('colOn', false, () => run().command(acts.colOn).run(), P.colOn, !can.colOn)}
        <i></i>
        {@render tool('headRow', can.header, () => run().toggleHeaderRow().run(), P.head)}
        {@render tool('cellMerge', false, () => run().command(acts.merge).run(), P.merge, !can.merge)}
        {@render tool('cellSplit', false, () => run().splitCell().run(), P.split, !can.split)}
        <button class="i" title={t('cellColor')} aria-label={t('cellColor')} aria-expanded={panel === 'cell'} onclick={() => open('cell')}><span class="fill" style="border-color:{can.color || '#fff'}">{@render svg(P.bucket)}</span></button>
        <i></i>
        {@render tool('rowDel', false, () => run().deleteRow().run(), P.rowDel, !can.rowDel)}
        {@render tool('colDel', false, () => run().deleteColumn().run(), P.colDel, !can.colDel)}
        {@render tool('tableDel', false, () => run().deleteTable().run(), P.tableDel)}
      </div>
    {/if}
  </div>
</div>

<style>
  .bar {
    width: 508px;
    max-width: 100%;
    display: flex;
    flex-direction: column;
    gap: 6px;
    cursor: default;
    color: #fff;
    font: 400 13px/1.2 Inter, 'Segoe UI', Roboto, system-ui, sans-serif;
    user-select: none;
    -webkit-user-select: none;
  }
  .below {
    flex-direction: column-reverse;
  }
  .rows,
  .panel {
    border-radius: 10px;
    background: #26282b;
    box-shadow: 0 4px 12px rgb(0 0 0 / 0.3);
    padding: 4px;
  }
  .rows {
    display: flex;
    flex-direction: column;
    gap: 2px;
  }
  .rows > div {
    display: flex;
    align-items: center;
    gap: 1px;
  }
  .rows > .table {
    order: -1;
  }
  .below .rows > .table {
    order: 0;
  }
  .rows i {
    width: 1px;
    height: 18px;
    margin: 0 4px;
    background: rgb(255 255 255 / 0.2);
    flex: none;
  }
  .panel {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: 3px;
    max-height: 74px;
    overflow-y: auto;
    align-self: flex-start;
    max-width: 100%;
  }
  button {
    border: 0;
    background: none;
    color: inherit;
    font: inherit;
    flex: none;
    border-radius: 6px;
    display: inline-flex;
    align-items: center;
    justify-content: center;
    padding: 0;
  }
  button:hover:not(:disabled) {
    background: rgb(255 255 255 / 0.14);
  }
  button[aria-pressed='true'],
  button[aria-expanded='true'] {
    background: rgb(255 255 255 / 0.24);
  }
  /* A press on one that is off would take the cursor from the note; this way the bar gets it. */
  button:disabled {
    pointer-events: none;
    opacity: 0.35;
  }
  button:focus-visible {
    outline: 2px solid #9ec5b5;
    outline-offset: -2px;
  }
  .i {
    width: 30px;
    height: 29px;
    font-size: 15px;
  }
  .s {
    width: 56px;
    height: 27px;
    margin: 0 2px;
    padding: 0 4px 0 8px;
    justify-content: space-between;
    border: 1px solid rgb(255 255 255 / 0.28);
  }
  .s.wide {
    width: 100px;
  }
  .s span {
    line-height: 1.5;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }
  .ink {
    line-height: 16px;
    border-bottom: 3px solid;
    padding: 0 2px;
  }
  .ink.mark {
    border: 0;
    line-height: 19px;
    padding: 0 5px;
    border-radius: 3px;
    color: #26282b;
  }
  .fill {
    display: grid;
    border-bottom: 3px solid;
  }
  .w {
    height: 30px;
    padding: 0 10px;
  }
  .c {
    width: 32px;
    height: 30px;
  }
  .c span {
    width: 20px;
    height: 20px;
    border-radius: 50%;
    border: 1px solid rgb(255 255 255 / 0.45);
    line-height: 18px;
    text-align: center;
  }
  form {
    display: flex;
    gap: 3px;
  }
  form input {
    width: 230px;
    min-width: 0;
    height: 30px;
    padding: 0 9px;
    border: 1px solid rgb(255 255 255 / 0.35);
    border-radius: 6px;
    background: rgb(255 255 255 / 0.1);
    color: #fff;
    font: inherit;
    user-select: text;
    -webkit-user-select: text;
  }
  form input::placeholder {
    color: rgb(255 255 255 / 0.65);
  }
  .grid {
    display: grid;
    grid-template-columns: repeat(8, 22px);
    gap: 2px;
  }
  .grid button {
    height: 14px;
    border-radius: 2px;
    border: 1px solid rgb(255 255 255 / 0.4);
  }
  .grid button.sel,
  .grid button.sel:hover {
    background: #6fa58f;
  }
  .of {
    min-width: 40px;
    padding: 0 6px;
  }
  .touch {
    width: 100%;
  }
  .touch .rows,
  .touch .panel {
    border-radius: 0;
    box-shadow: none;
    align-self: stretch;
  }
  .touch {
    gap: 0;
    background: #26282b;
  }
  .touch .rows > div {
    overflow-x: auto;
    scrollbar-width: none;
  }
  .touch .panel {
    max-height: 132px;
    border-bottom: 1px solid rgb(255 255 255 / 0.18);
  }
  .touch .i,
  .touch .c {
    width: 44px;
    height: 44px;
  }
  .touch .s,
  .touch .w,
  .touch form input {
    height: 40px;
    font-size: 15px;
  }
  .touch form {
    flex: 1 1 100%;
  }
  .touch form input {
    flex: 1;
  }
  .touch .grid {
    grid-template-columns: repeat(8, 36px);
  }
  .touch .grid button {
    height: 28px;
  }
</style>
