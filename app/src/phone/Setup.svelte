<script lang="ts">
  import { api, errText, phone, type Settings, type SyncStatus } from '../lib/api';
  import { app, t } from '../lib/info.svelte';
  import Icon from '../lib/Icon.svelte';
  import { onBack as onPhoneBack } from './back';

  let { sync, onBack }: { sync: SyncStatus | null; onBack: () => void } = $props();

  const s = $derived(app.info.settings);
  let error = $state('');
  let message = $state('');
  let busy = $state('');
  let askLogout = $state(false);
  onPhoneBack(() => {
    const open = askLogout;
    askLogout = false;
    return open;
  });
  let now = $state(Date.now() / 1000);
  $effect(() => {
    void sync;
    now = Date.now() / 1000;
    const i = setInterval(() => (now = Date.now() / 1000), 20000);
    return () => clearInterval(i);
  });
  const ago = $derived(sync ? Math.floor((now - sync.last_sync) / 60) : 0);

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
</script>

<div class="setup">
  <header><button class="round" aria-label={t('back')} onclick={onBack}><Icon name="back" size={22} /></button><h1>{t('settings')}</h1></header>
  {#if error}<p class="error" role="alert">{error}</p>{/if}

  <h2>{t('googleSync')}</h2>
  <section>
    {#if !sync?.available}
      <p class="pad">{t('noClient')}</p>
    {:else if sync.signed_in}
      <div class="pad">
        <b>{sync.email}</b>
        <p class="state" class:bad={sync.error}>
          <span class="dot-state" aria-hidden="true"></span>
          {#if sync.error}{t(sync.error)}{:else if !sync.last_sync}{t('syncing')}{:else if ago < 1}{t('justNow')}{:else}{t('minutesAgo').replace('{n}', String(ago))}{/if}
        </p>
      </div>
      <div class="pad line two">
        {#if askLogout}
          <p>{t('phoneLogoutAsk')}</p>
          <button class="big soft" onclick={() => (askLogout = false)}>{t('cancel')}</button>
          <button class="big main" onclick={() => run('logout', api.logout).then(() => (askLogout = false))}>{t('logout')}</button>
        {:else}
          <button class="big main" disabled={sync.busy} onclick={api.syncNow}>{t('syncNow')}</button>
          <button class="big soft" onclick={() => (askLogout = true)}>{t('logout')}</button>
        {/if}
      </div>
    {:else}
      <div class="pad">
        <p>{sync.need_relogin ? t('needRelogin') : t('phoneSyncOff')}</p>
        <button class="big main" disabled={busy === 'login'} onclick={() => run('login', api.login)}>{t(busy === 'login' ? 'loginWait' : 'login')}</button>
      </div>
    {/if}
  </section>
  <p class="note">{t('phoneSyncNote')}</p>

  <h2>{t('look')}</h2>
  <section>
    <label><span>{t('theme')}</span>
      <select value={s.theme} onchange={(e) => set({ theme: e.currentTarget.value as Settings['theme'] })}>
        <option value="system">{t('phoneSystem')}</option><option value="light">{t('light')}</option><option value="dark">{t('dark')}</option>
      </select></label>
    <label class="line"><span>{t('language')}</span>
      <select value={s.language} onchange={(e) => set({ language: e.currentTarget.value as Settings['language'] })}>
        <option value="system">{t('phoneSystem')}</option><option value="hu">Magyar</option><option value="en">English</option>
      </select></label>
    <label class="line"><span>{t('handwriting')}</span><input type="checkbox" role="switch" checked={s.handwriting} onchange={(e) => set({ handwriting: e.currentTarget.checked })} /></label>
    <button class="item line" onclick={() => phone.widget()}><span>{t('listToHome')}</span><Icon name="home" size={20} /></button>
  </section>
  <p class="note">{t('widgetHint')}</p>

  <h2>{t('about')}</h2>
  <section>
    <div class="item"><span>{t('version')}</span><em>{app.info.version}</em></div>
    <div class="item line"><span>{t('licence')}</span><em>MIT</em></div>
    <button class="item line" disabled={busy === 'update'} onclick={() => run('update', async () => { if (!(await api.updateCheck())) message = t('upToDate'); })}><span>{t(busy === 'update' ? 'checking' : 'checkUpdate')}</span><em role="status">{message}</em></button>
  </section>
</div>

<style>
  .setup {
    height: 100%;
    overflow-y: auto;
    padding: 0 16px 32px;
  }
  header {
    position: sticky;
    top: 0;
    z-index: 1;
    height: 56px;
    margin: 0 -8px;
    display: flex;
    align-items: center;
    gap: 4px;
    background: var(--bg);
  }
  h1 {
    font-size: 21px;
    margin: 0;
  }
  h2 {
    margin: 20px 0 8px 4px;
    font-size: 14px;
    font-weight: 600;
    color: var(--muted);
  }
  section {
    border-radius: 16px;
    background: var(--surface);
    border: 1px solid var(--border);
    overflow: hidden;
  }
  .line {
    border-top: 1px solid var(--border);
  }
  .pad {
    margin: 0;
    padding: 14px 16px;
    display: grid;
    gap: 8px;
    overflow-wrap: anywhere;
  }
  .pad p {
    margin: 0;
  }
  .two {
    grid-template-columns: 1fr 1fr;
    gap: 10px;
  }
  .two p {
    grid-column: 1 / -1;
  }
  .state {
    font-size: 14px;
    color: var(--muted);
  }
  .state.bad {
    color: var(--danger);
  }
  .dot-state {
    display: inline-block;
    width: 9px;
    height: 9px;
    margin-right: 5px;
    border-radius: 5px;
    background: var(--logo-dot);
  }
  .bad .dot-state {
    background: none;
    border: 2px solid currentColor;
  }
  label,
  .item {
    width: 100%;
    min-height: 54px;
    padding: 0 16px;
    display: flex;
    align-items: center;
    gap: 10px;
    font-size: 16px;
    text-align: left;
  }
  button.item {
    border-width: 1px 0 0;
    background: none;
  }
  label span,
  .item span {
    flex: 1;
  }
  .item em {
    font-style: normal;
    color: var(--muted);
  }
  select {
    height: 48px;
    max-width: 60%;
    border: 0;
    color: var(--muted);
    text-align-last: right;
    appearance: none;
    padding: 0 20px 0 0;
    background: url("data:image/svg+xml,%3Csvg xmlns='http://www.w3.org/2000/svg' width='12' height='12' fill='none' stroke='%23808080' stroke-width='2' stroke-linecap='round' stroke-linejoin='round'%3E%3Cpath d='m4 2 4 4-4 4'/%3E%3C/svg%3E") no-repeat right center;
  }
  select option {
    background: var(--surface);
    color: var(--text);
  }
  input[role='switch'] {
    appearance: none;
    width: 52px;
    height: 32px;
    margin: 0;
    border-radius: 16px;
    border: 2px solid var(--muted);
    background: radial-gradient(circle at 14px 50%, var(--muted) 9px, transparent 9.5px);
    transition: background-color 0.15s;
  }
  input[role='switch']:checked {
    border-color: var(--accent);
    background: radial-gradient(circle at 34px 50%, var(--on-accent) 11px, transparent 11.5px) var(--accent);
  }
  .note {
    margin: 8px 4px 0;
    font-size: 14px;
    line-height: 1.4;
    color: var(--muted);
  }
</style>
