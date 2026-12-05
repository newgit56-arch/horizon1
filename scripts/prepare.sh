#!/usr/bin/env bash
set -euo pipefail
: "${VERSION:?VERSION is required}"
: "${TOOLS:?TOOLS branch is required}"
COMMIT=$(python3 - <<'PY'
import json, os, sys
versions=json.load(open("versions.json"))
version=os.environ["VERSION"]
if version not in versions: sys.exit(f"No commit for version {version!r} in versions.json")
print(versions[version])
PY
)
[[ "$COMMIT" =~ ^[0-9a-f]{40}$ ]] || { echo "Not a commit: $COMMIT"; exit 1; }
echo "COMMIT=$COMMIT" >> "$GITHUB_ENV"
echo "CARGO_HOME=$HOME/modbuild/cargo" >> "$GITHUB_ENV"
mkdir -p tools/ci
for name in mod_build_sandbox.sh mod_build_server.py mod_build_once.py; do
 curl -fsS --retry 5 -o "tools/$name" "https://raw.githubusercontent.com/newgit56-arch/starling/$TOOLS/packaging/android/$name"
done
for name in rustup_install.sh rust-version; do
 curl -fsS --retry 5 -o "tools/ci/$name" "https://raw.githubusercontent.com/newgit56-arch/starling/$TOOLS/tools/ci/$name"
done
root=$HOME/modbuild
mkdir -p "$root/jobs" "$root/base" "$root/cargo"
git init -q "$root/source"
git -C "$root/source" fetch -q --depth 1 https://github.com/newgit56-arch/starling "$COMMIT"
git -C "$root/source" checkout -q --detach FETCH_HEAD
cat > "$HOME/.profile" <<'EOF'
export ANDROID_HOME=$HOME/android
EOF
