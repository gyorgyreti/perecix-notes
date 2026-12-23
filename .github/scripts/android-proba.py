"""Az androidos app kipróbálása emulátoron, valódi érintésekkel: első indítás, írás, értesítés, widgetek, és a
widget ✓ gombja úgy is, hogy az app nem fut. Használat: android-proba.py <apk> <képek mappája>"""

import json
import os
import re
import subprocess
import sys
import time
import xml.etree.ElementTree as ET

APK, SHOTS = sys.argv[1], sys.argv[2]
PKG = "hu.perecix.notes"
ADB = os.path.join(os.environ["ANDROID_HOME"], "platform-tools", "adb")
DATA = f"/data/data/{PKG}/notes"
os.makedirs(SHOTS, exist_ok=True)
count = 0


def adb(*args, check=True, binary=False):
    r = subprocess.run([ADB, *args], capture_output=True, timeout=60)
    if check and r.returncode:
        raise RuntimeError(f"adb {args}: {r.stderr.decode()}")
    return r.stdout if binary else r.stdout.decode(errors="replace")


def sh(cmd, check=True):
    return adb("shell", cmd, check=check)


def shot(name):
    global count
    count += 1
    with open(f"{SHOTS}/{count:02}-{name}.png", "wb") as f:
        f.write(adb("exec-out", "screencap", "-p", binary=True))


def nodes():
    sh("uiautomator dump /sdcard/ui.xml", check=False)
    raw = sh("cat /sdcard/ui.xml", check=False)
    try:
        return list(ET.fromstring(raw).iter("node"))
    except ET.ParseError:
        return []


def find(text, seconds=20):
    """Az első elem, aminek a szövege vagy a leírása illik a mintára."""
    end = time.time() + seconds
    while time.time() < end:
        for n in nodes():
            if re.search(text, n.get("text", "")) or re.search(text, n.get("content-desc", "")):
                x1, y1, x2, y2 = map(int, re.findall(r"\d+", n.get("bounds")))
                if x2 > x1 and y2 > y1:
                    return (x1 + x2) // 2, (y1 + y2) // 2
        time.sleep(0.7)
    shot("nincs-meg")
    seen = [n.get("text") or n.get("content-desc") for n in nodes()]
    raise AssertionError(f"nem látszik: {text}; ami látszik: {[s for s in seen if s]}")


def tap(text, seconds=20, hold=0):
    x, y = find(text, seconds)
    sh(f"input swipe {x} {y} {x} {y} {hold}" if hold else f"input tap {x} {y}")
    time.sleep(1.2)


def notes():
    return {n["text"]: n for n in json.loads(sh(f"cat {DATA}/notes.json"))}


def wait(what, condition, seconds=20):
    end = time.time() + seconds
    while time.time() < end:
        if condition():
            print("rendben:", what, flush=True)
            return
        time.sleep(0.7)
    shot("hiba")
    raise AssertionError(what)


def running():
    return bool(sh(f"pidof {PKG}", check=False).strip())


