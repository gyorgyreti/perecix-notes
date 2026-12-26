<script lang="ts">
  import { api, type Trashed } from './api';
  import { now } from './clock.svelte';
  import { t } from './info.svelte';
  import Icon from './Icon.svelte';
  import { sayTime } from './when';

  // A note in the trash: it can be read, brought back, or deleted for good.
  let { note }: { note: Trashed } = $props();
  let asking = $state(false);
</script>

<article>
  <p style="background:{note.color}">{note.text}</p>
  {#if asking}
    <div class="row" role="alertdialog" aria-label={t('askPurge')}>
      <span>{t('askPurge')}</span>
      <button class="btn small" onclick={() => (asking = false)}>{t('cancel')}</button>
      <button class="btn small danger" onclick={() => api.purge([note.id])}>{t('forGood')}</button>
    </div>
  {:else}
    <div class="row">
      <button class="btn small" onclick={() => api.restore(note.id)}><Icon name="restore" size={14} />{t('undo')}</button>
      <time>{sayTime(new Date(note.deleted_at * 1000), now())}</time>
      <button class="icon-btn" title={t('forGood')} aria-label={t('forGood')} onclick={() => (asking = true)}><Icon name="trash" /></button>
    </div>
  {/if}
</article>

<style>
  article {
    background: var(--surface);
    border: 1px solid var(--border);
    border-radius: 12px;
    overflow: hidden;
  }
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
  .row {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: 6px;
    min-height: 46px;
    padding: 7px 8px 7px 10px;
  }
  .row span {
    flex: 1 1 120px;
  }
  time {
    flex: 1;
    text-align: right;
    color: var(--muted);
    font-size: 12.5px;
  }
</style>
