<script lang="ts">
  import { api, type Note } from '../lib/api';
  import { app, t } from '../lib/info.svelte';
  import Icon from '../lib/Icon.svelte';
  import { listCount, parseList } from '../lib/list';
  import When from '../lib/When.svelte';
  import Paper from './Paper.svelte';
  import { INK, textSize, tilt } from './paper';

  let { note, onOpen, onMore }: { note: Note; onOpen: () => void; onMore: () => void } = $props();

  const list = $derived(note.kind === 'list' ? parseList(note.text) : null);
  const flat = $derived(!!note.folded && !note.due && !note.done);
  const line = $derived(list?.title || list?.items[0]?.text || note.text.trim().split('\n')[0] || t('newNote'));
  const count = $derived(list && listCount(list));

  let finishing = $state(false);
  async function toggle() {
    if (note.done) return api.update(note.id, { done: false, visible: true });
    finishing = true;
    await new Promise((r) => setTimeout(r, 650));
    await api.finish(note.id);
    finishing = false;
  }

  // Long press: the other options. When scrolling, the browser cancels the press.
  let timer: ReturnType<typeof setTimeout> | undefined;
  let held = false;
  function down() {
    held = false;
    clearTimeout(timer);
    timer = setTimeout(() => {
      held = true;
      navigator.vibrate?.(12);
      onMore();
    }, 480);
  }
  const stop = () => clearTimeout(timer);
</script>

<article class:flat class:done={note.done} class:finishing style="transform:rotate({tilt(note)}deg);color:{INK}">
  <Paper color={finishing ? '#a9e6bf' : note.color}>
    <button
      class="text"
      class:hand={app.info.settings.handwriting}
      style="font-size:{textSize(note.font_size, 23)}px"
      aria-haspopup="dialog"
      onpointerdown={down}
      onpointerup={stop}
      onpointercancel={stop}
      onpointerleave={stop}
      oncontextmenu={(e) => {
        e.preventDefault();
        stop();
        if (!held) onMore();
        held = true;
      }}
      onclick={() => {
        stop();
        if (!held) onOpen();
        held = false;
      }}>
      {#if flat}
        <span class="one">{line}</span>
      {:else if list?.items.length}
        <span class="list">
          {#if list.title}<b>{list.title}</b>{/if}
          {#each list.items.slice(0, 8) as i}<span class:ticked={i.done}><i>{i.done ? '☑' : '☐'}</i>{i.text}</span>{/each}
          {#if list.items.length > 8}<small>+{list.items.length - 8}</small>{/if}
        </span>
      {:else}<span class="all">{note.text.trim() || t('newNote')}</span>{/if}
    </button>
    <span class="top">
      {#if app.info.settings.pinned.includes(note.id)}<Icon name="pin" size={16} />{/if}
      {#if note.remind && !note.done}<When {note} />{:else if count && !note.done}<small>{t('listDone').replace('{n}', `${count.n}`).replace('{all}', `${count.all}`)}</small>{/if}
    </span>
    <button class="tick" aria-label="{t(note.done ? 'undo' : 'markDone')}: {note.text.slice(0, 40)}" onclick={toggle}><Icon name={note.done ? 'restore' : 'check'} size={20} /></button>
  </Paper>
</article>

<style>
  article {
    position: relative;
    min-height: 124px;
    display: grid;
    grid-template-columns: minmax(0, 1fr);
    transition: opacity 0.25s;
  }
  .text {
    position: relative;
    flex: 1;
    display: block;
    width: 100%;
    padding: 9px 14px 18px;
    border: 0;
    background: none;
    text-align: left;
    line-height: 1.25;
    user-select: none;
    -webkit-user-select: none;
    -webkit-touch-callout: none;
    touch-action: pan-y;
  }
  .text .all {
    display: -webkit-box;
    -webkit-box-orient: vertical;
    -webkit-line-clamp: 8;
    line-clamp: 8;
    overflow: hidden;
    overflow-wrap: anywhere;
    white-space: pre-line;
    align-self: start;
  }
  .text {
    display: flex;
    align-items: flex-start;
  }
  .flat {
    min-height: 74px;
  }
  .flat .text {
    padding-bottom: 12px;
  }
  .one {
    min-width: 0;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }
  .list {
    display: grid;
    gap: 1px;
    min-width: 0;
    width: 100%;
  }
  .list b {
    font-weight: inherit;
    font-size: 1.1em;
  }
  .list b,
  .list > span {
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }
  .list i {
    font: 0.8em 'Segoe UI Symbol', system-ui, sans-serif;
    margin-right: 0.35em;
  }
  .ticked {
    text-decoration: line-through;
    opacity: 0.5;
  }
  small {
    font: 600 12px/1.4 Roboto, system-ui, sans-serif;
  }
  .tick {
    position: absolute;
    right: 0;
    top: -7px;
    width: 48px;
    height: 44px;
    border: 0;
    background: none;
    color: #56513f;
    display: grid;
    place-items: center;
  }
  .top {
    position: absolute;
    left: 8px;
    right: 44px;
    top: 0;
    height: 30px;
    display: flex;
    align-items: center;
    gap: 4px;
    color: #56513f;
    pointer-events: none;
  }
  .top :global(svg) {
    flex: none;
  }
  .done .text {
    text-decoration: line-through;
    text-decoration-color: rgb(0 0 0 / 0.4);
    opacity: 0.7;
  }
  .finishing {
    opacity: 0;
    transition: opacity 0.3s 0.35s;
    pointer-events: none;
  }
</style>
