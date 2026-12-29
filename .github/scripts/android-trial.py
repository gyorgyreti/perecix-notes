"""Tries the Android app on an emulator with real touches: first start, writing, notification, widgets, and the
widget's ✓ button when the app is not running too. The parts don't need each other, so each can have an emulator of its
own. Usage: android-trial.py <apk> <folder of the pictures> <start | sign-in | use>"""

import datetime
import json
import os
import re
import sqlite3
import subprocess
import sys
import tempfile
import time
import xml.etree.ElementTree as ET
from contextlib import closing
from urllib.parse import parse_qs, urlencode, urlparse

APK, SHOTS, PART = sys.argv[1:4]
PKG = "hu.perecix.notes"
ADB = os.path.join(os.environ["ANDROID_HOME"], "platform-tools", "adb")
DATA = f"/data/data/{PKG}/notes"
CHROME = "/data/data/com.android.chrome/app_chrome/Default"
os.makedirs(SHOTS, exist_ok=True)
count = 0
began = time.time()
eyes = None  # the screen reader that stays running


def adb(*args, check=True, binary=False):
    for _ in range(15):
        r = subprocess.run([ADB, *args], capture_output=True, timeout=60)
        if not re.search(rb"device offline|device '.*' not found", r.stderr):
            break
        time.sleep(1)  # the connection is lost for a moment: nothing has reached the phone, so it can be asked again
    if check and r.returncode:
        raise RuntimeError(f"adb {args}: {r.stderr.decode()}")
    return r.stdout if binary else r.stdout.decode(errors="replace")


def sh(cmd, check=True):
    if check and cmd.startswith("dumpsys"):  # a busy phone now and then drops a question: that is not the app's fault
        for _ in range(2):
            try:
                return adb("shell", cmd)
            except RuntimeError as e:
                print("asked again:", e, flush=True)
                time.sleep(1)
    return adb("shell", cmd, check=check)


def shot(name):
    global count
    count += 1
    with open(f"{SHOTS}/{count:02}-{name}.png", "wb") as f:
        f.write(adb("exec-out", "screencap", "-p", binary=True))


def tool(name):
    """A program of the newest Android build tools."""
    folder = os.path.join(os.environ["ANDROID_HOME"], "build-tools")
    path = os.path.join(folder, max(os.listdir(folder), key=lambda v: [int(n) for n in re.findall(r"\d+", v)]), name)
    return path if os.path.exists(path) else path + ".bat"  # on Windows


def reader():
    """Screen.java on the phone: "uiautomator dump" would start again for every look, over two seconds each time."""
    platforms = os.path.join(os.environ["ANDROID_HOME"], "platforms")
    android = os.path.join(platforms, max(os.listdir(platforms), key=lambda v: [int(n) for n in re.findall(r"\d+", v)]), "android.jar")
    with tempfile.TemporaryDirectory() as d:
        subprocess.run(["javac", "-nowarn", "--release", "11", "-cp", android, "-d", d, os.path.join(os.path.dirname(os.path.abspath(__file__)), "Screen.java")], check=True, capture_output=True)
        subprocess.run([tool("d8"), "--min-api", "34", "--lib", android, "--output", d, f"{d}/Screen.class"], check=True, capture_output=True)
        adb("push", f"{d}/classes.dex", "/data/local/tmp/screen.dex")


def look(calm=300):
    """The screen's XML, once nothing has moved on it for so many milliseconds."""
    global eyes
    for _ in range(3):  # it ends when the phone restarts
        if not eyes or eyes.poll() is not None:
            eyes = subprocess.Popen([ADB, "shell", "-T", "CLASSPATH=/system/framework/uiautomator.jar:/data/local/tmp/screen.dex app_process /system/bin Screen"],
                                    stdin=subprocess.PIPE, stdout=subprocess.PIPE, stderr=subprocess.DEVNULL)
        try:
            eyes.stdin.write(b"%d\n" % calm)
            eyes.stdin.flush()
            length = eyes.stdout.readline()
            if length:
                return eyes.stdout.read(int(length)).decode(errors="replace")
        except BrokenPipeError:
            pass
        eyes.wait(20)
        time.sleep(1)
    return ""


def nodes(calm=300):
    try:
        return list(ET.fromstring(look(calm)).iter("node"))
    except ET.ParseError:
        return []


