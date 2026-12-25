<script lang="ts">
  // The tab at the edge of the screen, the same as in the other Perecix apps, with this app's sign on it.
  // The app follows the dragging: the tab always jumps to where it would stay when let go.
  import { Menu } from '@tauri-apps/api/menu';
  import { onMount } from 'svelte';
  import { api, on } from '../lib/api';
  import { app, t } from '../lib/info.svelte';

  let look = $state<{ edge: string; dragging: boolean }>({ edge: 'right', dragging: false }), open = $state(false);
  let from: { x: number; y: number } | null = null, dragging = false;

  onMount(() => {
    void api.tabLook().then((v) => (look = v));
    return on({ tab: (v: typeof look) => (look = v), 'tab-panel': (v: boolean) => (open = v) });
  });

  function down(e: PointerEvent) {
    if (e.button !== 0) return;
    from = { x: e.screenX, y: e.screenY };
    dragging = false;
    (e.currentTarget as HTMLElement).setPointerCapture(e.pointerId);
  }
  function move(e: PointerEvent) {
    if (!from || dragging || Math.abs(e.screenX - from.x) + Math.abs(e.screenY - from.y) <= 4) return;
    dragging = true;
    void api.tabDragStart();
  }
  function up() {
    if (dragging) void api.tabDragEnd();
    else if (from) void api.tabToggle();
    from = null;
    dragging = false;
  }
  async function menu(e: MouseEvent) {
    e.preventDefault();
    const m = await Menu.new({
      items: [
        { id: 'tab-open', text: t('openMain'), action: () => void api.tabDo('open') },
        { id: 'tab-settings', text: t('settings'), action: () => void api.tabDo('settings') },
        { id: 'tab-hide', text: t('hideTab'), action: () => void api.settings({ tab: { ...app.info.settings.tab, visible: false } }) },
      ],
    });
    await m.popup();
  }
</script>

<div
  class={['tab', look.edge, { open, drag: look.dragging }]} role="button" tabindex="-1" aria-label={t('edgeTab')} title={t('edgeTabTip')}
  onpointerdown={down} onpointermove={move} onpointerup={up} onpointercancel={up} oncontextmenu={menu}
>
  <svg viewBox="42 42 116 116" aria-hidden="true"><path d="M144 66V66a14 14 0 0 0-14-14H70a14 14 0 0 0-14 14V132a14 14 0 0 0 14 14H122L144 124V66M144 124H128a6 6 0 0 0-6 6V146" /></svg>
</div>

<style>
  .tab {
    position: fixed;
    inset: 0;
    display: flex;
    align-items: center;
    justify-content: center;
    background: #141414;
    color: #f8fafc;
    cursor: grab;
    opacity: 0.85;
    transition: opacity 0.15s;
  }
  .tab:hover,
  .open,
  .drag {
    opacity: 1;
  }
  .right { border-radius: 8px 0 0 8px; }
  .left { border-radius: 0 8px 8px 0; }
  .top { border-radius: 0 0 8px 8px; }
  .bottom { border-radius: 8px 8px 0 0; }
  .drag {
    background: #4e7364;
    box-shadow: inset 0 0 0 2px #a9cdbe;
    cursor: grabbing;
  }
  svg {
    width: 13px;
    height: 13px;
    pointer-events: none;
  }
  path {
    fill: none;
    stroke: currentColor;
    stroke-width: 16;
    stroke-linecap: round;
    stroke-linejoin: round;
  }
</style>
