#!/usr/bin/env bash
set -euo pipefail
sudo apt-get update
sudo apt-get install -y --no-install-recommends rsync unzip zip util-linux curl git
mkdir -p "$HOME/android" "$HOME/modbuild/cargo"
export ANDROID_HOME="$HOME/android" ANDROID_SDK_ROOT="$HOME/android" CARGO_HOME="$HOME/modbuild/cargo"
export PATH="$CARGO_HOME/bin:$PATH" CARGO_BUILD_JOBS=3
sdkmanager_bin="$(command -v sdkmanager || true)"
if [ -z "$sdkmanager_bin" ]; then sdkmanager_bin="$(find /usr/local/lib/android/sdk/cmdline-tools -type f -name sdkmanager -print -quit 2>/dev/null || true)"; fi
[ -n "$sdkmanager_bin" ] || { echo "Android sdkmanager was not found on this runner"; exit 1; }
set +o pipefail
yes | "$sdkmanager_bin" --sdk_root="$ANDROID_HOME" --install "build-tools;35.0.0" "platforms;android-36" "ndk;28.2.13676358"
set -o pipefail
command -v rustup >/dev/null || { echo "rustup is missing from the GitHub runner"; exit 1; }
bash tools/ci/rustup_install.sh --profile minimal --component rust-src --target aarch64-linux-android
# The native-build sandbox mounts only CARGO_HOME as ~/.cargo. GitHub runners may keep
# rustup's cargo/rustc launchers in the runner's default ~/.cargo/bin instead, so copy
# the launchers into the mounted directory before entering the sandbox.
mkdir -p "$CARGO_HOME/bin"
for tool in rustup cargo rustc; do
  tool_path="$(command -v "$tool" || true)"
  [ -n "$tool_path" ] || { echo "$tool is missing after rustup installation"; exit 1; }
  install -m 0755 "$tool_path" "$CARGO_HOME/bin/$tool"
done
export PATH="$CARGO_HOME/bin:$PATH"
"$CARGO_HOME/bin/cargo" --version
"$CARGO_HOME/bin/rustc" --version
cargo install cargo-ndk --version 3.5.4 --locked
# Populate every dependency before entering the network-isolated mod-build sandbox.
cargo fetch --locked --manifest-path "$HOME/modbuild/source/Cargo.toml"
MIXINS_REV=5a64af938ec86b00d53d16a408aabc0038fb3e57
MIXINS_GIT=https://github.com/horizon-rust/horizon-mixins
if ! GIT_TERMINAL_PROMPT=0 git ls-remote "$MIXINS_GIT" >/dev/null 2>&1; then
  echo "$MIXINS_GIT is unavailable; using the verified mirror"
  MIXINS_GIT=https://github.com/arismoko/horizon-mixins
fi
cargo install --locked --git "$MIXINS_GIT" --rev "$MIXINS_REV" \
  --root "$HOME/modbuild/base/mixins-${MIXINS_REV:0:12}" horizon-mixins-cli
echo "CARGO_HOME=$CARGO_HOME" >> "$GITHUB_ENV"
echo "$CARGO_HOME/bin" >> "$GITHUB_PATH"
echo "ANDROID_HOME=$ANDROID_HOME" >> "$GITHUB_ENV"
echo "ANDROID_SDK_ROOT=$ANDROID_HOME" >> "$GITHUB_ENV"
echo "CARGO_BUILD_JOBS=3" >> "$GITHUB_ENV"
