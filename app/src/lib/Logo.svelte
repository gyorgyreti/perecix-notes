<script lang="ts">
  import Logo from 'perecix-common/Logo.svelte';

  let { size = 16 }: { size?: number } = $props();
</script>

<Logo app="Notes" {size} view="48 44 106 110" dot={[138, 58]} path="M112 52H70a14 14 0 0 0-14 14V132a14 14 0 0 0 14 14H122L144 124V86M144 124H128a6 6 0 0 0-6 6V146" />
