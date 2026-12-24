#!/usr/bin/env bash
# Signs an APK: sign-apk.sh <unsigned APK> <folder to put it in>. With the ANDROID_KEYSTORE secret if it is set, so it
# installs over the old version on the phone; without it, with a new throwaway key, only good for trying out: release.yml
# does not let that out.
set -euo pipefail
apk=$1 out=$2
bt=$(ls -d "$ANDROID_HOME"/build-tools/* | sort -V | tail -1)
signer=$bt/apksigner; [ -e "$signer" ] || signer=$signer.bat  # on Windows
work=$(mktemp -d); trap 'rm -f "$work"/ks.jks "$work"/aligned.apk' EXIT
name=perecix-notes
if [ -n "${ANDROID_KEYSTORE:-}" ]; then
  echo "$ANDROID_KEYSTORE" | base64 -d > "$work/ks.jks"
  export KS_PASS="$ANDROID_KEYSTORE_PASSWORD"
else
  echo "::warning title=Signing::no ANDROID_KEYSTORE, signed with a throwaway key"
  export KS_PASS=throwaway-key
  name=perecix-notes-trial
  keytool -genkeypair -keystore "$work/ks.jks" -storepass "$KS_PASS" -keypass "$KS_PASS" -alias perecix-notes \
    -keyalg RSA -keysize 4096 -validity 10000 -dname "CN=Perecix Notes"
fi
version=$(jq -r .version app/src-tauri/tauri.conf.json | tr -d '\r')
mkdir -p "$out"
"$bt/zipalign" -f -p 4 "$apk" "$work/aligned.apk"
"$signer" sign --ks "$work/ks.jks" --ks-pass env:KS_PASS --ks-key-alias perecix-notes --out "$out/$name-$version.apk" "$work/aligned.apk"
"$signer" verify "$out/$name-$version.apk"
ls -la "$out"
