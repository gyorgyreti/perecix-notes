<script lang="ts">
  import { onMount, tick } from 'svelte';
  import { api, on, type Note } from '../lib/api';
  import { app, t } from '../lib/info.svelte';

  let { id }: { id: string } = $props();

  const CURL = 18;
  let note = $state<Note | null>(null);
  let text = $state('');
  let editing = $state(false);
  let asking = $state<'' | 'hide' | 'delete'>('');
  let finishing = $state(false);
  let hole = $state<{ x: number; y: number; r: number } | null>(null);
  let area = $state<HTMLTextAreaElement>();
  // While resizing and rotating, the note follows the mouse at once, the stored value changes only at the end.
  let live = $state<{ w: number; h: number; rotation: number } | null>(null);

  const box = $derived(live ?? note ?? { w: 260, h: 240, rotation: 0 });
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
    const sent = text;
    await api.update(id, { text: sent });
    if (text === sent) unsaved = false;
  }

  function receive(n: Note) {
    note = n;
    if (unsaved || n.text === text) return;
    // It was written on another computer or in the main window: the cursor stays in its place.
    const at = area?.selectionStart ?? 0;
    text = n.text;
    if (editing) tick().then(() => area?.setSelectionRange(Math.min(at, n.text.length), Math.min(at, n.text.length)));
  }

  function edit(atEnd = true) {
    editing = true;
    area?.focus({ preventScroll: true });
    if (atEnd) area?.setSelectionRange(text.length, text.length);
  }
  function stopEdit() {
    editing = false;
    getSelection()?.removeAllRanges();
    area?.blur();
    save();
  }

  // --- mouse: moves when dragged, can be edited after a click ---
  let press: { x: number; y: number; onText: boolean } | null = null;
  function down(e: PointerEvent) {
    if (e.button !== 0 || asking || finishing) return;
    const onText = e.target === area;
    if (onText && editing) return; // text selection
    press = { x: e.screenX, y: e.screenY, onText };
  }
  function move(e: PointerEvent) {
    if (!press || Math.abs(e.screenX - press.x) + Math.abs(e.screenY - press.y) <= 4) return;
    press = null;
    if (editing) save();
    else stopEdit();
    api.drag(id);
  }
  function up(e: PointerEvent) {
    if (!press) return;
    const p = press;
    press = null;
    if ((e.target as HTMLElement).closest('button')) return;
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
    finishing = true;
    const calm = matchMedia('(prefers-reduced-motion: reduce)').matches;
    await new Promise((r) => setTimeout(r, calm ? 500 : 1450));
    await api.update(id, { done: true, visible: false });
    finishing = false;
  }
  function addNear(e: MouseEvent) {
    // The button must not stay selected: the next keystroke belongs to the new note.
    (e.currentTarget as HTMLElement).blur();
    api.newNear(id);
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
    if (editing && e.target === area) return; // the text field's own menu
    await save();
    api.menu(id);
  }

  onMount(() => {
    const off = on({
      note: receive,
      edit: () => edit(),
      hole: (h) => (hole = h),
      'ask-delete': () => ask('delete'),
    });
    api.note(id).then(async (n) => {
      if (!n) return;
      receive(n);
      await tick();
      api.ready(id);
    });
    return off;
  });
</script>

<svelte:window
  onblur={() => (editing ? stopEdit() : save())}
  onpointermove={move}
  onpointerup={up}
  onkeydown={(e) => {
    if (e.key !== 'Escape') return;
    if (asking) asking = '';
    else stopEdit();
  }}
/>

{#if note}
  <div class="stage" style:mask-image={mask}>
    <!-- svelte-ignore a11y_no_static_element_interactions -->
    <div
      class="paper"
      class:editing
      class:finishing
      style="width:{box.w}px;height:{box.h}px;transform:translate(-50%,-50%) rotate({box.rotation}deg);opacity:{note.opacity};--c:{note.color}"
      onpointerdown={down}
      onmousedown={(e) => e.button !== 0 && !editing && e.preventDefault()}
      oncontextmenu={menu}
    >
      <svg class="sheet" width={box.w} height={box.h} style="filter:drop-shadow({shadow.x}px {shadow.y}px 7px rgb(0 0 0 / .34))" aria-hidden="true">
        <defs>
          <linearGradient id="g" x2="0" y2="1"><stop offset=".72" stop-color="#000" stop-opacity="0" /><stop offset="1" stop-color="#000" stop-opacity=".07" /></linearGradient>
          <linearGradient id="k" x2="1" y2="1"><stop stop-color="#000" stop-opacity=".16" /><stop offset="1" stop-color="#fff" stop-opacity=".35" /></linearGradient>
        </defs>
        <path d={paper} class="fill" /><path d={paper} fill="url(#g)" />
        <path d={curl} fill="rgb(0 0 0 / .17)" transform="translate(-1.5 -1.5)" />
        <path d={curl} class="fill" /><path d={curl} fill="url(#k)" />
      </svg>
      <header title={tip('tipHeader')} use:rotatable>
        <button class="b" title={tip('tipNew')} aria-label={t('tipNew')} onclick={addNear}><svg viewBox="0 0 12 12"><path d="M6 1.5v9M1.5 6h9" /></svg></button>
        <span></span>
        {#if !editing}
          <button class="b" title={tip('tipDone')} aria-label={t('markDone')} onclick={finish}><svg viewBox="0 0 12 12"><path d="m1.5 6.5 3 3 6-7" /></svg></button>
        {/if}
        <button class="b" title={tip('tipHide')} aria-label={t('hide')} onclick={dismiss}><svg viewBox="0 0 12 12"><path d="m2 2 8 8M10 2l-8 8" /></svg></button>
      </header>
      <textarea
        bind:this={area}
        bind:value={text}
        oninput={typed}
        onfocus={() => !press && (editing = true)}
        placeholder={t('placeholder')}
        aria-label={t('notes')}
        spellcheck={editing}
        style="font-size:{Math.round((note.font_size * 96) / 72)}px"
      ></textarea>
      <!-- svelte-ignore a11y_no_static_element_interactions -->
      <div class="grip" title={tip('tipResize')} onpointerdown={gripDown} onpointermove={gripMove} onpointerup={gripUp} onlostpointercapture={gripUp}></div>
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
    font-family: 'Segoe Print', Noteworthy, 'Chalkboard SE', 'Comic Sans MS', 'Segoe UI', cursive, sans-serif;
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
    .tick {
      animation: none;
    }
  }
</style>
