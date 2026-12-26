<script lang="ts">
  import { onMount } from 'svelte';
  import { api, KINDS, phone, PALETTE, type Note } from '../lib/api';
  import { app, t } from '../lib/info.svelte';
  import Icon from '../lib/Icon.svelte';
  import { onBack } from './back';
  import { paperColor } from './paper';

  let { note, onClose, onGone, onRemind }: { note: Note; onClose: () => void; onGone: () => void; onRemind: () => void } = $props();

  const KIND_TEXT = { '': 'kindStandard', list: 'kindList', time: 'kindTime', rich: 'kindRich' } as const;
  const COLORS = ['yellow', 'pink', 'green', 'blue', 'orange', 'purple'] as const;
  const pinned = $derived(app.info.settings.pinned.includes(note.id));
  let asking = $state(false);
  let trouble = $state<'' | 'notifyOff' | 'widgetHint'>('');
  let dialog: HTMLDialogElement;

  let draft = $state<Partial<Note>>({});
  let timer: ReturnType<typeof setTimeout> | undefined;
  const shown = $derived({ ...note, ...draft });
  function change(patch: Partial<Note>) {
    Object.assign(draft, patch);
    clearTimeout(timer);
    timer = setTimeout(async () => {
      const sent = $state.snapshot(draft);
      await api.update(note.id, sent);
      draft = {};
    }, 120);
  }

  async function pin() {
    if (!pinned && !(await phone.notifications())) {
      trouble = 'notifyOff';
      return;
    }
    await phone.pin(note.id, !pinned);
    onClose();
  }
  async function toHome() {
    if (await phone.widget(note.id)) onClose();
    else trouble = 'widgetHint';
  }
  async function done() {
    if (note.done) await api.update(note.id, { done: false, visible: true });
    else await api.finish(note.id);
    onGone();
  }
  async function remove() {
    await api.remove(note.id);
    onGone();
  }

  onBack(() => {
    const open = asking;
    asking = false;
    return open;
  });

  onMount(() => {
    dialog.showModal();
  });
</script>

<!-- svelte-ignore a11y_click_events_have_key_events, a11y_no_noninteractive_element_interactions -->
<dialog
  bind:this={dialog}
  aria-label={t('more')}
  oncancel={(e) => {
    e.preventDefault();
    onClose();
  }}
  onclick={(e) => e.target === dialog && onClose()}
