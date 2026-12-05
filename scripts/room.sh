#!/usr/bin/env bash
set -euo pipefail
if [ "${1:-}" = clean ]; then
 sudo apt-get clean
 sudo rm -rf /usr/share/dotnet /usr/local/lib/android/ndk 2>/dev/null || true
fi
sudo swapoff -a 2>/dev/null || true
where=/mnt; size=20G
avail=$(df --output=avail -BG "$where" 2>/dev/null | tail -1 | tr -dc '0-9')
if [ "${avail:-0}" -lt 30 ]; then where="$RUNNER_TEMP"; size=10G; fi
avail=$(df --output=avail -BG "$where" 2>/dev/null | tail -1 | tr -dc '0-9')
if [ "${avail:-0}" -lt 15 ]; then echo "Not enough disk space for swap; continuing without it."; exit 0; fi
sudo rm -f "$where/release.swap"
sudo fallocate -l "$size" "$where/release.swap"
sudo chmod 600 "$where/release.swap"
sudo mkswap "$where/release.swap" >/dev/null
sudo swapon "$where/release.swap"
