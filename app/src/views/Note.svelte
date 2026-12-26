<script lang="ts">
  import { onMount, tick } from 'svelte';
  import type { Editor } from '@tiptap/core';
  import { api, on, type BarPlace, type Kind, type Note, type Remind } from '../lib/api';
  import { app, t } from '../lib/info.svelte';
  import Chooser from '../lib/Chooser.svelte';
  import List from '../lib/List.svelte';
  import Reminder from '../lib/Reminder.svelte';
  import When from '../lib/When.svelte';
  import { parseList } from '../lib/list';

  let { id }: { id: string } = $props();

  const CURL = 18;
  const FOLDED = 40;
  let note = $state<Note | null>(null);
  let text = $state('');
  let editing = $state(false);
  let asking = $state<'' | 'hide' | 'delete'>('');
  let finishing = $state(false);
  let hole = $state<{ x: number; y: number; r: number } | null>(null);
  let area = $state<HTMLTextAreaElement>();
  let list = $state<List>();
  // A complex note: its formatted text, the editor, and the bar beside the paper.
  let complex = $state.raw<typeof import('../lib/complex')>();
  let rich = $state.raw<unknown>();
  let richText = $state<{ focus: (atEnd?: boolean) => void; choose: () => void }>();
  let editor = $state.raw<Editor>();
  let bar = $state<BarPlace | null>(null);
  let panel = $state(false);
  // Standard was chosen from the types, or the reminder is being set.
  let standard = $state(false);
  let setting = $state(false);
  // While resizing and rotating, the note follows the mouse at once, the stored value changes only at the end.
  let live = $state<{ w: number; h: number; rotation: number } | null>(null);

  const box = $derived(live ?? note ?? { w: 260, h: 240, rotation: 0 });
  const flat = $derived(!!note?.folded && !note.due);
  const high = $derived(flat ? FOLDED : box.h);
  const isList = $derived(note?.kind === 'list');
  const isRich = $derived(note?.kind === 'rich');
  const load = async () => (complex ??= await import('../lib/complex'));
  $effect(() => void (isRich && load()));
  // The window keeps room for the bar all the time, see set_bar.
  const place = $derived(isRich && complex && note && !flat ? [note.x, note.y, note.w, note.h, note.rotation].join() : '');
  const open = $derived(!complex || !editing ? 0 : panel ? complex.BAR.h : complex.BAR.closed);
  $effect(() => {
    if (!complex || live) return;
    if (place) api.bar(id, [complex.BAR.w, complex.BAR.h], open).then((b) => (bar = b));
    else if (bar) api.bar(id, null, 0).then(() => (bar = null));
  });
  const choosing = $derived(!!note && !note.kind && !note.remind && !standard && !setting && !text.trim());
  const reminding = $derived(!!note && (note.due || setting || (note.kind === 'time' && !note.remind)));
  const first = $derived(isList ? parseList(text) : null);
  const line = $derived(first ? first.title || first.items[0]?.text || '' : (text.split('\n').find((l) => l.trim()) ?? ''));
  // When it is folded or unfolded, the window follows a moment later: until then the header is held where it was.
  let [seenW, seenH] = $state([0, 0]);
  const shift = $derived.by(() => {
    const a = (box.rotation * Math.PI) / 180;
    const room = (h: number) => Math.abs(box.w * Math.sin(a)) + Math.abs(h * Math.cos(a)) + 60;
    const wide = (h: number) => Math.abs(box.w * Math.cos(a)) + Math.abs(h * Math.sin(a)) + 60;
    const off = (h: number) => Math.abs(seenH - room(h)) + Math.abs(seenW - wide(h));
    const d = live || !seenH || off(high) <= off(flat ? box.h : FOLDED) ? 0 : ((flat ? 1 : -1) * (FOLDED - box.h)) / 2;
    return { x: -d * Math.sin(a), y: d * Math.cos(a) };
  });
  const tip = (k: Parameters<typeof t>[0]) => (app.info.settings.tooltips ? t(k) : undefined);
  const paper = $derived(`M0 0H${box.w}V${box.h - CURL}Q${box.w - CURL * 0.35} ${box.h - CURL * 0.35} ${box.w - CURL} ${box.h}H0Z`);
  const curl = $derived(
    `M${box.w} ${box.h - CURL}Q${box.w - CURL * 0.35} ${box.h - CURL * 0.35} ${box.w - CURL} ${box.h}Q${box.w - CURL * 0.85} ${box.h - CURL * 0.85} ${box.w} ${box.h - CURL}Z`,
  );
  // The shadow always falls down and right on the screen, however the paper stands.
  const shadow = $derived.by(() => {
    const a = (-box.rotation * Math.PI) / 180;
    return { x: 3 * Math.cos(a) - 7 * Math.sin(a), y: 3 * Math.sin(a) + 7 * Math.cos(a) };
  });
  const size = $derived(Math.round((((note?.font_size ?? 12) * 96) / 72) * (note?.due ? 1.25 : 1)));
  const mask = $derived(hole ? `radial-gradient(circle ${hole.r}px at ${hole.x}px ${hole.y}px, transparent 55%, #000 100%)` : 'none');

  // --- text: saved at short pauses while typing ---
  let timer: ReturnType<typeof setTimeout> | undefined;
  let unsaved = false;
  function typed() {
    unsaved = true;
    clearTimeout(timer);
    timer = setTimeout(save, 300);
  }
  async function save() {
    clearTimeout(timer);
    if (!unsaved) return;
    const [sent, look] = [text, rich];
    await api.update(id, isRich ? { text: sent, rich: look } : { text: sent });
    if (text === sent && rich === look) unsaved = false;
  }

  function receive(n: Note) {
    if (n.due && !note?.due) setting = false;
    note = n;
    if (unsaved) return;
    rich = n.rich;
    if (n.text === text) return;
    // It was written on another computer or in the main window: the cursor stays in its place.
    const at = area?.selectionStart ?? 0;
    text = n.text;
    if (editing) tick().then(() => area?.setSelectionRange(Math.min(at, n.text.length), Math.min(at, n.text.length)));
  }

  function edit(atEnd = true) {
    moving = false;
    editing = true;
    if (isList) return list?.focus();
    if (isRich) return richText?.focus(atEnd);
    area?.focus({ preventScroll: true });
    if (atEnd) area?.setSelectionRange(text.length, text.length);
  }
  function stopEdit() {
    editing = false;
    (document.activeElement as HTMLElement | null)?.blur();
    getSelection()?.removeAllRanges();
    save();
  }

  // --- mouse: moves when dragged, can be edited after a click ---
  let press: { x: number; y: number; onText: boolean } | null = null;
  // While the note is moved by its text, the text may ask for the cursor again.
  let moving = false;
  function down(e: PointerEvent) {
    moving = false;
    if (e.button !== 0 || asking || finishing) return;
    const el = e.target as HTMLElement;
    if (el.closest('.form')) return;
    const onText = !!el.closest('textarea, .tiptap');
    if (onText && editing) return; // text selection
    press = { x: e.screenX, y: e.screenY, onText };
  }
  function move(e: PointerEvent) {
    if (!press || Math.abs(e.screenX - press.x) + Math.abs(e.screenY - press.y) <= 4) return;
    press = null;
    moving = !editing;
    if (editing) save();
    else stopEdit();
    api.drag(id);
  }
  function up(e: PointerEvent) {
    if (!press) return;
    const p = press;
    press = null;
    if (flat || (e.target as HTMLElement).closest('button, input, select, a, .form, .kinds')) return;
    // When the text is clicked, the browser has already put the cursor to the place of the click.
    if (!editing) edit(!p.onText);
  }

  // --- resizing with the folded corner ---
  let grab: { x: number; y: number; w: number; h: number } | null = null;
  let frame = 0;
  function sendLayout() {
    if (frame) return;
    frame = requestAnimationFrame(() => {
      frame = 0;
      if (live) api.layout(id, live.w, live.h, live.rotation, false);
    });
  }
  async function commitLayout() {
    if (!live || !note) return;
    cancelAnimationFrame(frame);
    frame = 0;
    const l = $state.snapshot(live)!;
    await api.layout(id, l.w, l.h, l.rotation, true);
    Object.assign(note, l);
    live = null;
  }
  function gripDown(e: PointerEvent) {
    if (e.button !== 0) return;
    e.stopPropagation();
    e.preventDefault();
    (e.currentTarget as HTMLElement).setPointerCapture(e.pointerId);
    grab = { x: e.screenX, y: e.screenY, w: box.w, h: box.h };
  }
  function gripMove(e: PointerEvent) {
    if (!grab) return;
    const a = (-box.rotation * Math.PI) / 180;
    const [dx, dy] = [e.screenX - grab.x, e.screenY - grab.y];
    const w = grab.w + dx * Math.cos(a) - dy * Math.sin(a);
    const h = grab.h + dx * Math.sin(a) + dy * Math.cos(a);
    live = { w: Math.round(Math.min(2000, Math.max(150, w))), h: Math.round(Math.min(2000, Math.max(100, h))), rotation: box.rotation };
    sendLayout();
  }
  function gripUp() {
    if (!grab) return;
    grab = null;
    commitLayout();
  }

  // --- rotating by scrolling on the header (finer with Shift) ---
  let wheelTimer: ReturnType<typeof setTimeout> | undefined;
  function wheel(e: WheelEvent) {
    e.preventDefault();
    const d = e.deltaY || e.deltaX;
    if (!d) return;
    const r = box.rotation + (e.shiftKey ? 0.5 : 2) * (d < 0 ? 1 : -1);
    live = { w: box.w, h: box.h, rotation: Math.round((((r + 540) % 360) - 180) * 10) / 10 };
    sendLayout();
    clearTimeout(wheelTimer);
    wheelTimer = setTimeout(commitLayout, 400);
  }
  // Svelte adds scroll listeners as passive ones, where the default action can't be turned off.
  function rotatable(el: HTMLElement) {
    el.addEventListener('wheel', wheel, { passive: false });
  }

  // --- buttons ---
  async function finish() {
    stopEdit();
    // Only this time of it is done, the note stays.
    if (note?.due && note.remind?.repeat) return api.finish(id);
    finishing = true;
    const calm = matchMedia('(prefers-reduced-motion: reduce)').matches;
    await new Promise((r) => setTimeout(r, calm ? 500 : 1450));
    await api.finish(id);
    finishing = false;
  }
  async function pick(kind: Kind) {
    if (!kind) standard = true;
    else await api.update(id, { kind });
    if (kind === 'rich') await load();
    if (note) note.kind = kind;
    await tick();
    edit();
  }
  async function remind(r: Remind | null) {
    setting = false;
    await save();
    await api.update(id, { remind: r });
  }
  function fold(e: MouseEvent) {
    if (!note || note.due || (e.target as HTMLElement).closest('button')) return;
    stopEdit();
    setting = false;
    api.update(id, { folded: !note.folded });
  }
  function ask(what: 'hide' | 'delete') {
    stopEdit();
    asking = what;
  }
  /** The × button: there is no reason to keep an empty note, it is deleted for good without asking. */
  function dismiss() {
    if (text.trim()) return ask('hide');
    clearTimeout(timer);
    unsaved = false;
    api.remove(id);
  }
  async function confirm() {
    const what = asking;
    asking = '';
    await save();
    if (what === 'delete') api.remove(id);
    else api.update(id, { visible: false });
  }
  async function menu(e: MouseEvent) {
    if (editing && (e.target as HTMLElement).closest('textarea, input, .tiptap')) return; // the text field's own menu
    await save();
    api.menu(id);
  }

  onMount(() => {
    const off = on({
      note: receive,
      edit: () => edit(),
      hole: (h) => (hole = h),
      'ask-delete': () => ask('delete'),
      'ask-remind': async () => {
        if (note?.due) return;
        if (note?.folded) await api.update(id, { folded: false });
        setting = true;
      },
    });
    api.note(id).then(async (n) => {
      if (!n) return;
      receive(n);
      if (n.kind === 'rich') await load();
      await tick();
      api.ready(id);
    });
    return off;
  });
