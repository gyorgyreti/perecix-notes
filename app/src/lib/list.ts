// A list is kept in the note's text, one item a line, with ☐ or ☑ before it; a first line without a mark is the title.
// So the versions that know no lists show it as a readable note too, and what is written there comes back as an item.

export interface Item {
  text: string;
  done: boolean;
}
export interface List {
  title: string;
  items: Item[];
}

const MARK = /^\s*([☐☑])\s?(.*)$/;

export function parseList(text: string): List {
  const lines = text.split('\n').filter((l) => l.trim());
  const title = lines.length && !MARK.test(lines[0]) ? lines.shift()!.trim() : '';
  return {
    title,
    items: lines.map((l) => {
      const m = MARK.exec(l);
      return m ? { text: m[2], done: m[1] === '☑' } : { text: l.trim(), done: false };
    }),
  };
}

/** How many are ticked, such as "1/4", or nothing for an empty list. */
export const listCount = ({ items }: List) => (items.length ? { n: items.filter((i) => i.done).length, all: items.length } : null);

export function listText({ title, items }: List): string {
  const lines = items.map((i) => `${i.done ? '☑' : '☐'} ${i.text}`);
  return (title.trim() ? [title, ...lines] : lines).join('\n');
}
