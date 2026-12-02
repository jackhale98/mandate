#!/usr/bin/env bash
# Native = WASM state hashes over a set of worlds (DEC-041 rule 7, TEST-001).
# Needs scripts/build-wasm.sh first. The native hashes come from the release
# CLI; every case then runs on the web package the app ships
# (web/src/engine/pkg: --target web, names stripped) and the longest one on the
# Node build the other tests use (target/wasm-node, or MANDATE_WASM_NODE).
#
# Cases: new games at both sizes the title screen offers over a spread of
# seeds (seed 333 small was reported apart on 2026-12-02; see
# docs/development/progress/2026-12-02-wasm-parity.md), one small world
# played 20 turns, and the long run CI always checked (777 medium, 60 turns).
# About a minute on a 4-core machine (TEST_STRATEGY, "Native = WASM parity").
set -euo pipefail
cd "$(dirname "$0")/.."
PKG="${MANDATE_WASM_PKG:-web/src/engine/pkg}"
CASES=(
  "1 small 0" "1 medium 0"
  "2 small 0" "2 medium 0"
  "3 small 0" "3 medium 0"
  "42 small 0" "42 medium 0"
  "333 small 0" "333 medium 0"
  "777 small 0" "777 medium 0"
  "2026 small 0" "2026 medium 0"
  "4040 small 0" "4040 medium 0"
  "333 small 20"
  "777 medium 60"
)
cargo build -q --release -p mandate-cli
CLI="${CARGO_TARGET_DIR:-target}/release/mandate-cli"
list=$(mktemp)
trap 'rm -f "$list"' EXIT
for c in "${CASES[@]}"; do
  read -r seed size turns <<<"$c"
  echo "$seed $size $turns $("$CLI" run --seed "$seed" --size "$size" --turns "$turns" --hash-only)" >>"$list"
done
node scripts/wasm-parity.mjs --pkg "$PKG" --cases "$list" >/dev/null
tail -n 1 "$list" | node scripts/wasm-parity.mjs --cases - >/dev/null
