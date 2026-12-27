# Perecix Notes: plans

Ideas and decisions that are not made yet.

## Done, decided

- 1.0.0: Post-it's new name is Perecix Notes. A completely rewritten app (Tauri, Svelte, Rust, the same base as Perecix
  Safe's): its own main window in place of the control page in the browser, English and Hungarian interface, installer,
  automatic update. The old notes, settings and the sign-in are taken over, the sync's format has not changed.
- 1.3.0: types (standard, list, time), reminders with repetition, folding, the trash, sharing into Notes on Android. No ready
  times are offered for a reminder on purpose. What older versions don't know is in a file of its own, see the README.
- 1.4.0: complex notes: formatted text, tables, lists, pictures and links, with a floating bar of two rows that is there
  whenever the cursor is in the note.
- 1.6.0: a third row in that bar while the cursor is in a table, for its rows, columns and cells.
- *Dropped* (they cost money): Apple signing and notarisation, Windows code signing. This is why the first start needs
  "Open Anyway" on a Mac and "Run anyway" on Windows.

## Smaller improvements

- **A tab for the hidden state**: while the notes are hidden, a small tab ("📝 3") at the edge of the screen would show
  it, and a click would bring them back. (The grey, crossed-out tray icon is done.)
- *Dropped*: "Hide all" ending by itself. It is not needed; the notes come back when the computer is unlocked or wakes up.
- Links in the note that can be clicked; a daily automatic backup; cleaning up done notes; recognising a time in the text.

## Put off for later: sharing notes with others

The **content** (text) of some notes can be shared with others, in sync. The look (place, size, colour, visibility and so
on) stays everyone's own, which is why the data model has to be split in two already in step 1.

- Handling: right-click → **Share…** → e-mail address(es); a 👥 icon in the header (tooltip: with whom, who changed it
  last); "Stop sharing" / "Leave the sharing".
- When edited at the same time, the later one wins, but the overwritten version is kept (a "conflict" mark, brought back
  with one click).
- Two possible ways:
  1. **One Drive file for each shared note** (`drive.file` permission, not a sensitive one either), with Google's own
     sharing. No server; the recipient has to accept it once (Google's file picker). It has to be checked whether the file
     picker works in the app's window.
  2. **A cloud of our own (e.g. Firebase)**: more convenient (without accepting, it appears almost at once), but a project
     of our own has to be run, and the shared content is stored with us.
- Open questions: whether the done (✓) state should be shared; which way to choose.
