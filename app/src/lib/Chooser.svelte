<script lang="ts">
  import { KINDS, type Kind } from './api';
  import { t } from './info.svelte';
  import Icon from './Icon.svelte';

  // The type of an empty note. It is there only until something is written or a type is chosen.
  let { onPick }: { onPick: (kind: Kind) => void } = $props();
  const LOOK = { '': ['note', 'kindStandard'], list: ['list', 'kindList'], time: ['clock', 'kindTime'], rich: ['table', 'kindRich'] } as const;
</script>

<div class="kinds" role="group" aria-label={t('kind')}>
  {#each KINDS as k}
    <button class:standard={!k} onpointerdown={(e) => e.preventDefault()} onclick={() => onPick(k)}><Icon name={LOOK[k][0]} size={20} />{t(LOOK[k][1])}</button>
  {/each}
</div>

<style>
  .kinds {
    position: relative;
    flex: none;
    display: flex;
    gap: 4px;
    padding: 0 10px 20px;
    cursor: default;
  }
  button {
    flex: 1;
    min-width: 0;
    height: var(--kind-h, 58px);
    padding: 0;
    border: 1px solid rgb(0 0 0 / 0.16);
    border-radius: 10px;
    background: rgb(255 255 255 / 0.4);
    color: #333;
    font: 600 11.5px/1.2 Inter, 'Segoe UI', system-ui, sans-serif;
    display: flex;
    flex-direction: column;
    align-items: center;
    justify-content: center;
    gap: 5px;
    overflow: hidden;
  }
  button:hover,
  .standard {
    background: rgb(255 255 255 / 0.75);
    border-color: rgb(0 0 0 / 0.3);
  }
</style>
