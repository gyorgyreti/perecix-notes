<script lang="ts">
  import { onMount } from 'svelte';
  import { api, errText, on, phone, type Note, type SyncStatus, type Trashed, type UpdateInfo } from '../lib/api';
  import { app, t } from '../lib/info.svelte';
  import Icon from '../lib/Icon.svelte';
  import Logo from '../lib/Logo.svelte';
  import TrashCard from '../lib/TrashCard.svelte';
  import './phone.css';
  import Edit from './Edit.svelte';
  import NoteCard from './NoteCard.svelte';
  import Setup from './Setup.svelte';
  import Sheet from './Sheet.svelte';
  import Start from './Start.svelte';
  import { handleBack, onBack } from './back';
  import { columns } from './paper';

  let route = $state('');
  let more = $state('');
  let visit = $state(0);
  let notes = $state<Note[] | null>(null);
  let sync = $state<SyncStatus | null>(null);
  let update = $state<UpdateInfo | null>(null);
  let updateError = $state('');
  let trash = $state<Trashed[]>([]);
  let emptying = $state(false);
  let tab = $state<'notes' | 'done' | 'trash'>('notes');
  let searching = $state(false);
  let query = $state('');

  const lists = $derived<Record<typeof tab, Note[]>>({
    // What speaks now is on the top.
    notes: (notes ?? []).filter((n) => !n.done).reverse().sort((a, b) => +!!b.due - +!!a.due),
    done: (notes ?? []).filter((n) => n.done).sort((a, b) => b.updated - a.updated),
    trash,
  });
  const shown = $derived(lists[tab].filter((n) => n.text.toLocaleLowerCase().includes(query.trim().toLocaleLowerCase())));
  const cols = $derived(columns(shown));
  const byId = (id: string) => notes?.find((n) => n.id === id) ?? null;
  // `note/<id>`, or `note/<id>/remind` and `note/<id>/later` to open it at its reminder.
  const editing = $derived(route === 'new' ? null : byId(route.split('/')[1] ?? ''));
  const sheetNote = $derived(more ? byId(more) : null);
  const starting = $derived(!app.info.settings.started && sync !== null && !sync.signed_in && !sync.need_relogin);

  type Place = { route: string; more: string };
  function show(p: Place) {
    if (p.route !== route) visit++;
    route = p.route;
    more = p.more;
  }
  // The open screens, the board first.
  let places: Place[] = [{ route: '', more: '' }];
  function go(to: string, sheet = '') {
    places.push({ route: to, more: sheet });
    show(places[places.length - 1]);
  }
  function back(steps = 1) {
    places = places.slice(0, Math.max(1, places.length - steps));
    show(places[places.length - 1]);
  }
  onBack(() => {
    if (places.length > 1) back();
    else if (searching) stopSearch();
    else if (tab !== 'notes') tab = 'notes';
    else return false;
    return true;
  });
  function stopSearch() {
    searching = false;
    query = '';
  }

  const load = async () => ([notes, trash] = await Promise.all([api.notes(), api.trash()]));
  /** The new note exists from now on: its page stays, and follows it. */
  async function made(id: string) {
    await load();
    if (route !== 'new') return;
    const place = places.filter((p) => p.route === 'new').at(-1);
    if (place) place.route = `note/${id}`;
    route = `note/${id}`;
  }
  async function emptyTrash() {
    emptying = false;
    await api.purge(trash.map((n) => n.id));
  }

  /** Opened from a widget or a notification. */
  async function followLink() {
    const to = await phone.route().catch(() => undefined);
    if (to == null) return;
    await load();
    if (to.startsWith('note/') && !byId(to.split('/')[1])) return;
    places = [places[0]];
    route = '';
    if (to) go(to);
    else back(0);
  }

  async function install() {
    updateError = '';
    await api.updateInstall().catch((e) => (updateError = errText(e)));
  }

  $effect(() => {
    phone.theme(app.dark, app.dark ? '#17191c' : '#f7f7f6').catch(() => {});
  });

  onMount(() => {
    handleBack();
    load().then(followLink);
    api.sync().then((s) => (sync = s));
    api.updatePending().then((u) => (update = u));
    const link = phone.onRoute(followLink);
    const off = on({ notes: load, sync: (s) => (sync = s), update: (u) => (update = u) });
    return () => {
      off();
      link.then((l) => l.unregister());
    };
  });
</script>

