<script lang="ts">
  import { tick } from 'svelte';
  import { t } from './info.svelte';
  import { listText, parseList, type Item } from './list';

  // `text` is the note's text (see list.ts); `rotation` is how the paper stands on the screen.
  let { text, size, rotation = 0, onChange, onBlur }: { text: string; size: number; rotation?: number; onChange: (text: string) => void; onBlur?: () => void } = $props();

  type Row = Item & { key: number };
  let keys = 0;
  let title = $state('');
  let rows = $state<Row[]>([]);
  let fresh = $state('');
  let asking = $state(-1);
  let dragged = $state(-1);
  let box: HTMLElement;
  let input: HTMLTextAreaElement;

  // What comes from elsewhere is taken over; the rows keep their places, so the cursor stays where it is.
  let mine: string | null = null;
  $effect.pre(() => {
    if (text === mine) return;
    mine = text;
    const l = parseList(text);
    title = l.title;
    rows = l.items.map((i, n) => ({ ...i, key: rows[n]?.key ?? keys++ }));
    asking = -1;
  });

  function changed() {
    mine = listText({ title, items: rows });
    onChange(mine);
  }

  /** From outside: the cursor goes to the new item. */
  export function focus() {
    input?.focus({ preventScroll: true });
  }

  function add() {
    const texts = fresh.split('\n').map((s) => s.trim()).filter(Boolean);
    if (!texts.length) return;
    rows.push(...texts.map((text) => ({ text, done: false, key: keys++ })));
    fresh = '';
    changed();
    tick().then(() => input.scrollIntoView({ block: 'nearest' }));
  }
  function remove(i: number) {
    rows.splice(i, 1);
    asking = -1;
    changed();
  }
  function move(from: number, to: number) {
    if (to < 0 || to >= rows.length) return;
    rows.splice(to, 0, ...rows.splice(from, 1));
    changed();
  }

  const field = (i: number) => box.querySelector<HTMLTextAreaElement>(`[data-i="${i}"] textarea`);
  async function keydown(e: KeyboardEvent, i: number) {
    if (e.key === 'Enter' && !e.isComposing) {
      // The next item, right below this one.
      e.preventDefault();
      const at = (e.currentTarget as HTMLTextAreaElement).selectionStart;
      const rest = rows[i].text.slice(at).trim();
      rows[i].text = rows[i].text.slice(0, at).trimEnd();
      rows.splice(i + 1, 0, { text: rest, done: false, key: keys++ });
      changed();
      await tick();
      field(i + 1)?.setSelectionRange(0, 0);
      field(i + 1)?.focus();
    } else if (e.key === 'Backspace' && !rows[i].text) {
      e.preventDefault();
      remove(i);
      await tick();
      (rows.length ? field(Math.max(0, i - 1)) : input)?.focus();
    } else if (e.altKey && (e.key === 'ArrowUp' || e.key === 'ArrowDown')) {
      e.preventDefault();
      const to = i + (e.key === 'ArrowUp' ? -1 : 1);
      move(i, to);
      await tick();
      field(to)?.focus();
    }
  }
  async function typed(e: Event, i: number) {
    // Several lines pasted: each of them is an item. Some phone keyboards write the Enter too instead of pressing it.
    const [first, ...more] = (e.currentTarget as HTMLTextAreaElement).value.split('\n');
    const enter = more.length === 1 && !more[0].trim();
    rows[i].text = first;
    rows.splice(i + 1, 0, ...more.filter((s) => s.trim()).map((s) => ({ text: s.trim(), done: false, key: keys++ })));
    if (enter) rows.splice(i + 1, 0, { text: '', done: false, key: keys++ });
    changed();
    if (!enter) return;
    await tick();
    field(i + 1)?.focus();
  }
  function left(i: number) {
    if (rows[i] && !rows[i].text.trim()) remove(i);
    onBlur?.();
  }

  // --- sorting by the handle ---
  let last = { x: 0, y: 0 };
  function grab(e: PointerEvent, i: number) {
    if (e.button !== 0) return;
    e.preventDefault();
    e.stopPropagation();
    box.setPointerCapture(e.pointerId);
    dragged = i;
    last = { x: e.clientX, y: e.clientY };
  }
  function drag(e: PointerEvent) {
    if (dragged < 0) return;
    // How far it has gone down on the paper itself, however that stands.
    const a = (rotation * Math.PI) / 180;
    const down = (e.clientY - last.y) * Math.cos(a) - (e.clientX - last.x) * Math.sin(a);
    if (Math.abs(down) < 2) return;
    last = { x: e.clientX, y: e.clientY };
    const over = document.elementsFromPoint(e.clientX, e.clientY).find((el) => box.contains(el) && el.closest('[data-i]'))?.closest<HTMLElement>('[data-i]');
    const to = over ? +over.dataset.i! : -1;
    if (to < 0 || to === dragged || to > dragged !== down > 0) return;
    rows.splice(to, 0, ...rows.splice(dragged, 1));
    dragged = to;
  }
  function drop() {
    if (dragged < 0) return;
    dragged = -1;
    if (listText({ title, items: rows }) !== mine) changed();
  }

  /** As high as its text. */
  function grow(el: HTMLTextAreaElement, _: string) {
    const fit = () => {
      el.style.height = '0';
      el.style.height = `${el.scrollHeight}px`;
    };
    let width = 0;
    const seen = new ResizeObserver(() => {
      if (el.clientWidth !== width) {
        width = el.clientWidth;
        fit();
      }
    });
    seen.observe(el);
    fit();
    return { update: fit, destroy: () => seen.disconnect() };
  }
