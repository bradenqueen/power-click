#!/usr/bin/env bash
# Xcode pre-build phase: build libpower_tycoon_mobile.a for the SDK being built.
# Output goes to <repo>/target/<triple>/<profile>/ (see LIBRARY_SEARCH_PATHS in project.yml).
set -eux

PATH="$PATH:$HOME/.cargo/bin:/opt/homebrew/bin"
# Xcode puts its toolchain first, which breaks `cc` for build scripts
# (ld: library 'System' not found, rust-lang/rust#80817). Use the system tools.
export PATH="/usr/local/bin:/usr/bin:/bin:/usr/sbin:/sbin:$PATH"
export IPHONEOS_DEPLOYMENT_TARGET="${IPHONEOS_DEPLOYMENT_TARGET:-16.0}"

RELFLAG=
[ "${RUST_PROFILE:-debug}" = "release" ] && RELFLAG=--release

cd "$SRCROOT/../.."
# Isolate from Xcode's SDK env vars, which confuse cc-rs for host build scripts.
unset SDKROOT
cargo build -p power_tycoon_mobile --target "${RUST_TARGET:?}" $RELFLAG
