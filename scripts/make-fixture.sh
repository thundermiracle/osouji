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

# Named so they're easy to tell apart once they're in the Trash.
blob Library/Caches/osouji-fixture-cache-a/Cache/data_1 512
blob Library/Caches/osouji-fixture-cache-a/Cache/data_2 256
blob Library/Caches/osouji-fixture-cache-b/downloads/example.tar.gz 1024
blob Library/Logs/osouji-fixture-log-a/app.log 64
blob Library/Logs/osouji-fixture-log-b/crash.ips 32
# Listed but left unchecked: an Apple-style name, and a cache that keeps state.
blob Library/Caches/com.apple.osouji-fixture/cache.db 128
blob Library/Caches/ms-playwright/chromium/chrome 256
blob Code/web/package.json 1
blob Code/web/node_modules/react/index.js 768
blob Code/tool/Cargo.toml 1
blob Code/tool/target/debug/tool 1536
# No Cargo.toml next to it, so this `target` must never be listed.
blob Code/notes/target/keep-me.md 64
# Outside every category, so this must never be listed either.
blob Documents/keep-me.txt 16

# Old enough for the "untouched for 30 days" button to pick it.
touch -t 202501010000 "$root/Code/web/node_modules/react/index.js"

echo "Fixture ready. Try it with:"
echo "  OSOUJI_HOME=$root pnpm tauri:dev"
