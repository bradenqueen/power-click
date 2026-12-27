# Agent guide: Power Tycoon

Idle tycoon game in Rust 2024 + Bevy 0.20.1. One codebase for Windows, macOS, Linux, Android and iOS. Design docs: `PLAN.md` (desktop game), `MOBILE_PLAN.md` (mobile, current plan in §12a, status in §13a).

## Current scope
- **Local-only, no server.** Cloud sync is deferred. Its UI and types stay in the code behind `sync::ENABLED = false` (`src/sync/mod.rs`). Don't build or deploy a backend, or turn it on, unless the user asks.
- The mobile apps use no network. Android has no `INTERNET` permission on purpose.

## Layout
| Path | What |
|---|---|
| `src/economy/` | Game rules. Everything except `mod.rs` must stay free of Bevy |
| `src/save/` | Atomic JSON save, offline earnings. `GameState` is the save file format |
| `src/platform/` | Window, save paths, suspend/resume, safe areas, battery |
| `src/ui/`, `src/fx/` | Screen and effects. `phone.rs` adapts the desktop entities in place |
| `mobile/` | Rust wrapper crate, `android/` (Gradle), `ios/` (XcodeGen) |
| `.github/workflows/` | `mobile.yml` (APK, IPA, lifecycle tests), `release.yml` (desktop + IPA), `ios-ipa.yml` (IPA build shared by both) |

## Checks before committing
```bash
cargo fmt --all --check
```
```bash
cargo clippy --workspace --all-targets -- -D warnings
```
```bash
cargo test --workspace
```
Android and iOS can only be fully checked by the **Mobile** workflow. A new push to the same branch cancels the run in progress.

## Looking at the UI without a phone
Run under a display or `xvfb-run` (see `scripts/smoke.sh`) with these variables:

| Variable | Example |
|---|---|
| `PT_WINDOW` | `390x844` |
| `PT_LAYOUT` | `phone` or `desktop` |
| `PT_SAFE_AREA` | `48,34` (top, bottom) |
| `PT_TAB` | `grid`, `upgrades`, `crew`, `market`, `stats` |
| `PT_SAVE_DIR` | an empty temp folder, so a real save is never touched |
| `PT_SCREENSHOT`, `PT_EXIT_AFTER` | output path, seconds |

## Traps we already hit
- **Bevy lifecycle:** the winit runner sends only `AppLifecycle::Suspended` and `Running`. `WillSuspend` and `WillResume` are documented but never arrive.
- **Time away:** pay it from the wall clock (`platform/lifecycle.rs`). `Instant` stops while a device sleeps, and the economy tick is capped at 1 h.
- **Android activity destroyed:** `android_main` never returns, so `onDestroy` would hang. `MainActivity` kills the process instead, after the suspend save.
- **Android BACK:** the native side swallows it, so it is handled in `dispatchKeyEvent`.
- **iOS linking:** link `libpower_tycoon_mobile.a` by full path. `-lpower_tycoon_mobile` picks the dylib, which only works on the build machine.
- **iOS UIScene:** apps built with the iOS 27 SDK (Xcode 27) are refused at launch without a scene manifest, and winit 0.30 has no scene support. `mobile/ios/PowerTycoon/main.m` attaches the window itself. Keep it until Bevy ships a winit that fixes rust-windowing/winit#4224. CI uses the `xcode-27` runner so that this is tested.
- **Versions that must match:** `games-activity` in Gradle with the `android-activity` crate in `Cargo.lock`.
- **Bevy 0.20 APIs** differ from older versions. Check the crate source or `docs/bevy-0.20-reference.rs`, not memory.

## Installing on a phone
- **iPhone:** the Mobile workflow uploads `power-tycoon-ios-unsigned-ipa`. The user sideloads it with **atvloadly**, which signs it with their Apple ID. Releases attach the same build as `power-tycoon-ios.ipa`, which atvloadly's GitHub source finds by its `.ipa` extension (keep the name stable, or its automatic updates stop matching). Keep the IPA unsigned and the bundle ID (`com.powertycoon.game`) stable, so updates keep the save.
- **Android:** `power-tycoon-android-debug-apk` from the same run.

## Balance
`tests/campaign.rs` and `tests/replay.rs` play whole games with the same functions as the UI and hold the pacing targets. When a new bonus breaks them, change the bonus, not the target. Backlog and status: `docs/OVERNIGHT_BACKLOG.md`.

## Rules
- Never change the save format in a way that breaks old saves. Add fields with serde defaults, and raise `SAVE_VERSION` only with a migration.
- Never commit signing keys, Apple IDs or tokens.
- Releases are started by the user (**Actions → Release → Run workflow**).
