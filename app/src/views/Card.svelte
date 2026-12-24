<script lang="ts">
  import { onMount } from 'svelte';
  import { api, PALETTE, type Note } from '../lib/api';
  import { t } from '../lib/info.svelte';
  import Icon from '../lib/Icon.svelte';

  let { note, focus = false }: { note: Note; focus?: boolean } = $props();

  const COLORS = ['yellow', 'pink', 'green', 'blue', 'orange', 'purple'] as const;
  let open = $state(false);
  let asking = $state(false);
  let area: HTMLTextAreaElement;

  // While someone types here or drags a slider, the local value is shown; the change is saved after a short delay.
  let draft = $state<Partial<Note>>({});
  let timer: ReturnType<typeof setTimeout> | undefined;
  const shown = $derived({ ...note, ...draft });
  function change(patch: Partial<Note>, ms: number) {
    Object.assign(draft, patch);
    clearTimeout(timer);
    timer = setTimeout(save, ms);
  }
  async function save() {
    clearTimeout(timer);
    const sent = $state.snapshot(draft) as Partial<Note>;
    if (!Object.keys(sent).length) return;
    await api.update(note.id, sent);
    for (const k of Object.keys(sent) as (keyof Note)[]) if (draft[k] === sent[k]) delete draft[k];
  }

  onMount(() => {
    if (focus) area.focus();
    return () => void save();
  });
</script>

<article class:off={!note.visible && !note.done} class:done={note.done}>
  <textarea bind:this={area} style="background:{note.color}" value={shown.text} placeholder={t('placeholder')} aria-label={t('notes')} oninput={(e) => change({ text: e.currentTarget.value }, 350)} onblur={save}></textarea>
  {#if asking}
    <div class="row ask" role="alertdialog" aria-label={t('askDelete')}>
      <span>{t('askDelete')}</span>
      <button class="btn small" onclick={() => (asking = false)}>{t('cancel')}</button>
      <button class="btn small danger" onclick={() => api.remove(note.id)}>{t('remove')}</button>
    </div>
  {:else}
    <div class="row">
      {#if note.done}
        <button class="btn small" onclick={() => api.update(note.id, { done: false, visible: true })}><Icon name="restore" size={14} />{t('undo')}</button>
      {:else}
        <button class="btn small ok" onclick={() => api.update(note.id, { done: true, visible: false })}><Icon name="check" size={14} />{t('markDone')}</button>
      {/if}
      <span class="grow"></span>
      {#if !note.done}
        <button class="icon-btn" title={t(note.visible ? 'hide' : 'show')} aria-label={t(note.visible ? 'hide' : 'show')} onclick={() => api.update(note.id, { visible: !note.visible })}><Icon name={note.visible ? 'eye-off' : 'eye'} /></button>
        <button class="icon-btn" class:active={open} title={t('look')} aria-label={t('look')} aria-expanded={open} onclick={() => (open = !open)}><Icon name="sliders" /></button>
      {/if}
      <button class="icon-btn" title={t('remove')} aria-label={t('remove')} onclick={() => (asking = true)}><Icon name="trash" /></button>
    </div>
  {/if}
  {#if open && !note.done}
    <div class="look">
      <div class="swatches">
        {#each PALETTE as c, i}
          <button style="background:{c}" class:sel={note.color === c} title={t(COLORS[i])} aria-label={t(COLORS[i])} aria-pressed={note.color === c} onclick={() => api.update(note.id, { color: c })}></button>
        {/each}
      </div>
      <label>{t('fontSize')}<input type="range" min="8" max="36" value={shown.font_size} oninput={(e) => change({ font_size: +e.currentTarget.value }, 80)} /><output>{shown.font_size}</output></label>
      <label>{t('opacity')}<input type="range" min="20" max="100" step="5" value={Math.round(shown.opacity * 100)} oninput={(e) => change({ opacity: +e.currentTarget.value / 100 }, 80)} /><output>{Math.round(shown.opacity * 100)}%</output></label>
      <label>{t('rotation')}<input type="range" min="-45" max="45" step="0.5" value={shown.rotation} oninput={(e) => change({ rotation: +e.currentTarget.value }, 80)} /><output>{shown.rotation}°</output></label>
      <label class="check"><input type="checkbox" checked={note.topmost} onchange={(e) => api.update(note.id, { topmost: e.currentTarget.checked })} />{t('topmost')}</label>
      <button class="btn small" onclick={() => api.resetPosition(note.id)}>{t('resetPosition')}</button>
    </div>
  {/if}
</article>

<style>
  article {
    background: var(--surface);
    border: 1px solid var(--border);
    border-radius: 12px;
    overflow: hidden;
  }
  textarea {
    display: block;
    width: 100%;
    height: 132px;
    padding: 12px 14px;
    border: 0;
    outline-offset: -3px;
    resize: vertical;
    color: #333;
    line-height: 1.5;
  }
  .off textarea {
    opacity: 0.6;
  }
  .done textarea {
    text-decoration: line-through;
    text-decoration-color: rgb(0 0 0 / 0.35);
    opacity: 0.6;
  }
  .row {
    display: flex;
    align-items: center;
    gap: 4px;
    min-height: 46px;
    padding: 7px 8px 7px 10px;
  }
  .ask {
    gap: 8px;
    flex-wrap: wrap;
  }
  .ask span {
    flex: 1 1 120px;
  }
  .grow {
    flex: 1;
  }
  .ok {
    color: var(--accent-ink);
  }
  .active {
    background: var(--accent-soft);
    color: var(--accent-ink);
  }
  .look {
    border-top: 1px solid var(--border);
    padding: 12px;
    display: grid;
    gap: 10px;
    font-size: 13px;
    justify-items: start;
  }
  .look label {
    display: grid;
    grid-template-columns: 5.6em 1fr 3em;
    gap: 8px;
    align-items: center;
    width: 100%;
  }
  .look label.check {
    display: flex;
    width: auto;
  }
  .look input {
    accent-color: var(--accent-line);
    min-width: 0;
  }
  .look output {
    text-align: right;
    color: var(--muted);
    font-variant-numeric: tabular-nums;
  }
  .swatches {
    display: flex;
    gap: 7px;
  }
  .swatches button {
    width: 26px;
    height: 26px;
    border-radius: 50%;
    border: 1px solid rgb(0 0 0 / 0.18);
  }
  .swatches .sel {
    outline: 2px solid var(--accent-line);
    outline-offset: 2px;
  }
</style>
