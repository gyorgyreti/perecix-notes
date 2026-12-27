"""The real app tried from outside: types, reminders, folding and the trash, with real windows. See drive.py.

cargo build -p perecix-notes --features drive,tauri/custom-protocol
python3 app/test/notes.py target/debug/perecix-notes
"""
import datetime, json, pathlib, sys, tempfile, time

from drive import App


def order(app):
    """The app's windows from the uppermost, as Windows has them. Their names are found by their places."""
    import ctypes
    from ctypes import wintypes
    user, found = ctypes.windll.user32, []

    @ctypes.WINFUNCTYPE(wintypes.BOOL, wintypes.HWND, wintypes.LPARAM)
    def each(h, _):
        pid, name, r = wintypes.DWORD(), ctypes.create_unicode_buffer(32), wintypes.RECT()
        user.GetWindowThreadProcessId(h, ctypes.byref(pid))
        user.GetClassNameW(h, name, 32)
        user.GetWindowRect(h, ctypes.byref(r))
        if pid.value == app.p.pid and name.value == "Tauri Window":
            found.append([r.left, r.top, r.right - r.left, r.bottom - r.top])
        return True

    user.SetProcessDPIAware()
    user.EnumWindows(each, 0)
    places = {name: w["at"] for name, w in app.ask(windows=True).items()}
    return [name for f in found for name, at in places.items() if all(abs(a - b) < 2 for a, b in zip(f, at))]