</script>

<svelte:window
  bind:innerWidth={seenW}
  bind:innerHeight={seenH}
  onblur={() => (editing ? stopEdit() : save())}
  onpointermove={move}
  onpointerup={up}
  onkeydown={(e) => {
    if (e.key !== 'Escape') return;
    if (asking) asking = '';
    else if (editing) stopEdit();
    else setting = false;
  }}
/>

{#if note}
  <div class="stage" style:mask-image={mask}>
    <!-- svelte-ignore a11y_no_static_element_interactions -->
    <div
      class="paper"
      class:editing
      class:finishing
      class:flat
      class:due={note.due}
      style="width:{box.w}px;height:{high}px;transform:translate(-50%,-50%) translate({shift.x}px,{shift.y}px) rotate({box.rotation}deg);opacity:{note.opacity};--c:{note.color}"
      onpointerdown={down}
      onmousedown={(e) => e.button !== 0 && !editing && e.preventDefault()}
      oncontextmenu={menu}
    >
      <svg class="sheet" width={box.w} height={high} style="filter:drop-shadow({shadow.x}px {shadow.y}px 7px rgb(0 0 0 / .34))" aria-hidden="true">
        <defs>
          <linearGradient id="g" x2="0" y2="1"><stop offset=".72" stop-color="#000" stop-opacity="0" /><stop offset="1" stop-color="#000" stop-opacity=".07" /></linearGradient>
          <linearGradient id="k" x2="1" y2="1"><stop stop-color="#000" stop-opacity=".16" /><stop offset="1" stop-color="#fff" stop-opacity=".35" /></linearGradient>
        </defs>
        {#if flat}
          <rect width={box.w} height={high} class="fill" />
        {:else}
          <path d={paper} class="fill" /><path d={paper} fill="url(#g)" />
          <path d={curl} fill="rgb(0 0 0 / .17)" transform="translate(-1.5 -1.5)" />
          <path d={curl} class="fill" /><path d={curl} fill="url(#k)" />
        {/if}
      </svg>
      <!-- svelte-ignore a11y_no_static_element_interactions -->
      <header title={tip('tipHeader')} use:rotatable ondblclick={fold}>
        {#if flat}
          <span class="line">{line || t('newNote')}</span>
          {#if first?.items.length}<small>{t('listDone').replace('{n}', String(first.items.filter((i) => i.done).length)).replace('{all}', String(first.items.length))}</small>{/if}
          <When {note} />
        {:else}
          <When {note} onClick={note.due ? undefined : () => (setting = !setting)} />
          <span></span>
        {/if}
        {#if !editing}
          <button class="b" title={tip('tipDone')} aria-label={t('markDone')} onclick={finish}><svg viewBox="0 0 12 12"><path d="m1.5 6.5 3 3 6-7" /></svg></button>
        {/if}
        {#if !note.due}
          <button class="b" title={tip('tipHide')} aria-label={t('hide')} onclick={dismiss}><svg viewBox="0 0 12 12"><path d="m2 2 8 8M10 2l-8 8" /></svg></button>
        {/if}
      </header>
      {#if !flat}
        {#if isList}
          <!-- svelte-ignore a11y_no_static_element_interactions -->
          <div class="body" onfocusin={() => !press && (editing = true)}>
            <List bind:this={list} {text} {size} rotation={box.rotation} onChange={(s) => ((text = s), typed())} onBlur={save} />
          </div>
        {:else if isRich}
          {#if complex}
            <!-- svelte-ignore a11y_no_static_element_interactions -->
            <div class="body" onfocusin={() => (moving ? stopEdit() : !press && (editing = true))}>
              <complex.RichText bind:this={richText} {text} {rich} {size} onChange={(s, r) => ((text = s), (rich = r), typed())} onBlur={save} onEditor={(e) => (editor = e)} />
            </div>
          {/if}
        {:else}
          <textarea
            bind:this={area}
            bind:value={text}
            oninput={typed}
            onfocus={() => !press && (editing = true)}
            placeholder={t(note.kind === 'time' ? 'timePlaceholder' : 'placeholder')}
            aria-label={t('notes')}
            spellcheck={editing}
            style="font-size:{size}px"
          ></textarea>
        {/if}
        {#if choosing}
          <Chooser onPick={pick} />
        {:else if reminding}
          {#key note.due}
            <div class="foot"><Reminder {note} onSet={remind} onDone={finish} onClose={setting ? () => (setting = false) : undefined} /></div>
          {/key}
        {/if}
        <!-- svelte-ignore a11y_no_static_element_interactions -->
        <div class="grip" title={tip('tipResize')} onpointerdown={gripDown} onpointermove={gripMove} onpointerup={gripUp} onlostpointercapture={gripUp}></div>
      {/if}
      {#if asking}
        <div class="ask" role="alertdialog" aria-label={t(asking === 'delete' ? 'askDelete' : 'askHide')}>
          <p>{t(asking === 'delete' ? 'askDelete' : 'askHide')}</p>
          <div>
            <button onclick={() => (asking = '')}>{t('cancel')}</button>
            <button class="yes" class:danger={asking === 'delete'} onclick={confirm}>{t(asking === 'delete' ? 'remove' : 'hide')}</button>
          </div>
        </div>
      {/if}
      {#if finishing}
        <svg class="tick" viewBox="0 0 100 100" aria-hidden="true"><path d="m22 53 20 20 37-44" pathLength="1" /></svg>
      {/if}
    </div>
    {#if complex && isRich && !flat && editing && bar && editor}
      <div class="tools" class:below={bar.below} style="left:calc(50% + {bar.x}px);top:calc(50% + {bar.y}px);height:{complex.BAR.h}px">
        <complex.RichBar {editor} size={note.font_size} below={bar.below} onImage={() => richText?.choose()} onPanel={(on) => (panel = on)} />
      </div>
    {/if}
  </div>
{/if}

<style>
  :global(html:has(body[data-view='note'])),
  :global(body[data-view='note']) {
    background: transparent;
    overflow: hidden;
    user-select: none;
    -webkit-user-select: none;
  }
  .stage {
    position: fixed;
    inset: 0;
  }
  .paper {
    position: absolute;
    left: 50%;
    top: 50%;
    color: #333;
    cursor: move;
    display: flex;
    flex-direction: column;
    /* The paper's fainter lines are made from its own colour. */
    --ink: color-mix(in srgb, var(--c) 45%, #000);
    --hand: 'Segoe Print', Noteworthy, 'Chalkboard SE', 'Comic Sans MS', 'Segoe UI', cursive, sans-serif;
  }
  .sheet {
    position: absolute;
    inset: 0;
    overflow: visible;
    pointer-events: none;
  }
  .fill {
    fill: var(--c);
    transition: fill 0.35s;
  }
  header {
    position: relative;
    height: 26px;
    flex: none;
    display: flex;
    align-items: center;
    padding: 0 3px;
    background: linear-gradient(rgb(0 0 0 / 0.07), rgb(0 0 0 / 0.02));
  }
  header span {
    flex: 1;
  }
  .b {
    width: 25px;
    height: 22px;
    border: 0;
    border-radius: 5px;
    background: none;
    color: var(--ink);
    opacity: 0.75;
    display: grid;
    place-items: center;
  }
  .b:hover {
    background: rgb(0 0 0 / 0.1);
    opacity: 1;
  }
  .b svg {
    width: 12px;
    height: 12px;
    fill: none;
    stroke: currentColor;
    stroke-width: 1.7;
    stroke-linecap: round;
    stroke-linejoin: round;
  }
  .flat header {
    height: 100%;
    padding: 0 5px 0 12px;
    gap: 6px;
    background: none;
  }
  .flat header :global(> *) {
    flex: none;
  }
  .flat header .line {
    flex: 1;
    min-width: 0;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
    font: 16px/1.3 var(--hand);
  }
  .flat small {
    font-size: 12px;
    font-weight: 600;
    color: var(--ink);
  }
  .flat .b + .b {
    margin-left: -6px;
  }
  .body {
    flex: 1;
    min-height: 0;
    display: flex;
    flex-direction: column;
    font-family: var(--hand);
  }
  .editing .body :global(.tiptap) {
    cursor: text;
  }
  .tools {
    position: absolute;
    display: flex;
    flex-direction: column;
    justify-content: flex-end;
  }
  .tools.below {
    justify-content: flex-start;
  }
  .foot {
    flex: none;
    max-height: calc(100% - 26px);
    overflow-y: auto;
    scrollbar-width: thin;
  }
  .due {
    animation: call 0.5s 3;
  }
  @keyframes call {
    25% {
      rotate: -1.5deg;
    }
    75% {
      rotate: 1.5deg;
    }
  }
  textarea {
    position: relative;
    flex: 1;
    min-height: 0;
    margin: 4px 4px 6px 10px;
    padding: 2px 6px 0 2px;
    border: 0;
    outline: 0;
    resize: none;
    background: none;
    color: inherit;
    cursor: move;
    line-height: 1.45;
    font-family: var(--hand);
    scrollbar-width: thin;
    scrollbar-color: color-mix(in srgb, var(--c) 60%, #000) transparent;
  }
  textarea::placeholder {
    color: color-mix(in srgb, var(--c) 45%, #000);
    opacity: 0.8;
  }
  textarea::selection {
    background: color-mix(in srgb, var(--c) 75%, #000);
    color: #222;
  }
  .editing textarea {
    cursor: text;
  }
  .grip {
    position: absolute;
    right: -8px;
    bottom: -8px;
    width: 34px;
    height: 34px;
    cursor: nwse-resize;
    touch-action: none;
  }
  .ask {
    position: absolute;
    inset: 0;
    z-index: 2;
    display: flex;
    flex-direction: column;
    align-items: center;
    justify-content: center;
    gap: 10px;
    padding: 12px 16px;
    background: color-mix(in srgb, var(--c) 94%, #fff);
    clip-path: polygon(0 0, 100% 0, 100% calc(100% - 18px), calc(100% - 18px) 100%, 0 100%);
    text-align: center;
    cursor: default;
    overflow: auto;
  }
  .ask p {
    margin: 0;
    font-size: 13px;
    line-height: 1.35;
  }
  .ask div {
    display: flex;
    gap: 8px;
    flex-wrap: wrap;
    justify-content: center;
  }
  .ask button {
    border: 1px solid rgb(0 0 0 / 0.25);
    border-radius: 7px;
    background: rgb(255 255 255 / 0.55);
    color: #26282b;
    font-size: 13px;
    padding: 5px 12px;
  }
  .ask .yes {
    background: #4e7364;
    border-color: #4e7364;
    color: #fff;
    font-weight: 600;
  }
  .ask .danger {
    background: #b91c1c;
    border-color: #b91c1c;
  }
  .finishing {
    --c: #a9e6bf !important;
    animation: vanish 1.45s forwards;
    pointer-events: none;
  }
  .finishing textarea {
    opacity: 0.35;
    transition: opacity 0.3s;
  }
  .tick {
    position: absolute;
    inset: 0;
    margin: auto;
    width: min(60%, 130px);
    fill: none;
    stroke: #1b7f4f;
    stroke-width: 11;
    stroke-linecap: round;
    stroke-linejoin: round;
    stroke-dasharray: 1;
    animation: draw 0.5s 0.2s ease-out backwards;
  }
  @keyframes draw {
    from {
      stroke-dashoffset: 1;
      opacity: 0;
    }
  }
  @keyframes vanish {
    0%,
    78% {
      filter: none;
    }
    100% {
      filter: opacity(0);
    }
  }
  @media (prefers-reduced-motion: reduce) {
    .finishing,
    .due,
    .tick {
      animation: none;
    }
  }
</style>
