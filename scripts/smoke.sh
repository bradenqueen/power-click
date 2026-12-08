#!/usr/bin/env bash
# Owned by A5.
set -euo pipefail
cargo fmt --check
cargo clippy --all-targets -- -D warnings
cargo test
