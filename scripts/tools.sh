#!/usr/bin/env bash
set -euo pipefail
sudo apt-get update
sudo apt-get install -y --no-install-recommends rsync unzip zip util-linux curl git
mkdir -p "$HOME/android" "$HOME/modbuild/cargo"
export ANDROID_HOME="$HOME/android" ANDROID_SDK_ROOT="$HOME/android" CARGO_HOME="$HOME/modbuild/cargo"
export PATH="$CARGO_HOME/bin:$PATH"
sdkmanager_bin="$(command -v sdkmanager || true)"
if [ -z "$sdkmanager_bin" ]; then sdkmanager_bin="$(find /usr/local/lib/android/sdk/cmdline-tools -type f -name sdkmanager -print -quit 2>/dev/null || true)"; fi
[ -n "$sdkmanager_bin" ] || { echo "Android sdkmanager was not found on this runner"; exit 1; }
yes | "$sdkmanager_bin" --sdk_root="$ANDROID_HOME" --install "build-tools;35.0.0" "platforms;android-36" "ndk;28.2.13676358"
command -v rustup >/dev/null || { echo "rustup is missing from the GitHub runner"; exit 1; }
bash tools/ci/rustup_install.sh --profile minimal --component rust-src --target aarch64-linux-android
cargo install cargo-ndk --version 3.5.4 --locked
echo "CARGO_HOME=$CARGO_HOME" >> "$GITHUB_ENV"
echo "ANDROID_HOME=$ANDROID_HOME" >> "$GITHUB_ENV"
echo "ANDROID_SDK_ROOT=$ANDROID_HOME" >> "$GITHUB_ENV"
echo "CARGO_BUILD_JOBS=3" >> "$GITHUB_ENV"
