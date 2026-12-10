#!/bin/sh
# Cross-compile the Rust .so, build the APK with Gradle, install it (pass --no-install to skip).
# Setup notes: ARCHITECTURE.md "Android build".
set -e
cd "$(dirname "$0")"
BIN=$HOME/Android/Sdk/ndk/25.2.9519653/toolchains/llvm/prebuilt/linux-x86_64/bin
export PATH=$HOME/.cargo/bin:$PATH
export ANDROID_HOME=$HOME/Android/Sdk
export CARGO_TARGET_AARCH64_LINUX_ANDROID_LINKER=$BIN/aarch64-linux-android26-clang
export SIGILS_RECEIVER=${SIGILS_RECEIVER-100.124.46.121:8787}  # play-log uploads for sideloaded test builds; SIGILS_RECEIVER= turns them off
export RUSTFLAGS="-C link-arg=-Wl,-z,max-page-size=16384"  # Android 15+ phones warn about 4 KB-aligned libs
cargo build --release --target aarch64-linux-android -p starshinesigils --lib
mkdir -p android/jniLibs/arm64-v8a
cp target/aarch64-linux-android/release/libstarshinesigils.so android/jniLibs/arm64-v8a/
(cd android && ./gradlew -q assembleDebug)
[ "$1" = "--no-install" ] || adb install -r android/build/outputs/apk/debug/starshinesigils-debug.apk
