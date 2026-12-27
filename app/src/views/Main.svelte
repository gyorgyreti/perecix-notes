<script lang="ts">
  import { onMount } from 'svelte';
  import AppWindow from 'perecix-common/AppWindow.svelte';
  import Cards from 'perecix-common/Cards.svelte';
  import Confirm from 'perecix-common/Confirm.svelte';
  import EmptyState from 'perecix-common/EmptyState.svelte';
  import MessageBar from 'perecix-common/MessageBar.svelte';
  import NavItem from 'perecix-common/NavItem.svelte';
  import NavStatus from 'perecix-common/NavStatus.svelte';
  import Toolbar from 'perecix-common/Toolbar.svelte';
  import { api, on, errText, ARRANGE, type Note, type SyncStatus, type Trashed, type UpdateInfo } from '../lib/api';
  import { app, t } from '../lib/info.svelte';
  import Icon from '../lib/Icon.svelte';
  import Logo from '../lib/Logo.svelte';
  import NoteCard from './Card.svelte';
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

<AppWindow navLabel={t('views')}>
  {#snippet logo()}<Logo />{/snippet}
  {#snippet nav()}
    {#each NAV as n}
      <NavItem text={t(n.id)} count={lists[n.id].length || ''} active={view === n.id} onclick={() => ((view = n.id), (emptying = false))}>{#snippet icon()}<Icon name={n.icon} />{/snippet}</NavItem>
    {/each}
  {/snippet}
  {#snippet foot()}
    <NavStatus text={syncText} bad={!!(sync?.need_relogin || sync?.error)} onclick={() => (view = 'settings/sync')}>{#snippet icon()}<Icon name="cloud" size={14} />{/snippet}</NavStatus>
    <NavItem text={t('settings')} active={inSettings} onclick={() => (view = 'settings/general')}>{#snippet icon()}<Icon name="settings" />{/snippet}</NavItem>
  {/snippet}
  {#snippet messages()}
    {#if update && !later}
      <MessageBar><b>{t('updateReady')} {update.version}</b><br />{updateError || t('updateText')}
        {#snippet buttons()}
          {#if progress === undefined}<button class="btn small" onclick={() => (later = true)}>{t('later')}</button>{/if}
          <button class="btn small primary" disabled={progress !== undefined} onclick={install}>{progress === undefined ? t('updateNow') : `${t('updating')} ${progress != null ? progress + '%' : ''}`}</button>
        {/snippet}
      </MessageBar>
    {/if}
    {#if app.info.save_error}<MessageBar kind="bad">{t('saveError')} {app.info.save_error}</MessageBar>{/if}
    {#if app.info.hidden_all && !inSettings}<MessageBar>{t('hiddenAllBar')}</MessageBar>{/if}
  {/snippet}

  {#if inSettings}
    <Settings page={view.split('/')[1] || 'general'} onPage={(p) => (view = `settings/${p}`)} {sync} />
  {:else}
    <Toolbar>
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
      {#snippet end()}<input class="input" type="search" placeholder={t('search')} aria-label={t('search')} bind:value={query} />{/snippet}
    </Toolbar>
    {#if view === 'trash' && trash.length}
      <div class="trash">
        {#if emptying}
          <Confirm text={t('askEmpty')} yes={t('forGood')} no={t('cancel')} onyes={emptyTrash} onno={() => (emptying = false)} />
        {:else}
          <span>{t('trashHint')}</span><button class="btn small" onclick={() => (emptying = true)}>{t('emptyIt')}</button>
        {/if}
      </div>
    {/if}
    {#if shown.length}
      <Cards>
        {#each shown as n (n.id)}
          {#if view === 'trash'}<TrashCard note={n as Trashed} />{:else}<NoteCard note={n} focus={n.id === focusId} />{/if}
        {/each}
      </Cards>
    {:else}
      <EmptyState text={t(query.trim() ? 'noMatch' : EMPTY[view as View])} />
    {/if}
  {/if}
</AppWindow>

<style>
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
</style>
