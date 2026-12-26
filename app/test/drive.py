"""The tab of the real app tried from outside, with its own empty folder, beside the user's own running one. The pointer is
not the real one either.

cargo build -p perecix-notes --features drive,tauri/custom-protocol
python3 app/test/drive.py target/debug/perecix-notes [folder for the pictures of the windows]
"""
import json, os, pathlib, subprocess, sys, tempfile, threading, time

EXE, SHOTS = [*sys.argv[1:], None, None][:2]
MAC = sys.platform == "darwin"


class App:
    def __init__(self, folder):
        self.p = subprocess.Popen([EXE, "--autostart"], env={**os.environ, "PERECIX_NOTES_DATA": str(folder)}, stdin=subprocess.PIPE, stdout=subprocess.PIPE, text=True, encoding="utf-8")
        self.answers, self.lock = [], threading.Condition()
        threading.Thread(target=self.read, daemon=True).start()

    def read(self):
        for line in self.p.stdout:
            if line.startswith("DRIVE "):
                with self.lock:
                    self.answers.append(json.loads(line[6:]))
                    self.lock.notify()
            else:
                print("app:", line, end="")

    def ask(self, **what):
        self.p.stdin.write(json.dumps(what) + "\n")
        self.p.stdin.flush()
        with self.lock:
            assert self.lock.wait_for(lambda: self.answers, 15), f"no answer: {what}"
            return self.answers.pop(0)

    def js(self, window, code):
        return self.ask(window=window, js=code)

    def visible(self, name):
        return self.ask(windows=True).get(name, {}).get("visible", False)

    def notes(self):
        return [v["visible"] for k, v in self.ask(windows=True).items() if k.startswith("note-")]

    def where(self, name="tab"):
        """In the app's own units: points on a Mac, pixels on Windows. The tab itself: its window is larger."""
        k = self.js("tab", "devicePixelRatio")
        x, y, w, h = [n / (k if MAC else 1) for n in self.ask(windows=True)[name]["at"]]
        if name != "tab":
            return [x, y, w, h]
        r = self.js("tab", "(r => [r.x, r.y, r.width, r.height])(document.querySelector('.tab').getBoundingClientRect())")
        r = [n * (1 if MAC else k) for n in r]
        return [x + r[0], y + r[1], r[2], r[3]]

    def size(self):
        """Of the tab's window. It is always the same: a window that gets another size is not seen for a moment."""
        return sorted(self.ask(windows=True)["tab"]["at"][2:])

    def until(self, what, f, seconds=15):
        end = time.time() + seconds
        while time.time() < end:
            r = f()
            if r and not (isinstance(r, dict) and "error" in r):
                return r
            time.sleep(.05)
        raise AssertionError(f"never happened: {what}; windows: {self.ask(windows=True)}")

    def shot(self, window, name):
        if SHOTS and MAC:
            time.sleep(.3)
            path = f"{SHOTS}/{name}.tiff"
            assert self.ask(window=window, shot=path) is True, name
            subprocess.run(["sips", "-s", "format", "png", path, "--out", f"{SHOTS}/{name}.png"], check=True, stdout=subprocess.DEVNULL)
            os.remove(path)


def held(path):
    f = open(path, "wb+")
    if os.name == "nt":
        import msvcrt
        msvcrt.locking(f.fileno(), msvcrt.LK_NBLCK, 1)
    else:
        import fcntl
        fcntl.flock(f, fcntl.LOCK_EX)
    return f