def main():
    adb("root", check=False)
    time.sleep(3)
    adb("wait-for-device")
    sh("settings put secure immersive_mode_confirmations confirmed")
    for s in ("window_animation_scale", "transition_animation_scale", "animator_duration_scale"):
        sh(f"settings put global {s} 0")
    adb("install", APK)
    # A widgetek a kezdőképernyő második oldalára kerülnek (az elsőn a rendszer saját dátuma van).
    home = lambda: (sh("input keyevent HOME"), time.sleep(1.5), sh("input swipe 900 1200 150 1200 200"), time.sleep(1.5))
    start = lambda: sh(f"monkey -p {PKG} -c android.intent.category.LAUNCHER 1")

    # Első indítás angolul (az emulátor nyelve), Google nélkül.
    start()
    find("Start without Google", 60)
    shot("elso-inditas")
    tap("Start without Google")
    find("I’m a note")

    # Új cetli, beírva a telefon billentyűzetével.
    tap("^New note$")
    time.sleep(1.5)
    sh("input text 'Bread%sand%smilk'")
    wait("a beírt szöveg elmentve", lambda: "Bread and milk" in notes())
    shot("iras")
    sh("input keyevent BACK")  # a billentyűzet
    sh("input keyevent BACK")  # a tábla
    find("Bread and milk")
    find("^New note$")
    shot("tabla")

    # „Elöl tartom”: engedélykérés, értesítés, „Kész” az értesítésen.
    tap("^Bread and milk$", hold=900)
    find("Keep in front")
    shot("hosszu-nyomas")
    tap("Keep in front")
    tap("^Allow$")
    wait("kint van az értesítés", lambda: f"pkg={PKG}" in sh("dumpsys notification --noredact"))
    sh("cmd statusbar expand-notifications")
    time.sleep(2)
    shot("ertesites")
    tap("^(Done|DONE)$")
    wait("az értesítés Kész gombja elvégezte", lambda: notes()["Bread and milk"]["done"])
    wait("a kész cetli értesítése eltűnt", lambda: not re.search(rf"NotificationRecord\(.*pkg={PKG}", sh("dumpsys notification --noredact")))
    sh("cmd statusbar collapse")

    # A cetli és a lista a kezdőképernyőre, az appból.
    start()
    tap("^New note$")
    time.sleep(1.5)
    sh("input text 'Dentist%sTuesday%s9:30'")
    wait("a második cetli elmentve", lambda: "Dentist Tuesday 9:30" in notes())
    sh("input keyevent BACK")
    sh("input keyevent BACK")
    tap("^Dentist", hold=900)
    tap("Put on home screen")
    shot("widget-kerdes")
    tap("(?i)^add (automatically|to home screen)$")
    tap("^Settings$")
    tap("Put all notes on the home screen")
    tap("(?i)^add (automatically|to home screen)$")
    shot("beallitasok")
    home()
    time.sleep(3)
    shot("kezdokepernyo")

    # A ✓ a widgeten akkor is működik, ha az app nem fut.
    wait("az app leállt", lambda: (sh(f"am kill {PKG}"), time.sleep(1), not running())[-1])
    tap("^Done$")
    wait("a widget ✓ gombja elvégezte, futó app nélkül", lambda: notes()["Dentist Tuesday 9:30"]["done"])
    time.sleep(3)
    shot("widget-kesz")

    # Magyarul, éjszakai témában.
    sh("cmd uimode night yes")
    start()
    tap("^Settings$", 40)
    shot("beallitasok-ejszakai")
    sh(f"am force-stop {PKG}")
    settings = json.loads(sh(f"cat {DATA}/settings.json"))
    settings["language"] = "hu"
    owner = sh(f"stat -c %u:%g {DATA}/settings.json").strip()
    text = json.dumps(settings).replace("'", "")
    sh(f"echo '{text}' > {DATA}/settings.json && chown {owner} {DATA}/settings.json")
    start()
    find("Új cetli", 40)
    shot("magyar-ejszakai")
    home()
    time.sleep(3)
    shot("kezdokepernyo-ejszakai")

    crash = [l for l in sh("logcat -d -b crash").splitlines() if PKG in l]
    assert not crash, crash
    print("minden rendben")


try:
    main()
finally:
    log = sh("logcat -d", check=False)
    with open(f"{SHOTS}/logcat.txt", "w") as f:
        f.write(log)
    ours = r"PerecixNotes|AndroidRuntime: (?!Shutting|Calling|Using|Leaving|>>)| E AndroidRuntime|RustStdoutStderr: (?!s_gl)|DEBUG  |ANR in|Tauri|chromium.*(CONSOLE|ERROR)|(Process|Killing|died).*perecix"
    print("\n".join([l[:400] for l in log.splitlines() if re.search(ours, l)][-90:]))
