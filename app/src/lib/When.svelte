<script lang="ts">
  import type { Note } from './api';
  import { now } from './clock.svelte';
  import { t } from './info.svelte';
  import Icon from './Icon.svelte';
  import { sayRemind } from './when';

  // The time of a note's reminder; a click on it sets another one.
  let { note, onClick }: { note: Pick<Note, 'remind' | 'due'>; onClick?: () => void } = $props();
  const text = $derived(note.remind ? sayRemind(note.remind, !!note.due, now()) : '');
</script>

{#if text}
  <button class:due={note.due} disabled={!onClick} aria-label="{t('reminder')}: {text}" onclick={onClick}><Icon name="bell" size={13} /><span>{text}</span>{#if note.remind?.repeat}<Icon name="repeat" size={12} />{/if}</button>
{/if}

<style>
  button {
    flex: 0 1 auto;
    min-width: 0;
    height: 21px;
    padding: 0 7px;
    border: 0;
    border-radius: 6px;
    background: rgb(255 255 255 / 0.5);
    color: #3b3937;
    font: 600 12px/1.4 Inter, 'Segoe UI', system-ui, sans-serif;
    display: inline-flex;
    align-items: center;
    gap: 5px;
  }
  button:not(:disabled):hover {
    background: rgb(255 255 255 / 0.85);
  }
  button:disabled {
    color: #3b3937;
    opacity: 1;
  }
  .due {
    background: #4e7364;
    color: #fff !important;
  }
  .due:not(:disabled):hover {
    background: #41614f;
  }
  span {
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }
  button :global(svg) {
    flex: none;
  }
</style>