def settle():
    """What was touched has its effect: the screen changes, then it is calm again."""
    time.sleep(0.3)
    look()


def find(text, seconds=20):
    """The first element whose text or description matches the pattern."""
    end = time.time() + seconds
    while time.time() < end:
        for n in nodes():
            if re.search(text, n.get("text", "")) or re.search(text, n.get("content-desc", "")):
                x1, y1, x2, y2 = map(int, re.findall(r"\d+", n.get("bounds")))
                if x2 > x1 and y2 > y1:
                    return (x1 + x2) // 2, (y1 + y2) // 2
        time.sleep(0.3)
    shot("not-found")
    seen = [n.get("text") or n.get("content-desc") for n in nodes()]
    raise AssertionError(f"not visible: {text}; what is visible: {[s for s in seen if s]}")


def tap(text, seconds=20, hold=0, later=0):
    """Later: the phone's own windows show their buttons some time before they take a touch."""
    x, y = 0, 0
    if later:
        find(text, seconds)
        time.sleep(later)
    while (x, y) != (at := find(text, seconds)):  # a page still being laid out would move it from under the finger
        x, y = at
        time.sleep(0.3)
    sh(f"input swipe {x} {y} {x} {y} {hold}" if hold else f"input tap {x} {y}")
    settle()


def notes():
    return {n["text"]: n for n in json.loads(sh(f"cat {DATA}/notes.json"))}


def wait(what, condition, seconds=20):
    end = time.time() + seconds
    while time.time() < end:
        if condition():
            print(f"{time.time() - began:4.0f} s  fine: {what}", flush=True)
            return
        time.sleep(0.3)
    shot("error")
    raise AssertionError(what)


def on_board():
    return any(n.get("text") == "Settings" or n.get("content-desc") == "Settings" for n in nodes())


def back_to_board():
    """The first BACK closes the keyboard, the second one the note. One more would leave the app, so a busy phone gets
    the time to show the board before BACK is pressed again."""
    if "mInputShown=true" in sh("dumpsys input_method"):
        sh("input keyevent BACK")
        wait("the keyboard closed", lambda: "mInputShown=true" not in sh("dumpsys input_method"))
        settle()
    for _ in range(2):
        if on_board():
            return
        sh("input keyevent BACK")
        end = time.time() + 10
        while time.time() < end:
            if on_board():
                return
            time.sleep(0.3)
    shot("no-board")
    raise AssertionError("BACK does not lead to the board")


def press_back(what, there, gone=None):
    """The phone's Back: one step inside the app. With the keyboard open, the first one only closes that."""
    if "mInputShown=true" in sh("dumpsys input_method"):
        sh("input keyevent BACK")
        settle()
    sh("input keyevent BACK")
    settle()
    shot("back")
    wait(f"Back: {what}", lambda: in_front() and visible(there) and not (gone and visible(gone)), 10)


def visible(text):
    return any(re.search(text, n.get("text", "")) or re.search(text, n.get("content-desc", "")) for n in nodes(1000))


def running():
    return bool(sh(f"pidof {PKG}", check=False).strip())


def in_front():
    return PKG if re.search(rf"topResumedActivity.*{re.escape(PKG)}/", sh("dumpsys activity activities")) else ""


def sign_in_address():
    """The address the app opened in Chrome, from Chrome's own history (the emulator lets root read it)."""
    with tempfile.TemporaryDirectory() as d:
        for f in ("History", "History-journal", "History-wal"):
            data = adb("exec-out", f"cat {CHROME}/{f} 2>/dev/null", check=False, binary=True)
            if data:
                with open(f"{d}/{f}", "wb") as out:
                    out.write(data)
        if not os.path.exists(f"{d}/History"):
            return None
        try:
            with closing(sqlite3.connect(f"{d}/History")) as db:  # Windows does not delete an open file
                rows = db.execute("select url from urls where url like 'https://accounts.google.com/o/oauth2/v2/auth%' order by id desc").fetchall()
        except sqlite3.Error:
            return None
    return rows[0][0] if rows else None


