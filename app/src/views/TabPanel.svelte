<script lang="ts">
  // What opens from the tab.
  import { onMount } from 'svelte';
  import { api, type HotkeyAction } from '../lib/api';
  import Icon from '../lib/Icon.svelte';
  import { app, t } from '../lib/info.svelte';
  import Logo from '../lib/Logo.svelte';

  let card = $state<HTMLElement>();
  // The system puts the focus on the first button when the panel opens: a frame there would only be in the way.
  let keys = false;
  const s = $derived(app.info.settings), hidden = $derived(app.info.hidden_all);

  const SIGNS: Record<string, string> = { ctrl: '⌃', alt: '⌥', shift: '⇧', cmd: '⌘' };
  function key(action: HotkeyAction): string {
    const combo = s[`hotkey_${action}`], mac = app.info.platform === 'macos';
    if (!combo || app.info.hotkeys_taken.includes(action)) return '';
    return combo.split('+').map((p) => (mac && SIGNS[p]) || p[0].toUpperCase() + p.slice(1)).join(mac ? '' : '+');
  }

  onMount(() => {
    const o = new ResizeObserver(() => void api.tabHeight(card!.offsetHeight));
    o.observe(card!);
    return () => o.disconnect();
  });
</script>

<svelte:window
  onkeydown={(e) => {
    keys = true;
    if (e.key === 'Escape') void api.tabClose();
  }}
  onblur={() => (keys = false)}
/>

{#snippet shortcut(action: HotkeyAction)}{#if key(action)}<kbd>{key(action)}</kbd>{/if}{/snippet}

<section bind:this={card} onfocusin={(e) => keys || (e.target as HTMLElement).blur()} aria-label="Perecix Notes">
  <header>
    <Logo size={15} />
    <button type="button" class="icon-btn" title={t('openMain')} aria-label={t('openMain')} onclick={() => api.tabDo('open')}><Icon name="edit" /></button>
  </header>
  <div class="list">
    <button type="button" onclick={() => api.tabDo('new')}><Icon name="plus" size={18} /><span>{t('newNote')}</span>{@render shortcut('new')}</button>
    <button type="button" onclick={() => api.tabDo('toggle')}><Icon name={hidden ? 'eye' : 'eye-off'} size={18} /><span>{t(hidden ? 'showNotes' : 'hideNotes')}</span>{@render shortcut('toggle')}</button>
    <button type="button" role="switch" aria-checked={s.clickthrough} title={t('clickthroughHint')} onclick={() => api.tabDo('clickthrough')}>
      <Icon name="through" size={18} /><span>{t('keyClickthrough')}</span>{@render shortcut('clickthrough')}<i></i></button>
  </div>
</section>

<style>
  section {
    margin: 10px;
    border: 1px solid var(--border-strong);
    border-radius: 14px;
    background: var(--surface);
    box-shadow: 0 4px 14px rgba(20, 20, 20, 0.22);
    overflow: hidden;
  }
  header {
    display: flex;
    align-items: center;
    justify-content: space-between;
    padding: 12px 12px 8px 16px;
  }
  .list {
    padding: 0 6px 6px;
  }
  .list button {
    display: flex;
    align-items: center;
    gap: 11px;
    width: 100%;
    height: 40px;
    padding: 0 10px;
    border: 0;
    border-radius: 9px;
    background: transparent;
    text-align: left;
  }
  .list button:hover {
    background: var(--accent-soft);
    color: var(--accent-ink);
  }
  .list span {
    flex: 1;
    min-width: 0;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }
  kbd {
    color: var(--muted);
    font: inherit;
    font-size: 12.5px;
  }
  /* The switch. */
  i {
    position: relative;
    width: 32px;
    height: 18px;
    border-radius: 9px;
    background: var(--faint);
    flex: none;
    transition: background 0.15s;
  }
  i::after {
    content: '';
    position: absolute;
    inset: 2px auto 2px 2px;
    width: 14px;
    border-radius: 50%;
    background: #ffffff;
    transition: translate 0.15s;
  }
  [aria-checked='true'] i {
    background: var(--ok-ink);
  }
  [aria-checked='true'] i::after {
    translate: 14px;
    background: var(--surface);
  }
</style>
