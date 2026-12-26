import { addPluginListener, invoke } from '@tauri-apps/api/core';
import { getCurrentWebviewWindow } from '@tauri-apps/api/webviewWindow';

/** The type of a note; '' is the standard one. A later version may know more. */
export const KINDS = ['', 'list', 'time', 'rich'] as const;
export type Kind = (typeof KINDS)[number];

export type Unit = 'day' | 'weekday' | 'week' | 'month' | 'year';

export interface Remind {
  at: string;
  repeat?: { unit: Unit; every: number; from?: string };
  /** Put off until this. */
  later?: string;
}

export interface Note {
  id: string;
  text: string;
  color: string;
  x: number | null;
  y: number | null;
  w: number;
  h: number;
  rotation: number;
  opacity: number;
  topmost: boolean;
  visible: boolean;
  done: boolean;
  font_size: number;
  updated: number;
  kind?: string;
  remind?: Remind | null;
  folded?: boolean;
  /** The formatted text of a complex note, see rich.ts. */
  rich?: unknown;
  /** Its reminder speaks now. */
  due?: boolean;
}

export interface Trashed extends Note {
  deleted_at: number;
}

export type HotkeyAction = 'new' | 'toggle' | 'clickthrough';

export type Edge = 'left' | 'right' | 'top' | 'bottom';

export interface Settings {
  language: 'system' | 'hu' | 'en';
  theme: 'system' | 'light' | 'dark';
  tooltips: boolean;
  clickthrough: boolean;
  hotkey_new: string;
  hotkey_toggle: string;
  hotkey_clickthrough: string;
  /** Only on computers. */
  tab: { visible: boolean; edge: Edge; monitor: string; ratio: number; moved: number };
  /** Only on phones. */
  handwriting: boolean;
  started: boolean;
  pinned: string[];
}

export interface Info {
  version: string;
  platform: 'windows' | 'macos' | 'linux' | 'android' | 'ios';
  lang: 'hu' | 'en';
  hidden_all: boolean;
  save_error: string | null;
  hotkeys_taken: HotkeyAction[];
  settings: Settings;
}

export interface SyncStatus {
  available: boolean;
  signed_in: boolean;
  need_relogin: boolean;
  email: string;
  busy: boolean;
  error: '' | 'e_offline' | 'e_google';
  last_sync: number;
}

export interface UpdateInfo {
  version: string;
}

/** Where the editing bar of a note is, from the paper's centre. */
export interface BarPlace {
  x: number;
  y: number;
  below: boolean;
}

export const PALETTE = ['#fff799', '#ffb8d9', '#c2f5b5', '#b3dcff', '#ffd08a', '#dcc2ff'] as const;
export const ARRANGE = ['grid', 'color', 'cascade', 'right', 'top', 'board', 'straighten'] as const;

export const api = {
  info: () => invoke<Info>('get_info'),
  notes: () => invoke<Note[]>('list_notes'),
  note: (id: string) => invoke<Note | null>('get_note', { id }),
  ready: (id: string) => invoke<void>('note_ready', { id }),
  update: (id: string, patch: Partial<Note>) => invoke<void>('update_note', { id, patch }),
  create: () => invoke<Note>('create_note'),
  remove: (id: string) => invoke<void>('delete_note', { id }),
  /** The ✓: the note is done, or if its reminder repeats and speaks now, this time of it. */
  finish: (id: string) => invoke<void>('finish_note', { id }),
  trash: () => invoke<Trashed[]>('list_trash'),
  restore: (id: string) => invoke<void>('restore_note', { id }),
  purge: (ids: string[]) => invoke<void>('purge_notes', { ids }),
  resetPosition: (id: string) => invoke<void>('reset_position', { id }),
  drag: (id: string) => invoke<void>('drag_note', { id }),
  layout: (id: string, w: number, h: number, rotation: number, commit: boolean) => invoke<void>('layout_note', { id, w: Math.round(w), h: Math.round(h), rotation, commit }),
  /** The room for the editing bar beside the note: its whole size, and how high it is now. */
  bar: (id: string, size: [number, number] | null, open: number) => invoke<BarPlace | null>('note_bar', { id, size, open }),
  openLink: (url: string) => invoke<void>('open_link', { url }),
  menu: (id: string) => invoke<void>('note_menu', { id }),
  arrange: (mode: string) => invoke<void>('arrange', { mode }),
  hideAll: (on: boolean) => invoke<void>('set_hidden_all', { on }),
  settings: (patch: Partial<Settings>) => invoke<void>('set_settings', { patch }),
  autostart: () => invoke<boolean>('get_autostart'),
  setAutostart: (on: boolean) => invoke<void>('set_autostart', { on }),
  sync: () => invoke<SyncStatus>('sync_status'),
  login: () => invoke<void>('sync_login'),
  logout: () => invoke<void>('sync_logout'),
  syncNow: () => invoke<void>('sync_now'),
  updateCheck: () => invoke<UpdateInfo | null>('update_check'),
  updatePending: () => invoke<UpdateInfo | null>('update_pending'),
  updateInstall: () => invoke<void>('update_install'),
  quit: () => invoke<void>('quit'),
  tabLook: () => invoke<{ edge: Edge; dragging: boolean }>('tab_look'),
  tabDragStart: () => invoke<void>('tab_drag_start'),
  tabDragEnd: () => invoke<void>('tab_drag_end'),
  tabToggle: () => invoke<void>('tab_toggle'),
  tabClose: () => invoke<void>('tab_close'),
  tabHeight: (h: number) => invoke<void>('tab_height', { h }),
  /** From the tab: a new note, hiding or showing all, the click-through mode, or the main window. */
  tabDo: (what: HotkeyAction | 'open' | 'settings') => invoke<void>('tab_do', { what }),
};

/** What only the phone has: the commands of the Rust side and of the Kotlin plugin. */
export const phone = {
  create: (patch: Partial<Note>) => invoke<Note>('create_note', { patch }),
  pin: (id: string, on: boolean) => invoke<void>('pin_note', { id, on }),
  route: () => invoke<{ route?: string }>('plugin:notes-mobile|route').then((r) => r.route),
  onRoute: (f: () => void) => addPluginListener('notes-mobile', 'route', f),
  keyboard: () => invoke<void>('plugin:notes-mobile|keyboard'),
  notifications: () => invoke<{ allowed: boolean }>('plugin:notes-mobile|notifications').then((r) => r.allowed),
  /** The app goes to the background, as with the Home button. */
  leave: () => invoke<void>('plugin:notes-mobile|leave'),
  /** False if the home screen does not let the app place a widget. */
  widget: (id = '') => invoke<{ asked: boolean }>('plugin:notes-mobile|widget', { id }).then((r) => r.asked),
  theme: (dark: boolean, color: string) => invoke<void>('plugin:notes-mobile|theme', { dark, color }),
};

/** Subscribes to the app's events; the returned function unsubscribes. */
export function on<T>(events: Record<string, (payload: T & any) => void>): () => void {
  const win = getCurrentWebviewWindow();
  const subs = Object.entries(events).map(([name, f]) => win.listen(name, (e) => f(e.payload as any)));
  return () => subs.forEach((s) => s.then((un) => un()));
}

export const errText = (e: unknown) => (e instanceof Error ? e.message : String(e));
