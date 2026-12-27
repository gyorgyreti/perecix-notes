<script lang="ts">
  import { onMount } from 'svelte';
  import AboutCard from 'perecix-common/AboutCard.svelte';
  import SettingsBlock from 'perecix-common/SettingsBlock.svelte';
  import SettingsCard from 'perecix-common/SettingsCard.svelte';
  import SettingsPage from 'perecix-common/SettingsPage.svelte';
  import SettingsRow from 'perecix-common/SettingsRow.svelte';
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

<SettingsPage title={t('settings')} pages={PAGES.map((id) => ({ id, text: t(id) }))} page={page as (typeof PAGES)[number]} onpage={onPage}>
  {#if error}<p class="error" role="alert">{error}</p>{/if}

  {#if page === 'general'}
    <SettingsCard>
      <SettingsRow text={t('language')}>
        <select class="input" value={s.language} onchange={(e) => set({ language: e.currentTarget.value as Settings['language'] })}>
          <option value="system">{t('system')}</option><option value="hu">Magyar</option><option value="en">English</option>
        </select>
      </SettingsRow>
      <SettingsRow text={t('theme')}>
        <select class="input" value={s.theme} onchange={(e) => set({ theme: e.currentTarget.value as Settings['theme'] })}>
          <option value="system">{t('system')}</option><option value="light">{t('light')}</option><option value="dark">{t('dark')}</option>
        </select>
      </SettingsRow>
      <SettingsRow text={t('autostart')} hint={t('autostartHint')}>
        <input type="checkbox" checked={autostart} onchange={(e) => { const on = e.currentTarget.checked; run('', async () => { await api.setAutostart(on); autostart = on; }); }} />
      </SettingsRow>
      <SettingsRow text={t('edgeTab')} hint={t('edgeTabHint')}>
        <input type="checkbox" checked={s.tab.visible} onchange={(e) => set({ tab: { ...s.tab, visible: e.currentTarget.checked } })} />
      </SettingsRow>
      <SettingsRow text={t('tooltips')} hint={t('tooltipsHint')}>
        <input type="checkbox" checked={s.tooltips} onchange={(e) => set({ tooltips: e.currentTarget.checked })} />
      </SettingsRow>
    </SettingsCard>
  {:else if page === 'shortcuts'}
    <SettingsCard hint={t('shortcutsHint')}>
      {#each KEYS as k}
        <SettingsRow text={t(k.name)} hint={t(k.hint)} error={app.info.hotkeys_taken.includes(k.action) ? t('taken') : ''}>
          <select class="input" value={s[`hotkey_${k.action}`]} onchange={(e) => set({ [`hotkey_${k.action}`]: e.currentTarget.value })}>
            {#each [`${base[0]}+${k.letter}`, `${base[1]}+${k.letter}`, `ctrl+shift+${k.f}`] as c}<option value={c}>{label(c)}</option>{/each}
            <option value="">{t('off')}</option>
          </select>
        </SettingsRow>
      {/each}
    </SettingsCard>
  {:else if page === 'sync'}
    <SettingsCard>
      <SettingsBlock>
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
          <button class="btn primary" disabled={busy === 'login'} onclick={() => run('login', api.login)}>{t(busy === 'login' ? 'loginWait' : 'login')}</button>
        {/if}
      </SettingsBlock>
    </SettingsCard>
  {:else}
    <AboutCard
      app="Perecix Notes" version="{t('version').toLowerCase()} {app.info.version}" license={t('license')} result={message}
      checkLabel={t(busy === 'update' ? 'checking' : 'checkUpdate')} busy={busy === 'update'} quitLabel={t('quit')}
      oncheck={() => run('update', async () => { if (!(await api.updateCheck())) message = t('upToDate'); })} onquit={api.quit}
    />
  {/if}
</SettingsPage>

<style>
  .btns {
    display: flex;
    flex-wrap: wrap;
    gap: 8px;
  }
</style>
