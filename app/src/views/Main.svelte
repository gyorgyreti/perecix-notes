<script lang="ts">
  import { onMount } from 'svelte';
  import { api, on, errText, ARRANGE, type Note, type SyncStatus, type Trashed, type UpdateInfo } from '../lib/api';
  import { app, t } from '../lib/info.svelte';
  import Icon from '../lib/Icon.svelte';
  import Logo from '../lib/Logo.svelte';
  import Card from './Card.svelte';
  import TrashCard from '../lib/TrashCard.svelte';
  import Settings from './Settings.svelte';

  let { route = '' }: { route?: string } = $props();

  type View = 'notes' | 'done' | 'trash';
  let view = $state<string>('');
  $effect.pre(() => {
    view ||= route || 'notes';
  });
  let notes = $state<Note[]>([]);
  let trash = $state<Trashed[]>([]);
  let emptying = $state(false);
  let sync = $state<SyncStatus | null>(null);
  let update = $state<UpdateInfo | null>(null);
  let later = $state(false);
  let progress = $state<number | null | undefined>(undefined);
  let updateError = $state('');
  let query = $state('');
  let focusId = $state('');

  const lists = $derived<Record<View, Note[]>>({
    notes: notes.filter((n) => !n.done), // the hidden ones stay here too, faded
    done: notes.filter((n) => n.done).sort((a, b) => b.updated - a.updated),
    trash,
  });
  const inSettings = $derived(view.startsWith('settings'));
  const shown = $derived(inSettings ? [] : lists[view as View].filter((n) => n.text.toLocaleLowerCase().includes(query.trim().toLocaleLowerCase())));
  const NAV: { id: View; icon: 'note' | 'check' | 'trash' }[] = [
    { id: 'notes', icon: 'note' },
    { id: 'done', icon: 'check' },
    { id: 'trash', icon: 'trash' },
  ];
  const EMPTY = { notes: 'emptyNotes', done: 'emptyDone', trash: 'emptyTrash' } as const;

  const syncText = $derived(
    !sync || (!sync.signed_in && !sync.need_relogin) ? t('syncOff') : sync.need_relogin || sync.error ? t('syncProblem') : sync.last_sync ? t('synced') : t('syncing'),
  );

  const load = async () => ([notes, trash] = await Promise.all([api.notes(), api.trash()]));

  async function add() {
    view = 'notes';
    query = '';
    const n = await api.create();
    focusId = n.id;
    await load();
  }
  async function emptyTrash() {
    emptying = false;
    await api.purge(trash.map((n) => n.id));
  }
  async function install() {
    updateError = '';
    progress = null;
    try {
      await api.updateInstall();
    } catch (e) {
      updateError = errText(e);
      progress = undefined;
    }
  }

  onMount(() => {
    load();
    api.sync().then((s) => (sync = s));
    api.updatePending().then((u) => (update = u));
    return on({
      notes: load,
      sync: (s) => (sync = s),
      navigate: (r: string) => (view = r),
      update: (u) => {
        update = u;
        later = false;
      },
      'update-progress': (p) => (progress = p),
    });
  });
</script>