def online():
    """There is a network and Google's name is known on it (its answer does not matter: some networks don't let a ping out)."""
    return "VALIDATED" in sh("dumpsys connectivity | grep 'NetworkAgentInfo{'", check=False) and "PING " in sh("ping -c 1 -W 1 accounts.google.com", check=False)


def sign_in(button):
    """The Google sign-in up to Google's answer: the browser comes back with a made-up code, the app has to come forward
    by itself, and it has to get Google's refusal. Without a network it would go on trying for a minute."""
    sh("echo 'chrome --disable-fre --no-first-run --no-default-browser-check' > /data/local/tmp/chrome-command-line")
    sh("am set-debug-app --persistent com.android.chrome")
    sh("pm grant com.android.chrome android.permission.POST_NOTIFICATIONS", check=False)  # so that Chrome does not ask
    wait("the phone is online", online, 60)
    tap(button)
    wait("the browser opened for the sign-in", lambda: not in_front())
    wait("the sign-in's address is known", sign_in_address, 60)
    q = parse_qs(urlparse(sign_in_address()).query)
    # A user needs this long for the password and the second step; an app left alone is frozen by then.
    time.sleep(75)
    shot("google")
    assert "SignInService" in sh(f"dumpsys activity services {PKG}"), "nothing keeps the app awake during the sign-in"
    back = f"{q['redirect_uri'][0]}/?{urlencode({'state': q['state'][0], 'code': 'made-up'})}"
    sh(f"am start -a android.intent.action.VIEW -d '{back}' com.android.chrome")
    try:
        wait("the app came forward by itself", in_front, 15)
    except AssertionError:
        # Chrome follows such a link by itself only after a touch on the page before it; then our page has a button.
        tap("^Back to Perecix")
        wait("the page's button brought the app forward", in_front, 15)
    wait("Google answered the app, the sign-in has ended", lambda: "SignInService" not in sh(f"dumpsys activity services {PKG}"), 15)
    time.sleep(1)
    shot("back-in-the-app")


def home():
    """The home screen's second page, where the widgets go (the first one has the system's own date)."""
    sh("input keyevent HOME")
    settle()
    look(1000)
    sh("input swipe 900 1200 150 1200 200")
    settle()


def start():
    # just as the icon among the apps does it
    sh(f"am start -a android.intent.action.MAIN -c android.intent.category.LAUNCHER -f 0x10200000 -n {PKG}/.MainActivity")
    wait("the app is in front", in_front, 60)
    settle()
    look(1000)


def type_sample(text):
    """Pace synthetic keystrokes while the WebView and soft keyboard settle."""
    assert re.fullmatch(r"[A-Za-z0-9 :]+", text)
    settle()
    for char in text:
        sh("input keyevent SPACE" if char == " " else f"input text '{char}'")
        time.sleep(0.08)


