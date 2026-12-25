<script lang="ts">
  import { onMount } from 'svelte';
  import { api, errText, type HotkeyAction, type Settings, type SyncStatus } from '../lib/api';
  import { app, t } from '../lib/info.svelte';
  import type { Key } from '../lib/i18n';

  let { page, onPage, sync }: { page: string; onPage: (p: string) => void; sync: SyncStatus | null } = $props();

  const PAGES = ['general', 'shortcuts', 'sync', 'about'] as const;
  const s = $derived(app.info.settings);
  const mac = $derived(app.info.platform === 'macos');
  const base = $derived(mac ? ['ctrl+cmd', 'ctrl+alt+cmd'] : ['win+shift', 'win+alt']);
  const KEYS: { action: HotkeyAction; letter: string; f: string; name: Key; hint: Key }[] = [
    { action: 'new', letter: 'n', f: 'f9', name: 'keyNew', hint: 'keyNewHint' },
    { action: 'toggle', letter: 'h', f: 'f10', name: 'keyToggle', hint: 'keyToggleHint' },
    { action: 'clickthrough', letter: 'k', f: 'f11', name: 'keyClickthrough', hint: 'keyClickthroughHint' },
  ];
  const label = (c: string) => c.split('+').map((p) => p[0].toUpperCase() + p.slice(1)).join('+');

  let autostart = $state(false);
  let error = $state('');
  let message = $state('');
  let busy = $state('');
  let askLogout = $state(false);

  onMount(() => {
    api.autostart().then((v) => (autostart = v));
  });
  $effect(() => {
    void page;
    error = message = '';
  });

  async function run(what: string, f: () => Promise<unknown>) {
    error = message = '';
    busy = what;
    try {
      await f();
    } catch (e) {
      error = errText(e);
    }
    busy = '';
  }
  const set = (patch: Partial<Settings>) => run('', () => api.settings(patch));
  const time = (v: number) => new Date(v * 1000).toLocaleTimeString(app.info.lang, { hour: '2-digit', minute: '2-digit' });
</script>