{#if notes && sync}
  {#if starting}
    <Start {sync} />
  {:else if route === 'settings'}
    <Setup {sync} onBack={() => back()} />
  {:else if route === 'new' || editing}
    {#key visit}<Edit note={editing} onBack={() => back()} asked={route.split('/')[2]} onMade={made} onMore={async (id) => { await made(id); go(route, id); }} />{/key}
  {:else}
    <div class="board">
      <header>
        {#if searching}
          <!-- svelte-ignore a11y_autofocus -->
          <input type="search" autofocus placeholder={t('search')} aria-label={t('search')} bind:value={query} />
          <button class="round" aria-label={t('cancel')} onclick={stopSearch}><Icon name="x" size={22} /></button>
        {:else}
          <h1><Logo size={21} /></h1>
          <button class="round" aria-label={t('search')} onclick={() => (searching = true)}><Icon name="search" size={22} /></button>
          <button class="round" aria-label={t('settings')} onclick={() => go('settings')}><Icon name="settings" size={22} />{#if sync.need_relogin || sync.error}<span class="alert"></span>{/if}</button>
        {/if}
      </header>
      <div class="tabs">
        {#each ['notes', 'done', 'trash'] as const as k}<button aria-pressed={tab === k} onclick={() => ((tab = k), (emptying = false))}>{t(k)} {lists[k].length || ''}</button>{/each}
      </div>
      {#if app.info.save_error}<p class="bar bad" role="alert">{t('saveError')} {app.info.save_error}</p>{/if}
      {#if sync.need_relogin}<button class="bar bad" onclick={() => go('settings')}>{t('needRelogin')}</button>{/if}
      {#if update}
        <div class="bar" role="status">
          <span><b>{t('updateReady')} {update.version}</b><br />{updateError || t('phoneUpdateText')}</span>
          <button class="big main" onclick={install}>{t('updateNow')}</button>
        </div>
      {/if}
      {#if tab === 'trash'}
        {#if trash.length}
          <div class="bar">
            <span>{t(emptying ? 'askEmpty' : 'trashHint')}</span>
            {#if emptying}
              <div class="two"><button class="big soft" onclick={() => (emptying = false)}>{t('cancel')}</button><button class="big danger" onclick={emptyTrash}>{t('forGood')}</button></div>
            {:else}
              <button class="big main" onclick={() => (emptying = true)}>{t('emptyIt')}</button>
            {/if}
          </div>
        {/if}
        <div class="trash">{#each shown as n (n.id)}<TrashCard note={n as Trashed} />{/each}</div>
      {:else}
      <div class="cols">
        {#each cols as col}
          <div>{#each col as n (n.id)}<NoteCard note={n} onOpen={() => go(`note/${n.id}`)} onMore={() => go('', n.id)} />{/each}</div>
        {/each}
      </div>
      {/if}
      {#if !shown.length}<p class="empty">{t(query.trim() ? 'noMatch' : tab === 'done' ? 'emptyDone' : tab === 'trash' ? 'emptyTrash' : 'phoneEmpty')}</p>{/if}
    </div>
    <button class="new" onclick={() => go('new')}><Icon name="plus" size={22} />{t('newNote')}</button>
  {/if}
  {#if sheetNote}
    <Sheet
      note={sheetNote}
      onClose={() => back()}
      onRemind={() => {
        const id = more;
        back(route ? 2 : 1);
        go(`note/${id}/remind`);
      }}
      onGone={() => {
        // The note's page closes too if it was opened from there: the board comes in place of a done or deleted note.
        back(route ? 2 : 1);
      }}
    />
  {/if}
{/if}

<style>
  .board {
    height: 100%;
    overflow-y: auto;
    padding: 0 16px 110px;
  }
  header {
    height: 56px;
    margin-right: -8px;
    display: flex;
    align-items: center;
  }
  h1 {
    flex: 1;
    margin: 0;
    font-size: inherit;
  }
  input {
    flex: 1;
    min-width: 0;
    height: 46px;
    padding: 0 16px;
    border: 1px solid var(--border-strong);
    border-radius: 14px;
    background: var(--surface);
    font-size: 17px;
  }
  .alert {
    position: absolute;
    right: 10px;
    top: 10px;
    width: 9px;
    height: 9px;
    border-radius: 5px;
    background: var(--danger);
  }
  .tabs {
    display: flex;
    gap: 4px;
    padding: 3px;
    border-radius: 15px;
    background: var(--surface);
    border: 1px solid var(--border);
    margin-bottom: 20px;
  }
  .tabs button {
    flex: 1;
    height: 44px;
    border: 0;
    border-radius: 12px;
    background: none;
    color: var(--muted);
    font-size: 15px;
    font-weight: 500;
  }
  .tabs [aria-pressed='true'] {
    background: var(--accent-soft);
    color: var(--accent-ink);
    font-weight: 600;
  }
  .cols {
    display: grid;
    grid-template-columns: repeat(2, minmax(0, 1fr));
    column-gap: 18px;
    max-width: 720px;
    margin: 0 auto;
  }
  .cols > div {
    display: flex;
    flex-direction: column;
    gap: 22px;
  }
  .empty {
    margin: 20vh 24px 0;
    text-align: center;
    font-size: 17px;
    line-height: 1.45;
    color: var(--muted);
  }
  .bar {
    display: grid;
    gap: 10px;
    width: 100%;
    margin: 0 0 18px;
    padding: 12px 14px;
    border: 0;
    border-radius: 14px;
    background: var(--accent-soft);
    color: var(--accent-ink);
    font-size: 15px;
    line-height: 1.4;
    text-align: left;
  }
  .bar.bad {
    background: var(--danger-bg);
    color: var(--danger);
  }
  .trash {
    display: grid;
    gap: 16px;
    max-width: 560px;
    margin: 0 auto;
  }
  .trash :global(.btn) {
    height: 48px;
    font-size: 15px;
    padding: 0 14px;
  }
  .trash :global(.icon-btn) {
    width: 48px;
    height: 48px;
  }
  .trash :global(time) {
    font-size: 14px;
  }
  .two {
    display: grid;
    grid-template-columns: 1fr 1fr;
    gap: 10px;
  }
  .new {
    position: fixed;
    right: 16px;
    bottom: 20px;
    height: 56px;
    padding: 0 24px 0 18px;
    border: 0;
    border-radius: 16px;
    background: var(--accent);
    color: var(--on-accent);
    font-size: 17px;
    font-weight: 600;
    display: inline-flex;
    align-items: center;
    gap: 8px;
    box-shadow: 0 6px 18px rgb(20 22 24 / 0.28);
  }
</style>