def use():
    # New note, typed with the phone's keyboard.
    tap("^New note$")
    wait("the keyboard is there", lambda: "mInputShown=true" in sh("dumpsys input_method"))
    type_sample("Bread and milk")
    wait("the typed text is saved", lambda: "Bread and milk" in notes())
    shot("writing")
    sh("settings put system font_scale 1.15")  # the window has to stay the same, or Back would leave the app
    settle()
    find("Bread and milk")
    sh("settings put system font_scale 1.0")
    settle()
    shot("after-another-font-size")
    back_to_board()
    find("Bread and milk")
    find("^New note$")
    shot("board")

    # The phone's Back: one step at a time, and out of the app only from the board.
    tap("^Bread and milk$", hold=900)
    find("Keep in front")
    tap("^Delete$")
    press_back("from the question to the note's sheet", "Keep in front")
    press_back("the note's sheet closes", "^New note$", "Keep in front")
    tap("^Settings$")
    find("Put all notes on the home screen")
    press_back("from the settings to the board", "^New note$", "Put all notes on the home screen")
    sh("input keyevent BACK")
    wait("Back on the board leaves the app", lambda: not in_front(), 10)
    assert running(), "Back stopped the app"
    start()
    find("^Bread and milk$")
    shot("opened-again")

    # "Keep in front": asking for permission, notification, "Done" on the notification.
    tap("^Bread and milk$", hold=900)
    find("Keep in front")
    shot("long-press")
    tap("Keep in front")
    tap("^Allow$", later=1)
    wait("the notification is there", lambda: f"pkg={PKG}" in sh("dumpsys notification --noredact"))
    sh("cmd statusbar expand-notifications")
    find("^(Done|DONE)$")
    shot("notification")
    tap("^(Done|DONE)$", later=0.5)
    wait("the notification's Done button marked it done", lambda: notes()["Bread and milk"]["done"])
    wait("the done note's notification is gone", lambda: not re.search(rf"NotificationRecord\(.*pkg={PKG}", sh("dumpsys notification --noredact")))
    sh("cmd statusbar collapse")

    # The note and the list onto the home screen, from the app.
    start()
    tap("^New note$")
    wait("the keyboard is there", lambda: "mInputShown=true" in sh("dumpsys input_method"))
    type_sample("Dentist Tuesday 9:30")
    wait("the second note is saved", lambda: "Dentist Tuesday 9:30" in notes())
    back_to_board()
    tap("^Dentist", hold=900)
    tap("Put on home screen")
    shot("widget-question")
    tap("(?i)^add (automatically|to home screen)$", later=1)
    tap("^Settings$")
    tap("Put all notes on the home screen")
    tap("(?i)^add (automatically|to home screen)$", later=1)
    shot("settings")
    home()
    time.sleep(3)
    shot("home-screen")

    # Opened from a widget there was no touch in the app yet: Back still leads to the board.
    tap("^Dentist")
    wait("the widget opened the note", in_front)
    find("^Notes$")
    press_back("from a note opened by a widget to the board", "^New note$")
    home()

    # The same if the app is not running: Android gives its old window back, but the note has to be there.
    stopped = lambda: wait("the app has stopped", lambda: (sh(f"am kill {PKG}"), time.sleep(1), not running())[-1])
    stopped()
    tap("^Dentist")
    find("^Notes$")
    press_back("from a note opened by a widget without a running app", "^New note$")
    home()

    # The ✓ on the widget works even if the app is not running.
    stopped()
    tap("^Done$")
    wait("the widget's ✓ button marked it done, without a running app", lambda: notes()["Dentist Tuesday 9:30"]["done"])
    time.sleep(3)
    shot("widget-done")

    kinds()

    # In Hungarian, in the night theme.
    sh("cmd uimode night yes")
    start()
    tap("^Settings$", 40)
    shot("settings-night")
    sh(f"am force-stop {PKG}")
    settings = json.loads(sh(f"cat {DATA}/settings.json"))
    settings["language"] = "hu"
    owner = sh(f"stat -c %u:%g {DATA}/settings.json").strip()
    text = json.dumps(settings).replace("'", "")
    sh(f"echo '{text}' > {DATA}/settings.json && chown {owner} {DATA}/settings.json")
    start()
    find("Új cetli", 40)
    shot("hungarian-night")
    home()
    time.sleep(3)
    shot("home-screen-night")


