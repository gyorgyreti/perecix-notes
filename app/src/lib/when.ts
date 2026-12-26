// The times of reminders. They are the wall clock's, without a time zone: "2026-12-28T09:00" (see notes-core/remind.rs).
import type { Remind, Unit } from './api';
import { app, t } from './info.svelte';

const DAYS = {
  hu: ['vasárnap', 'hétfő', 'kedd', 'szerda', 'csütörtök', 'péntek', 'szombat'],
  en: ['Sunday', 'Monday', 'Tuesday', 'Wednesday', 'Thursday', 'Friday', 'Saturday'],
};
const MONTHS = {
  hu: ['jan.', 'febr.', 'márc.', 'ápr.', 'máj.', 'jún.', 'júl.', 'aug.', 'szept.', 'okt.', 'nov.', 'dec.'],
  en: ['Jan', 'Feb', 'Mar', 'Apr', 'May', 'Jun', 'Jul', 'Aug', 'Sep', 'Oct', 'Nov', 'Dec'],
};

const two = (n: number) => String(n).padStart(2, '0');

export const dateOf = (d: Date) => `${d.getFullYear()}-${two(d.getMonth() + 1)}-${two(d.getDate())}`;
export const timeOf = (d: Date) => `${two(d.getHours())}:${two(d.getMinutes())}`;
export const stamp = (d: Date) => `${dateOf(d)}T${timeOf(d)}`;

export function parseStamp(s: string): Date | null {
  const m = /^(\d{4})-(\d\d)-(\d\d)T(\d\d):(\d\d)/.exec(s);
  return m && new Date(+m[1], +m[2] - 1, +m[3], +m[4], +m[5]);
}

const clock = (d: Date) => `${d.getHours()}:${two(d.getMinutes())}`;

function monthDay(d: Date) {
  const month = MONTHS[app.info.lang][d.getMonth()];
  return app.info.lang === 'hu' ? `${month} ${d.getDate()}.` : `${d.getDate()} ${month}`;
}

/** "ma 15:00", "holnap 9:00", "dec. 28. 9:00" */
export function sayTime(d: Date, now: Date): string {
  const day = (x: Date) => Date.UTC(x.getFullYear(), x.getMonth(), x.getDate()) / 86400000;
  const near = { '-1': 'yesterday', '0': 'today', '1': 'tomorrow' } as const;
  const key = near[String(day(d) - day(now)) as keyof typeof near];
  if (key) return `${t(key)} ${clock(d)}`;
  if (d.getFullYear() === now.getFullYear()) return `${monthDay(d)} ${clock(d)}`;
  return app.info.lang === 'hu' ? `${d.getFullYear()}. ${monthDay(d)} ${clock(d)}` : `${monthDay(d)} ${d.getFullYear()} ${clock(d)}`;
}

/** What is written on a note about its reminder. */
export function sayRemind(r: Remind, due: boolean, now: Date): string {
  const at = parseStamp(r.at);
  const next = parseStamp(r.later ?? r.at);
  if (!at || !next) return '';
  if (due) return dateOf(next) === dateOf(now) ? `${t('now')}, ${clock(next)}` : sayTime(next, now);
  if (!r.repeat || r.later) return sayTime(next, now);
  const { unit, every } = r.repeat;
  const from = parseStamp(r.repeat.from ?? r.at) ?? at;
  const hu = app.info.lang === 'hu';
  const day = DAYS[app.info.lang][at.getDay()];
  const often = every > 1;
  const texts: Record<Unit, string> = hu
    ? {
        day: often ? `${every} naponta` : 'naponta',
        weekday: 'hétköznap',
        week: often ? `${every} hetente, ${day}` : `minden ${day}`,
        month: `${often ? `${every} havonta` : 'havonta'}, ${from.getDate()}.`,
        year: `${often ? `${every} évente` : 'évente'}, ${monthDay(from)}`,
      }
    : {
        day: often ? `every ${every} days` : 'every day',
        weekday: 'weekdays',
        week: often ? `every ${every} weeks, ${day}` : `every ${day}`,
        month: `${often ? `every ${every} months` : 'every month'}, day ${from.getDate()}`,
        year: `${often ? `every ${every} years` : 'every year'}, ${monthDay(from)}`,
      };
  return `${texts[unit]} ${clock(at)}`;
}
