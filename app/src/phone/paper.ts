import type { Note } from '../lib/api';
import { app } from '../lib/info.svelte';
import { parseList } from '../lib/list';

export const INK = '#2b2a28';

export function mix(a: string, b: string, t: number): string {
  const ch = (s: string, i: number) => parseInt(s.slice(i, i + 2), 16);
  return '#' + [1, 3, 5].map((i) => Math.round(ch(a, i) + (ch(b, i) - ch(a, i)) * t).toString(16).padStart(2, '0')).join('');
}

/** At night the paper is 17% darker; the stored colour does not change. The widget draws the same way (Paper.kt). */
export const paperColor = (hex: string) => (app.dark ? mix(hex, '#17191c', 0.17) : hex);

/** From the font size set on the computer (12 by default), one easy to read on a phone. */
export const textSize = (fontSize: number, base: number) =>
  Math.min(44, Math.max(14, base * Math.pow(fontSize / 12, 0.7) * (app.info.settings.handwriting ? 1 : 0.8)));

/** On a computer a note can stand at any angle; in the phone's two columns it can only be tilted slightly. */
export const tilt = (n: Pick<Note, 'rotation'>) => Math.min(5, Math.max(-5, n.rotation));

/** Divides the notes into two columns by estimated height, starting with the newest. */
export function columns(notes: Note[]): [Note[], Note[]] {
  const out: [Note[], Note[]] = [[], []];
  const height = [0, 0];
  for (const n of notes) {
    const perLine = Math.max(6, 340 / textSize(n.font_size, 23));
    const flat = n.folded && !n.due && !n.done;
    const lines = flat ? 1 : n.kind === 'list' ? parseList(n.text).items.length + 1 : n.text.split('\n').reduce((sum, l) => sum + Math.max(1, Math.ceil(l.length / perLine)), 0);
    const i = height[0] <= height[1] ? 0 : 1;
    out[i].push(n);
    height[i] += (flat ? 45 : 60) + Math.max(flat ? 1 : 2, Math.min(8, lines)) * textSize(n.font_size, 23) * 1.25;
  }
  return out;
}
