#!/bin/sh
# Cross-compile the Rust .so, build the APK with Gradle, install it (pass --no-install to skip).
# The APK is stamped versionCode = commit count, versionName = git describe; installing over a higher versionCode is refused unless --force.
# Setup notes: ARCHITECTURE.md "Android build".
set -e
cd "$(dirname "$0")"
VCODE=$(git rev-list --count HEAD)
export SIGILS_VERSION=$(git describe --always --dirty)  # shown on the stats screen
BIN=$HOME/Android/Sdk/ndk/25.2.9519653/toolchains/llvm/prebuilt/linux-x86_64/bin
export PATH=$HOME/.cargo/bin:$PATH
export ANDROID_HOME=$HOME/Android/Sdk
export CARGO_TARGET_AARCH64_LINUX_ANDROID_LINKER=$BIN/aarch64-linux-android26-clang
export SIGILS_RECEIVER=${SIGILS_RECEIVER-100.124.46.121:8787}  # play-log uploads for sideloaded test builds; SIGILS_RECEIVER= turns them off
export RUSTFLAGS="-C link-arg=-Wl,-z,max-page-size=16384"  # Android 15+ phones warn about 4 KB-aligned libs
cargo build --release --target aarch64-linux-android -p starshinesigils --lib
mkdir -p android/jniLibs/arm64-v8a
cp target/aarch64-linux-android/release/libstarshinesigils.so android/jniLibs/arm64-v8a/
# the unstripped .so per build: llvm-symbolizer --obj ~/.cache/sigils-so/<version>.so 0x<pc> reads a tombstone (#998)
mkdir -p "$HOME/.cache/sigils-so" && cp target/aarch64-linux-android/release/libstarshinesigils.so "$HOME/.cache/sigils-so/$SIGILS_VERSION.so"
(cd android && ./gradlew -q assembleDebug -PversionCode=$VCODE -PversionName=$SIGILS_VERSION)
case " $* " in *" --no-install "*) exit 0 ;; esac
PHONE=$(adb shell dumpsys package dev.pixie.starshinesigils | sed -n 's/.*versionCode=\([0-9]*\).*/\1/p' | head -1)
case " $* " in *" --force "*) ;; *)
  if [ -n "$PHONE" ] && [ "$PHONE" -gt "$VCODE" ]; then
    echo "refusing to install: the phone has build $PHONE, this checkout is build $VCODE (older, e.g. a branch behind master). Rebase, or pass --force." >&2
    exit 1
  fi ;;
esac
adb install -r -d android/build/outputs/apk/debug/starshinesigils-debug.apk
