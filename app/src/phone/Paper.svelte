<script lang="ts">
  import type { Snippet } from 'svelte';
  import { mix, paperColor } from './paper';

  // Egy cetli papírja: fejléc, felhajtott sarok, árnyék. A magassága a tartalmához igazodik.
  let { color, strip = 30, children }: { color: string; strip?: number; children: Snippet } = $props();
  const K = 22;
  let w = $state(0);
  let h = $state(0);
  const paper = $derived(paperColor(color));
  const curl = $derived(`${w - K * 0.35} ${h - K * 0.35} ${w - K} ${h}`);
</script>

<div class="paper" bind:clientWidth={w} bind:clientHeight={h} style="padding-top:{strip}px">
  {#if w}
    <svg width={w} height={h} viewBox="0 0 {w} {h}" aria-hidden="true">
      <path d="M0 0H{w}V{h - K}Q{curl}H0Z" fill={paper} />
      <path d="M0 0H{w}V{strip}H0Z" fill={mix(paper, '#000000', 0.055)} />
      <path d="M{w} {h - K}Q{curl}Q{w - K * 0.85} {h - K * 0.85} {w} {h - K}Z" fill={mix(paper, '#ffffff', 0.45)} />
    </svg>
  {/if}
  {@render children()}
</div>

<style>
  .paper {
    position: relative;
    width: 100%;
    height: 100%;
    min-height: inherit;
    display: flex;
    flex-direction: column;
  }
  svg {
    position: absolute;
    inset: 0;
    filter: drop-shadow(0 2px 3px rgb(0 0 0 / 0.22));
    pointer-events: none;
  }
</style>
