#!/usr/bin/env bash
# Puts the files of a release into out/ and signs the update packages: assemble.sh <Build's run> <part>...
# Parts: windows, mac, android-phone. What is already in out/ stays as it is, so the Mac's files can be added later.
# Needs VERSION, GH_TOKEN and the updater's signing key.
set -euo pipefail
run=$1; shift
here=.github/scripts
mkdir -p out
for part in "$@"; do
  gh run download "$run" --name "Perecix-Notes-$part" --dir "raw/$part"
  # GitHub changes the spaces of the names to dots
  find "raw/$part" -type f | while read -r f; do mv "$f" "out/$(basename "$f" | tr ' ' .)"; done
done
for f in out/*-setup.exe out/*.app.tar.gz; do
  if [ -f "$f" ] && [ ! -f "$f.sig" ]; then app/node_modules/.bin/tauri signer sign --app-version "$VERSION" "$f" > /dev/null; fi
done
node "$here/latest.mjs" out "$VERSION" "https://github.com/$GITHUB_REPOSITORY" .github/release-notes.md
# With another key the APK could not be installed over the released one.
[ -d released ] || gh release download --pattern '*.apk' --dir released
signer() { "$(ls "$ANDROID_HOME"/build-tools/*/apksigner | sort -V | tail -1)" verify --print-certs "$1" | grep 'certificate SHA-256 digest'; }
new=$(signer "out/perecix-notes-$VERSION.apk"); old=$(signer released/perecix-notes-*.apk)
[ -n "$new" ] && [ "$new" = "$old" ] || { echo "::error::the APK is signed with another key: $new, the released one: $old"; exit 1; }
ls -l out
