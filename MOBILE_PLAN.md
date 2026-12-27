# Power Tycoon Mobile: Implementation Plan (cloud sync deferred)

> **Scope change, 2026-12-27: no server for now.** The mobile app ships local-only: each device keeps its own save, and nothing uses the network. Milestones **N3 (backend)** and **N4 (sync client)** are on hold, and the Sync screens are hidden behind `sync::ENABLED = false`. Sections marked **[Deferred]** are kept as the design for later. The current plan is in **§12a**.

This plan turns the desktop game into an Android and iOS app. Cloud saves that sync across phones, tablets and desktop are designed here but deferred. It builds on `PLAN.md` (desktop MVP, done) and keeps one Rust/Bevy codebase for every platform.

> **How to use this plan.** The lead runs **N0** alone: the workspace restructure and the frozen contracts in §5. Five Sonnet coding agents then work in parallel on the files they own (§9). The lead merges at each checkpoint (§10). Facts marked *(verified)* were checked against bevy 0.20.1 source or crates.io on 2026-12-09.

---

## 1. Goals and scope

**Goal now:** a solid local-only game on Android and iOS, with offline earnings that survive backgrounding and restarts.

**Goal later [Deferred]:** the same save follows the player everywhere. Play on the phone at lunch, the tablet in the evening and the desktop at night, and each device picks up where the last one left off, including offline earnings.

