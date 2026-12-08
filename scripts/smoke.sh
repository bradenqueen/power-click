#!/usr/bin/env bash
# All gates in sequence (PLAN.md §10, §12). Owned by A5.
# Mandatory: fmt, clippy, tests, pacing report. Optional: xvfb screenshot (SKIPPED if unavailable).
set -euo pipefail
cd "$(dirname "$0")/.."

step() { printf '\n==> %s\n' "$*"; }

step "cargo fmt --check"
cargo fmt --check

step "cargo clippy --all-targets -- -D warnings"
cargo clippy --all-targets -- -D warnings

step "cargo test"
cargo test

step "cargo run --example sim"
cargo run --example sim

step "render check (xvfb screenshot)"
if ! command -v xvfb-run >/dev/null 2>&1; then
    echo "SKIPPED: xvfb-run not installed"
    exit 0
fi
save_dir="$(mktemp -d)"
shot="$(pwd)/target/smoke.png"
rm -f "$shot"
if PT_SAVE_DIR="$save_dir" PT_SCREENSHOT="$shot" PT_EXIT_AFTER=6 \
    timeout 180 xvfb-run -a -s "-screen 0 1280x800x24" cargo run \
    && [ -s "$shot" ]; then
    echo "OK: screenshot written to $shot"
else
    echo "SKIPPED: render check did not produce $shot (no display/GPU adapter?)"
fi
rm -rf "$save_dir"

step "all mandatory gates passed"