def kinds():
    """A list, a complex note, a reminder that comes while the app is not running, a text shared by another app, and the trash."""
    keyboard = lambda: "mInputShown=true" in sh("dumpsys input_method")
    start()
    tap("^New note$")
    tap("^List$")
    wait("the keyboard is there", keyboard)
    for item in ("Milk", "Bread"):
        type_sample(item)
        sh("input keyevent ENTER")
    wait("the list is saved", lambda: "☐ Milk\n☐ Bread" in notes())
    shot("list")
    back_to_board()

    # Formatted text, with the bar above the keyboard.
    tap("^New note$")
    tap("^Complex$")
    wait("the keyboard is there", keyboard)
    tap("^Bold$")
    type_sample("Party")
    rich = lambda: next((json.dumps(f["rich"]["v"]) for f in json.loads(sh(f"cat {DATA}/extras.json"))["notes"].values() if "rich" in f), "")
    wait("the bold text is saved", lambda: "Party" in notes() and '"bold"' in rich())
    assert keyboard(), "the bar took the keyboard away"
    shot("complex")
    back_to_board()

    # What another app shares.
    sh(f"am start -a android.intent.action.SEND -t text/plain --es android.intent.extra.TEXT 'Shared text' -n {PKG}/{PKG}.mobile.ShareActivity")
    wait("the shared text is a note", lambda: "Shared text" in notes())
    wait("the app is in front", in_front)
    find("Shared text")
    shot("shared")

    # A reminder for tomorrow, set with the phone's own pickers.
    sh(f"pm grant {PKG} android.permission.POST_NOTIFICATIONS")
    tap("^Set a reminder$")
    now = datetime.datetime.strptime(sh("date +%Y-%m-%dT%H:%M").strip(), "%Y-%m-%dT%H:%M")
    day = now + datetime.timedelta(days=1)
    tap("^Day$")
    if day.month != now.month:
        tap("(?i)^next month$", later=1)
    tap(f"^{day:%d %B %Y}$", later=1)
    tap("(?i)^set$")
    tap("^Time$")
    tap("(?i)^set$", later=1)
    shot("reminder")
    tap("^Set it$")
    find("tomorrow")
    extras = lambda: json.loads(sh(f"cat {DATA}/extras.json"))["notes"].get(notes()["Shared text"]["id"], {})
    wait("the reminder is saved", lambda: extras()["remind"]["v"]["at"].startswith(f"{day:%Y-%m-%d}"))
    due = datetime.datetime.strptime(extras()["remind"]["v"]["at"], "%Y-%m-%dT%H:%M")
    home()
    wait("the alarm is set", lambda: "AlarmReceiver" in sh("dumpsys alarm"))
    wait("the app has stopped", lambda: (sh(f"am kill {PKG}"), time.sleep(1), not running())[-1])
    sh("settings put global auto_time 0")
    sh(f"date {due - datetime.timedelta(seconds=5):%m%d%H%M%Y.%S}")
    speaks = lambda: re.search(rf"NotificationRecord\(.*pkg={PKG}.*tag=due", sh("dumpsys notification --noredact"))
    wait("the reminder speaks, without a running app", speaks, 40)
    sh("cmd statusbar expand-notifications")
    find("^Shared text$")
    shot("reminder-speaks")
    tap("(?i)^later$", later=0.5)
    wait("Later opened the app", in_front)
    tap("^In how long$")
    wait("the keyboard is there", keyboard)
    sh("input text 3")
    shot("later")
    tap("^Remind me ")
    later = f"{due + datetime.timedelta(hours=3):%Y-%m-%dT%H}"
    wait("it speaks again in 3 hours", lambda: extras()["remind"]["v"].get("later", "").startswith(later))
    wait("its notification is gone", lambda: not speaks())

    # Into the trash, and back.
    back_to_board()
    tap("^Shared text$", hold=900)
    tap("^Delete$")
    tap("^Delete$")
    wait("the note is deleted", lambda: "Shared text" not in notes())
    tap("^Trash")
    find("^Shared text$")
    shot("trash")
    tap("^Bring back$")
    wait("the note is back", lambda: "Shared text" in notes())
    tap("^Notes")
    sh("settings put global auto_time 1")
    home()


def main():
    adb("root", check=False)
    adb("wait-for-device")
    wait("root", lambda: sh("id -u", check=False).strip() == "0")
    reader()
    sh("settings put secure immersive_mode_confirmations confirmed")
    for s in ("window_animation_scale", "transition_animation_scale", "animator_duration_scale"):
        sh(f"settings put global {s} 0")
    adb("install", "--no-incremental", APK)

    # First start in English (the emulator's language), without Google.
    start()
    find("Start without Google", 60)
    shot("first-start")
    if PART == "sign-in" and os.environ.get("GOOGLE_CLIENT") == "true":
        sign_in("^Sign in with Google$")
    tap("Start without Google")
    find("I’m a note")
    shot("first-note")
    if PART == "use":
        use()

    crash = [l for l in sh("logcat -d -b crash").splitlines() if PKG in l]
    assert not crash, crash
    print("all is well")


try:
    main()
finally:
    log = sh("logcat -d", check=False)
    with open(f"{SHOTS}/logcat.txt", "w") as f:
        f.write(log)
    ours = r"PerecixNotes|AndroidRuntime: (?!Shutting|Calling|Using|Leaving|>>)| E AndroidRuntime|RustStdoutStderr: (?!s_gl)|DEBUG  |ANR in|Tauri|chromium.*(CONSOLE|ERROR)|(Process|Killing|died).*perecix"
    print("\n".join([l[:400] for l in log.splitlines() if re.search(ours, l)][-90:]))
