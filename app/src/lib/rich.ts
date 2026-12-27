// A complex note's formatted text: the editor's document, and the readable text made of it that the lists, the widgets and
// the older versions show. That text is kept next to the document: if the note's text is another one, an older version has
// changed it, and the parts that are the same keep their formatting.

import { getSchema, type JSONContent, type Node } from '@tiptap/core';
import Image from '@tiptap/extension-image';
import { TaskItem, TaskList } from '@tiptap/extension-list';
import { TableCell, TableHeader, TableKit } from '@tiptap/extension-table';
import TextAlign from '@tiptap/extension-text-align';
import { TextStyleKit } from '@tiptap/extension-text-style';
import StarterKit from '@tiptap/starter-kit';

export interface Rich {
  doc: JSONContent;
  text: string;
}

/** With pictures it can't be larger than this; the Rust side refuses it above 6 million bytes. */
export const MAX = 4_500_000;

// A cell with a colour. Versions before 1.6 show it without one, and leave it out if the note is changed there. Only our own
// is taken from what is pasted: the dark cells of a web page would make the text unreadable.
const colored = (cell: Node) =>
  cell.extend({
    addAttributes() {
      return {
        ...this.parent?.(),
        background: {
          default: null,
          parseHTML: (el: HTMLElement) => el.getAttribute('data-color'),
          renderHTML: ({ background: c }: { background?: unknown }) => (/^#[0-9a-f]{6}$/.test(String(c)) ? { 'data-color': c, style: `background-color:${c}` } : {}),
        },
      };
    },
  });

export const extensions = [
  StarterKit.configure({ link: { openOnClick: false, autolink: false, defaultProtocol: 'https' }, heading: { levels: [1, 2, 3] } }),
  TextStyleKit.configure({ lineHeight: false }),
  TextAlign.configure({ types: ['heading', 'paragraph'] }),
  TaskList,
  TaskItem.configure({ nested: true }),
  TableKit.configure({ table: { resizable: false, renderWrapper: true }, tableCell: false, tableHeader: false }),
  colored(TableCell),
  colored(TableHeader),
  // Only what is in the note itself: a picture of a web page would not be shown, and would tell that page who reads it.
  Image.extend({ draggable: false, parseHTML: () => [{ tag: 'img[src^="data:image/"]' }] }).configure({ allowBase64: true }),
];

const schema = getSchema(extensions);

// --- document -> text ---

const inline = (n: JSONContent): string => (n.type === 'hardBreak' ? '\n' : n.type === 'image' ? '🖼' : (n.text ?? (n.content ?? []).map(inline).join('')));

function lines(n: JSONContent): string[] {
  const kids = n.content ?? [];
  const items = (mark: (item: JSONContent, i: number) => string) =>
    kids.flatMap((item, i) => (item.content ?? []).flatMap(lines).map((l, k) => (k ? `  ${l}` : `${mark(item, i)} ${l}`)));
  switch (n.type) {
    case 'bulletList':
      return items(() => '•');
    case 'orderedList':
      return items((_, i) => `${(n.attrs?.start ?? 1) + i}.`);
    case 'taskList':
      return items((item) => (item.attrs?.checked ? '☑' : '☐'));
    case 'table':
      return kids.map((row) => (row.content ?? []).map((cell) => (cell.content ?? []).flatMap(lines).join(' ').replace(/\n/g, ' ')).join(' | '));
    case 'horizontalRule':
      return ['———'];
    case 'blockquote':
      return kids.flatMap(lines);
    default:
      return inline(n).split('\n');
  }
}

const blocks = (doc: JSONContent) => (doc.content ?? []).map((n) => lines(n).join('\n'));

export const textOf = (doc: JSONContent) => blocks(doc).join('\n').trimEnd();

// --- text -> document ---

const paragraph = (text: string): JSONContent => ({ type: 'paragraph', ...(text && { content: [{ type: 'text', text }] }) });

/** `tables`: the lines with bars in them were the rows of tables. */
function fromText(text: string, tables = false): JSONContent[] {
  const out: JSONContent[] = [];
  for (const line of text.split('\n')) {
    const cells = tables ? line.split(' | ') : [];
    if (cells.length > 1) {
      let table = out[out.length - 1];
      const head = table?.type !== 'table' || table.content![0].content!.length !== cells.length;
      if (head) out.push((table = { type: 'table', content: [] }));
      table.content!.push({ type: 'tableRow', content: cells.map((c) => ({ type: head ? 'tableHeader' : 'tableCell', content: [paragraph(c)] })) });
      continue;
    }
    const m = /^([☐☑•])\s(.*)$/.exec(line);
    if (!m) {
      out.push(paragraph(line));
      continue;
    }
    const task = m[1] !== '•';
    const type = task ? 'taskList' : 'bulletList';
    let list = out[out.length - 1];
    if (list?.type !== type) out.push((list = { type, content: [] }));
    list.content!.push({ type: task ? 'taskItem' : 'listItem', ...(task && { attrs: { checked: m[1] === '☑' } }), content: [paragraph(m[2])] });
  }
  return out;
}

/** What the editor has to show for this note. */
export function docOf(text: string, rich?: Rich | null): JSONContent {
  const plain = () => ({ type: 'doc', content: fromText(text) });
  if (!rich) return plain();
  try {
    // One written by a later version may have something in it that is not known here.
    schema.nodeFromJSON(rich.doc).check();
  } catch {
    return plain();
  }
  if (rich.text === text) return rich.doc;
  const had = rich.doc.content ?? [];
  const texts = blocks(rich.doc);
  let rest = text;
  let [from, to] = [0, had.length];
  while (from < to && (rest === texts[from] || rest.startsWith(`${texts[from]}\n`))) rest = rest.slice(texts[from++].length + 1);
  // Empty lines at the end are not in the text.
  while (to > from && !texts[to - 1]) to--;
  const tail = to;
  while (to > from && (rest === texts[to - 1] || rest.endsWith(`\n${texts[to - 1]}`))) rest = rest.slice(0, -texts[--to].length - 1);
  const middle = rest ? fromText(rest, had.slice(from, to).some((n) => n.type === 'table')) : [];
  const content = [...had.slice(0, from), ...middle, ...had.slice(to, tail)];
  return { type: 'doc', content: content.length ? content : [paragraph('')] };
}

/** The document as it is kept: without the empty paragraphs the editor puts at the end. */
export function tidy(doc: JSONContent): JSONContent {
  const content = [...(doc.content ?? [])];
  while (content.length > 1 && content[content.length - 1].type === 'paragraph' && !content[content.length - 1].content) content.pop();
  return { ...doc, content };
}

/** The same for two equal documents, whatever the order of their fields is. */
export const canon = (v: unknown): string =>
  JSON.stringify(v, (_, x) => (x && typeof x === 'object' && !Array.isArray(x) ? Object.fromEntries(Object.entries(x).sort(([a], [b]) => (a < b ? -1 : 1))) : x));

// --- pictures and links ---

/** A picture made small enough for a note. */
export async function picture(file: Blob): Promise<string> {
  const img = await createImageBitmap(file);
  const k = Math.min(1, 1000 / Math.max(img.width, img.height));
  const c = document.createElement('canvas');
  [c.width, c.height] = [Math.max(1, Math.round(img.width * k)), Math.max(1, Math.round(img.height * k))];
  const g = c.getContext('2d')!;
  g.drawImage(img, 0, 0, c.width, c.height);
  img.close();
  const webp = c.toDataURL('image/webp', 0.82);
  if (webp.startsWith('data:image/webp')) return webp;
  // This web view can't make WebP; JPEG has no transparent parts.
  g.globalCompositeOperation = 'destination-over';
  g.fillStyle = '#fff';
  g.fillRect(0, 0, c.width, c.height);
  return c.toDataURL('image/jpeg', 0.82);
}

/** What was typed as a link, as an address that can be opened; '' if it can't be one. */
export function address(typed: string): string {
  const s = typed.trim();
  if (!s || /\s/.test(s)) return '';
  if (/^(https?:\/\/|mailto:|tel:)./i.test(s)) return s;
  if (/^[^/@]+@[^/@]+\.[^/@]+$/.test(s)) return `mailto:${s}`;
  return /^[a-z][a-z0-9+.-]*:(?!\d)/i.test(s) ? '' : `https://${s}`;
}
