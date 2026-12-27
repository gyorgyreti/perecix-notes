// What the bar can do with the table the cursor is in. Rows and columns move by moving their neighbour to their other side,
// so the cursor and what is selected stay where they are. Merged cells go together. A header row stays at the top.

import type { Command as Act, Editor } from '@tiptap/core';
import { type EditorState, TextSelection, type Transaction } from '@tiptap/pm/state';
import { addRowBefore, CellSelection, deleteColumn, deleteRow, isInTable, mergeCells, rowIsHeader, selectedRect, splitCell, type TableRect } from '@tiptap/pm/tables';

/** From the first to before the last, of rows or of columns. */
type Span = [number, number];

/** The smallest group of whole rows (or columns) around these that no merged cell reaches out of. */
function whole({ map }: TableRect, [from, to]: Span, rows: boolean): Span {
  for (;;) {
    // Every cell that has a part in them, also one that begins outside: `cellsInRect` would leave that out.
    const seen = map.map.filter((_, i) => ((n) => n >= from && n < to)(rows ? Math.floor(i / map.width) : i % map.width));
    const cells = [...new Set(seen)].map((pos) => map.findCell(pos));
    const [a, b] = [Math.min(...cells.map((c) => (rows ? c.top : c.left))), Math.max(...cells.map((c) => (rows ? c.bottom : c.right)))];
    if (a >= from && b <= to) return [from, to];
    [from, to] = [Math.min(a, from), Math.max(b, to)];
  }
}

/** The group with the cursor and the one it changes places with. */
function pair(rect: TableRect, rows: boolean, forward: boolean): [Span, Span] | null {
  const { map, table } = rect;
  const size = rows ? map.height : map.width;
  const mine = whole(rect, rows ? [rect.top, rect.bottom] : [rect.left, rect.right], rows);
  const at = forward ? mine[1] : mine[0] - 1;
  if (at < 0 || at >= size) return null;
  const other = whole(rect, [at, at + 1], rows);
  if (rows && Math.min(mine[0], other[0]) === 0 && rowIsHeader(map, table, 0)) return null;
  return [mine, other];
}

function move(tr: Transaction, rect: TableRect, rows: boolean, forward: boolean) {
  const found = pair(rect, rows, forward);
  if (!found) return;
  const { map, table, tableStart } = rect;
  const swap = (mine: Span, other: Span) => {
    const nodes = tr.doc.slice(...other).content;
    tr.delete(...other).insert(forward ? mine[0] : mine[1] - (other[1] - other[0]), nodes);
  };
  const starts: number[] = [];
  table.forEach((_, offset) => starts.push(tableStart + offset));
  starts.push(tableStart + table.content.size);
  const [mine, other] = found;
  if (rows) return swap([starts[mine[0]], starts[mine[1]]], [starts[other[0]], starts[other[1]]]);
  for (let row = 0; row < map.height; row++) {
    // The cells of the group that begin in this row: they are next to each other in it.
    const cells = ([from, to]: Span): Span | null => {
      const all = map.cellsInRect({ left: from, right: to, top: row, bottom: row + 1 });
      const last = all[all.length - 1];
      return all.length ? [tableStart + all[0], tableStart + last + table.nodeAt(last)!.nodeSize] : null;
    };
    const [a, b] = [cells(mine), cells(other)];
    // What moves keeps the row's length, so the places in the other rows are still right.
    if (a && b) swap(a, b);
  }
}

/** The cells to merge: the selected ones, or this one and the next to the right (cells can't be selected on a phone). */
function toMerge(state: EditorState): CellSelection | null {
  const { selection, doc } = state;
  if (selection instanceof CellSelection && selection.$anchorCell.pos !== selection.$headCell.pos) return selection;
  const { map, tableStart, top, left, right } = selectedRect(state);
  if (right >= map.width) return null;
  const cell = (col: number) => tableStart + map.map[top * map.width + col];
  return CellSelection.create(doc, cell(left), cell(right));
}

/** What `mergeCells` looks at, with these cells selected. */
const only = (selection: CellSelection, tr?: Transaction) => ({ selection, tr }) as unknown as EditorState;

const merge: Act = ({ state, tr, dispatch }) => {
  const cells = toMerge(state);
  if (!cells) return false;
  if (!mergeCells(only(cells, tr), dispatch)) return false;
  // A selected cell would be overwritten by the next letter.
  const { $anchorCell } = tr.selection as CellSelection;
  tr.setSelection(TextSelection.near(tr.doc.resolve($anchorCell.pos + $anchorCell.nodeAfter!.nodeSize - 1), -1));
  return true;
};

const mover = (rows: boolean, forward: boolean): Act => ({ state, tr }) => (move(tr, selectedRect(state), rows, forward), true);

export const acts = { merge, rowUp: mover(true, false), rowDown: mover(true, true), colBack: mover(false, false), colOn: mover(false, true) };

/** What can be done at the cursor; null outside tables. */
export function tableAt(editor: Editor) {
  const { state } = editor;
  if (!isInTable(state)) return null;
  const rect = selectedRect(state);
  const cells = toMerge(state);
  const header = rowIsHeader(rect.map, rect.table, 0);
  return {
    header,
    color: (rect.table.nodeAt(rect.map.map[rect.top * rect.map.width + rect.left])?.attrs.background as string | null) ?? '',
    above: !(header && rect.top === 0) && addRowBefore(state),
    rowUp: !!pair(rect, true, false),
    rowDown: !!pair(rect, true, true),
    colBack: !!pair(rect, false, false),
    colOn: !!pair(rect, false, true),
    rowDel: deleteRow(state),
    colDel: deleteColumn(state),
    merge: !!cells && mergeCells(only(cells)),
    split: splitCell(state),
  };
}