def main():
    with tempfile.TemporaryDirectory(ignore_cleanup_errors=True) as tmp:
        folder = pathlib.Path(tmp)
        app, done = App(folder), []

        def check(name):
            done.append(name)
            print("ok:", name)

        def call(cmd, **args):
            app.js("tab", f"(window.__TAURI_INTERNALS__.invoke({json.dumps(cmd)}, {json.dumps(args)}).then((r) => (window.answer = [r]), (e) => (window.answer = ['failed', String(e)])), window.answer = 0, 1)")
            r = app.until(cmd, lambda: app.js("tab", "window.answer"))
            assert r[0] != "failed", (cmd, r)
            return r[0]

        note = lambda: next((n for n in call("list_notes") if n["id"] == id), None)
        saved = lambda: json.loads((folder / "notes.json").read_text(encoding="utf-8"))
        extras = lambda: json.loads((folder / "extras.json").read_text(encoding="utf-8"))["notes"].get(id, {})
        change = lambda **patch: call("update_note", id=id, patch=patch)
        at = lambda minutes: (datetime.datetime.now() + datetime.timedelta(minutes=minutes)).strftime("%Y-%m-%dT%H:%M")
        try:
            app.until("a page", lambda: app.ask(windows=True).get("tab") and app.js("tab", "!!window.__TAURI_INTERNALS__"))
            app.until("the first note", lambda: app.notes() == [True])
            id = call("list_notes")[0]["id"]
            win = f"note-{id}"
            text = note()["text"]
            assert app.js(win, "!document.querySelector('.new, [title*=Új]')")

            change(kind="list", text="Shopping\n☐ Milk\n☑ Bread")
            app.until("its items", lambda: app.js(win, "document.querySelectorAll('li').length === 2"))
            app.js(win, "(document.querySelector('li input').click(), 1)")
            app.until("the tick is saved", lambda: saved()[0]["text"] == "Shopping\n☑ Milk\n☑ Bread")
            assert extras()["kind"]["v"] == "list" and "kind" not in saved()[0], (extras(), saved())
            check("a list, kept in the note's text")

            if sys.platform == "win32":
                # The tab and its panel, open or not, are above a note that has just come to the front.
                for _ in range(5):
                    change(topmost=False)
                    app.until("the note is behind", lambda: order(app)[-1] == win)
                    change(topmost=True)
                    app.until("the tab and the panel are above it", lambda: set(order(app)[:2]) == {"tab", "tab-panel"}, 3)
                check("the tab and the panel stay above the notes")

            change(rotation=0)
            time.sleep(1)
            x, y, w, h = app.where(win)
            change(folded=True)
            app.until("the window is low", lambda: app.where(win)[3] < h * .6)
            app.until("the line", lambda: app.js(win, "document.querySelector('.line')?.textContent === 'Shopping'"))
            low = app.where(win)
            assert abs(low[0] - x) < 2 and abs(low[1] - y) < 2, ((x, y), low)
            change(folded=False)
            app.until("it is as before", lambda: all(abs(a - b) < 2 for a, b in zip(app.where(win), [x, y, w, h])))
            check("folded to one line, its header stays where it is")

            # What was hidden comes forward when its time has come.
            change(folded=True, topmost=False)
            call("set_hidden_all", on=True)
            app.until("hidden", lambda: app.notes() == [False])
            change(remind={"at": at(1)})
            assert not note().get("due")
            app.until("its time has come", lambda: app.visible(win), 75)
            app.until("it is open", lambda: app.where(win)[3] > h * .9 and app.js(win, "document.querySelectorAll('.form button').length === 2"))
            assert note().get("due")
            check("a reminder brings the hidden, folded note forward")
            change(remind={**note()["remind"], "later": at(180)})
            app.until("it is hidden again", lambda: app.notes() == [False])
            check("put off, it goes back")
            call("set_hidden_all", on=False)
            change(folded=False, topmost=True, remind={"at": at(-60), "repeat": {"unit": "day", "every": 1}})
            app.until("it speaks", lambda: note().get("due"))
            call("finish_note", id=id)
            n = note()
            assert not n["done"] and not n.get("due") and n["remind"]["at"] > at(0), n
            check("done with a repeating one, it waits for the next time")
            change(remind=None)

            call("delete_note", id=id)
            app.until("its window is gone", lambda: app.notes() == [])
            assert [n["id"] for n in call("list_trash")] == [id]
            call("restore_note", id=id)
            app.until("it is back", lambda: app.notes() == [True])
            assert note()["text"].startswith("Shopping") and note().get("kind") == "list" and not call("list_trash")
            call("delete_note", id=id)
            call("purge_notes", ids=[id])
            assert not call("list_trash") and "Shopping" not in (folder / "extras.json").read_text(encoding="utf-8")
            check("deleted, brought back, deleted for good")

            # A complex note: its window has room for the bar from the start, so nothing jumps when the writing begins.
            call("tab_do", what="new")
            app.until("the new note", lambda: app.notes() == [True])
            id = call("list_notes")[0]["id"]
            win = f"note-{id}"
            small = app.where(win)
            change(kind="rich", text="Party\nMilk\n☐ Music")
            app.until("the editor", lambda: app.js(win, "document.querySelectorAll('.tiptap p').length === 3 && document.querySelectorAll('.tiptap li').length === 1"))
            app.until("room for the bar", lambda: app.where(win)[2] > small[2] * 1.3)
            time.sleep(.5)
            wide = app.where(win)
            app.js(win, "(document.querySelector('.tiptap').focus(), 1)")
            app.until("the bar", lambda: app.js(win, "document.querySelectorAll('.bar .rows > div').length === 2"))
            r = app.js(win, "(r => [r.left, r.top, innerWidth - r.right, innerHeight - r.bottom])(document.querySelector('.bar .rows').getBoundingClientRect())")
            assert min(r) >= 0 and app.where(win) == wide, (r, wide, app.where(win))
            app.js(win, "(getSelection().selectAllChildren(document.querySelector('.tiptap p')), 1)")
            time.sleep(.3)
            app.js(win, "(document.querySelector('.bar .i').click(), 1)")
            app.until("the bold text is saved", lambda: '"bold"' in json.dumps(extras().get("rich", {})))
            app.js(win, "(document.execCommand('insertText', false, 'Feast'), 1)")
            app.until("its plain text", lambda: saved()[0]["text"] == "Feast\nMilk\n☐ Music")
            assert extras()["rich"]["v"]["text"] == saved()[0]["text"] and "rich" not in saved()[0]
            # An older version, which knows only the text, has changed a line.
            change(text="Feast\nBread\n☐ Music")
            app.until("the line is another one, the rest is as it was", lambda: app.js(win, "document.querySelectorAll('.tiptap p')[1].textContent === 'Bread' && !!document.querySelector('.tiptap strong') && document.querySelectorAll('.tiptap li').length === 1"))
            check("a complex note, with its bar beside it")
            app.js(win, "(document.querySelector('.tiptap').focus(), getSelection().collapse(document.querySelectorAll('.tiptap p')[1], 0), 1)")
            time.sleep(.3)
            app.js(win, "(document.querySelector('.bar .rows > div:nth-child(2) i:last-of-type + .i').click(), 1)")
            app.until("the sizes of a table", lambda: app.js(win, "document.querySelectorAll('.bar .grid button').length === 32"))
            app.js(win, "(document.querySelectorAll('.bar .grid button')[9].click(), 1)")
            app.until("a row for the table", lambda: app.js(win, "document.querySelectorAll('.bar .rows > div').length === 3 && !document.querySelector('.bar .panel')"))
            r = app.js(win, "(r => [r.left, r.top, innerWidth - r.right, innerHeight - r.bottom])(document.querySelector('.bar .rows').getBoundingClientRect())")
            assert min(r) >= 0 and app.where(win) == wide, (r, wide, app.where(win))
            app.js(win, "(document.querySelectorAll('.bar .table .i')[1].click(), 1)")
            app.until("the new row is saved", lambda: json.dumps(extras()["rich"]).count('"tableRow"') == 3)
            app.js(win, "(getSelection().collapse(document.querySelector('.tiptap p'), 0), 1)")
            app.until("outside the table the row is gone", lambda: app.js(win, "document.querySelectorAll('.bar .rows > div').length === 2"))
            check("in a table the bar has a row for it")

            app.p.stdin.close()
            assert app.p.wait(15) == 0
        finally:
            app.p.kill()
    print(len(done), "checks passed")


if __name__ == "__main__":
    main()
