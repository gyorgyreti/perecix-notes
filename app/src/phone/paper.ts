import type { Note } from '../lib/api';
import { app } from '../lib/info.svelte';

export const INK = '#2b2a28';

export function mix(a: string, b: string, t: number): string {
  const ch = (s: string, i: number) => parseInt(s.slice(i, i + 2), 16);
  return '#' + [1, 3, 5].map((i) => Math.round(ch(a, i) + (ch(b, i) - ch(a, i)) * t).toString(16).padStart(2, '0')).join('');
}

/** Éjszaka a papír 17%-kal sötétebb; a tárolt szín nem változik. Ugyanígy rajzol a widget is (Paper.kt). */
export const paperColor = (hex: string) => (app.dark ? mix(hex, '#17191c', 0.17) : hex);

/** A gépen beállított betűméretből (alapja 12) telefonon jól olvasható méret. */
export const textSize = (fontSize: number, base: number) =>
  Math.min(44, Math.max(14, base * Math.pow(fontSize / 12, 0.7) * (app.info.settings.handwriting ? 1 : 0.8)));

/** A gépen bármilyen szögben állhat egy cetli; a telefon két oszlopában csak enyhén dőlhet. */
export const tilt = (n: Pick<Note, 'rotation'>) => Math.min(5, Math.max(-5, n.rotation));

/** A cetlik két oszlopba osztása becsült magasság szerint, a legújabbal kezdve. */
export function columns(notes: Note[]): [Note[], Note[]] {
  const out: [Note[], Note[]] = [[], []];
  const height = [0, 0];
  for (const n of notes) {
    const perLine = Math.max(6, 340 / textSize(n.font_size, 23));
    const lines = n.text.split('\n').reduce((sum, l) => sum + Math.max(1, Math.ceil(l.length / perLine)), 0);
    const i = height[0] <= height[1] ? 0 : 1;
    out[i].push(n);
    height[i] += 60 + Math.max(2, Math.min(8, lines)) * textSize(n.font_size, 23) * 1.25;
  }
  return out;
}
