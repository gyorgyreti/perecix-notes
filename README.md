# Perecix Notes

[Magyarul](README.hu.md)

Sticky notes that stay on your screen, above every window, for Windows and macOS, and the same notes on your Android
phone. Available in English and Hungarian.

- `crates/notes-core`: the core: data model, storage, merging, taking over the old data, arranging (Rust, with tests)
- `app/src-tauri`: the app (Tauri 2): note windows, tray icon, hotkeys, sync, update; the phone's part is in the
  `src/mobile` folder
- `app/src`: the interface (Svelte + TypeScript): the note and the main window, the phone's in the `phone` folder
- `crates/tauri-plugin-notes-mobile`: the Android widgets, notifications and the background sync (Kotlin)
- [perecix-common](https://github.com/gyorgyreti/perecix-common): what the Perecix apps have in common (the tab at the edge of
  the screen, the parts of the main window and the settings, the logo, the colours, updating, starting with the system) is in a repository of its own
- `.github/workflows`: GitHub builds and releases the installers with these

## Installing

### Windows

1. Download `Perecix.Notes_…_x64-setup.exe` from the **Releases** page
   (https://github.com/gyorgyreti/perecix-notes/releases/latest) and start it. The app is not signed, so Windows
   (SmartScreen) warns the first time: **More info → Run anyway**.
2. No administrator rights are needed: it is installed into your own user folder (`%LOCALAPPDATA%\Perecix Notes`).

The data is in `%APPDATA%\Perecix Notes`. **Uninstalling:** in Settings, among the apps; the notes' folder stays.

### macOS (Apple silicon and Intel)

1. Download the `.dmg` from the **Releases** page, open it, and drag **Perecix Notes** onto the **Applications** folder.
2. **First start:** the app is not signed with an Apple certificate. Double-click it → **Done**, then **System Settings →
   Privacy & Security** → **Open Anyway**. This is needed only once.
3. The app runs in the menu bar (no Dock icon). The data is in `~/Library/Application Support/Perecix Notes`.

### Android (from 7.0)

1. Download `perecix-notes-….apk` from the **Releases** page on the phone and open it. The first time Android asks whether
   the browser may install apps: this has to be allowed.
2. Sign in with the Google account you use on your computer, or start without Google.

- **Board:** tap a note to write on it, ✓ marks it done, a long press brings the type, the colour, the text
  size, the tilt, folding and deleting.
- **On the home screen:** a note in its own shape, or all of them in a list that can be scrolled. ✓ works there too.
- **Reminders:** a notification comes to the minute, with **Done** and **Later** on it, even if the app is not running.
- **Sharing from another app:** share a text or a link in any app, choose **New note**, and it is there as a note.
- **Keep in front:** the note stays out as a notification, readable on the lock screen too. The **Take down** button
  removes it.
- **Sync:** while the app is open, changes get over within seconds; the widgets are refreshed at least every 15 minutes,
  which is Android's limit. You can write without a network too, the change goes up later.
- The phone does not change the place, size and opacity set on the computer.

### Updating

The app looks for a newer version at start and every 6 hours. If there is one, a bar appears at the top of the main
window: **Update now**. The notes and the settings are kept, and the app restarts by itself. It accepts only an update made
with its own signing key.

## Moving over from the old Post-it program

The app used to be called Post-it. At the first start Perecix Notes:

- stops the running old program, and takes over the notes, the settings, the Google sign-in and the automatic start (from
  the installed version and from the one run from source with `start.bat` too);
- stays Hungarian even if the system has another language (it can be switched in the Settings);
- does not change or delete the old program's files.

The old program can be uninstalled after that. Its control page in the browser and its local HTTP API are gone.

What kept its old name: the file in Drive's hidden folder (`postit.json`). Because of this the old and the new program see
the same notes until you have moved over on every computer.

## Using it

**The tab:** a small tab sits at the edge of the screen. Mouse over it: a new note, hiding or showing all the notes, the
click-through mode, and the pencil that opens the main window. Drag it to any edge of any screen; it lands
exactly where you see it while dragging, and the tabs of the other Perecix apps make room for it (one it has only pushed aside springs back). Right-click on it, or the tray icon's menu, hides it.

**On the note**

- Moving: grab it anywhere and drag. Writing: click on it. Leaving the text: Esc or a click elsewhere. Everything is saved
  by itself.
- Resizing: with the folded bottom right corner. Rotating: scroll on the header (finer with Shift).
- `✓` done (it turns green and disappears, and can be brought back from the main window's **Done** page), `×` hides it
  (an empty note is deleted for good).
- Folding to one line: double-click on the header; the same opens it again.
- Right-click: type, reminder, colour, rotation, opacity, text size, always on top, fold, hide, delete.

**Types:** an empty note asks what it should be. If you simply start typing, it is a standard one. The type can be changed
later, the text stays.

- **Standard:** a text.
- **List:** items with a tick, for shopping for example. Enter adds the next one, the dots on the left move it, `×` deletes
  it. A ticked item goes grey and stays where it is.
- **Time:** something to be reminded of at a given day and time, once or again and again (every day, on weekdays, every
  week, month or year, or every 2 weeks and so on).

- **Complex:** formatted text with headings, lists, tables, pictures and links. While you write in it, a bar of two rows is
  beside the note: font, size, bold, colours and so on in the first, the style, alignment, lists, table, picture and link in
  the second. A click opens a link; while you write, Ctrl+click. While the cursor is in a table, there is a third row: new
  rows and columns, moving and deleting them, the header, merging, splitting and colouring cells. A table wider than the
  note is scrolled by itself.

**Reminders** can be put on a note of any type. When the time comes, the note comes forward from wherever it is, folded or
hidden too, and stays on top until you choose **Done** or **Later**; for later you say in how long or exactly when. The time
is that of the clock on the wall, wherever you are.

**Trash:** a deleted note stays on the main window's **Trash** page for 30 days, and can be brought back from there.

**In the main window** (click the tray icon or the Dock icon, or start the app again): all the notes (the hidden ones
faded) and the done ones, search, setting the look, and **Arrange**: grid, by colour, cascade, column on the right, row at
the top, cork board, straighten. If a note gets off the screen (e.g. you unplugged a monitor), it is put back at the next
start.

**Hiding:** **Hide all** is temporary, it does not change whether each note is visible. While they are hidden, the tray
icon is grey and crossed out. They come back by themselves when the computer is unlocked or wakes up.

**Click-through mode:** clicks go through the notes to the windows behind them, and the notes become transparent around the
mouse.

### Hotkeys

| | Windows | macOS |
|---|---|---|
| New note next to the mouse | Win+Shift+N | Ctrl+Cmd+N |
| Hide all notes, bring them back | Win+Shift+H | Ctrl+Cmd+H |
| Click-through mode | Win+Shift+K | Ctrl+Cmd+K |

Others can be chosen, or turned off, on the **Settings → Shortcuts** page, which also shows if another program has already
taken one. There is no Ctrl+Alt combination on purpose: on a Hungarian keyboard AltGr is the same.

## Sync with a Google account

**Settings → Sync → Sign in with Google.** The notes' text, type, reminder, done state, colour, size, rotation, text size, opacity and
"always on top" are shared between your computers. The **place** and the visibility stay separate on each computer.

- The data goes into the **hidden app folder** of your own Google Drive. The app sees nothing else of your Drive
  (`drive.appdata` permission).
- If you change the same note on two computers, the later version is kept; the text and the look are synced separately.
  Deletions are remembered for 90 days.
- The type, the reminder, folding and the trash are in a file of their own (`notes-extras.json`), so a computer or phone
  with a version before 1.3 does not lose them. A list is there as a text with ☐ and ☑ signs, a complex note as its plain
  text; if that is changed there, the parts left as they were keep their formatting. Versions 1.4 and 1.5 don't know the
  colour of a cell: it is lost if the note is changed there.
- It uploads within about 1 second after a local change, and checks every 10 seconds whether the file on Drive has changed
  (more often for a while after a change).
- The sign-in goes into the system's keychain. Signing out deletes it only on this computer; to revoke it fully: Google
  Account → Security → Third-party apps.
- Every Google account has its own notes. At the computer's very first sign-in the existing notes (without an account) go
  to that account.

## Development

It needs Rust, Node.js 22 and [Tauri's prerequisites](https://v2.tauri.app/start/prerequisites/).

```
cd app
npm install
npx tauri dev                 # run
npm run check                 # check the interface
npm run build && cargo test   # tests
cargo build -p perecix-notes --features drive,tauri/custom-protocol
python3 app/test/drive.py target/debug/perecix-notes   # the tab of the real app, with notes of its own
python3 app/test/notes.py target/debug/perecix-notes   # its lists, reminders, folding and trash
npx tauri build               # installer
```

On Linux the app starts for development, but it is not supported.

**Android:** Deploy has the APK made and tried on an emulator (`.github/scripts/android-trial.py`). A
release needs two secrets: `ANDROID_KEYSTORE` (the keystore in base64, with a key named `perecix-notes` in it) and
`ANDROID_KEYSTORE_PASSWORD`. Keep the key safe: Android does not install an update signed with another key, so the
**Release** workflow stops if the key is not that of the released APK.

- **Texts:** the interface's are in `app/src/lib/i18n.ts`, those of the menus and errors in `app/src-tauri/src/i18n.rs`.
  Every text is needed in both languages; if one is missing, the type check or the test reports it. Everything else in the
  code is in English.
- **Brand:** the rules of the logo and the colours are in the README of the
  [perecix](https://github.com/gyorgyreti/perecix) repository.
- **Google client:** the OAuth client needed for syncing is given by the `GOOGLE_CLIENT_JSON` environment variable during
  the build (a secret on GitHub), it is not in the code. Without it, `google_client.json` is loaded from the app's data
  folder.

### Releasing

1. In the pull request, raise the version in `app/src-tauri/tauri.conf.json`, `app/package.json` and the root `Cargo.toml`
   (and in the two lock files).
2. Try the change on your own computer, then merge it to `main`. Pull requests, pushes and tags start no workflow.
3. [Perecix Deploy](https://github.com/gyorgyreti/perecix-deploy) makes the release from `main`. It has the installers made and tried on our own computers,
   and GitHub tries them on clean machines and signs them. Then it publishes the very files that were tried, all systems
   together. If a trial fails, nothing is published.

**Which number goes up** (X.Y.Z): X if something people are used to stops working or their notes can no longer be opened by
the version before; Y for a new feature; Z for fixes and for changes of texts.

**How deep the trials go:** before a release every trial runs, whatever has changed.

#### Building on our own Mac

Deploy starts `.github/scripts/build-here.sh` on our own Mac: it makes the Mac's installer and the APK, and runs the tests
and the Android trials in emulators. By hand it is good
for looking at the files. Commit first, then:

```
.github/scripts/build-here.sh --no-hand
```

The computer has no signing key. The script runs what is in the commit, so **never start it on someone else's pull request.**

Started by hand, it runs the Android trials that the changed files call for; `--all` runs every one.

It needs, once, all in `~/.perecix-build` (nothing goes to the system or to the shell's settings): `rustup` and `cargo` with
the Mac's and Android's targets, a JDK 17 in `jdk`, the Android tools in `sdk` (command line tools, platform tools, platform
and build tools, NDK, emulator, the `android-35;google_apis;arm64-v8a` image), and `google_client.json`.

#### Building on our own PC

`.github/scripts/build-here-windows.sh` is the same for a Windows PC: it makes the Windows installer and the APK, and runs the
Android trials in emulators. By hand,
from PowerShell:

```
& "$env:ProgramFiles\Git\bin\bash.exe" .github/scripts/build-here-windows.sh --no-hand
```

The installer is not tried on the PC: that would write into the folder of the Notes installed there. What is
said above about signing keys and someone else's pull requests holds here too.

It needs, once, all in `~/.perecix-build` (or in the folder named in `PERECIX_BUILD`): `rustup` and `cargo` with Android's
targets (`aarch64`, `armv7`), a JDK 17 in `jdk`, the Android tools in `sdk` as on the Mac, but with the
`android-35;google_apis;x86_64` image, `jq` in `bin`, and `google_client.json`. On the computer itself it
needs Git, Node 22, Python 3, the C++ tools of Visual Studio, and *Windows Hypervisor Platform* turned on among the Windows
features, which the emulator runs on.

## Licence

MIT
