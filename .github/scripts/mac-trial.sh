#!/usr/bin/env bash
# Starts the Mac's app on a clean machine: mac-trial.sh <the .app.tar.gz>. It moves over from the installed old program's
# data folder and LaunchAgent. Only for disposable machines: it writes into the folder where the notes are.
set -eo pipefail
[ "${GITHUB_ACTIONS:-}" = true ] || { [ "${PERECIX_GUEST:-}" = 1 ] && [ -f /etc/perecix-disposable ]; } || { echo "Requires a disposable desktop"; exit 1; }
fail() { screencapture -x screenshots/error.png || true; echo "::error title=Trial::$1"; exit 1; }
mkdir -p screenshots
OLD="$HOME/Library/Application Support/Post-it"; NEW="$HOME/Library/Application Support/Perecix Notes"
AGENT="$HOME/Library/LaunchAgents/hu.postit.app.plist"
D="$RUNNER_TEMP/trial"; mkdir -p "$D"; tar -xzf "$1" -C "$D"
APP="$D/Perecix Notes.app"
lipo -archs "$APP/Contents/MacOS/perecix-notes" | grep arm64 | grep x86_64 || fail "it was not built for both processor types"
mkdir -p "$OLD" "$(dirname "$AGENT")"
cp crates/notes-core/tests-data/post-it-13/{notes,sync,settings}*.json "$OLD/"
BEFORE=$(cat "$OLD"/*.json | shasum)
printf '<?xml version="1.0"?><plist version="1.0"><dict><key>Label</key><string>hu.postit.app</string><key>ProgramArguments</key><array><string>/usr/bin/true</string></array></dict></plist>' > "$AGENT"
"$APP/Contents/MacOS/perecix-notes" & PID=$!
sleep 15
kill -0 $PID 2>/dev/null || fail "the app has quit"
screencapture -x screenshots/start.png || true
grep -q helyi "$NEW/notes.json" || fail "the old notes were not taken over"
[ "$(cat "$OLD"/*.json | shasum)" = "$BEFORE" ] || fail "the old files have changed"
[ ! -e "$AGENT" ] || fail "the old program still starts with the computer"
ls "$HOME/Library/LaunchAgents"; grep -l perecix-notes "$HOME"/Library/LaunchAgents/*.plist || fail "the automatic start was not taken over"
swift - $PID <<'S' || fail "the note's window is not visible"
import CoreGraphics
let pid = Int(CommandLine.arguments[1])!
let all = CGWindowListCopyWindowInfo([.optionOnScreenOnly], kCGNullWindowID) as! [[String: Any]]
let own = all.filter { $0["kCGWindowOwnerPID"] as? Int == pid }
own.forEach { print($0["kCGWindowLayer"]!, $0["kCGWindowBounds"]!) }
// At least one note in the layer above the other windows, and the main window.
exit(own.contains { ($0["kCGWindowLayer"] as! Int) > 0 && (($0["kCGWindowBounds"] as! [String: Any])["Height"] as! Double) > 100 } && own.contains { ($0["kCGWindowLayer"] as! Int) == 0 } ? 0 : 1)
S
echo "::notice title=Trial (macOS)::it has started, the old notes and the automatic start were taken over"
kill $PID || true
