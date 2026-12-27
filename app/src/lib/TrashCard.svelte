<script lang="ts">
  import Card from 'perecix-common/Card.svelte';
  import Confirm from 'perecix-common/Confirm.svelte';
  import { api, type Trashed } from './api';
  import { now } from './clock.svelte';
  import { t } from './info.svelte';
  import Icon from './Icon.svelte';
  import { sayTime } from './when';

  // A note in the trash: it can be read, brought back, or deleted for good.
  let { note }: { note: Trashed } = $props();
  let asking = $state(false);
</script>

<Card>
  <p style="background:{note.color}">{note.text}</p>
  {#snippet foot()}
    {#if asking}
      <Confirm text={t('askPurge')} yes={t('forGood')} no={t('cancel')} onyes={() => api.purge([note.id])} onno={() => (asking = false)} />
    {:else}
      <button class="btn small" onclick={() => api.restore(note.id)}><Icon name="restore" size={14} />{t('undo')}</button>
      <time>{sayTime(new Date(note.deleted_at * 1000), now())}</time>
      <button class="icon-btn" title={t('forGood')} aria-label={t('forGood')} onclick={() => (asking = true)}><Icon name="trash" /></button>
    {/if}
  {/snippet}
</Card>

<style>
  p {
    margin: 0;
    padding: 12px 14px;
    min-height: 90px;
    max-height: 220px;
    overflow-y: auto;
    color: #333;
    opacity: 0.75;
    line-height: 1.5;
    white-space: pre-wrap;
    overflow-wrap: anywhere;
    user-select: text;
    -webkit-user-select: text;
  }
  time {
    flex: 1;
    text-align: right;
    color: var(--muted);
    font-size: 12.5px;
  }
</style>
