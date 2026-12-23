<script lang="ts">
  import { api, errText, PALETTE, type SyncStatus } from '../lib/api';
  import { t } from '../lib/info.svelte';
  import Logo from '../lib/Logo.svelte';
  import Paper from './Paper.svelte';

  let { sync }: { sync: SyncStatus | null } = $props();
  const TILTS = [-4, 3, -2];
  let error = $state('');
  let busy = $state(false);

  const start = () => api.settings({ started: true });
  async function login() {
    error = '';
    busy = true;
    try {
      await api.login();
      await start();
    } catch (e) {
      error = errText(e);
    }
    busy = false;
  }
</script>

<div class="start">
  <Logo size={24} />
  <div class="pile" aria-hidden="true">
    {#each TILTS as r, i}<div style="transform:rotate({r}deg)"><Paper color={PALETTE[[0, 1, 3][i]]} strip={20}><i></i><i class="short"></i></Paper></div>{/each}
  </div>
  <h1>{t('startTitle')}</h1>
  {#if sync?.available}<p>{t('startText')}</p>{/if}
  <span class="grow"></span>
  {#if error}<p class="error" role="alert">{error}</p>{/if}
  {#if sync?.available}
    <button class="big main" disabled={busy} onclick={login}>{t(busy ? 'loginWait' : 'login')}</button>
  {/if}
  <button class="big" class:main={sync && !sync.available} class:plain={sync?.available} onclick={start}>{t('startSkip')}</button>
  {#if sync?.available}<small>{t('startFine')}</small>{/if}
</div>

<style>
  .start {
    min-height: 100%;
    padding: 28px 24px 20px;
    display: flex;
    flex-direction: column;
    gap: 12px;
  }
  .pile {
    display: flex;
    justify-content: center;
    padding: 9vh 0 6vh;
  }
  .pile div {
    width: 116px;
    height: 108px;
    margin: 0 -5px;
    flex: none;
  }
  .pile div:nth-child(2) {
    margin-top: 26px;
  }
  .pile i {
    position: relative;
    height: 5px;
    margin: 14px 16px 0;
    border-radius: 3px;
    background: #2b2a28;
    opacity: 0.55;
  }
  .pile .short {
    width: 45%;
    margin-top: 12px;
  }
  h1 {
    margin: 0;
    font-size: 30px;
    line-height: 1.2;
  }
  p {
    margin: 0;
    font-size: 17px;
    line-height: 1.45;
    color: var(--muted);
  }
  .error {
    color: var(--danger);
  }
  .grow {
    flex: 1;
  }
  .plain {
    background: none;
    color: var(--accent-ink);
  }
  small {
    font-size: 14px;
    text-align: center;
    color: var(--muted);
  }
</style>
