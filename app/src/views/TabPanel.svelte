<script lang="ts">
  // What opens from the tab.
  import PanelCard from 'perecix-common/PanelCard.svelte';
  import PanelRow from 'perecix-common/PanelRow.svelte';
  import { api, type HotkeyAction } from '../lib/api';
  import Icon from '../lib/Icon.svelte';
  import { app, t } from '../lib/info.svelte';
  import Logo from '../lib/Logo.svelte';

  const s = $derived(app.info.settings), hidden = $derived(app.info.hidden_all);

  const SIGNS: Record<string, string> = { ctrl: '⌃', alt: '⌥', shift: '⇧', cmd: '⌘' };
  function key(action: HotkeyAction): string {
    const combo = s[`hotkey_${action}`], mac = app.info.platform === 'macos';
    if (!combo || app.info.hotkeys_taken.includes(action)) return '';
    return combo.split('+').map((p) => (mac && SIGNS[p]) || p[0].toUpperCase() + p.slice(1)).join(mac ? '' : '+');
  }
</script>

<PanelCard label="Perecix Notes" openLabel={t('openMain')} onopen={() => void api.tabDo('open')} onclose={() => void api.tabClose()} onheight={(h) => void api.tabHeight(h)}>
  {#snippet logo()}<Logo size={15} />{/snippet}
  {#snippet openIcon()}<Icon name="edit" />{/snippet}
  <PanelRow text={t('newNote')} keys={key('new')} onclick={() => void api.tabDo('new')}>
    {#snippet icon()}<Icon name="plus" size={18} />{/snippet}
  </PanelRow>
  <PanelRow text={t(hidden ? 'showNotes' : 'hideNotes')} keys={key('toggle')} onclick={() => void api.tabDo('toggle')}>
    {#snippet icon()}<Icon name={hidden ? 'eye' : 'eye-off'} size={18} />{/snippet}
  </PanelRow>
  <PanelRow text={t('keyClickthrough')} keys={key('clickthrough')} on={s.clickthrough} tip={t('clickthroughHint')} onclick={() => void api.tabDo('clickthrough')}>
    {#snippet icon()}<Icon name="through" size={18} />{/snippet}
  </PanelRow>
</PanelCard>
