<script lang="ts">
  import { onMount } from 'svelte';
  import { api, phone, PALETTE, type Note } from '../lib/api';
  import { app, t } from '../lib/info.svelte';
  import Icon from '../lib/Icon.svelte';
  import Paper from './Paper.svelte';
  import { INK, paperColor, textSize } from './paper';

  // Without `note` it is a new note: it is created when the first letter goes into it.
  let { note, onBack, onMore }: { note: Note | null; onBack: () => void; onMore: (id: string) => void } = $props();

  const COLORS = ['yellow', 'pink', 'green', 'blue', 'orange', 'purple'] as const;
  const SIZES = [10, 12, 15, 19, 24];
  // svelte-ignore state_referenced_locally
  let id = $state(note?.id ?? '');
  // svelte-ignore state_referenced_locally
  let text = $state(note?.text ?? '');
  // svelte-ignore state_referenced_locally
  let look = $state({ color: note?.color ?? PALETTE[0], font_size: note?.font_size ?? 12 });
  let saved = $state(false);
  let area: HTMLTextAreaElement;

  let unsaved = false;
  let timer: ReturnType<typeof setTimeout> | undefined;
  let running = Promise.resolve();
  function changed() {
    unsaved = true;
    saved = false;
    clearTimeout(timer);
    timer = setTimeout(save, 350);
  }
  /** We save one after the other, so that a new note can't be created twice. */
  function save() {
    clearTimeout(timer);
    running = running.then(async () => {
      if (!unsaved) return;
      const patch = { text, ...$state.snapshot(look) };
      if (!id && !text.trim()) return;
      unsaved = false;
      if (id) await api.update(id, patch);
      else id = (await phone.create(patch)).id;
      saved = !unsaved;
    });
    return running;
  }

  // It may be written on another computer too: what is not saved here yet stays.
  $effect(() => {
    if (!note || unsaved) return;
    if (note.text !== text) {
      const at = area?.selectionStart ?? 0;
      text = note.text;
      queueMicrotask(() => area?.setSelectionRange(at, at));
    }
    if (note.color !== look.color) look.color = note.color;
    if (note.font_size !== look.font_size) look.font_size = note.font_size;
  });

  function setLook(patch: Partial<typeof look>) {
    Object.assign(look, patch);
    if (id || text.trim()) changed();
  }
  const bigger = () => setLook({ font_size: SIZES.find((s) => s > look.font_size) ?? SIZES[0] });

  onMount(() => {
    area.focus();
    area.setSelectionRange(text.length, text.length);
    phone.keyboard().catch(() => {});
    const hide = () => document.hidden && save();
    document.addEventListener('visibilitychange', hide);
    return () => {
      document.removeEventListener('visibilitychange', hide);
      save();
    };
  });
</script>

<div class="edit">
  <header>
    <button class="back" onclick={onBack}><Icon name="back" size={22} />{t('notes')}</button>
    <span class="state" role="status">{app.info.save_error ? '' : saved ? t('saved') : ''}</span>
    <button class="round" aria-label={t('more')} disabled={!id} onclick={async () => { await save(); onMore(id); }}><Icon name="sliders" size={22} /></button>
  </header>
  {#if app.info.save_error}<p class="error" role="alert">{t('saveError')} {app.info.save_error}</p>{/if}
  <div class="sheet" style="color:{INK}">
    <Paper color={look.color} strip={34}>
      <textarea
        bind:this={area}
        bind:value={text}
        class:hand={app.info.settings.handwriting}
        style="font-size:{textSize(look.font_size, 30)}px"
        placeholder={t('phonePlaceholder')}
        aria-label={t('newNote')}
        autocapitalize="sentences"
        oninput={changed}
        onblur={save}></textarea>
    </Paper>
  </div>
  <div class="tools">
    {#each PALETTE as c, i}
      <button class="dot" aria-label={t(COLORS[i])} aria-pressed={look.color === c} onpointerdown={(e) => e.preventDefault()} onclick={() => setLook({ color: c })}><span style="background:{paperColor(c)}"></span></button>
    {/each}
    <button class="aa" aria-label="{t('fontSize')}: {look.font_size}" onpointerdown={(e) => e.preventDefault()} onclick={bigger}>Aa</button>
  </div>
</div>

<style>
  .edit {
    height: 100%;
    display: flex;
    flex-direction: column;
  }
  header {
    height: 52px;
    flex: none;
    display: flex;
    align-items: center;
    padding: 0 8px;
  }
  .back {
    height: 48px;
    padding: 0 12px 0 6px;
    display: inline-flex;
    align-items: center;
    gap: 4px;
    border: 0;
    background: none;
    font-size: 17px;
    font-weight: 500;
  }
  .state {
    flex: 1;
    text-align: right;
    padding-right: 8px;
    font-size: 14px;
    color: var(--muted);
  }
  .error {
    margin: 0 20px 8px;
  }
  .sheet {
    flex: 1;
    min-height: 90px;
    padding: 4px 20px 8px;
  }
  textarea {
    position: relative;
    flex: 1;
    min-height: 0;
    width: 100%;
    padding: 12px 18px;
    border: 0;
    outline: 0;
    resize: none;
    background: none;
    color: inherit;
    line-height: 1.3;
    caret-color: #4e7364;
  }
  textarea::placeholder {
    color: #56513f;
    opacity: 0.85;
  }
  .tools {
    flex: none;
    height: 56px;
    display: flex;
    justify-content: space-between;
    align-items: center;
    padding: 0 12px;
  }
  .aa {
    width: 52px;
    height: 48px;
    border: 0;
    background: none;
    font-size: 20px;
    font-weight: 600;
  }
</style>
