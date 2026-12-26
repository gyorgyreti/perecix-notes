<script lang="ts">
  import { onMount, tick } from 'svelte';
  import type { Editor } from '@tiptap/core';
  import { api, KINDS, phone, PALETTE, type Kind, type Note, type Remind } from '../lib/api';
  import Chooser from '../lib/Chooser.svelte';
  import { app, t } from '../lib/info.svelte';
  import Icon from '../lib/Icon.svelte';
  import List from '../lib/List.svelte';
  import Reminder from '../lib/Reminder.svelte';
  import When from '../lib/When.svelte';
  import Paper from './Paper.svelte';
  import { INK, paperColor, textSize } from './paper';

  // Without `note` it is a new note: it is created when the first letter goes into it. `asked`: it opens at its reminder.
  let {
    note,
    asked = '',
    onMade,
    onBack,
    onMore,
  }: { note: Note | null; asked?: string; onMade: (id: string) => void; onBack: () => void; onMore: (id: string) => void } = $props();

  const COLORS = ['yellow', 'pink', 'green', 'blue', 'orange', 'purple'] as const;
  const SIZES = [10, 12, 15, 19, 24];
  // svelte-ignore state_referenced_locally
  let id = $state(note?.id ?? '');
  // svelte-ignore state_referenced_locally
  let text = $state(note?.text ?? '');
  // svelte-ignore state_referenced_locally
  let look = $state({ color: note?.color ?? PALETTE[0], font_size: note?.font_size ?? 12 });
  let saved = $state(false);
  let area = $state<HTMLTextAreaElement>();
  let list = $state<List>();
  let complex = $state.raw<typeof import('../lib/complex')>();
  // svelte-ignore state_referenced_locally
  let rich = $state.raw<unknown>(note?.rich);
  let richText = $state<{ focus: () => void; choose: () => void }>();
  let editor = $state.raw<Editor>();
  // What a note not created yet is going to be.
  let first = $state<{ kind: Kind; remind: Remind | null }>({ kind: '', remind: null });
  const kind = $derived(note ? ((KINDS as readonly string[]).includes(note.kind ?? '') ? ((note.kind ?? '') as Kind) : '') : first.kind);
  const load = async () => (complex ??= await import('../lib/complex'));
  $effect(() => void (kind === 'rich' && load()));
  const time = $derived({ remind: note ? note.remind : first.remind, due: !!note?.due });
  let standard = $state(false);
  // svelte-ignore state_referenced_locally
  let setting = $state(!!asked);
  let refused = $state(false);
  const choosing = $derived(!note?.done && !kind && !time.remind && !setting && !standard && !text.trim());
  const reminding = $derived(!note?.done && (time.due || setting || (kind === 'time' && !time.remind)));
  // With the keyboard open there is no room for the form under the text.
  let height = $state(1000);
  let writing = $state(false);
  const tight = $derived(writing && height < 480);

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
      const patch: Partial<Note> = { text, ...$state.snapshot(look) };
      if (kind === 'rich') patch.rich = rich;
      if (!id && !text.trim() && !first.remind) return;
      unsaved = false;
      if (id) await api.update(id, patch);
      else {
        if (first.kind) patch.kind = first.kind;
        if (first.remind) patch.remind = $state.snapshot(first.remind);
        id = (await phone.create(patch)).id;
        onMade(id);
      }
      saved = !unsaved;
    });
    return running;
  }

  // It may be written on another computer too: what is not saved here yet stays.
  $effect(() => {
    if (!note || unsaved) return;
    rich = note.rich;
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

  async function pick(k: Kind) {
    if (note) await api.update(note.id, { kind: k });
    else first.kind = k;
    standard = !k;
    if (k === 'rich') await load();
    // The time comes first, so the keyboard is not in the way.
    if (k === 'time') (document.activeElement as HTMLElement | null)?.blur();
    else {
      await tick();
      if (k === 'list') list?.focus();
      else if (k === 'rich') richText?.focus();
      else area?.focus();
      // The keyboard goes with the field it was opened for.
      phone.keyboard().catch(() => {});
    }
  }
  async function remind(r: Remind | null) {
    setting = false;
    if (id) await api.update(id, { remind: r });
    else {
      first.remind = r;
      unsaved = true;
      await save();
    }
    refused = !!r && !(await phone.notifications());
  }
  // From the text to the bar's own field and back it is still being written.
  function away(e: FocusEvent) {
    writing = !!(e.relatedTarget as HTMLElement | null)?.closest('.tiptap, .format');
  }
  function ask() {
    (document.activeElement as HTMLElement | null)?.blur();
    setting = !setting;
  }
  async function finish() {
    await save();
    await api.finish(id);
    onBack();
  }

  onMount(() => {
    // One that is there to be read or answered does not open the keyboard.
    if (!reminding && ((kind !== 'list' && kind !== 'rich') || !text)) {
      if (kind === 'list') list?.focus();
      area?.focus();
      area?.setSelectionRange(text.length, text.length);
      phone.keyboard().catch(() => {});
    }
    const hide = () => document.hidden && save();
    document.addEventListener('visibilitychange', hide);
    return () => {
      document.removeEventListener('visibilitychange', hide);
      save();
    };
  });
</script>

<svelte:window bind:innerHeight={height} />

<div class="edit">
  <header>
    <button class="back" onclick={onBack}><Icon name="back" size={22} />{t('notes')}</button>
    <span class="state" role="status">{app.info.save_error ? '' : saved ? t('saved') : ''}</span>
    {#if !note?.done && !time.due}<button class="round" aria-label={t('addRemind')} aria-expanded={reminding} onclick={ask}><Icon name="bell" size={22} /></button>{/if}
    <button class="round" aria-label={t('more')} disabled={!id} onclick={async () => { await save(); onMore(id); }}><Icon name="sliders" size={22} /></button>
  </header>
  {#if app.info.save_error}<p class="error" role="alert">{t('saveError')} {app.info.save_error}</p>{/if}
  {#if refused}<p class="error" role="alert">{t('notifyOff')}</p>{/if}
  <div class="sheet" style="color:{INK}">
    <Paper color={look.color} strip={34}>
      {#if time.remind}<div class="when"><When note={time} onClick={time.due || note?.done ? undefined : ask} /></div>{/if}
      {#if kind === 'list'}
        <div class="items" class:hand={app.info.settings.handwriting} inert={note?.done} onfocusin={() => (writing = true)} onfocusout={() => (writing = false)}>
          <List bind:this={list} {text} size={textSize(look.font_size, 25)} onChange={(s) => ((text = s), changed())} onBlur={save} />
        </div>
      {:else if kind === 'rich'}
        {#if complex}
          <div class="items" class:hand={app.info.settings.handwriting} style="--c:{look.color}" onfocusin={() => (writing = true)} onfocusout={(e) => away(e)}>
            <complex.RichText bind:this={richText} {text} {rich} size={textSize(look.font_size, 25)} editable={!note?.done} onChange={(s, r) => ((text = s), (rich = r), changed())} onBlur={save} onEditor={(e) => (editor = e)} />
          </div>
        {/if}
      {:else}
      <textarea
        bind:this={area}
        bind:value={text}
        class:hand={app.info.settings.handwriting}
        style="font-size:{textSize(look.font_size, 30)}px"
        placeholder={t(kind === 'time' ? 'timePlaceholder' : 'phonePlaceholder')}
        aria-label={t('newNote')}
        autocapitalize="sentences"
        oninput={changed}
        onfocus={() => (writing = true)}
        onblur={() => ((writing = false), save())}></textarea>
      {/if}
      {#if choosing}
        <Chooser onPick={pick} />
      {:else if reminding && tight}
        <div class="form"><button onclick={() => (document.activeElement as HTMLElement | null)?.blur()}>{t(time.due ? 'reminder' : 'addRemind')}</button></div>
      {:else if reminding}
        {#key time.due}<Reminder note={time} later={asked === 'later' && time.due} onSet={remind} onDone={finish} onClose={setting ? () => ((setting = false), asked === 'later' && onBack()) : undefined} />{/key}
      {/if}
    </Paper>
  </div>
  {#if complex && kind === 'rich' && writing && editor}
    <div class="format" onfocusout={(e) => away(e)}><complex.RichBar {editor} touch size={look.font_size} onImage={() => richText?.choose()} /></div>
  {:else}
  <div class="tools">
    {#each PALETTE as c, i}
      <button class="dot" aria-label={t(COLORS[i])} aria-pressed={look.color === c} onpointerdown={(e) => e.preventDefault()} onclick={() => setLook({ color: c })}><span style="background:{paperColor(c)}"></span></button>
    {/each}
    <button class="aa" aria-label="{t('fontSize')}: {look.font_size}" onpointerdown={(e) => e.preventDefault()} onclick={bigger}>Aa</button>
  </div>
  {/if}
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
  .sheet {
    --kind-h: 72px;
    --form-h: 48px;
    --form-font: 16px;
    --row-h: 48px;
  }
  .sheet :global(.kinds button) {
    font-size: 13px;
  }
  .when {
    position: absolute;
    left: 8px;
    top: 3px;
    max-width: calc(100% - 16px);
    display: flex;
  }
  .when :global(button) {
    height: 28px;
    font-size: 14px;
  }
  .items {
    flex: 1;
    min-height: 0;
    display: flex;
    flex-direction: column;
  }
  /* The list's small parts in a size for fingers. */
  .items :global(li),
  .items :global(.fresh) {
    align-items: center;
  }
  .items :global(.handle),
  .items :global(.x) {
    width: 36px;
    height: 48px;
    margin: -4px 0;
  }
  .items :global(.handle) {
    margin-left: -8px;
  }
  .items :global(li input) {
    width: 24px;
    height: 24px;
    margin: 0 4px 0 -4px;
  }
  .items :global(.yes),
  .items :global(.no) {
    height: 42px;
    font-size: 15px;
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
  .format {
    flex: none;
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
