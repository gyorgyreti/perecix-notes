<script lang="ts">
  import { api, type Note } from '../lib/api';
  import { app, t } from '../lib/info.svelte';
  import Icon from '../lib/Icon.svelte';
  import Paper from './Paper.svelte';
  import { INK, textSize, tilt } from './paper';

  let { note, onOpen, onMore }: { note: Note; onOpen: () => void; onMore: () => void } = $props();

  let finishing = $state(false);
  async function toggle() {
    if (note.done) return api.update(note.id, { done: false, visible: true });
    finishing = true;
    await new Promise((r) => setTimeout(r, 650));
    await api.update(note.id, { done: true, visible: false });
    finishing = false;
  }

  // Hosszú nyomás: a további lehetőségek. Görgetéskor a böngésző megszakítja a nyomást.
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

<article class:done={note.done} class:finishing style="transform:rotate({tilt(note)}deg);color:{INK}">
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
      }}><span>{note.text.trim() || t('newNote')}</span></button>
    {#if app.info.settings.pinned.includes(note.id)}<span class="pin"><Icon name="pin" size={16} /></span>{/if}
    <button class="tick" aria-label="{t(note.done ? 'undo' : 'markDone')}: {note.text.slice(0, 40)}" onclick={toggle}><Icon name={note.done ? 'restore' : 'check'} size={20} /></button>
  </Paper>
</article>

<style>
  article {
    position: relative;
    min-height: 124px;
    display: grid;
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
  .text span {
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
  .pin {
    position: absolute;
    left: 12px;
    top: 7px;
    color: #56513f;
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
