#!/usr/bin/env bash
# Builds target/lit.apk for a phone or tablet. Add --install to load it with adb.
# Needs the Android SDK (ANDROID_HOME, or ~/Android/Sdk) and Java 21.
set -euo pipefail
cd "$(dirname "$0")/../crates/lit-app"

export ANDROID_HOME="${ANDROID_HOME:-$HOME/Android/Sdk}"
export ANDROID_NDK_HOME="${ANDROID_NDK_HOME:-$(ls -d "$ANDROID_HOME"/ndk/* | sort -V | tail -1)}"
# Some versions of dx look here first, even if it is empty.
export NDK_HOME="$ANDROID_NDK_HOME"
export JAVA_HOME="${JAVA_HOME:-$(mise where java@temurin-21)}"

# Dioxus has no setting for our own icon, so put it where the Android build looks.
app=../../target/dx/lit-app/release/android/app/app
# Clips and libraries left from other builds would be packed in too.
rm -rf "$app/src/main/jniLibs" "$app/src/main/assets"
# Packing over an old APK leaves gaps in it, which made it half as big again.
rm -rf "$app/build/outputs/apk"
mkdir -p "$app/src/main/res"
cp -r android/res/. "$app/src/main/res/"

dx build --platform android --release --target aarch64-linux-android
cp "$app/build/outputs/apk/debug/app-debug.apk" ../../target/lit.apk
echo "Built $(realpath ../../target/lit.apk)"

if [[ "${1:-}" == "--install" ]]; then
  "$(command -v adb || echo "$ANDROID_HOME/platform-tools/adb")" install -r ../../target/lit.apk
fi
