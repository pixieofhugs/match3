#!/bin/sh
# Build the Android APK and install it on the connected phone (pass --no-install to skip).
# cargo-quad-apk 0.1.4 expects a 2022 toolchain: Java 8, build-tools 30 (dx), binutils names in the NDK.
# Setup notes: ARCHITECTURE.md "Android build".
set -e
cd "$(dirname "$0")"
NDK=$HOME/Android/Sdk/ndk/25.2.9519653
export PATH=$HOME/.cargo/bin:$HOME/.local/share/jdk8/bin:$PATH
export JAVA_HOME=$HOME/.local/share/jdk8
export ANDROID_HOME=$HOME/Android/quad-sdk NDK_HOME=$NDK
export CARGO_NET_GIT_FETCH_WITH_CLI=true
export RUSTFLAGS="-L $NDK/toolchains/llvm/prebuilt/linux-x86_64/lib64/clang/14.0.7/lib/linux/aarch64"
sed -i 's/^version = 4$/version = 3/' Cargo.lock # the packager's bundled cargo can't read v4
cargo quad-apk build --release -p starshinesigils
APK=target/android-artifacts/release/apk/starshinesigils.apk
[ "$1" = "--no-install" ] || adb install -r "$APK"