<div class="shell">
  <nav aria-label={t('views')}>
    <div class="brand"><Logo /></div>
    {#each NAV as n}
      <button class="nav" class:active={view === n.id} aria-current={view === n.id ? 'page' : undefined} onclick={() => ((view = n.id), (emptying = false))}>
        <Icon name={n.icon} />{t(n.id)}<span>{lists[n.id].length || ''}</span>
      </button>
    {/each}
    <div class="grow"></div>
    <button class="sync" class:bad={sync?.need_relogin || sync?.error} onclick={() => (view = 'settings/sync')}><Icon name="cloud" size={14} />{syncText}</button>
    <button class="nav" class:active={inSettings} aria-current={inSettings ? 'page' : undefined} onclick={() => (view = 'settings/general')}><Icon name="settings" />{t('settings')}</button>
  </nav>

  <main>
    {#if update && !later}
      <div class="bar" role="status">
        <span><b>{t('updateReady')} {update.version}</b><br />{updateError || t('updateText')}</span>
        {#if progress === undefined}<button class="btn small" onclick={() => (later = true)}>{t('later')}</button>{/if}
        <button class="btn small primary" disabled={progress !== undefined} onclick={install}>{progress === undefined ? t('updateNow') : `${t('updating')} ${progress != null ? progress + '%' : ''}`}</button>
      </div>
    {/if}
    {#if app.info.save_error}
      <div class="bar bad" role="alert">{t('saveError')} {app.info.save_error}</div>
    {/if}
    {#if inSettings}
      <Settings page={view.split('/')[1] || 'general'} onPage={(p) => (view = `settings/${p}`)} {sync} />
    {:else}
      <div class="tools">
        <button class="btn primary" onclick={add}><Icon name="plus" />{t('newNote')}</button>
        <label class="btn select"><Icon name="grid" />{t('arrange')}
          <select
            aria-label={t('arrange')}
            onchange={(e) => {
              api.arrange(e.currentTarget.value);
              e.currentTarget.value = '';
            }}
          >
            <option value="" hidden></option>
            {#each ARRANGE as m}<option value={m}>{t(m)}</option>{/each}
          </select>
        </label>
        <button class="btn" class:on={app.info.settings.clickthrough} aria-pressed={app.info.settings.clickthrough} title={t('clickthroughHint')} onclick={() => api.settings({ clickthrough: !app.info.settings.clickthrough })}><Icon name="through" />{t('clickthrough')}</button>
        <button class="btn" class:on={app.info.hidden_all} aria-pressed={app.info.hidden_all} onclick={() => api.hideAll(!app.info.hidden_all)}><Icon name={app.info.hidden_all ? 'eye' : 'eye-off'} />{t(app.info.hidden_all ? 'showAll' : 'hideAll')}</button>
        <input class="input" type="search" placeholder={t('search')} aria-label={t('search')} bind:value={query} />
      </div>
      {#if app.info.hidden_all}<p class="hint">{t('hiddenAllBar')}</p>{/if}
      {#if view === 'trash' && trash.length}
        <div class="trash">
          <span>{t(emptying ? 'askEmpty' : 'trashHint')}</span>
          {#if emptying}
            <button class="btn small" onclick={() => (emptying = false)}>{t('cancel')}</button>
            <button class="btn small danger" onclick={emptyTrash}>{t('forGood')}</button>
          {:else}
            <button class="btn small" onclick={() => (emptying = true)}>{t('emptyIt')}</button>
          {/if}
        </div>
      {/if}
      <div class="cards">
        {#each shown as n (n.id)}
          {#if view === 'trash'}<TrashCard note={n as Trashed} />{:else}<Card note={n} focus={n.id === focusId} />{/if}
        {:else}
          <p class="empty">{t(query.trim() ? 'noMatch' : EMPTY[view as View])}</p>
        {/each}
      </div>
    {/if}
  </main>
</div>

<style>
  .shell {
    display: flex;
    height: 100vh;
  }
  nav {
    width: 220px;
    flex: none;
    background: var(--nav-bg);
    color: var(--nav-text);
    border-right: 1px solid var(--nav-border);
    padding: 14px 10px;
    display: flex;
    flex-direction: column;
    gap: 2px;
  }
  .brand {
    padding: 4px 8px 16px;
  }
  .nav {
    display: flex;
    align-items: center;
    gap: 10px;
    padding: 8px 10px;
    min-height: 36px;
    border: 0;
    border-radius: 8px;
    background: transparent;
    text-align: left;
  }
  .nav span {
    margin-left: auto;
    color: var(--nav-muted);
    font-size: 12.5px;
  }
  .nav:hover {
    background: var(--nav-hover);
  }
  .nav.active,
  .nav.active span {
    background: var(--nav-active);
    color: var(--accent-ink);
    font-weight: 600;
  }
  .grow {
    flex: 1;
  }
  .sync {
    display: flex;
    gap: 7px;
    align-items: center;
    padding: 8px 10px;
    border: 0;
    border-radius: 8px;
    background: none;
    color: var(--nav-muted);
    font-size: 12.5px;
    text-align: left;
  }
  .sync:hover {
    background: var(--nav-hover);
  }
  .sync.bad {
    color: var(--danger);
  }
  main {
    flex: 1;
    min-width: 0;
    overflow-y: auto;
    padding: 18px 22px 40px;
  }
  .tools {
    display: flex;
    flex-wrap: wrap;
    gap: 8px;
    margin-bottom: 18px;
  }
  .tools .input {
    height: 36px;
    flex: 1 1 130px;
    max-width: 260px;
    margin-left: auto;
  }
  .btn.on {
    background: var(--accent-soft);
    border-color: var(--accent-line);
    color: var(--accent-ink);
  }
  .select {
    position: relative;
    cursor: pointer;
  }
  .select select {
    position: absolute;
    inset: 0;
    width: 100%;
    opacity: 0;
    cursor: pointer;
  }
  .select select option {
    background: var(--surface);
    color: var(--text);
  }
  .select:focus-within {
    outline: 2px solid var(--accent-line);
    outline-offset: 1px;
  }
  .hint {
    margin: -6px 0 16px;
    color: var(--muted);
  }
  .trash {
    display: flex;
    align-items: center;
    gap: 8px;
    margin: -4px 0 16px;
    color: var(--muted);
  }
  .trash span {
    flex: 1;
  }
  .cards {
    display: grid;
    gap: 16px;
    grid-template-columns: repeat(auto-fill, minmax(250px, 1fr));
    align-items: start;
  }
  .empty {
    grid-column: 1 / -1;
    text-align: center;
    color: var(--muted);
    padding: 80px 0;
  }
  .bar {
    display: flex;
    align-items: center;
    gap: 8px;
    padding: 10px 14px;
    margin-bottom: 16px;
    border-radius: 12px;
    background: var(--accent-soft);
    color: var(--accent-ink);
    font-size: 13px;
    line-height: 1.45;
  }
  .bar span {
    flex: 1;
  }
  .bar.bad {
    background: var(--danger-bg);
    color: var(--danger);
  }
</style>
