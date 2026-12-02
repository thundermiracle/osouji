#!/bin/bash
# Builds a throwaway home folder to try Osouji on without touching real files:
#   scripts/make-fixture.sh /tmp/osouji-fixture
#   OSOUJI_HOME=/tmp/osouji-fixture pnpm tauri:dev
set -euo pipefail

root=${1:?usage: scripts/make-fixture.sh <new or empty folder>}
if [ -d "$root" ] && [ -n "$(ls -A "$root")" ]; then
  echo "make-fixture.sh: $root is not empty" >&2
  exit 1
fi

# blob <path under the fixture> <kilobytes>
blob() {
  mkdir -p "$(dirname "$root/$1")"
  head -c "$(($2 * 1024))" /dev/zero >"$root/$1"
}

# app <path under the fixture> <bundle identifier> <name>: an app bundle Osouji recognizes
app() {
  mkdir -p "$root/$1/Contents"
  cat >"$root/$1/Contents/Info.plist" <<PLIST
<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd">
<plist version="1.0">
<dict>
  <key>CFBundleIdentifier</key>
  <string>$2</string>
  <key>CFBundleName</key>
  <string>$3</string>
  <key>CFBundleShortVersionString</key>
  <string>1.0</string>
</dict>
</plist>
PLIST
  blob "$1/Contents/MacOS/$3" 256
}

# Named so they're easy to tell apart once they're in the Trash.
blob Library/Caches/osouji-fixture-cache-a/Cache/data_1 512
blob Library/Caches/osouji-fixture-cache-a/Cache/data_2 256
blob Library/Caches/osouji-fixture-cache-b/downloads/example.tar.gz 1024
blob Library/Logs/osouji-fixture-log-a/app.log 64
blob Library/Logs/osouji-fixture-log-b/crash.ips 32
# Listed but left unchecked: an Apple-style name.
blob Library/Caches/com.apple.osouji-fixture/cache.db 128
# Dev tools' caches: npm's and uv's start checked; Playwright's (it keeps browser profiles) and
# an unknown tool's don't. The tool itself under .cargo/bin must never be listed.
blob .npm/_cacache/content-v2/sha512/ab/cd 384
blob .cache/uv/archive-v0/wheel.whl 256
blob .cache/osouji-fixture-tool/state.db 64
blob Library/Caches/ms-playwright/chromium/chrome 256
blob .cargo/bin/cargo 128
# Downloads: nothing starts checked; the installer and the unfinished download get a tag.
blob Downloads/osouji-fixture-installer.dmg 512
blob Downloads/osouji-fixture-video.mp4.crdownload 128
blob Downloads/osouji-fixture-report.pdf 64
blob Code/web/package.json 1
blob Code/web/node_modules/react/index.js 768
blob Code/tool/Cargo.toml 1
blob Code/tool/target/debug/tool 1536
# No Cargo.toml next to it, so this `target` must never be listed.
blob Code/notes/target/keep-me.md 64
# Outside every category, so this must never be listed either.
blob Documents/keep-me.txt 16
# An app to uninstall, with the files it keeps in Library. With OSOUJI_HOME set, apps are looked
# for only in this folder's Applications, never in the real /Applications.
app Applications/OsoujiFixture.app com.example.osouji-fixture-app OsoujiFixture
blob "Library/Application Support/OsoujiFixture/data.db" 128
blob Library/Preferences/com.example.osouji-fixture-app.plist 4
blob "Library/Saved Application State/com.example.osouji-fixture-app.savedState/window" 8

# Leftovers. tmp stands in for the temporary folder: a Kiro CLI update folder goes, its log
# folder stays. Chrome's AI model goes (once Chrome isn't running), its profile stays.
blob "tmp/kiro-cli-downloadFIXT01/Kiro%20CLI.dmg" 256
blob "tmp/kiro-cli-downloadFIXT01/Kiro CLI.app/Contents/MacOS/kiro-cli" 128
blob tmp/kiro-log/keep-me.log 4
blob "Library/Application Support/Google/Chrome/OptGuideOnDeviceModel/2025.8.8.1141/weights.bin" 512
blob "Library/Application Support/Google/Chrome/Default/keep-me" 4

# Old enough for the "untouched for 30 days" button to pick it.
touch -t 202501010000 "$root/Code/web/node_modules/react/index.js"

# Code as the project folder, as if chosen in the app. Delete the file to choose from scratch.
settings="$root/Library/Application Support/com.thundermiracle.osouji/settings.json"
mkdir -p "$(dirname "$settings")"
printf '{\n  "projectRoots": ["%s/Code"]\n}\n' "$root" >"$settings"

echo "Fixture ready. Try it with:"
echo "  OSOUJI_HOME=$root pnpm tauri:dev"