</script>

<!-- svelte-ignore a11y_no_static_element_interactions -->
<div class="list" bind:this={box} style="font-size:{size}px" onpointermove={drag} onpointerup={drop} onlostpointercapture={drop}>
  <textarea
    class="title"
    rows="1"
    placeholder={t('listTitle')}
    aria-label={t('listTitle')}
    value={title}
    use:grow={title}
    oninput={(e) => {
      title = e.currentTarget.value.replaceAll('\n', ' ');
      changed();
    }}
    onkeydown={(e) => {
      if (e.key !== 'Enter' || e.isComposing) return;
      e.preventDefault();
      (field(0) ?? input).focus();
    }}
    onblur={onBlur}
  ></textarea>
  <ul>
    {#each rows as r, i (r.key)}
      <li data-i={i} class:done={r.done} class:dragged={dragged === i}>
        {#if asking === i}
          <span class="gone">{r.text}</span>
          <button class="yes" onclick={() => remove(i)}>{t('deleteItem')}</button>
          <button class="no" onclick={() => (asking = -1)}>{t('cancel')}</button>
        {:else}
          <span class="handle" title={t('dragItem')} onpointerdown={(e) => grab(e, i)}><svg viewBox="0 0 10 16" aria-hidden="true"><path d="M2.5 3h.01M7.5 3h.01M2.5 8h.01M7.5 8h.01M2.5 13h.01M7.5 13h.01" /></svg></span>
          <input
            type="checkbox"
            aria-label={r.text}
            checked={r.done}
            onchange={(e) => {
              rows[i].done = e.currentTarget.checked;
              changed();
            }}
          />
          <textarea rows="1" aria-label={t('listItem')} value={r.text} use:grow={r.text} oninput={(e) => typed(e, i)} onkeydown={(e) => keydown(e, i)} onblur={() => left(i)}></textarea>
          <button class="x" aria-label="{t('remove')}: {r.text}" onclick={() => (asking = i)}><svg viewBox="0 0 12 12" aria-hidden="true"><path d="m2 2 8 8M10 2l-8 8" /></svg></button>
        {/if}
      </li>
    {/each}
  </ul>
  <div class="fresh">
    <textarea
      bind:this={input}
      rows="1"
      placeholder={t('newItem')}
      aria-label={t('newItem')}
      enterkeyhint="enter"
      bind:value={fresh}
      use:grow={fresh}
      oninput={() => fresh.includes('\n') && add()}
      onkeydown={(e) => {
        if (e.key !== 'Enter' || e.isComposing) return;
        e.preventDefault();
        add();
      }}
      onblur={() => {
        add();
        onBlur?.();
      }}
    ></textarea>
    <button class="x" aria-label={t('newItem')} onpointerdown={(e) => e.preventDefault()} onclick={() => (add(), focus())}><svg viewBox="0 0 12 12" aria-hidden="true"><path d="M6 1.5v9M1.5 6h9" /></svg></button>
  </div>
</div>

<style>
  .list {
    position: relative;
    flex: 1;
    min-height: 0;
    overflow: hidden auto;
    margin: 2px 4px 6px 6px;
    padding: 2px 4px 14px;
    line-height: 1.35;
    scrollbar-width: thin;
    scrollbar-color: rgb(0 0 0 / 0.35) transparent;
  }
  ul {
    list-style: none;
    margin: 0;
    padding: 0;
  }
  li,
  .fresh {
    display: flex;
    align-items: flex-start;
    gap: 0.35em;
    min-height: var(--row-h, 1.7em);
    padding: 0.12em 0;
    border-radius: 6px;
  }
  textarea {
    display: block;
    flex: 1;
    min-width: 0;
    width: 100%;
    margin: 0;
    padding: 0;
    border: 0;
    outline: 0;
    resize: none;
    overflow: hidden;
    background: none;
    color: inherit;
    font: inherit;
    line-height: inherit;
    cursor: inherit;
    caret-color: #4e7364;
    overflow-wrap: anywhere;
  }
  textarea:focus {
    cursor: text;
  }
  textarea::placeholder {
    color: inherit;
    opacity: 0.62;
  }
  .title {
    font-size: 1.15em;
    margin: 0 0 0.15em 0.25em;
    width: calc(100% - 0.25em);
  }
  .handle {
    flex: none;
    width: 0.9em;
    height: 1.35em;
    display: grid;
    place-items: center;
    opacity: 0.5;
    cursor: grab;
    touch-action: none;
  }
  .handle:hover {
    opacity: 0.9;
  }
  svg {
    fill: none;
    stroke: currentColor;
    stroke-width: 1.7;
    stroke-linecap: round;
  }
  .handle svg {
    width: 0.6em;
    stroke-width: 2.4;
  }
  input {
    flex: none;
    width: 1em;
    height: 1em;
    margin: 0.18em 0.1em 0;
    accent-color: #4e7364;
  }
  .x {
    flex: none;
    width: 1.5em;
    height: 1.35em;
    padding: 0;
    border: 0;
    border-radius: 5px;
    background: none;
    color: inherit;
    opacity: 0.55;
    display: grid;
    place-items: center;
  }
  .x svg {
    width: 0.62em;
  }
  .x:hover {
    background: rgb(0 0 0 / 0.1);
    opacity: 1;
  }
  .done textarea {
    text-decoration: line-through;
    opacity: 0.5;
  }
  .dragged {
    background: rgb(255 255 255 / 0.55);
    box-shadow: 0 2px 6px rgb(0 0 0 / 0.2);
  }
  .gone {
    flex: 1;
    min-width: 0;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
    opacity: 0.6;
    padding-left: 0.3em;
  }
  .yes,
  .no {
    flex: none;
    height: 26px;
    padding: 0 10px;
    border: 1px solid rgb(0 0 0 / 0.2);
    border-radius: 7px;
    background: rgb(255 255 255 / 0.65);
    color: #333;
    font: 600 12.5px/1 Inter, 'Segoe UI', system-ui, sans-serif;
  }
  .yes {
    background: #b91c1c;
    border-color: #b91c1c;
    color: #fff;
  }
  .fresh {
    margin-left: 0.3em;
  }
  .fresh textarea {
    border-bottom: 1.5px dashed rgb(0 0 0 / 0.3);
  }
</style>