>
  <div class="body">
    <button class="handle" aria-label={t('closeSheet')} onclick={onClose}><span></span></button>
    {#if asking}
      <p class="ask">{t('askDelete')}</p>
      <div class="two">
        <button class="big soft" onclick={() => (asking = false)}>{t('cancel')}</button>
        <button class="big danger" onclick={remove}>{t('remove')}</button>
      </div>
    {:else}
      <button class="big main" onclick={done}><Icon name={note.done ? 'restore' : 'check'} size={22} />{t(note.done ? 'undo' : 'markDone')}</button>
      {#if !note.done}
        <button class="front" aria-pressed={pinned} onclick={pin}><Icon name="pin" size={24} /><span><b>{t(pinned ? 'takeDown' : 'keepFront')}</b><small>{t('keepFrontHint')}</small></span></button>
        <button class="front" onclick={toHome}><Icon name="home" size={24} /><span><b>{t('toHome')}</b><small>{t('toHomeHint')}</small></span></button>
        <button class="front" onclick={onRemind}><Icon name="bell" size={24} /><b>{t('reminder')}</b></button>
        {#if trouble}<p class="error" role="alert">{t(trouble)}</p>{/if}
        <div class="kinds" role="group" aria-label={t('kind')}>
          {#each KINDS as k}<button aria-pressed={(note.kind ?? '') === k} onclick={() => api.update(note.id, { kind: k })}>{t(KIND_TEXT[k])}</button>{/each}
        </div>
        <div class="dots">
          {#each PALETTE as c, i}
            <button class="dot" aria-label={t(COLORS[i])} aria-pressed={note.color === c} onclick={() => api.update(note.id, { color: c })}><span style="background:{paperColor(c)}"></span></button>
          {/each}
        </div>
        <label><span>{t('fontSize')}</span><i class="small" aria-hidden="true">A</i><input type="range" min="8" max="28" value={shown.font_size} oninput={(e) => change({ font_size: +e.currentTarget.value })} /><i class="large" aria-hidden="true">A</i></label>
        <label><span>{t('tilt')}</span><i aria-hidden="true">−5°</i><input type="range" min="-5" max="5" step="0.5" value={shown.rotation} aria-valuetext="{shown.rotation}°" oninput={(e) => change({ rotation: +e.currentTarget.value })} /><i aria-hidden="true">5°</i></label>
        <label class="fold"><b>{t('fold')}<small>{t('foldHint')}</small></b><input type="checkbox" checked={note.folded} onchange={(e) => api.update(note.id, { folded: e.currentTarget.checked })} /></label>
      {/if}
      <button class="delete" onclick={() => (asking = true)}><Icon name="trash" size={20} />{t('remove')}</button>
    {/if}
  </div>
</dialog>

<style>
  dialog {
    width: 100%;
    max-width: 560px;
    margin: auto auto 0;
    padding: 0;
    border: 0;
    border-radius: 28px 28px 0 0;
    background: var(--surface);
    color: var(--text);
    max-height: 92%;
    animation: up 0.2s ease-out;
  }
  dialog::backdrop {
    background: rgb(20 22 24 / 0.42);
  }
  @keyframes up {
    from {
      transform: translateY(60px);
      opacity: 0;
    }
  }
  @media (prefers-reduced-motion: reduce) {
    dialog {
      animation: none;
    }
  }
  .body {
    padding: 0 20px 16px;
    display: grid;
    gap: 10px;
  }
  .handle {
    height: 28px;
    border: 0;
    background: none;
    display: grid;
    place-items: center;
  }
  .handle span {
    width: 36px;
    height: 5px;
    border-radius: 3px;
    background: var(--muted);
    opacity: 0.5;
  }
  .front {
    min-height: 64px;
    border: 0;
    border-radius: 16px;
    background: var(--accent-soft);
    color: var(--accent-ink);
    padding: 8px 16px;
    display: flex;
    align-items: center;
    gap: 12px;
    text-align: left;
  }
  .front small {
    display: block;
    font-size: 14px;
  }
  .kinds {
    display: flex;
    gap: 4px;
    padding: 3px;
    border: 1px solid var(--border);
    border-radius: 15px;
  }
  .kinds button {
    flex: 1;
    min-width: 0;
    height: 44px;
    border: 0;
    border-radius: 12px;
    background: none;
    color: var(--muted);
    font-size: 15px;
    font-weight: 500;
  }
  .kinds [aria-pressed='true'] {
    background: var(--accent-soft);
    color: var(--accent-ink);
    font-weight: 600;
  }
  .fold b {
    flex: 1;
    font-weight: 500;
  }
  .fold small {
    display: block;
    color: var(--muted);
    font-size: 14px;
    font-weight: 400;
  }
  .fold input {
    flex: none;
    width: 26px;
    height: 26px;
    margin: 0 8px;
  }
  .dots {
    display: flex;
    justify-content: space-between;
    margin: 4px -4px 0;
  }
  label {
    display: flex;
    align-items: center;
    gap: 10px;
    min-height: 48px;
    font-size: 15px;
  }
  label span {
    width: 82px;
    color: var(--muted);
  }
  label i {
    font-style: normal;
    font-size: 14px;
    min-width: 24px;
    text-align: center;
  }
  label .large {
    font-size: 22px;
  }
  input {
    flex: 1;
    min-width: 0;
    height: 44px;
    accent-color: var(--accent-line);
  }
  .delete {
    justify-self: start;
    height: 48px;
    margin-left: -8px;
    padding: 0 8px;
    border: 0;
    background: none;
    color: var(--danger);
    display: flex;
    align-items: center;
    gap: 8px;
    font-size: 16px;
    font-weight: 500;
  }
  .ask {
    margin: 4px 0 6px;
    font-size: 18px;
    text-align: center;
  }
  .two {
    display: grid;
    grid-template-columns: 1fr 1fr;
    gap: 10px;
  }
  .error {
    margin: 0;
  }
</style>