<h1>{t('settings')}</h1>
<div class="tabs" role="group" aria-label={t('settingsPages')}>
  {#each PAGES as p}<button class:active={page === p} aria-current={page === p ? 'page' : undefined} onclick={() => onPage(p)}>{t(p)}</button>{/each}
</div>

{#if error}<p class="error" role="alert">{error}</p>{/if}

{#if page === 'general'}
  <section>
    <label class="line"><span>{t('language')}</span>
      <select class="input" value={s.language} onchange={(e) => set({ language: e.currentTarget.value as Settings['language'] })}>
        <option value="system">{t('system')}</option><option value="hu">Magyar</option><option value="en">English</option>
      </select>
    </label>
    <label class="line"><span>{t('theme')}</span>
      <select class="input" value={s.theme} onchange={(e) => set({ theme: e.currentTarget.value as Settings['theme'] })}>
        <option value="system">{t('system')}</option><option value="light">{t('light')}</option><option value="dark">{t('dark')}</option>
      </select>
    </label>
    <label class="line"><span>{t('autostart')}<small>{t('autostartHint')}</small></span>
      <input type="checkbox" checked={autostart} onchange={(e) => { const on = e.currentTarget.checked; run('', async () => { await api.setAutostart(on); autostart = on; }); }} />
    </label>
    <label class="line"><span>{t('edgeTab')}<small>{t('edgeTabHint')}</small></span>
      <input type="checkbox" checked={s.tab.visible} onchange={(e) => set({ tab: { ...s.tab, visible: e.currentTarget.checked } })} />
    </label>
    <label class="line"><span>{t('tooltips')}<small>{t('tooltipsHint')}</small></span>
      <input type="checkbox" checked={s.tooltips} onchange={(e) => set({ tooltips: e.currentTarget.checked })} />
    </label>
  </section>
{:else if page === 'shortcuts'}
  <p class="muted">{t('shortcutsHint')}</p>
  <section>
    {#each KEYS as k}
      <label class="line"><span>{t(k.name)}<small>{t(k.hint)}</small>
          {#if app.info.hotkeys_taken.includes(k.action)}<small class="error">{t('taken')}</small>{/if}</span>
        <select class="input" value={s[`hotkey_${k.action}`]} onchange={(e) => set({ [`hotkey_${k.action}`]: e.currentTarget.value })}>
          {#each [`${base[0]}+${k.letter}`, `${base[1]}+${k.letter}`, `ctrl+shift+${k.f}`] as c}<option value={c}>{label(c)}</option>{/each}
          <option value="">{t('off')}</option>
        </select>
      </label>
    {/each}
  </section>
{:else if page === 'sync'}
  <section class="pad">
    {#if !sync?.available}
      <p>{t('noClient')}</p>
    {:else if sync.signed_in}
      <p>{t('signedIn')}: <b>{sync.email}</b></p>
      <p class:error={sync.error} class:muted={!sync.error}>
        {#if sync.error}{t(sync.error)}{:else if sync.last_sync}{t('lastSync')}: {time(sync.last_sync)}{:else}{t('syncing')}{/if}
      </p>
      {#if askLogout}
        <p>{t('logoutAsk')}</p>
        <div class="btns">
          <button class="btn" onclick={() => (askLogout = false)}>{t('cancel')}</button>
          <button class="btn primary" onclick={() => run('logout', api.logout).then(() => (askLogout = false))}>{t('logout')}</button>
        </div>
      {:else}
        <div class="btns">
          <button class="btn" disabled={sync.busy} onclick={api.syncNow}>{t('syncNow')}</button>
          <button class="btn" onclick={() => (askLogout = true)}>{t('logout')}</button>
        </div>
      {/if}
    {:else}
      {#if sync.need_relogin}<p class="error">{t('needRelogin')} ({sync.email})</p>{/if}
      <p>{t('syncIntro')}</p>
      <div class="btns">
        <button class="btn primary" disabled={busy === 'login'} onclick={() => run('login', api.login)}>{t(busy === 'login' ? 'loginWait' : 'login')}</button>
      </div>
    {/if}
  </section>
{:else}
  <section class="pad">
    <p><b>Perecix Notes</b> · {t('version')} {app.info.version}</p>
    <p class="muted">{t('license')}</p>
    <div class="btns">
      <button class="btn" disabled={busy === 'update'} onclick={() => run('update', async () => { if (!(await api.updateCheck())) message = t('upToDate'); })}>{t(busy === 'update' ? 'checking' : 'checkUpdate')}</button>
      <button class="btn" onclick={api.quit}>{t('quit')}</button>
    </div>
  </section>
{/if}
{#if message}<p class="message" role="status">{message}</p>{/if}

<style>
  h1 {
    font-size: 20px;
    margin: 4px 0 14px;
  }
  .tabs {
    display: flex;
    flex-wrap: wrap;
    gap: 4px;
    margin-bottom: 18px;
  }
  .tabs button {
    border: 0;
    border-radius: 8px;
    background: none;
    padding: 7px 12px;
    color: var(--muted);
  }
  .tabs button:hover {
    background: var(--nav-hover);
  }
  .tabs .active {
    background: var(--accent-soft);
    color: var(--accent-ink);
    font-weight: 600;
  }
  section {
    max-width: 640px;
    margin-bottom: 16px;
    background: var(--surface);
    border: 1px solid var(--border);
    border-radius: 12px;
  }
  .pad {
    padding: 16px;
    display: grid;
    gap: 10px;
    line-height: 1.5;
  }
  .pad p {
    margin: 0;
  }
  .line {
    display: flex;
    align-items: center;
    gap: 16px;
    padding: 12px 16px;
  }
  .line + .line {
    border-top: 1px solid var(--border);
  }
  .line > span {
    flex: 1;
  }
  .line small {
    display: block;
    margin-top: 2px;
    font-size: 12.5px;
    line-height: 1.4;
    color: var(--muted);
  }
  .line small.error {
    color: var(--danger);
  }
  .line select {
    width: 200px;
  }
  .line input {
    width: 18px;
    height: 18px;
    accent-color: var(--accent-line);
  }
  .btns {
    display: flex;
    flex-wrap: wrap;
    gap: 8px;
    margin-top: 4px;
  }
  .message {
    color: var(--accent-ink);
  }
</style>
