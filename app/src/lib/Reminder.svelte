<script lang="ts">
  import type { Note, Remind, Unit } from './api';
  import { now } from './clock.svelte';
  import { app, t } from './info.svelte';
  import { dateOf, parseStamp, sayTime, stamp, timeOf } from './when';
  import './form.css';

  // Setting a reminder, or while it speaks: done, or when it should speak again.
  // `later`: it opens at that at once. `onClose` is missing where there is nothing to go back to.
  let {
    note,
    later = false,
    onSet,
    onDone,
    onClose,
  }: { note: Pick<Note, 'remind' | 'due'>; later?: boolean; onSet: (r: Remind | null) => void; onDone?: () => void; onClose?: () => void } = $props();

  type Choice = '' | Unit | 'own';
  const CHOICES: { v: Choice; key: Parameters<typeof t>[0] }[] = [
    { v: '', key: 'once' },
    { v: 'day', key: 'daily' },
    { v: 'weekday', key: 'weekdays' },
    { v: 'week', key: 'weekly' },
    { v: 'month', key: 'monthly' },
    { v: 'year', key: 'yearly' },
    { v: 'own', key: 'ownRepeat' },
  ];
  const OWN: { v: Unit; key: Parameters<typeof t>[0] }[] = [
    { v: 'day', key: 'everyDays' },
    { v: 'week', key: 'everyWeeks' },
    { v: 'month', key: 'everyMonths' },
    { v: 'year', key: 'everyYears' },
  ];

  // svelte-ignore state_referenced_locally
  const old = note.remind;
  const at = old && parseStamp(old.at);
  let day = $state(at ? dateOf(at) : '');
  let hour = $state(at ? timeOf(at) : '');
  let choice = $state<Choice>(old?.repeat ? (old.repeat.every > 1 ? 'own' : old.repeat.unit) : '');
  let every = $state<number | null>(old?.repeat?.every ?? null);
  let unit = $state<Unit>(old?.repeat && old.repeat.unit !== 'weekday' ? old.repeat.unit : 'day');

  // svelte-ignore state_referenced_locally
  let putting = $state(later);
  let count = $state<number | null>(null);
  let measure = $state<'60000' | '3600000' | 'days' | 'exact'>('3600000');

  const exact = $derived(day && hour ? parseStamp(`${day}T${hour}`) : null);
  const target = $derived.by(() => {
    if (!putting || measure === 'exact') return exact && exact > now() ? exact : null;
    if (!count || count <= 0) return null;
    const d = new Date(now());
    if (measure === 'days') d.setDate(d.getDate() + count);
    else d.setTime(d.getTime() + count * +measure);
    d.setTime(d.getTime() + 30000); // to the nearest minute
    return Number.isNaN(d.getTime()) || d.getFullYear() > 9999 || (measure === 'days' && !Number.isInteger(count)) ? null : d;
  });
  const owned = $derived(choice !== 'own' || (!!every && every >= 1 && Number.isInteger(every)));

  function set() {
    if (!target || !owned) return;
    const repeat = choice === 'own' ? { unit, every: every! } : choice ? { unit: choice, every: 1 } : undefined;
    onSet({ at: stamp(target), repeat });
  }
  function putOff() {
    if (target && old) onSet({ ...$state.snapshot(old), later: stamp(target) });
  }
  function open() {
    [day, hour, count] = ['', '', null];
    putting = true;
  }
  // Android shows nothing in an empty date or time field, not even what it is for.
  const bare = $derived(app.info.platform === 'android');
  const missing = $derived(exact && !target ? t('giveLater') : t('setIt'));
</script>

{#snippet dayAndHour()}
  <div class="line">
    <span class="field wide"><input type="date" aria-label={t('day')} min={dateOf(now())} max="9999-12-31" bind:value={day} />{#if bare && !day}<i>{t('day')}</i>{/if}</span>
    <span class="field"><input type="time" aria-label={t('hour')} bind:value={hour} />{#if bare && !hour}<i>{t('hour')}</i>{/if}</span>
  </div>
{/snippet}

{#if putting}
  <form class="form" novalidate onsubmit={(e) => (e.preventDefault(), putOff())}>
    <div class="line">
      {#if measure !== 'exact'}<input type="number" min="1" max="9999" inputmode="numeric" aria-label={t('howMuch')} bind:value={count} />{/if}
      <select class="wide" aria-label={t('howMuch')} bind:value={measure}>
        <option value="60000">{t('inMinutes')}</option>
        <option value="3600000">{t('inHours')}</option>
        <option value="days">{t('inDays')}</option>
        <option value="exact">{t('exactly')}</option>
      </select>
    </div>
    {#if measure === 'exact'}{@render dayAndHour()}{/if}
    <div class="line">
      <button type="button" onclick={() => (later ? onClose?.() : (putting = false))}>{t('cancel')}</button>
      <button class="yes wide" style="flex-grow:2.2" disabled={!target}>{target ? t('remindAt').replace('{when}', sayTime(target, now())) : t('giveLater')}</button>
    </div>
  </form>
{:else if note.due}
  <div class="form">
    <div class="line">
      <button class="yes" onclick={onDone}>{t('markDone')}</button>
      <button onclick={open}>{t('later')}</button>
    </div>
  </div>
{:else}
  <form class="form" novalidate onsubmit={(e) => (e.preventDefault(), set())}>
    {@render dayAndHour()}
    <select aria-label={t('repeat')} bind:value={choice}>
      {#each CHOICES as c}<option value={c.v}>{t(c.key)}</option>{/each}
    </select>
    {#if choice === 'own'}
      <div class="line">
        <input type="number" min="1" max="999" step="1" inputmode="numeric" aria-label={t('howOften')} bind:value={every} />
        <select class="wide" aria-label={t('repeat')} bind:value={unit}>
          {#each OWN as o}<option value={o.v}>{t(o.key)}</option>{/each}
        </select>
      </div>
    {/if}
    <div class="line">
      {#if old}<button type="button" title={t('noRemindHint')} onclick={() => onSet(null)}>{t('noRemind')}</button>{/if}
      {#if onClose}<button type="button" onclick={onClose}>{t('cancel')}</button>{/if}
      <button class="yes wide" disabled={!target || !owned}>{missing}</button>
    </div>
  </form>
{/if}