| In scope | Out of scope (post-mobile) |
|---|---|
| Android app (phones and tablets, arm64) | Leaderboards, server-side cheat validation |
| iOS app (iPhone and iPad) | In-app purchases, ads |
| ~~Cloud sync for Android, iOS and desktop~~ [Deferred] | Web build |
| ~~Device linking with a **sync code**~~ [Deferred] | Sign in with Apple/Google, as an optional recovery method later |
| Portrait phone layout, touch scrolling, safe areas | Push notifications ("your plants earned $X") |
| Pause/resume handling, offline earnings across devices | Prestige (still post-MVP, see `PLAN.md` §15) |
| CI builds: APK/AAB and iOS; internal testing tracks | Public store launch (gated on the user's decision, §12) |

---

## 2. Key decisions

| Topic | Decision | Why |
|---|---|---|
| Engine | **Keep Rust + Bevy 0.20.1.** Bevy targets Android (GameActivity) and iOS *(verified: `bevy_android` crate, `android-game-activity` feature, `AppLifecycle` messages)* | One codebase. The economy, tests and UI are reused. No rewrite |
| Backend [Deferred] | **Cloudflare Worker (TypeScript) + D1 (SQLite)** | The user already has Cloudflare connected. The free tier covers a hobby game (§11). No servers to manage, about 200 lines of code |
| Identity [Deferred] | **Anonymous account + sync code** (`PT-XXXX-XXXX-XXXX-XXXX`, 80 random bits). Each device gets its own secret token | No personal data, so a simple privacy label. No OAuth and no app-review requirement for Sign in with Apple |
| HTTP client [Deferred] | **`ureq` 3.6.0** (blocking, rustls), run on Bevy's `IoTaskPool` | Small, sync, and has no async runtime. *(verified: version)* |
| Conflict policy [Deferred] | **Revisioned saves + "most progress wins"**: the higher `lifetime_earned` is kept, and the losing save is backed up locally | An idle game's progress only goes up, so there's no merge logic. Deterministic and testable |
| Time source [Deferred] | **Server time** for offline earnings whenever the server is reachable | Stops devices with wrong or tampered clocks from minting money |
| Mobile build tooling | Android: **cargo-ndk 4.1.2 + a Gradle GameActivity project**. iOS: **an Xcode project linking a Rust `staticlib`** | Mirrors Bevy's official mobile example. *(verified: cargo-ndk version)* |
| Distribution | **CI builds artifacts.** Internal testing first: Play Internal Testing, then TestFlight | Store fees and signing need the user's accounts (§12) |

---

## 3. Architecture

```
            ┌──────────── Rust workspace (one game) ─────────────┐
 Desktop ──►│ power_tycoon (lib)                                  │
  bin       │  economy/ (unchanged, Bevy-free)                    │
            │  save/    (+ per-platform paths, lifecycle saves)   │
 Android ──►│  sync/    NEW  client state machine + HTTP          │──HTTPS──► Cloudflare Worker ──► D1
  cdylib    │  platform/ NEW save dir, safe area, lifecycle       │           /v1/accounts         accounts
            │  ui/      (+ phone layout, touch scroll)            │           /v1/link              devices
 iOS ──────►│  fx/      (unchanged)                               │           /v1/save              saves
  staticlib └─────────────────────────────────────────────────────┘
```

### 3.1 Repo layout after N0
```
power-click/
├── Cargo.toml                 # LEAD  [workspace] members = [".", "mobile"]; features: touch, android-game-activity
├── src/                       # existing lib + desktop bin
│   ├── platform/ (mod.rs, paths.rs, insets.rs, lifecycle.rs)   # B1
│   ├── sync/ (mod.rs, api.rs, client.rs, store.rs, resolve.rs) # B4
│   └── ui/ (+ layout.rs, touch_scroll.rs, settings.rs)          # B2
├── mobile/                    # B1  crate-type = ["cdylib", "staticlib"]; #[bevy_main] calls power_tycoon::run()
│   ├── android/               # B1  Gradle project (GameActivity), app icon, manifest
│   └── ios/                   # B1  Xcode project, Info.plist, LaunchScreen, icons
├── server/                    # B3  Cloudflare Worker (TypeScript), wrangler.toml, migrations/, test/
└── .github/workflows/
    ├── release.yml            # existing desktop
    ├── mobile.yml             # B1  Android APK/AAB + iOS build (simulator + device)
    └── server.yml             # B3  typecheck + tests (deploy stays manual)
```

---

## 4. Platform work (B1)

| Item | Detail |
|---|---|
| **Entry point** | `mobile/src/lib.rs`: `#[bevy_main] fn main() { power_tycoon::run(); }`. `run()` picks the window settings per platform: fullscreen on mobile, no resize constraints |
| **Bevy features** | Mobile crate adds `"touch"`, plus `"android-game-activity"` on Android *(verified: neither is in the `2d` or `ui` groups)*. Audio stays off |
| **Save directory** (`platform/paths.rs`) | Android: `bevy::android::ANDROID_APP.get()?.internal_data_path()` *(verified: `ANDROID_APP` static in `bevy_android`)*. iOS: `$HOME/Library/Application Support/power_tycoon`. Desktop: unchanged (`dirs`). `dirs` returns `None` for the home fallback on Android and iOS *(verified)*, so this is required |
| **Lifecycle** (`platform/lifecycle.rs`) | Bevy's winit runner only sends `AppLifecycle::Suspended` and `Running`. The documented `WillSuspend` and `WillResume` never arrive *(found by the emulator test, confirmed in `bevy_winit/src/state.rs`)*. On `Suspended`, write the local save **synchronously**: there is only one frame. Resume doesn't rely on messages: any gap of 10 s or more between frames, by wall clock, is paid as offline time, with the Welcome back modal from 60 s |
| **Resume gap bug to avoid** | The economy tick clamps `dt` to 3600 s. A 5-hour suspend would lose 4 hours. Resume must go through `apply_offline`, and `WallClock` must be reset afterwards |
| **Safe areas** (`platform/insets.rs`) | Bevy 0.20 has no safe-area API *(verified: no match in bevy_window, bevy_winit or bevy_ui)*. Android: read `WindowInsets` via the `jni` crate. iOS: read `safeAreaInsets` via `objc2`. Expose a `SafeArea { top, bottom, left, right }` resource in logical px. **Fallback if native reads fail:** top 48 / bottom 34 on phones |
| **Frame rate / battery** | Use `WinitSettings` with 60 fps while touched, dropping to a ~30 fps reactive cap after 10 s idle. Measure battery on device |
| **Android project** | minSdk 28, the target SDK Play currently requires (check at submission; API 35+), arm64-v8a (+ x86_64 for the emulator). Icons (adaptive), splash, `screenOrientation="fullUser"`, `android:allowBackup` on for local-save backup |
| **iOS project** | iOS 16+, iPhone + iPad, all orientations on iPad and portrait on iPhone, App Icon set, LaunchScreen storyboard, `ITSAppUsesNonExemptEncryption = false` (HTTPS only) |
| **CI** (`mobile.yml`) | Ubuntu: install targets, `cargo ndk -t arm64-v8a build --release`, Gradle `assembleRelease` + `bundleRelease`, upload the APK as an artifact. macOS: `aarch64-apple-ios` + `aarch64-apple-ios-sim` builds and `xcodebuild` for the simulator. Signing steps are skipped unless secrets exist (§12) |
| **Emulator smoke test** | Android emulator job in CI: install the APK, launch, wait 10 s, `adb exec-out screencap`, upload the screenshot, and fail if the app crashed (`adb logcat` has `FATAL`) |

---

## 5. Frozen contracts (LEAD writes in N0)

### 5.1 [Deferred] Sync HTTP API (`server/` implements, `src/sync/api.rs` consumes)
Base URL is a compile-time const (`PT_SYNC_URL`). JSON is used everywhere, and every request except account creation and linking sends `Authorization: Bearer <device_token>`.

| Method and path | Request | Success | Errors |
|---|---|---|---|
| `POST /v1/accounts` | `{ "device_name": "Pixel 8" }` | `201 { account_id, sync_code, device_token }` | 429 |
| `POST /v1/link` | `{ "sync_code", "device_name" }` | `200 { account_id, device_token }` | 404 bad code, 429 |
| `GET /v1/save` | | `200 { rev, save, lifetime_earned, updated_at, server_time }` or `204 { server_time }` if empty | 401 |
| `PUT /v1/save` | `{ base_rev, save, lifetime_earned }` | `200 { rev, server_time }` | 409 `{ rev, save, lifetime_earned, server_time }` (stale base), 413 (over 64 KB), 401 |
| `GET /v1/devices` | | `200 [{ device_id, name, last_seen }]` | 401 |
| `DELETE /v1/devices/:id` | | `204` (unlink a lost phone) | 401, 404 |
| `POST /v1/code/rotate` | | `200 { sync_code }` (the old code stops working) | 401 |

`save` is the existing `GameState` JSON, unchanged. The server treats it as an opaque blob plus `lifetime_earned` for conflict hints.

### 5.2 [Deferred] Client types (`src/sync/mod.rs`)
```rust
#[derive(Resource, Default, Clone, Serialize, Deserialize)]
pub struct SyncLink {            // stored in <save_dir>/sync.json, never inside save.json
    pub account_id: Option<String>,
    pub device_token: Option<String>,
    pub sync_code: Option<String>, // shown in Settings
    pub synced_rev: u64,           // last rev this device pushed or adopted
    pub dirty: bool,               // local changes since synced_rev
}
#[derive(Resource, Default, Clone, Copy, PartialEq, Eq, Debug)]
pub enum SyncStatus { #[default] Off, Idle, Pulling, Pushing, Offline, Error }
#[derive(Message, Clone, Debug)] pub enum SyncRequest { Enable, Link(String), Pull, Push, Unlink, RotateCode }
#[derive(Message, Clone, Debug)] pub enum SyncEvent { Linked, Adopted { from_device: bool }, Pushed, ConflictKeptLocal, Failed(String) }
```

### 5.3 UI layout contract (`src/ui/layout.rs`)
```rust
#[derive(Resource, Clone, Copy, PartialEq, Eq, Debug)]
pub enum LayoutMode { Desktop, Phone }   // Phone when logical width < 760 or portrait aspect < 0.8
#[derive(Resource, Clone, Copy, Default)]
pub struct SafeArea { pub top: f32, pub bottom: f32, pub left: f32, pub right: f32 } // written by platform/insets.rs
```

---

## 6. [Deferred] Cloud sync design (B3 server, B4 client)

### 6.1 Data model (D1)
```sql
CREATE TABLE accounts (id TEXT PRIMARY KEY, code_hash TEXT UNIQUE NOT NULL, created_at INTEGER NOT NULL);
CREATE TABLE devices  (id TEXT PRIMARY KEY, account_id TEXT NOT NULL REFERENCES accounts(id),
                       token_hash TEXT UNIQUE NOT NULL, name TEXT, created_at INTEGER, last_seen INTEGER);
CREATE TABLE saves    (account_id TEXT PRIMARY KEY REFERENCES accounts(id), rev INTEGER NOT NULL,
                       data TEXT NOT NULL, lifetime_earned REAL NOT NULL, updated_at INTEGER, updated_by TEXT);
```
- Tokens and sync codes are stored only as **SHA-256 hashes**.
- `PUT` is a single conditional statement, `UPDATE saves SET ... WHERE account_id=? AND rev=?`. If no row changes, the response is a 409 carrying the current row. This makes the write atomic, with no read-modify-write race.

### 6.2 Security
- **Secrets:**
  - device tokens: 256 bits
  - sync codes: 80 bits, Crockford base32
- **HTTPS and payloads:** HTTPS only. Requests are capped at 64 KB, and the server checks that `save` parses as JSON with a numeric `version` field.
- **Rate limits:** a Cloudflare Workers rate-limit binding allows `/v1/link` 10 tries per minute per IP and `/v1/accounts` 5 per hour per IP. With 80-bit codes and that limit, guessing a code is infeasible: $2^{80} / (10 \cdot 60 \cdot 24 \cdot 365) \approx 2.3 \times 10^{17}$ years per IP.
- **No personal data:** device names are user-editable, defaulting to the model name.
- **Unlinking:** losing a phone means unlinking it from another device (`DELETE /v1/devices/:id`) and optionally rotating the code.

### 6.3 Client sync state machine (`src/sync/client.rs`)
- **When it syncs:**
  - **Pull:** at launch and on resume (2.5 s timeout, then fall back to local), when the user taps "Sync now", and after linking.
  - **Push:** every 60 s while playing if `dirty`, on `WillSuspend` (best effort, after the local save is written), on desktop exit, and after any purchase that crosses a milestone (debounced 5 s).
- **Pull result handling:**
  - Cloud empty: push local.
  - `cloud.rev == synced_rev`: nothing to do.
  - `cloud.rev > synced_rev` and not `dirty`: **adopt the cloud save**.
  - `cloud.rev > synced_rev` and `dirty` (both changed): run **resolve()** (§6.5).
- **Push result handling:**
  - 200: set `synced_rev = rev` and `dirty = false`.
  - 409: run **resolve()** with the returned cloud save.
- **Networking:** every request runs on `IoTaskPool` and returns through a `Task` polled each frame, so it never blocks rendering. Failures set `SyncStatus::Offline` and retry with backoff (5 s, 15 s, 60 s, then 5 min).

### 6.4 Offline earnings across devices (no double collection)
1. On launch or resume, **pull before** applying offline earnings.
2. Offline time $\Delta = \mathrm{clamp}(t_{server} - \texttt{last\_seen\_unix},\ 0,\ 8\,\mathrm{h})$. Fall back to the device clock if the pull failed.
3. Apply the earnings, set `last_seen_unix` and push.

Device B therefore starts from device A's latest `last_seen_unix`. The same away time is never paid twice, because a later pull returns the newer revision and its newer timestamp.

### 6.5 Conflict resolution (`src/sync/resolve.rs`, pure and unit-tested)
```
resolve(local, cloud) -> Winner:
  if cloud.lifetime_earned > local.lifetime_earned * 1.0001 { Cloud }
  else { Local }   // ties and near-ties keep the device in hand
```
- **If cloud wins:**
  - adopt the cloud save
  - write the local save to `save.prev-<unix>.json` (keep the last 3)
  - toast "Loaded newer progress from another device"
- **If local wins:** force-push with `base_rev = cloud.rev`, then toast "Kept this device's progress".
- **Settings → Restore previous save:** lists the backups, for the rare "wrong winner" case.

Two devices played offline at the same time is the only case where progress is lost, and the losing save stays recoverable. This is the standard trade-off for idle games and needs no merge code.

---

## 7. Mobile UI and touch (B2)

### 7.1 Phone layout (portrait, `LayoutMode::Phone`)
```
┌──────────────────────────────┐  ← SafeArea.top padding
│ ⚡ $2.57M          +$10.2K/s │  56px top bar
├──────────────────────────────┤
│ ┌─[badge] Rooftop Solar ×130┐│
│ │ [######------] $390/cyc   ││  one column, card height 148px,
│ │ 00:00.6   [BUY ×10 $365K] ││  buttons ≥ 44px tall (touch target)
│ │ next 200 » speed ×2 [HIRE]││
│ └───────────────────────────┘│
│ ┌── Diesel Generators ... ──┐│  swipe to scroll (momentum)
│          ...                 │
│   [ x1 | x10 | x100 | MAX ]  │  floating pill above the tab bar
├──────────────────────────────┤
│  ⚡Grid  ▲Upgrades  👷Crew  📊Stats  │  64px bottom tab bar + SafeArea.bottom
└──────────────────────────────┘
```
- Desktop and tablet-landscape keep the current layout. Phones swap the side panel for a **bottom tab bar** that shows one full-screen page at a time.
- **Re-parent, don't rebuild:** the side-panel tab contents are spawned once and moved between the desktop panel and the phone page container when `LayoutMode` changes. The existing sync systems keep working unchanged.
- **Sizes:**
  - minimum text 13 px
  - touch targets at least 44×44 logical px
  - the side-panel width rules do not apply in Phone mode
- **[Deferred, built but hidden] Settings/Sync page** (`ui/settings.rs`):
  - "Turn on cloud sync"
  - "Your sync code: PT-…" (tap to copy, uses the clipboard feature already in `default_platform`)
  - "Link this device" (code entry)
  - device list with Unlink
  - "Sync now"
  - last-synced time
  - "Restore previous save"

### 7.2 Touch
- **Swipe scrolling** (`ui/touch_scroll.rs`): Bevy's `ScrollArea` handles mouse wheel and trackpad only *(verified)*. Add a drag system: pointer drag on any `ScrollArea` descendant updates `ScrollPosition`. Momentum decays as $v \leftarrow v\,e^{-4\,dt}$.
- **Tap vs. drag:** a press that moves more than 8 px becomes a scroll and **must not activate** the button underneath. Test this on device early (risk R2).
- **No hover on touch:** FX hover scale is gated on `PointerId::Mouse`. Press feel stays.
- **Haptics:** optional, post-MVP (needs JNI/objc).

---

## 8. [Deferred] Backend (B3)

- **`server/`:**
  - `wrangler.toml` (D1 binding `DB`, rate-limit bindings)
  - `src/index.ts`: router, handlers, auth middleware, about 200 lines with no framework
  - `migrations/0001_init.sql`
  - `test/*.test.ts` using `@cloudflare/vitest-pool-workers`
- **Tests:**
  - create → link → pull/push round trip
  - a 409 on a stale `base_rev`
  - two concurrent PUTs (exactly one wins)
  - token and code hashing (no plaintext in the DB)
  - 64 KB limit
  - rate limit
  - unlink revokes the token
  - code rotation invalidates the old code
- **Deploy:**
  - `wrangler d1 create power_tycoon`
  - `wrangler d1 migrations apply`
  - `wrangler deploy`
  - Done manually, or by the lead through the Cloudflare connection, **only after the user approves (§12)**.
  - Route: `*.workers.dev` first, with an optional custom domain later.
- **Observability:** Workers logs plus a `/v1/health` endpoint.

---

## 9. Parallel agent assignments (Sonnet subagents, exclusive file ownership)

Same rules as `PLAN.md` §9:
- Edit only the files you own.
- Copy Bevy APIs from the source, not from memory.
- Keep your code compiling.
- The lead commits.

| Agent | Owns | Delivers |
|---|---|---|
| **LEAD** | `Cargo.toml` (workspace, features), `src/lib.rs`, `src/state.rs`, `src/messages.rs`, contracts in §5, `MOBILE_PLAN.md`, `README.md` | N0 restructure, integration, checkpoints, deploy (after approval) |
| **B1 Platform/Build** | `mobile/**`, `src/platform/**`, `src/save/io.rs` (path hook only), `.github/workflows/mobile.yml` | §4: entry point, paths, lifecycle, safe area, Android + iOS projects, CI, emulator smoke |
| **B2 Mobile UI** | `src/ui/**` (incl. new `layout.rs`, `touch_scroll.rs`, `settings.rs`), `src/fx/effects.rs` (hover gating only) | §7: phone layout, tab bar, settings/sync page, touch scroll, tap-vs-drag |
| **B3 Backend** | `server/**`, `.github/workflows/server.yml` | §6.1, §6.2, §8 with a full test suite |
| **B4 Sync client** | `src/sync/**`, `src/save/mod.rs` (sync hooks) | §5.2, §6.3–6.5: state machine, `ureq` calls on `IoTaskPool`, resolve, backups, offline-with-server-time |
| **B5 QA** | `tests/sync_*.rs`, `tests/layout_*.rs`, `scripts/mobile_smoke.sh`, a `server/test/e2e` script | Resolve and state-machine tests against a mock server, phone-resolution screenshots (xvfb at 390×844 and 412×915), a two-device simulation, the device test matrix (§10) |

**Order:** B3 and B4 can start in parallel immediately, because the API contract is frozen in §5.1. B4 tests against a local mock server (`tiny_http` dev-dependency, or a stub in `tests/`). B1 and B2 run in parallel. B2 can work fully on desktop by forcing `LayoutMode::Phone` with `PT_LAYOUT=phone` at a 390×844 window.

---

## 10. Milestones and checkpoints

| Milestone | Exit gate |
|---|---|
| **N0 Restructure** (lead) | Workspace builds. Desktop unchanged (all 54 existing tests green). `mobile/` crate compiles for `aarch64-linux-android` in CI. Contracts in place |
| **N1 Android runs** (B1) | CI produces an APK. The emulator smoke screenshot shows the game. Pause → resume pays offline earnings. The save survives killing the app |
| **N2 Phone UI** (B2) | Phone layout at 390×844 and 412×915 has no overlap. Swipe scroll with momentum works. Taps never fire while scrolling. Safe areas are respected (emulator with a notch cutout). The Settings page renders |
| **N3 Sync backend** (B3) **[Deferred]** | All server tests green. Deployed to a **staging** Worker after user approval. `curl` round trip works |
| **N4 Sync end-to-end** (B4 + B5) **[Deferred]** | Two-device sim test passes: A plays → B adopts → B plays offline → A plays offline → both reconnect → the higher-progress save wins, and the loser is in backups. Desktop and Android stay in sync against staging. No double offline pay |
| **N5 iOS** (B1) | The simulator build runs in CI. A device build is signed if Apple secrets exist. TestFlight upload |
| **N6 Store readiness** (lead + B1) | Icons, screenshots, privacy policy page, data-safety and privacy labels ("Data not collected" apart from an app-scoped identifier), signed AAB to Play Internal Testing |

**Device test matrix (manual, N5–N6):**
- **Devices:**
  - a mid-range Android (e.g. Pixel 6a class)
  - a small Android at 360 dp width
  - an iPhone with a notch or Dynamic Island
  - an iPad
  - desktop
- **Checks:**
  - 60 fps while active and ≤ 30 fps idle
  - cold start under 3 s
  - battery drain over 30 minutes active
  - airplane-mode play
  - kill during a save
  - clock set 1 day ahead (offline pay stays capped at 8 h), then set back (no negative pay)

---

## 11. Cost and limits

| Item | Cost |
|---|---|
| Cloudflare Workers + D1 [Deferred] | **Free tier** (100k Worker requests/day; D1 5M reads and 100k writes/day). Paid Workers is $5/month if outgrown |
| Google Play developer account | $25 one-time |
| Apple Developer Program | $99/year (needed for TestFlight and the App Store; a free account can only side-load to your own device for 7 days) |
| GitHub Actions | Free (public repo); macOS runners are used for iOS |

**Write budget:** each active player pushes at most once a minute, so the D1 free tier supports about $100{,}000 / 60 \approx 1{,}600$ active player-hours per day. That's comfortable for a hobby launch.

---

## 12. Decisions needed from the user before N5/N6

1. **Cloudflare [Deferred, not needed now]:** OK to deploy the sync Worker and D1 database to your Cloudflare account? Staging first, then production.
2. **App stores:** internal testing only (TestFlight + Play Internal Testing), or a public launch? Public needs a privacy policy page, store listings and screenshots.
3. **Accounts and signing:** do you have (or want to create) the Apple Developer ($99/yr) and Google Play ($25) accounts? Signing keys go into GitHub repo secrets: `ANDROID_KEYSTORE_*`, `APPLE_*`, `ASC_API_KEY_*`. CI skips signing until they exist.
4. **App identity:** bundle ID (default `com.<you>.powertycoon`) and display name ("Power Tycoon").

Playing on your own Android phone needs none of these: a debug APK can be side-loaded.

---

## 12a. Current plan (local-only)

| Step | What | Exit gate |
|---|---|---|
| **L1 Robust lifecycle** | Suspend, resume, back button, kill and OS-destroyed activity on Android; background and relaunch on iOS | The CI emulator and simulator scripts drive all of these and pass |
| **L2 Real device check** | Side-load the debug APK on a phone. Check touch feel, notch insets, text size, battery and frame rate | Device matrix (§10) run on at least one Android phone |
| **L3 Phone polish** | Fixes from L2, a landscape phone layout (phones are locked to portrait until then), real iOS safe-area insets instead of constants | No open device bugs |
| **L4 Signing** (was N5) | Stable Android signing key, then an iOS device build | Updates install over the old version and keep the save. Needs §12 items 3 and 4 |
| **L5 Stores** (was N6) | Icons, screenshots, privacy policy, internal testing tracks | Needs §12 item 2 |

**What you give up without a server:**
- Progress doesn't move between devices. Each install is its own game.
- Offline earnings trust the device clock, so changing the clock can earn up to 8 h of income at a time. There are no leaderboards, so this only affects the player's own game.

**What still protects the save:** Android Auto Backup (`allowBackup`) and iOS device backups can include the save file, so it may carry over when a phone is replaced. This is up to the OS and hasn't been tested.

**Turning sync back on later:** build N3 and N4 from §5, §6 and §8, set `sync::ENABLED = true`, and put the Android `INTERNET` permission back. The save format needs no change.

**Cheaper middle step, if wanted:** export and import the save as a file or a copy-paste code. It moves a game between devices by hand, with no server.

---

## 13. Risks and mitigations

| # | Risk | Mitigation |
|---|---|---|
| R1 | Bevy mobile rough edges (lifecycle, surface loss on resume, GameActivity quirks) | Follow Bevy's official mobile example structure. Run the emulator smoke test in CI from N1. Test resume early |
| R2 | Tap vs. scroll conflicts with `bevy_ui_widgets::Button` activation | Prototype `touch_scroll.rs` first in N2. If `Activate` can't be suppressed, cancel via `InteractionDisabled` on the pressed button once drag passes 8 px |
| R3 | No safe-area API in Bevy | JNI/objc2 reads with a constant fallback. Verify on a notched emulator and an iPhone |
| R4 | One-frame `WillSuspend` window drops the cloud push | Local save is synchronous and authoritative. The push is best effort, and the next launch pulls and reconciles |
| R5 [Deferred] | Progress lost when two devices play offline at the same time | "Most progress wins" plus 3 local backups and a Restore UI |
| R6 | Clock tampering for offline money | Server time when online. Device time is clamped to 8 h. No leaderboards, so the stakes are low |
| R7 [Deferred] | Lost sync code or device | Unlink from another device, rotate the code. Optional Sign in with Apple/Google later for recovery |
| R8 | iOS builds need macOS, signing is complex | GitHub macOS runners. A simulator build needs no signing. Device and TestFlight only once secrets exist |
| R9 | Battery drain from continuous rendering | 30 fps idle cap, rendering stops when suspended, measured in the device matrix |
| R10 | Mobile binary size | Already about 20 MB compressed. Strip, thin LTO, arm64-only. Check the AAB size in CI |

---

## 13a. Execution status (2026-12-27)

- **N0, N1, N2 done.** The workspace, the Android and iOS projects, the phone layout and touch scrolling are in place, and the desktop game still works.
- **Sync hidden.** `sync::ENABLED = false` removes the Sync tab, page and cloud button. The code stays for later. The Android app no longer asks for the `INTERNET` permission.
- **L1 done on Android.** The emulator test seeds a save, then checks backgrounding for 70 s, resuming with pay, force-stop, the back button and OS-destroyed activity. It first caught two bugs (Bevy's missing lifecycle messages, and BACK being swallowed), both fixed.
- **iOS: L1 done on the simulator.** Built with Xcode 27.3 and run on an iPhone 18 Pro Max simulator, the app launches, draws, backgrounds for 70 s, resumes with pay and relaunches from its save (`mobile/ios/ci-smoke.sh`). The iOS 27 SDK refuses apps without the UIScene life cycle, so `main.m` attaches winit's window to the scene. It also reports the real safe-area insets. CI builds an unsigned device IPA for sideloading. It has not been confirmed on a real iPhone.
- **L2 to L5 not started.**

## 14. Build and run (after N1)

Android (needs Android SDK + NDK r27+, JDK 17):

```bash
rustup target add aarch64-linux-android
```
```bash
cargo install cargo-ndk
```
```bash
cd mobile/android
```
```bash
./gradlew installDebug
```

iOS (on a Mac with Xcode):

```bash
rustup target add aarch64-apple-ios aarch64-apple-ios-sim
```
```bash
open mobile/ios/PowerTycoon.xcodeproj
```

**[Deferred]** Backend (none of this exists yet):

```bash
cd server && npm install
```
```bash
npx wrangler dev
```

**[Deferred]** Desktop with sync against the local server:

```bash
PT_SYNC_URL=http://127.0.0.1:8787 cargo run
```
