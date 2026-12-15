#!/usr/bin/env bash
# 统一改版本号：core/pom.xml（revision）、app/package.json 和 package-lock.json、tauri.conf.json、Cargo.toml
#   build/set-version.sh 0.1.0
set -euo pipefail
V=${1:?用法：build/set-version.sh 版本号，比如 0.1.0}
[[ "$V" =~ ^[0-9]+\.[0-9]+\.[0-9]+(-[0-9A-Za-z.]+)?$ ]] || { echo "版本号格式不对：${V}（要像 0.1.0 或 0.2.0-beta.1）"; exit 1; }
ROOT=$(cd "$(dirname "$0")/.." && pwd)

sed -i.bak -E "s#<revision>[^<]*</revision>#<revision>$V</revision>#" "$ROOT/core/pom.xml"
sed -i.bak -E "0,/^version = \"[^\"]*\"/s//version = \"$V\"/" "$ROOT/app/src-tauri/Cargo.toml"
sed -i.bak -E "0,/\"version\": \"[^\"]*\"/s//\"version\": \"$V\"/" "$ROOT/app/src-tauri/tauri.conf.json"
(cd "$ROOT/app" && npm version "$V" --no-git-tag-version --allow-same-version >/dev/null)
rm -f "$ROOT/core/pom.xml.bak" "$ROOT/app/src-tauri/Cargo.toml.bak" "$ROOT/app/src-tauri/tauri.conf.json.bak"

echo "版本号已改成 ${V}："
grep -m1 '<revision>' "$ROOT/core/pom.xml"
grep -m1 '^version' "$ROOT/app/src-tauri/Cargo.toml"
grep -m1 '"version"' "$ROOT/app/src-tauri/tauri.conf.json"
grep -m1 '"version"' "$ROOT/app/package.json"
