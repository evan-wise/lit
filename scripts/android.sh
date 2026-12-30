#!/usr/bin/env bash
# Builds target/lit.apk for a phone or tablet. Add --install to load it with adb.
# Needs the Android SDK (ANDROID_HOME, or ~/Android/Sdk), Java 21 and this
# computer's private build settings (~/.config/lit/android.env). Add --unchecked to
# build without those, for an emulator or a device that has never had Lit. Add
# --developer for the page that checks the built-in voice, under "Wiz's voice".
set -euo pipefail
cd "$(dirname "$0")/../crates/lit-app"

export ANDROID_HOME="${ANDROID_HOME:-$HOME/Android/Sdk}"
export ANDROID_NDK_HOME="${ANDROID_NDK_HOME:-$(ls -d "$ANDROID_HOME"/ndk/* | sort -V | tail -1)}"
# Some versions of dx look here first, even if it is empty.
export NDK_HOME="$ANDROID_NDK_HOME"
export JAVA_HOME="${JAVA_HOME:-$(mise where java@temurin-21)}"

install= unchecked= developer=()
for option in "$@"; do
  case "$option" in
    --install) install=1 ;;
    --unchecked) unchecked=1 ;;
    --developer) developer=(--features developer) ;;
    *) echo "Unknown option: $option" >&2; exit 2 ;;
  esac
done

# A phone may refuse an update built on another computer, and removing the app to
# get past that erases the child's progress. So check before building.
if [[ -z "$unchecked" ]]; then
  settings="${LIT_ANDROID_ENV:-$HOME/.config/lit/android.env}"
  if [[ ! -f "$settings" ]]; then
    echo "$settings is missing. Restore it, or see --unchecked in this script." >&2
    exit 1
  fi
  source "$settings"
  : "${LIT_KEYSTORE:?}" "${LIT_KEYSTORE_PASSWORD:?}" "${LIT_KEY_SHA256:?}"
  found=$("$JAVA_HOME/bin/keytool" -list -keystore "$LIT_KEYSTORE" -storepass "$LIT_KEYSTORE_PASSWORD" 2>/dev/null || true)
  if [[ "$found" != *"$LIT_KEY_SHA256"* ]]; then
    echo "This computer cannot build an update for phones that have Lit. See $settings." >&2
    exit 1
  fi
fi

# Dioxus has no setting for our own icon, so put it where the Android build looks.
app=../../target/dx/lit-app/release/android/app/app
# Clips and libraries left from other builds would be packed in too.
rm -rf "$app/src/main/jniLibs" "$app/src/main/assets"
# Packing over an old APK leaves gaps in it, which made it half as big again.
rm -rf "$app/build/outputs/apk"
mkdir -p "$app/src/main/res"
cp -r android/res/. "$app/src/main/res/"

dx build --platform android --release --target aarch64-linux-android "${developer[@]}"
cp "$app/build/outputs/apk/debug/app-debug.apk" ../../target/lit.apk
echo "Built $(realpath ../../target/lit.apk)"

if [[ -n "$install" ]]; then
  "$(command -v adb || echo "$ANDROID_HOME/platform-tools/adb")" install -r ../../target/lit.apk
fi
