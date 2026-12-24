<script lang="ts">
  // The Perecix Notes logo by the shared rule (perecix repository, README, "Logo and app name"): the mark without a
  // background, in the wordmark's colour, at the middle of the capitals' height. All its sizes follow the font size.
  let { size = 16 }: { size?: number } = $props();
</script>

<span class="logo" style="font-size: {size}px">
  <svg viewBox="48 44 106 110" aria-hidden="true">
    <path d="M112 52H70a14 14 0 0 0-14 14V132a14 14 0 0 0 14 14H122L144 124V86M144 124H128a6 6 0 0 0-6 6V146" />
    <circle cx="138" cy="58" r="13" />
  </svg><span>Perecix <span class="app">Notes</span></span>
</span>

<style>
  .logo {
    display: inline-flex;
    align-items: baseline;
    gap: 0.4em;
    font-weight: 700;
    line-height: 1.3;
    white-space: nowrap;
  }
  svg {
    height: 1.094em;
    width: 1.054em;
    /* From the letters' baseline to the middle: (1.094em - 0.727em) / 2 */
    transform: translateY(0.18em);
    flex: none;
  }
  path {
    fill: none;
    stroke: currentColor;
    stroke-width: 16;
    stroke-linecap: round;
    stroke-linejoin: round;
  }
  circle {
    fill: var(--logo-dot);
  }
  .app {
    font-weight: 400;
  }
</style>