def main():
    with tempfile.TemporaryDirectory(ignore_cleanup_errors=True) as tmp:
        folder = pathlib.Path(tmp)
        tabs = folder / "tabs"
        tabs.mkdir()
        neighbour = held(tabs / "capture.lock")  # another Perecix app, running
        app = App(folder)
        done = []

        def check(name):
            done.append(name)
            print("ok:", name)

        try:
            app.until("a page", lambda: app.ask(windows=True).get("tab") and app.js("tab", "!!document.querySelector('.tab.right')"))
            app.ask(pointer=[0, 0, False])
            app.until("the tab and the first note", lambda: app.visible("tab") and app.notes() == [True])
            wish = json.loads((tabs / "notes.json").read_text())
            # It slides in.
            app.until("it is all there", lambda: abs(app.where()[0] + app.where()[2] - wish["area"][0] - wish["area"][2]) < 0.1)
            x, y, w, h = app.where()
            size = app.size()
            assert abs(w - wish["short"]) < 2 and abs(h - wish["long"]) < 2 and abs(x + w - wish["area"][0] - wish["area"][2]) < 2, (app.where(), wish)
            check("the tab is at the edge of the screen")

            left, top, wide, tall = wish["area"]
            (tabs / "capture.json").write_text(json.dumps({**wish, "app": "capture", "rank": 2, "moved": 5}))
            app.until("it makes room", lambda: abs(abs(app.where()[1] - y) - h) < 2)
            app.shot("tab", "notes-tab")
            check("it makes room for the tab of another app that was moved later")

            touch = lambda kind, x: f"(() => {{ const t = document.querySelector('.tab'); t.setPointerCapture = () => {{}}; t.dispatchEvent(new PointerEvent('{kind}', {{ screenX: {x}, screenY: 0, button: 0, pointerId: 1, bubbles: true }})); return 1; }})()"
            app.ask(pointer=[x + w / 2, app.where()[1] + h / 2, True])
            app.js("tab", touch("pointerdown", 0)), app.js("tab", touch("pointermove", 20))
            app.until("it is dragged", lambda: app.js("tab", "!!document.querySelector('.drag')") and (tabs / "now.moving").exists())
            app.ask(pointer=[left + 5, top + tall / 2, True])
            app.until("it is at the left edge, and thicker", lambda: abs(app.where()[0] - left) < 2 and app.where()[2] > w * 1.3)
            assert app.size() == size, (app.size(), size)
            # A real hand: many small steps down past the other tab, and fast ones. The tab is always at the pointer, and tells
            # the other one where to go to make room.
            other = json.loads((tabs / "capture.json").read_text())
            room = tall - h
            grab = app.where()[1] + app.where()[3] / 2 - top - tall / 2
            def follow(py):
                app.ask(pointer=[left + wide - 3, py, True])
                middle = max(top + h / 2, min(top + tall - h / 2, py + grab))
                app.until(f"the tab is at the pointer ({py:.0f})", lambda: abs(app.where()[1] + app.where()[3] / 2 - middle) < 2 and app.where()[0] > left + w)
                time.sleep(.02)
                moving = json.loads((tabs / "now.moving").read_text())
                mine, its = room * moving["wish"]["ratio"], room * dict(moving["places"]).get("capture", other["ratio"])
                assert abs(top + mine + h / 2 - middle) < 2 and abs(mine - its) > h - 2, (middle, moving)
                return mine, its
            at = top + room * other["ratio"]
            begin_y, end_y = at - h, at + 2 * h
            for i in range(61):
                follow(begin_y + (end_y - begin_y) * i / 60)
            for py in (begin_y, end_y, top + tall * .8, begin_y):
                follow(py)
            check("dragged past the other tab it goes with the pointer, and the other one is told to make room")
            # Let go past the middle of the other tab: it has taken the place of that, and is there where it was seen.
            def let_go(py):
                """Returns where it and the other one settle."""
                app.ask(pointer=[left + wide - 3, py, False])
                time.sleep(.1)
                moving = json.loads((tabs / "now.moving").read_text())
                app.until("it is let go", lambda: abs(app.where()[2] - w) < 2 and not (tabs / "now.moving").exists())
                mine, its = room * moving["wish"]["ratio"], room * dict(moving["places"]).get("capture", other["ratio"])
                assert abs(app.where()[1] - top - mine) < 2, (app.where(), top + mine)
                assert app.size() == size, (app.size(), size)
                return mine, its
            seen = follow(at + h * .7)
            mine, its = let_go(at + h * .7)
            assert abs(mine - seen[0]) < 2 and abs(its - seen[1]) < 2, (seen, mine, its)
            other["ratio"] = its / room
            (tabs / "capture.json").write_text(json.dumps(other))
            time.sleep(1)
            assert abs(app.where()[1] - top - mine) < 2, (app.where(), top + mine)
            check("it takes the place of the one it has passed, where it was seen while it was dragged")
            # Only a little over the other one: that springs back, and it settles right beside it.
            x, y, grab = left + wide - 3, app.where()[1] + h / 2, 0
            app.ask(pointer=[x, y, True])
            app.js("tab", touch("pointerdown", 0)), app.js("tab", touch("pointermove", 20))
            app.until("it is dragged", lambda: app.js("tab", "!!document.querySelector('.drag')") and (tabs / "now.moving").exists())
            way = 1 if its > mine else -1
            goal = top + its + h / 2 - way * h * .7
            for i in range(1, 31):
                pushed = follow(y + (goal - y) * i / 30)
            assert abs(pushed[1] - its) > h * .2, (pushed, its)
            mine, now = let_go(goal)
            assert abs(now - its) < 1 and abs(mine - its + way * h) < 2, (mine, now, its)
            check("the one it has only pushed aside springs back, and it settles beside that")
            # Another one is dragged over it: it makes room at once, and stays there when that is let go.
            y = app.where()[1]
            aside = (mine - h if mine > room / 2 else mine + h) / room
            mover = {**other, "ratio": mine / room, "moved": 9999999999999}
            (tabs / "now.moving").write_text(json.dumps({"wish": mover, "places": [["notes", aside]]}))
            app.until("it makes room", lambda: abs(app.where()[1] - top - room * aside) < 1, 1)
            (tabs / "capture.json").write_text(json.dumps(mover))
            (tabs / "now.moving").unlink()
            time.sleep(1.5)
            assert abs(app.where()[1] - top - room * aside) < 1, app.where()
            check("it makes room for another one that is being dragged")

            x, y, w, h = app.where()
            app.ask(pointer=[left, top, False])
            time.sleep(.3)
            over = lambda: app.ask(pointer=[x + w / 2, y + h / 2, False])
            over()
            app.until("the panel", lambda: app.visible("tab-panel") and app.js("tab-panel", "document.querySelectorAll('.list button').length === 3"))
            time.sleep(.5)
            px, py, pw, ph = app.where("tab-panel")
            assert abs(px + pw - x) < 2, ((px, pw), x)
            app.shot("tab-panel", "notes-tab-panel")
            app.ask(pointer=[px - 60, py, False])
            app.until("the panel is gone", lambda: not app.visible("tab-panel"))
            check("the panel opens under the pointer, and closes without it")

            def press(n, where=".list button"):
                app.ask(pointer=[px + pw / 2, py + ph / 2, False])
                app.js("tab-panel", f"(document.querySelectorAll('{where}')[{n}].click(), 1)")

            over(), app.until("the panel", lambda: app.visible("tab-panel"))
            press(1), app.until("the notes are hidden", lambda: app.notes() == [False])
            app.until("it offers showing them", lambda: over() or app.visible("tab-panel"))
            press(1), app.until("the notes are back", lambda: app.notes() == [True])
            check("hides and shows the notes")

            on = lambda: app.js("tab-panel", "document.querySelector('[role=switch]').getAttribute('aria-checked')")
            app.until("the panel", lambda: over() or app.visible("tab-panel"))
            assert on() == "false"
            press(2), app.until("on", lambda: on() == "true")
            assert app.visible("tab-panel")
            app.shot("tab-panel", "notes-tab-panel-on")
            press(2), app.until("off", lambda: on() == "false")
            check("the click-through mode is switched, and its state is seen")

            press(0), app.until("a new note, and the panel is gone", lambda: app.notes() == [True, True] and not app.visible("tab-panel"))
            check("a new note")

            app.until("the panel", lambda: over() or app.visible("tab-panel"))
            press(0, "header button")
            app.until("the main window", lambda: app.visible("main") and not app.visible("tab-panel"))
            check("opens the main window")

            app.ask(pointer=[left, top, False])
            neighbour.close()
            time.sleep(1)
            assert json.loads((folder / "settings.json").read_text())["tab"]["moved"] > 5
            app.p.stdin.close()
            assert app.p.wait(15) == 0
            check("quit")
        finally:
            app.p.kill()
    print(len(done), "checks passed")


if __name__ == "__main__":
    main()
