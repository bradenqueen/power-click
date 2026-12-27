# Power Tycoon: Implementation Plan

A 2D idle/incremental desktop game in Rust + Bevy. You start with one rooftop solar panel and grow into a global electric utility. This plan is written to be executed by a lead (integrator) agent plus five parallel coding agents in one development session.

> **How to use this plan.** The lead runs **M0** alone (scaffold, frozen contracts, warm build). Then the five coding agents run in parallel. Each agent reads only the sections listed in its assignment (§9) and edits only the files it owns. The lead merges work at each checkpoint (§10). Every number in this document is final for the MVP. Change a number only through `src/economy/data.rs`, never by hardcoding it.

---

## 1. Final concept and MVP scope

**Core loop:**
1. Click a power asset to run a production cycle.
2. Earn cash when the cycle ends.
3. Buy more units, which raises revenue.
4. Hire an operator, who runs cycles automatically.
5. Hit unit-count milestones, which double speed.
6. Buy upgrades, which triple revenue.
7. Unlock the next, bigger tier.
8. Close the game; you earn offline income while away.

**The 9 tiers:** Rooftop Solar, Diesel Generators, Solar Farms, Wind Farms, Hydro Dams, Gas Plants, Nuclear Plants, Transmission Networks, Fusion Reactors.

**MVP (in scope)**

| Area | Included |
|---|---|
| Economy | 9 tiers, exponential unit costs, timed cycles, 9 operators, per-tier speed and revenue milestones, global milestones, 16 one-time upgrades, buy modes x1 / x10 / x100 / Max |
| Persistence | JSON save in the OS data dir, atomic writes, autosave every 10 s and on exit, corrupt-save quarantine |
| Offline | Earnings from automated tiers only, capped at 8 h, shown in a "Welcome back" modal |
| UI | Top bar (cash, income/s), a 2-column grid of tier cards, a side panel with Upgrades / Operators / Stats tabs, a buy-mode toggle, locked-tier silhouettes |
| Polish | Procedural tier icons, gradients, glows, button press/hover feel, affordable pulse, progress sheen, striped "max speed" bars, floating "+$X", purchase particle bursts, milestone toasts, unlock reveal, cash roll-up, display font |
| Dev | Pacing simulator, unit tests, dev cheats (debug builds only), headless screenshot hook |

**Out of scope for the MVP:** prestige, audio, settings menu, achievements, multiplayer, backend, cloud saves, web build, a power-grid simulation, localization.

---

## 2. Technology stack

All versions were checked against crates.io and compiled on **2026-12-08**:

| Item | Version | Note |
|---|---|---|
| Rust | stable **1.100.1** | Bevy 0.20.1 needs **≥ 1.97.1**. The container shipped 1.97.0, so run `rustup update stable` first. |
| bevy | **0.20.1** | `default-features = false, features = ["2d", "ui"]`. That gives UI, text, picking, `ui_widgets`, winit, x11 + wayland and the default font, and leaves out 3D and audio. |
| serde | 1.0.229 (`derive`) | Save model |
| serde_json | 1.0.157 | Save format |
| dirs | 7.0.0 | Save location |

**Rejected dependencies:**
- `bevy_egui`: it doesn't match the visual target.
- `bevy_tweening`: a 60-line in-house tween is enough.
- `break_infinity`: f64 is enough for this content (§5.7).
- `rand`: an xorshift in 5 lines covers the particle angles.

**Assets:** Rajdhani SemiBold and Bold (SIL OFL 1.1) are already in `assets/fonts/` with `OFL.txt`. They are embedded with `include_bytes!` and used for headings and labels. All numbers use Bevy's built-in default font, which has monospaced digits, so number widths stay steady. There are no image assets: every icon and graphic is built from procedural UI nodes.

### 2.1 Project structure

The game is a lib + bin crate, so tests, the simulator and the game all share one economy.

```
power-click/
├── Cargo.toml                 # LEAD
├── rust-toolchain.toml        # LEAD  (channel = "stable")
├── PLAN.md  README.md         # LEAD
├── assets/fonts/              # LEAD  (Rajdhani-SemiBold.ttf, Rajdhani-Bold.ttf, OFL.txt) DONE
├── docs/bevy-0.20-reference.rs# LEAD  verified API spike (not compiled) DONE
├── src/
│   ├── main.rs                # LEAD  fn main() { power_tycoon::run() }
│   ├── lib.rs                 # LEAD  mod decls, run(): App, window, plugins, states, sets
│   ├── state.rs               # LEAD  AppState, GameSet
│   ├── messages.rs            # LEAD  all Message types (frozen contract)
│   ├── dev.rs                 # PLATFORM  debug cheats, screenshot/exit env hooks
│   ├── economy/
│   │   ├── mod.rs             # ECONOMY  EconomyPlugin, Game resource, WallClock, systems
│   │   ├── data.rs            # ECONOMY  TIERS, UPGRADES, constants (§5)
│   │   ├── model.rs           # ECONOMY  GameState, TierState, BuyMode, Milestone (Bevy-free, serde)
│   │   ├── math.rs            # ECONOMY  pure formulas + #[cfg(test)] unit tests (Bevy-free)
│   │   └── format.rs          # ECONOMY  fmt_money, fmt_rate, fmt_duration, fmt_count (Bevy-free)
│   ├── sim.rs                 # QA  greedy bot over GameState (Bevy-free)
│   ├── save/
│   │   ├── mod.rs             # PLATFORM  SavePlugin, load→offline→state transition, autosave, save-on-exit
│   │   └── io.rs              # PLATFORM  paths, atomic write, quarantine, (de)serialize + tests (std only)
│   ├── ui/
│   │   ├── mod.rs             # UI  UiPlugin, spawn screen, sync systems, UiScale
│   │   ├── markers.rs         # UI (contract written by LEAD in M0)  marker components shared with FX
│   │   ├── theme.rs           # UI  palette, sizes, radii, fonts resource
│   │   ├── widgets.rs         # UI  bundle builder fns
│   │   ├── icons.rs           # UI  9 procedural tier icons
│   │   ├── tier_card.rs       # UI  card spawn + sync (unlocked/locked/hidden)
│   │   ├── hud.rs             # UI  top bar, cash roll-up, buy-mode toggle
│   │   ├── side_panel.rs      # UI  tabs: Upgrades / Operators / Stats
│   │   └── offline.rs         # UI  Welcome-back modal (AppState::OfflineReport)
│   └── fx/
│       ├── mod.rs             # FX  FxPlugin, FxLayer spawn, message→effect systems
│       ├── tween.rs           # FX  Tween component + driver system
│       ├── ease.rs            # FX  easing fns
│       └── effects.rs         # FX  float text, bursts, toasts, button feel, glow pulse, sheen/stripes, reveal
├── tests/
│   ├── pacing.rs              # QA  bot pacing assertions
│   └── app_smoke.rs           # QA  MinimalPlugins ECS wiring test
├── examples/sim.rs            # QA  prints the pacing report table
└── scripts/smoke.sh           # QA  fmt+clippy+test+sim+(optional) xvfb screenshot
```

---

## 3. Verified Bevy 0.20 API cheat sheet

The model's training knowledge of Bevy is older than 0.20 and **wrong in several places**. Use these verified APIs. Full compiling example: `docs/bevy-0.20-reference.rs`. When unsure, grep `~/.cargo/registry/src/*/bevy_*-0.20.1/`.

| Need | Use (0.20.1) | Don't use (old or deprecated) |
|---|---|---|
| Buttons | `bevy::ui_widgets::{Button, Activate, observe}`; import `Button` explicitly; add `Hovered::default()` (`bevy::picking::hover::Hovered`) | `bevy::prelude::{Button, Interaction}` (deprecated) |
| Click handling | `observe(\|ev: On<Activate>, ...\| { ev.entity ... })` inside the spawn tuple | `Interaction::Pressed` polling |
| Pressed / hover state | `Has<bevy::ui::Pressed>`, `Hovered::get()` | `Interaction` |
| Disabled | `bevy::ui::InteractionDisabled` (optional; the economy validates anyway) | |
| Picking events | `PointerClick`, `PointerOver`, `PointerOut`, `PointerPress` | `Pointer<Click>` |
| Corner radius | **field** `Node { border_radius: BorderRadius::all(px(12)), .. }`; `BorderRadius::MAX` for pills and circles | `BorderRadius` component |
| Units | `px(12)`, `percent(100)`, `vw()`, `vh()` (prelude fns) | `Val::Px` (still works, but verbose) |
| Text | `Text::new(..)`, `TextFont { font: handle, font_size: FontSize::Px(18.0), ..default() }` or `TextFont::from_font_size(18.0)`, `TextColor`, `TextShadow` | `font_size: 18.0` (it is an enum now), `Text` sections |
| Fonts from bytes | `fonts.add(Font::from_bytes(include_bytes!(..).to_vec()))` | asset server path loading (avoids missing-file runtime failures) |
| Gradients | `BackgroundGradient::from(LinearGradient::to_bottom(vec![ColorStop::auto(a), ColorStop::auto(b)]))`, `LinearGradient::degrees`, `RadialGradient`, `ConicGradient`, `BorderGradient`, `ColorStop::percent(c, 50)` | (there is no repeating gradient; build stripes from rotated nodes) |
| Shadow / glow | `BoxShadow::new(color, x, y, spread, blur)` | |
| Animation without relayout | `UiTransform { translation: Val2, scale: Vec2, rotation: Rot2 }` (`UiTransform::IDENTITY`) | animating `Node` width/margins (except the progress fill) |
| Scrolling | `Node { overflow: Overflow::scroll_y(), .. }` + `bevy::ui_widgets::ScrollArea` marker (mouse wheel) | hand-written `MouseWheel` system |
| Layering | `GlobalZIndex(i32)`, `PositionType::Absolute` | |
| Buffered messages | `#[derive(Message)]`, `app.add_message::<T>()`, `MessageWriter::write`, `MessageReader::read` | `Event`/`EventReader`/`EventWriter` (those names are now observer events) |
| Observer events | `#[derive(Event)]` / `EntityEvent`, `commands.trigger(..)`, `On<E>` | |
| States | `#[derive(States)]`, `init_state`, `OnEnter`, `in_state`, `NextState::set` | |
| Exit save | systems in `Last`: read `MessageReader<WindowCloseRequested>` `.before(ExitSystems)` and `MessageReader<AppExit>` `.after(ExitSystems)` (`bevy::window::ExitSystems`) | |
| Window | `WindowResolution::new(1280, 800)` (u32), `resize_constraints: WindowResizeConstraints { min_width: 1024.0, min_height: 640.0, ..default() }` | |
| UI scale | `UiScale(f32)` resource | |
| Screenshot | `commands.spawn(Screenshot::primary_window()).observe(save_to_disk(path))` (`bevy::render::view::window::screenshot`) | |
| Time | `Time<Virtual>` **clamps delta to 250 ms**. Use it for FX only. The economy uses a wall clock (§4.4). | |

---

## 4. Architecture

### 4.1 Principles
- **Game state is plain data, not entities.** There is one `Game(GameState)` resource. `GameState` is a Bevy-free, serde-serializable struct, and it is exactly what gets saved. The simulator, the tests and the game all operate on it through pure functions in `economy::math`.
- **UI entities are views.** They carry marker components (`TierCard(i)`, `BuyButton(i)` and so on) and are spawned once. Sync systems update only `Text`, colors and the progress-fill width. Text is updated only when the formatted string changes. Nothing is spawned per frame except short-lived FX nodes, which are rate-limited.
- **Input → Economy → UI → FX.** UI observers write *request* messages. Economy systems validate, mutate `Game` and write *result* messages. UI and FX react to result messages.

### 4.2 States and system sets (`src/state.rs`, frozen)

```rust
#[derive(States, Default, Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum AppState { #[default] Loading, OfflineReport, Playing }

#[derive(SystemSet, Debug, Clone, PartialEq, Eq, Hash)]
pub enum GameSet { Input, Economy, Ui, Fx }

#[derive(SystemSet, Debug, Clone, PartialEq, Eq, Hash)]
pub enum SaveSystems { Load } // Startup set: A2 puts its load system in it; UI/FX spawn .after(SaveSystems::Load)

#[derive(Resource, Default, Debug, Clone, Copy)]
pub struct OfflineReport { pub secs: f64, pub earned: f64 } // inserted by A2 at load, read by UI modal

// Also frozen (in src/economy/mod.rs, written by LEAD in M0, owned by A1):
// #[derive(Resource, Default)] pub struct Game(pub GameState);
// lib.rs: configure_sets(Update, (Input, Economy, Ui, Fx).chain())
//         Input and Economy additionally .run_if(in_state(AppState::Playing))
//         Ui and Fx run in every state (so the screen is alive behind the offline modal)
```

**State flow:**
1. `Startup`: the save plugin loads the save, or creates `GameState::default()`.
2. It calls `math::apply_offline` and inserts `OfflineReport { secs, earned }`.
3. It sets `AppState::OfflineReport` if `earned > 0`, else `AppState::Playing`.
4. The UI spawns the main screen in `Startup` (ordered after the load system via `.after(SaveSystems::Load)`). The modal is spawned on `OnEnter(OfflineReport)`.
5. **Collect** sets the state to `Playing`.

### 4.3 Frozen contracts (written by LEAD in M0, then owned as listed)

**`src/economy/model.rs`** (Bevy-free; owned by ECONOMY after M0):
```rust
use serde::{Deserialize, Serialize};
pub const SAVE_VERSION: u32 = 1;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum BuyMode { #[default] X1, X10, X100, Max }

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct TierState {
    pub owned: u32,
    pub progress: f64,   // fraction of current cycle in [0,1); survives cycle-time changes
    pub running: bool,   // manual cycle in progress (automated tiers are always running)
    pub automated: bool, // operator hired
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct GameState {
    pub version: u32,
    pub cash: f64,
    pub lifetime_earned: f64, // kept for post-MVP prestige
    pub tiers: Vec<TierState>, // len == TIERS.len()
    pub upgrades: Vec<bool>,   // len == UPGRADES.len()
    pub buy_mode: BuyMode,
    pub last_seen_unix: u64,
    pub play_secs: f64,
}
// Default: version=SAVE_VERSION, cash=0, tiers[0].owned=1, everything else zero/false.
// GameState::normalize(&mut self): pad/truncate vecs to table lengths, replace non-finite
//   cash with 0 (or f64::MAX if +inf), clamp progress to [0,1).

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Milestone { Speed { tier: usize, at: u32 }, Revenue { tier: usize, at: u32 }, Global { at: u32 } }

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum TierView { Owned, Buildable, Hidden } // Buildable: owned==0 and (tier==0 or prev owned>0)

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Payout { pub cycles: u64, pub amount: f64 }

#[derive(Clone, Debug, PartialEq)]
pub struct BuyOutcome { pub tier: usize, pub count: u32, pub cost: f64, pub unlocked: bool, pub milestones: Vec<Milestone> }
```

**`src/economy/math.rs` signatures** (M0 writes them with `todo!()` bodies; ECONOMY implements them):
```rust
pub fn unit_cost(tier: usize, owned: u32) -> f64;                 // f64::INFINITY if overflow
pub fn bulk_cost(tier: usize, owned: u32, k: u32) -> f64;
pub fn max_affordable(tier: usize, owned: u32, cash: f64) -> u32;
pub fn buy_quantity(s: &GameState, tier: usize) -> u32;           // from s.buy_mode; Max → max(k_max,1) for display
pub fn speed_milestones(owned: u32) -> u32;
pub fn revenue_milestones(owned: u32) -> u32;
pub fn global_milestones(s: &GameState) -> u32;
pub fn next_milestone(owned: u32) -> Option<(u32, Milestone)>;    // for "next: 50 → speed x2"
pub fn cycle_secs(tier: usize, owned: u32) -> f64;
pub fn revenue_per_cycle(s: &GameState, tier: usize) -> f64;
pub fn income_per_sec(s: &GameState, tier: usize) -> f64;        // revenue_per_cycle / cycle_secs
pub fn total_income(s: &GameState) -> f64;                        // automated tiers only
pub fn is_continuous(s: &GameState, tier: usize) -> bool;         // automated && cycle < CONTINUOUS_CYCLE_SECS
pub fn tier_view(s: &GameState, tier: usize) -> TierView;
pub fn advance(s: &mut GameState, dt: f64) -> [Payout; TIER_COUNT]; // closed form, any dt ≥ 0
pub fn start_cycle(s: &mut GameState, tier: usize) -> bool;
pub fn try_buy(s: &mut GameState, tier: usize) -> Option<BuyOutcome>;
pub fn try_hire(s: &mut GameState, tier: usize) -> bool;          // requires owned ≥ 1
pub fn try_upgrade(s: &mut GameState, id: usize) -> bool;
pub fn apply_offline(s: &mut GameState, secs: f64) -> f64;        // clamps secs to [0, OFFLINE_CAP_SECS]; returns earned
```

**`src/economy/format.rs`:** `fmt_money(f64) -> String`, `fmt_rate(f64) -> String` (adds `/s`), `fmt_count(u32) -> String`, `fmt_duration(f64) -> String`, `fmt_money_long(f64) -> String` (e.g. "12.34 Million", for the top bar caption only).

**`src/messages.rs`** (frozen; LEAD):
```rust
#[derive(Message, Clone, Copy, Debug)] pub struct BuyRequested { pub tier: usize }
#[derive(Message, Clone, Copy, Debug)] pub struct StartCycleRequested { pub tier: usize }
#[derive(Message, Clone, Copy, Debug)] pub struct HireRequested { pub tier: usize }
#[derive(Message, Clone, Copy, Debug)] pub struct UpgradeRequested { pub id: usize }
#[derive(Message, Clone, Copy, Debug)] pub struct SetBuyMode(pub BuyMode);
#[derive(Message, Clone, Copy, Debug)] pub struct Purchased { pub tier: usize, pub count: u32, pub cost: f64 }
#[derive(Message, Clone, Copy, Debug)] pub struct TierUnlocked { pub tier: usize }
#[derive(Message, Clone, Copy, Debug)] pub struct Hired { pub tier: usize }
#[derive(Message, Clone, Copy, Debug)] pub struct UpgradeBought { pub id: usize }
#[derive(Message, Clone, Copy, Debug)] pub struct CycleCompleted { pub tier: usize, pub cycles: u64, pub amount: f64 } // ≤1 per tier per frame
#[derive(Message, Clone, Copy, Debug)] pub struct MilestoneReached(pub Milestone);
#[derive(Message, Clone, Copy, Debug)] pub struct Saved;
```

**`src/ui/markers.rs`** (contract written by LEAD in M0, owned by UI; read by FX):
```rust
#[derive(Component)] pub struct TierCard(pub usize);
#[derive(Component)] pub struct TierBadge(pub usize);   // click = start manual cycle
#[derive(Component)] pub struct BuyButton(pub usize);
#[derive(Component)] pub struct HireButton(pub usize);
#[derive(Component)] pub struct ProgressTrack(pub usize); // has Overflow::clip; FX adds sheen/stripes as children
#[derive(Component)] pub struct ProgressFill(pub usize);
#[derive(Component)] pub struct UpgradeButton(pub usize);
#[derive(Component)] pub struct BuyModeButton(pub BuyMode);
#[derive(Component)] pub struct CashLabel;
#[derive(Component)] pub struct IncomeLabel;
#[derive(Component)] pub struct Affordable;   // UI inserts/removes on buttons; FX pulses glow
#[derive(Component)] pub struct FastCycle;    // UI inserts/removes on ProgressTrack when cycle < 0.25 s
#[derive(Component)] pub struct FxLayer;      // full-screen absolute root, GlobalZIndex(100), spawned by FX
#[derive(Component)] pub struct WindRotor;    // blades parent in the Wind icon; FX spins it while tier 4 runs
```

**Write-ownership rule for shared entities:** UI writes `BackgroundColor`, `BorderColor`, `Text`, `TextColor` and `Node`. FX is the **only** writer of `UiTransform` and `BoxShadow` on entities with `Button`, and of anything FX spawns. UI spawns buttons with `UiTransform::IDENTITY` and `BoxShadow::default()`. FX spawns its own nodes either as absolute-positioned children of a `TierCard` or `BuyButton` (floating text, bursts) or inside `FxLayer` (toasts).

### 4.4 Game tick
- `WallClock { last: std::time::Instant }` lives in `economy/mod.rs`. Each frame, `dt = now - last`, clamped to `[0, 3600]`. The wall clock is used because `Time<Virtual>` caps delta at 250 ms, which would lose income while the window is stalled or minimized.
- `math::advance(s, dt)` is closed-form, so a 10-minute stall pays out exactly, with no per-cycle loop. Per tier with `owned > 0` and cycle time $t$:
  - **Continuous** (automated and $t < 0.1$ s): add `income_per_sec * dt`. Progress stays at 0.
  - **Automated:** $x = p + dt/t$, cycles $= \lfloor x \rfloor$, $p \leftarrow x - \lfloor x \rfloor$.
  - **Manual and running:** $p \mathrel{+}= dt/t$. If $p \ge 1$, pay once, set $p = 0$ and `running = false`.
- The economy writes at most one `CycleCompleted` per tier per frame, carrying the count and amount. Continuous tiers emit one `CycleCompleted` every 0.5 s with the accumulated amount, so floating text still appears.
- `play_secs += dt`. Every value is checked with `debug_assert!(x.is_finite())` after it is mutated.

### 4.5 Economy system order (`GameSet::Economy`)
`tick` → `handle_set_buy_mode` → `handle_start_cycle` → `handle_buy` → `handle_hire` → `handle_upgrade`.

Each request handler calls the pure function and writes the result messages:
- `handle_buy` writes `Purchased`, `TierUnlocked` if `outcome.unlocked`, and one `MilestoneReached` per milestone.

### 4.6 Persistence (`src/save/`)
- **Path:** `$PT_SAVE_DIR` if set, else `dirs::data_dir()/power_tycoon/`. File `save.json`. If no data dir exists, play without saving and log a warning.
- **Format:** `serde_json::to_vec_pretty(&GameState)`. `version` is inside the struct. `#[serde(default)]` keeps older saves loadable. Run `normalize()` after loading.
- **Atomic write:** write `save.json.tmp`, call `sync_all`, then `rename` it to `save.json`.
- **Saves happen:**
  - every `AUTOSAVE_SECS = 10` (real time)
  - on `WindowCloseRequested` (`.before(ExitSystems)`)
  - on `AppExit` (`.after(ExitSystems)`, which also covers Ctrl-C)
  - after Collect
  - on `WindowFocused(false)`

  Each save sets `last_seen_unix = now` and writes `Saved`, which the HUD uses to show a "✓ Saved" blip.
- **Load failures:** a parse error or `version > SAVE_VERSION` renames the file to `save.corrupt-<unix>.json`, logs it and starts fresh. A bad file is never overwritten in place.
- **Offline time:** $\Delta = \mathrm{clamp}(now - last\_seen,\ 0,\ 28800)$. A clock that moved backwards gives 0. `apply_offline` uses the same closed-form `advance`, except that manual tiers pay at most their one pending cycle.

### 4.7 Dev hooks (`src/dev.rs`, `#[cfg(debug_assertions)]` except the env hooks)
| Input | Effect |
|---|---|
| `F1` | cash × 10 + $1,000 |
| `F2` | +25 units in every owned tier |
| `F3` | toggle FPS / entity-count overlay |
| `F12` | screenshot to `./screenshot-<unix>.png` |
| `PT_SCREENSHOT=path PT_EXIT_AFTER=secs` | take a screenshot at `secs - 0.5`, then write `AppExit` |
| `PT_SAVE_DIR=dir` | isolates saves for tests and smoke runs |

---

## 5. Gameplay mechanics and economy values (`src/economy/data.rs`)

### 5.1 Formulas
Tier $i$ has base cost $c_i$, growth rate $r_i$, base cycle time $\tau_i$, base revenue $v_i$, and $n$ units owned.

- **Cost of the next unit:** $c(n) = c_i\, r_i^{\,n}$. Compute $r^n$ as `exp(n * ln r)`. Any non-finite result means the unit can't be bought.
- **Cost of $k$ units:** $C(n,k) = c_i\, r_i^{\,n}\,\dfrac{r_i^{\,k}-1}{r_i-1}$
- **Max affordable:** $k_{\max} = \left\lfloor \log_{r_i}\!\left(1 + \dfrac{M\,(r_i-1)}{c_i\, r_i^{\,n}}\right)\right\rfloor$. Then correct for float error: decrement while $C(n,k) > M$, increment while $C(n,k{+}1) \le M$.
- **Speed milestones:** $s_i = |\{t \in \{25,50,100,200,300,400\} : n \ge t\}|$, so the effective cycle is $t_i = \tau_i / 2^{s_i}$.
- **Revenue milestones:** $m_i = |\{t \in \{500, 600, 700, \dots\} : n \ge t\}|$, i.e. $\max(0, \lfloor (n-400)/100 \rfloor)$.
- **Global milestones:** $g = |\{t \in \{25,50,100,200,300,400\} : \min_j n_j \ge t\}|$, where the minimum is over all 9 tiers.
- **Revenue per cycle:** $R_i = v_i \cdot n \cdot 2^{m_i} \cdot 3^{u_i} \cdot 3^{u_{all}} \cdot 2^{g}$. Here $u_i$ counts owned upgrades that target tier $i$, and $u_{all}$ counts owned "All" upgrades.
- **Income per second:** $I_i = R_i / t_i$. The total $I = \sum_{i \in \text{automated}} I_i$ is what the top bar shows.

### 5.2 Tiers

Tier 1 starts with **1 unit owned and $0 cash**.

| # | Tier | Unit | Base cost | $r$ | Cycle (s) | Rev/cycle/unit | Operator | Operator cost | Accent |
|---|---|---|---|---|---|---|---|---|---|
| 1 | Rooftop Solar | rooftop | 4 | 1.07 | 0.6 | 1 | Installer Crew | 1.2K | `#FFD84D` |
| 2 | Diesel Generators | genset | 60 | 1.15 | 3 | 60 | Shift Mechanic | 12K | `#C8823C` |
| 3 | Solar Farms | solar field | 1.2K | 1.14 | 6 | 720 | Site Manager | 150K | `#FFA928` |
| 4 | Wind Farms | turbine | 24K | 1.13 | 12 | 10.5K | Wind Technician | 1.5M | `#7FE3FF` |
| 5 | Hydro Dams | dam | 480K | 1.12 | 24 | 160K | Dam Superintendent | 15M | `#2F7BFF` |
| 6 | Gas Plants | gas plant | 9.6M | 1.11 | 48 | 2.4M | Plant Dispatcher | 150M | `#FF6A3D` |
| 7 | Nuclear Plants | reactor | 192M | 1.10 | 96 | 35M | Reactor Operator | 1.75B | `#9BFF3A` |
| 8 | Transmission Networks | grid line | 3.84B | 1.09 | 192 | 520M | Grid Controller | 23B | `#4DF0D0` |
| 9 | Fusion Reactors | tokamak | 76.8B | 1.08 | 384 | 7.6B | Plasma Physicist | 300B | `#C34DFF` |

**Tier visibility** (`tier_view`):
- **Owned:** a full card.
- **Buildable** (the next tier after an owned one): a silhouette card showing the name and a "BUILD $cost" button. Buying the first unit unlocks the tier and writes `TierUnlocked`.
- **Hidden:** a "???" silhouette with no name, showing only the cost.

**Simulated pacing** (greedy bot, Gameplay agent's simulation):

| Play pattern | Tier 2 | 1st operator | Tier 5 | Tier 7 | Tier 9 |
|---|---|---|---|---|---|
| Fully active, 0.5 s reaction | 0.4 min | 1.0 min | 3.3 min | 13.3 min | **39 min** |
| Fully active, 1.5 s reaction | 0.7 min | 1.6 min | 4.1 min | 14.3 min | **40 min** |
| 5 min on / 10 min away | 0.4 min | 1.0 min | 3.3 min | 30 min | **75 min** |

Humans play worse than the bot, so expect real players to reach Fusion in about 45–60 min of active play.

### 5.3 Milestones
| Kind | Trigger | Effect | Toast text |
|---|---|---|---|
| Speed | tier owned ≥ 25, 50, 100, 200, 300, 400 | that tier's cycle ×2 faster (×64 max) | `ROOFTOP SOLAR ×100: SPEED ×2` |
| Revenue | tier owned ≥ 500, 600, 700, … (every +100, no limit) | that tier's revenue ×2 | `… ×500: PROFIT ×2` |
| Global | **every** tier owned ≥ 25, 50, 100, 200, 300, 400 | all revenue ×2 | `GRID MILESTONE: ALL TIERS ×25: PROFIT ×2` |

Each card shows a milestone bar from the previous threshold to the next, with a hint such as `next 50 → speed ×2`. One purchase can cross several thresholds, and each one gets its own toast (at most 3 queued).

### 5.4 Upgrades (one-time, each ×3 revenue)
| # | Name | Cost | Target |
|---|---|---|---|
| 1 | Bifacial Panels | 12K | Rooftop Solar |
| 2 | Turbocharged Gensets | 75K | Diesel |
| 3 | Single-Axis Trackers | 750K | Solar Farms |
| 4 | Smart Meters | 7M | All |
| 5 | Taller Towers | 30M | Wind |
| 6 | Pumped Storage | 300M | Hydro |
| 7 | Combined Cycle | 2B | Gas |
| 8 | Grid-Scale Batteries | 12B | All |
| 9 | Gen-IV Fuel Recycling | 80B | Nuclear |
| 10 | HVDC Lines | 450B | Transmission |
| 11 | Superconducting Magnets | 2.5T | Fusion |
| 12 | AI Load Balancing | 12T | All |
| 13 | Perovskite Cells | 50T | Rooftop Solar |
| 14 | Biodiesel Blend | 200T | Diesel |
| 15 | Global Supergrid | 800T | All |
| 16 | Ignition Breakthrough | 8Qa | All |

The Upgrades tab lists the **5 cheapest unbought** upgrades sorted by cost, plus an "owned 7/16" counter. Upgrades 10–16 are post-Fusion goals.

### 5.5 Buy modes
- There is one global toggle, **x1 / x10 / x100 / Max**. Keys `1`–`4` select a mode, and clicking the pill selects it too.
- For x1, x10 and x100 the price is $C(n,k)$. The button is disabled unless cash ≥ price. There are no partial buys.
- In Max mode, $k = k_{\max}$ and the button shows `BUY ×k` with the price. If $k_{\max} = 0$, it shows the price of 1 unit, disabled.
- A purchase is atomic: subtract the cost, add $k$ units, then detect crossed milestones by comparing before and after.
- Operators and upgrades are always bought singly.

### 5.6 Manual play and operators
- A tier without an operator runs one cycle per click on its **badge**, or anywhere on its progress track. An idle manual tier pulses a "TAP" hint.
- Hiring an operator (from the card or the Operators tab) sets `automated = true` and `running = true`. The tier then loops forever, and its card shows an `AUTO` chip.

### 5.7 Offline earnings and numbers
- **Offline:** see §4.6. The cap is 8 h. Only automated tiers earn, plus any manual cycle that was already running. The modal shows `While you were away (2h 14m)` and `+$X`, with a roll-up animation and a **Collect** button. The money is credited at load time, so quitting while the modal is open loses nothing.
- **`fmt_money`:**

  | Value | Format |
  |---|---|
  | below 1,000 | `$123.45` |
  | from 1,000 up | group $g = \lfloor \log_{1000} v \rfloor$, mantissa **floored** to 2 decimals (bump the group if it reaches 1000): `$12.34M` |
  | suffixes | K, M, B, T, Qa, Qi, Sx, Sp, Oc, No, Dc |
  | ≥ 1e36 | `$1.23e36` |
  | non-finite | `∞` |

- **Durations:** `mm:ss.s` under 1 h, `h:mm:ss` from 1 h up, `MAX SPEED` for continuous tiers.
- **f64 range:** f64 is fine. MVP content tops out around Qa–Qi (about 1e15–1e18), far below `f64::MAX` (1.8e308). Never compare displayed (rounded) values in game logic.

### 5.8 Constants (`data.rs`)
```rust
pub const TIER_COUNT: usize = 9;
pub const SPEED_MILESTONES: [u32; 6] = [25, 50, 100, 200, 300, 400];
pub const REVENUE_MILESTONE_START: u32 = 500;   pub const REVENUE_MILESTONE_STEP: u32 = 100;
pub const GLOBAL_MILESTONES: [u32; 6] = [25, 50, 100, 200, 300, 400];
pub const MILESTONE_FACTOR: f64 = 2.0;          pub const UPGRADE_FACTOR: f64 = 3.0;
pub const OFFLINE_CAP_SECS: f64 = 28_800.0;     pub const AUTOSAVE_SECS: f64 = 10.0;
pub const CONTINUOUS_CYCLE_SECS: f64 = 0.1;     // economy: pay per frame below this
pub const FAST_VISUAL_CYCLE_SECS: f64 = 0.25;   // UI: striped full bar below this
pub const SUFFIXES: [&str; 11] = ["K","M","B","T","Qa","Qi","Sx","Sp","Oc","No","Dc"];
pub struct TierDef { pub name: &'static str, pub unit_name: &'static str, pub base_cost: f64, pub growth: f64,
  pub cycle_secs: f64, pub base_revenue: f64, pub operator_name: &'static str, pub operator_cost: f64,
  pub accent: u32 /* 0xRRGGBB */ }
pub enum UpgradeTarget { Tier(usize), All }
pub struct UpgradeDef { pub name: &'static str, pub cost: f64, pub target: UpgradeTarget }
pub const TIERS: [TierDef; TIER_COUNT] = [/* §5.2 */];
pub const UPGRADES: [UpgradeDef; 16] = [/* §5.4 */];
```

---

## 6. UI layout and visual direction

### 6.1 Visual identity (`src/ui/theme.rs`)
| Token | Hex | Use |
|---|---|---|
| `BG_0` | `#070B16` | window clear color, plus a subtle vertical gradient on the root to `#0B1222` |
| `BG_1` | `#0E1528` | panels, top bar, locked cards |
| `BG_2` | `#16203A` | cards |
| `BG_3` | `#1F2C4D` | wells, buttons, hover base |
| `LINE` | `#2A3A63` | 1 px borders |
| `ELECTRIC` | `#3DA9FF` | primary actions, focus, selected tab |
| `ENERGY` | `#3BF08A` (gradient to `#1FB866`) | affordable buttons, progress |
| `MONEY` | `#FFC23D` | cash, revenue, "+$" text |
| `FUSION` | `#C34DFF` | rare / "All" upgrades |
| `TEXT_HI` / `TEXT_MID` / `TEXT_LO` | `#EAF2FF` / `#9FB0D6` / `#5E6E96` | text (`TEXT_LO` is for captions only) |
| `DISABLED_BG` / `DISABLED_FG` | `#1A2236` / `#4A5675` | unaffordable |
| `DANGER` | `#FF4D5E` | unaffordable cost text at 0.8 alpha |

- **Type scale (px):**
  - cash 34
  - H1 22
  - card title 18
  - body 15
  - label 13
  - caption 11
- **Fonts:**
  - Rajdhani Bold for titles and buttons
  - Rajdhani SemiBold for labels
  - the default font for all numbers
- **Radii:**
  - chips and bar insides 4
  - buttons 8
  - cards 12
  - panels and modals 16
  - circles `BorderRadius::MAX`
- **Spacing scale:** 4 / 8 / 12 / 16 / 24 / 32. Card padding is 12, the gap between cards 10, the panel gutter 16.
- **Shadows:**
  - cards: `BoxShadow::new(#00000080, 0, 4, 0, 12)`
  - panels: `(#00000099, 0, 8, 0, 24)`
  - glow: offset 0, accent at alpha 0.55, spread 2, blur 14. Glow is used only on affordable buttons, running automated bars and the selected tab, with at most one glow color per card.
- **Top bar:** a 1 px `ELECTRIC` bottom border at alpha 0.35.

### 6.2 Main screen (1280×800; resizable; minimum 1024×640)
```
+--------------------------------------------------------------------------------+
| ⚡ POWER TYCOON     $ 1.23B              +$ 56.70M/s            ✓ Saved         |  64px
|                    1.23 Billion                                                 |
+-------------------------------------------------------+------------------------+
| +-[badge]-Rooftop Solar------- ×125 -+ +-[badge]-Diesel Generators--- ×40 --+  |[Upgrades][Operators][Stats]
| | /##\  [#########-----] $1.20K/cyc  | | /##\  [####----------] $2.4K/cyc   |  |------------------------|
| | |ic|  00:00.6           [AUTO]     | | |ic|  00:02.1   [HIRE Mechanic $12K]|  | [ic] Bifacial Panels    |
| | \##/  [ BUY ×10  $4.51K ]          | | \##/  [ BUY ×10  $1.31K ]           |  |      Solar ×3  [$12K]   |
| |       next 200 → speed ×2 [##---]  | |       next 50 → speed ×2  [####-]   |  | [ic] Turbocharged...    |
| +------------------------------------+ +-------------------------------------+  | ...                     |
| +-[ ?? ]-Wind Farms------- BUILD ----+ +-[ ?? ]-???---------------------------+  |  owned 2/16             |
| |  (silhouette 40% alpha)            | |   (silhouette)   $480K              |  |                        |
| |      [ BUILD  $24.0K ]  [##----]   | |                                     |  |                        |
| +------------------------------------+ +-------------------------------------+  |      width 340px       |
|            (scrollable; 2 columns ≥ 1180 px of window width, else 1 column)     |                        |
+-------------------------------------------------------+------------------------+
| [ x1 ][ x10 ][ x100 ][ MAX ]   floating pill, bottom-left of the tier list, 44px tall                |
+--------------------------------------------------------------------------------+
```

**Layout rules:**
- The tier list has `flex_grow: 1`, `Overflow::scroll_y()` and the `ScrollArea` marker.
- The side panel is fixed at 340 px (300 px when the window is narrower than 1100 px).
- Every card has a fixed 132 px height, and locked and unlocked cards share the same outer size.
- `UiScale = clamp(min(w/1280, h/800), 0.85, 1.25)`.

**Fixed-width, right-aligned numeric slots (so layout never jumps):**

| Field | Width |
|---|---|
| cash | 220 px |
| rate | 160 px |
| cost | 96 px |
| owned count | 64 px |
| timer | 72 px |

**Fixed button sizes:**

| Button | Size |
|---|---|
| buy | 150×44 |
| hire | 150×32 |
| mode | 56×32 |

**Side panel tabs:**
- **Upgrades:** see §5.4.
- **Operators:** 9 rows with name, tier and a hire button or ✓.
- **Stats:**
  - lifetime earned
  - play time
  - income/s
  - global milestone progress (`min owned 18 / 25`)
  - upgrades owned

### 6.3 Procedural tier icons (`src/ui/icons.rs`)
Each icon is a 56 px badge with radius 14 and a vertical accent gradient (from the accent to the accent at 55% brightness). Glyphs are child nodes inside a 40 px area, drawn in `TEXT_HI` or `BG_0`. Rotate shapes with `UiTransform.rotation`.

1. **Solar:** a 40×6 roof rotated −15°, over a 3×2 grid of 10×8 dark-blue cells with 2 px gaps.
2. **Diesel:** a 30×20 body with radius 4, a 6×12 stack, and two 6 px "smoke" circles at alpha 0.5.
3. **Solar Farm:** three 12×18 panels rotated −20°, each on a 2×8 post.
4. **Wind:** a 3×24 tower, a 6 px hub, and three 3×16 blades at 0°, 120° and 240°. The `WindRotor` marker on the blades' parent spins while the tier is running (FX).
5. **Hydro:** a 34×26 wall (a rect plus two rotated wedges) over three 26×3 water lines in `#7FC8FF`.
6. **Gas:** a 16×26 chimney with a flame of two stacked circles (12 px orange and 7 px yellow) rotated 45°, with three corners rounded.
7. **Nuclear:** a 28×30 cooling tower with radius 14/14/4/4, plus a small trefoil of three 10×10 quarter-rounded rects.
8. **Transmission:** a 4×32 pylon, 28×3 and 20×3 crossbars, and two 3×30 rects at ±25° for the lattice.
9. **Fusion:** a 34 px ring (3 px border), a 14 px core with a glow `BoxShadow`, and a second ring rotated 60° with `scale.y = 0.4`.

Hidden tiers render the same icon in `TEXT_LO` at 40% alpha with no gradient.

### 6.4 Widgets (`src/ui/widgets.rs`, each returns `impl Bundle`)
- `panel(level)`
- `card(tier)`
- `badge(tier, size)`
- `tier_icon(tier)`
- `button(label, ButtonStyle::{Primary, Buy, Ghost, Tab})`
- `buy_button(tier)` (two lines: `BUY ×10` and the cost)
- `hire_button(tier)`
- `buy_mode_toggle()`
- `progress_bar(tier)`
- `milestone_bar(tier)`
- `money_text(size)`
- `label(text, size, color)`
- `chip(text, color)`
- `tab_bar(tabs)`
- `upgrade_row(id)`
- `operator_row(tier)`
- `stat_row(label)`
- `modal(title)`

Button visual states (UI writes these colors; FX writes scale and glow):

| State | Look |
|---|---|
| normal | `BG_3` background, `LINE` border |
| hover | background lightened 6%, `ELECTRIC` border at 0.6 alpha |
| pressed | background darkened 8% |
| unaffordable | `DISABLED_BG` / `DISABLED_FG`, cost text in `DANGER` |
| affordable buy | `ENERGY` gradient, `BG_0` text, plus the `Affordable` marker |
| selected tab | `TEXT_HI`, 3 px accent underline |

Affordability is shown three ways (color, glow and a ✓ dot), so it never depends on color alone.

### 6.5 Animation and juice (FX; in-house tween)
```rust
#[derive(Component)] pub struct Tween { pub target: TweenTarget, pub from: f32, pub to: f32, pub elapsed: f32,
  pub dur: f32, pub ease: fn(f32) -> f32, pub repeat: Repeat, pub despawn_on_end: bool, pub delay: f32 }
pub enum TweenTarget { Scale, Alpha, TranslateY, Rotation, GlowAlpha } // Alpha multiplies BackgroundColor & TextColor
pub enum Repeat { Once, Loop, PingPong }
// ease.rs: linear, out_quad, in_quad, out_cubic, in_out_sine, out_back (s = 1.70158)
```

| Effect | Spec |
|---|---|
| Button hover / press | scale to 1.03 on hover. On press, scale to 0.94 over 60 ms `out_quad`, then back to 1.0 over 140 ms `out_back` |
| Affordable pulse | glow alpha 0.25↔0.7 over 1.2 s `in_out_sine`, PingPong. On becoming affordable: a one-time pop to 1.06 over 180 ms |
| Progress fill | width = progress% every frame (UI, no tween). FX adds a 24 px white sheen child at 0.25 alpha, rotated 20°, sweeping across every 1.6 s (clipped by the track) |
| Fast cycle (`FastCycle`) | bar held at 100%. 10 rotated 6 px stripe nodes translate 0→−16 px every 0.4 s, looped. The timer shows `MAX SPEED` |
| Floating "+$X" | on `CycleCompleted`, at most 4 per second per tier. Rises 40 px over 0.9 s `out_cubic`, fades over the last 0.4 s, then despawns. `MONEY` color, 16 px |
| Cash roll-up (UI) | $d \mathrel{+}= (c - d)(1 - e^{-12\,dt})$; snaps when within 0.5% |
| Purchase burst | 8 particles (6 px circles in the tier accent) fly out from the buy button 40–70 px over 0.45 s `out_cubic`, shrink 1→0.2, fade and despawn |
| Milestone toast | 360×56 banner centered under the top bar. Slides in over 0.35 s `out_back`, holds 2 s, slides out over 0.25 s `in_quad`. Tier-color left stripe; at most 3 queued |
| Unlock reveal | white flash 0→0.8→0 alpha over 0.3 s, card scale 0.96→1 over 0.4 s `out_back`, badge rotation −8°→0° |
| Operator hired | `AUTO` chip scale 0→1 over 0.3 s `out_back`, then a permanent 0.35 alpha glow on the track |
| Offline modal | backdrop `#000000B0` fades in over 0.2 s, modal scales 0.9→1 over 0.3 s `out_back`, amount rolls up from 0 over 1.2 s |
| Tab switch | content alpha 0→1 over 0.15 s |
| Save blip | "✓ Saved" alpha 0→1→0 over 1.2 s |

All FX nodes are absolute-positioned, so they never affect layout. The whole FX budget is ≤ 200 live FX entities; if it is exceeded, the oldest are dropped.

---

## 7. Decision log (conflicts between subagent recommendations, resolved)

| Topic | Options proposed | Decision | Why |
|---|---|---|---|
| Autosave interval | 30 s (Rust, QA) vs 10 s (Gameplay) | **10 s** | Small JSON is cheap to write, and less progress is lost |
| Offline cap | 7 days (Rust) vs 8 h (Gameplay) | **8 h** | Encourages coming back, and is genre standard |
| Cycle progress representation | seconds (Rust) vs fraction (Gameplay) | **fraction in [0,1)** | Stays valid when milestones change the cycle time |
| Fast-cycle threshold | 0.1 s (Gameplay) vs 0.25 s (UI) | **both, separated:** economy continuous below 0.1 s; visual stripes below 0.25 s | Economy correctness and visual clarity are separate concerns |
| Game state shape | several resources (Rust) | **one `Game(GameState)` resource** | The save, the sim and the tests share one struct, with no mapping layer |
| Data file location | `src/data.rs` vs `src/economy/data.rs` | **`src/economy/data.rs`** | Domain-local |
| Number format | 3 significant digits with a space (UI) vs floored 2 decimals (Gameplay) | **`$12.34M`, floored to 2 decimals** | Genre feel; never shows "1000.00K". The long word appears only in the top bar caption |
| Prestige button | in the UI wireframe | **removed from MVP** | Prestige is post-MVP |
| Fonts | Rajdhani (UI) vs default only (Rust) | **Rajdhani embedded via `include_bytes!` + default font for digits** | Readable as a finished game; no runtime asset failures |
| Save backup | `.bak` file (QA) | **dropped:** atomic rename plus corrupt-file quarantine | The atomic write already prevents torn files. One less code path |
| Upgrades shown | 3 cheapest (Gameplay) vs a full list | **5 cheapest + an owned counter** | Fills the panel without clutter |
| Pacing target for tier 9 | 45–120 min (QA) vs bot 39–40 min (Gameplay) | **bot assertion 30–90 min; human estimate 45–60 min** | The bot is near-optimal |
| Tick timing | `Time` (spike) | **`Instant` wall clock + closed-form `advance`** | `Time<Virtual>` clamps to 250 ms |
| Particles RNG | `rand` crate | **inline xorshift** | No dependency needed |
| Parallel workspace | worktrees vs a shared tree | **shared working tree, disjoint file ownership, one `target/`** | A second Bevy build per worktree costs minutes and GBs |

---

## 8. Implementation milestones

| Milestone | Who | Goal | Exit gate |
|---|---|---|---|
| **M0 Scaffold and contracts** (about 25 min, 5 of it compiling) | LEAD alone | All files in §2.1 exist. Contracts from §4.3 are written verbatim, `data.rs` is filled from §5, and `math.rs`/`format.rs` have `todo!()` bodies. `lib.rs` wires every plugin (stub plugins compile empty). The build is warm. | CP0 |
| **M1 Core loop** (parallel) | all 5 | Pure economy is complete and tested. The screen renders 9 cards from live state. Buying, manual cycles and cash display work. The tween engine works. Save io is tested. The bot sim runs. | CP1 |
| **M2 Feature complete** (parallel) | all 5 | Operators, milestones, upgrades, buy modes, the locked/hidden tiers, side panel tabs, offline modal, autosave/exit save and all FX in §6.5 are done. | CP2 |
| **M3 Polish and hardening** (parallel) | all 5 | Visual review against §6. Pacing is green. Dev hooks, README, clippy-clean, performance checked. | CP3 = DoD |

**M0 checklist (LEAD):**
1. `rustup update stable`.
2. Install system dependencies (§12).
3. Create the tree, `Cargo.toml` (§12) and `rust-toolchain.toml`.
4. Write the contracts and `data.rs`.
5. Write `lib.rs` with:
   - `WindowPlugin`: title "Power Tycoon", 1280×800, minimum 1024×640
   - `ClearColor(BG_0)`
   - `WinitSettings::game()`
   - `init_state::<AppState>()`
   - `add_message` for every message
   - the set configuration from §4.2
   - `EconomyPlugin`, `SavePlugin`, `UiPlugin`, `FxPlugin`, `DevPlugin`
6. Run `cargo build` (this warms `target/`).
7. Run `cargo clippy`.
8. Commit `M0: scaffold + contracts`.

---

## 9. Parallel agent assignments (file ownership is exclusive)

**Rules for every agent:**
- Edit **only** the files you own. If you need a contract change, message the LEAD; do not edit the contract yourself.
- Keep your files compiling at all times: stub first, then fill in. Run `cargo check` after each meaningful edit, and fix only errors in your own files.
- Copy Bevy patterns from §3 and `docs/bevy-0.20-reference.rs`, never from memory.
- Read only the sections listed for you.
- Never commit. The LEAD commits at checkpoints.
- Report back in at most 15 lines: what's done, what's stubbed, any contract requests.

| Agent | Reads | Owns (exclusive write) |
|---|---|---|
| **LEAD / Integrator** | all | `Cargo.toml`, `Cargo.lock`, `rust-toolchain.toml`, `src/main.rs`, `src/lib.rs`, `src/state.rs`, `src/messages.rs`, `assets/`, `docs/`, `README.md`, `PLAN.md` |
| **A1 ECONOMY** (from the Gameplay agent's design) | §1, §4.1, §4.3, §4.4, §4.5, §5 | `src/economy/*` (mod, data, model, math, format) |
| **A2 PLATFORM** (from the Rust/Bevy agent's design) | §3, §4.2, §4.3, §4.6, §4.7, §12 | `src/save/*`, `src/dev.rs` |
| **A3 UI** (from the UI/UX agent's design) | §3, §4.1–4.3, §5.2–5.7 (display rules), §6.1–6.4 | `src/ui/*` (markers.rs after M0) |
| **A4 FX** (from the UI/UX agent's design) | §3, §4.3 (messages, markers, write-ownership rule), §6.5 | `src/fx/*` |
| **A5 QA** (from the QA agent's design) | §4.3, §5, §10, §11, §13 | `src/sim.rs`, `tests/*`, `examples/*`, `scripts/*` |

### A1 ECONOMY tasks
1. **(M1)** Implement every `math.rs` and `format.rs` function, plus `GameState::default()` and `normalize()`.
2. **(M1)** Unit tests inside `math.rs` / `format.rs`. Names are in §11.1.
3. **(M1)** `EconomyPlugin`:
   - `Game` resource
   - `WallClock`
   - `tick` (§4.4)
   - the request handlers (§4.5), all in `GameSet::Economy`
   - continuous-tier `CycleCompleted` batching every 0.5 s
4. **(M2)** Milestone detection in `try_buy` (compare before and after, including global), `TierUnlocked`, and `try_hire` / `try_upgrade`.
5. **Rule:** no `f64` comparisons on displayed values. Use `exp`/`ln` for powers, and return `f64::INFINITY` for any cost that isn't finite.

### A2 PLATFORM tasks
1. **(M1)** `save/io.rs`:
   - `save_dir()` (honors `PT_SAVE_DIR`)
   - `write_atomic(&GameState)`
   - `load() -> LoadResult { Fresh, Loaded(GameState), Quarantined(path) }`
   - std-only tests using a temp dir under `std::env::temp_dir()`
2. **(M2)** `save/mod.rs`:
   - `SavePlugin`
   - `SaveSystems::Load` system set in `Startup`: load, `normalize`, `apply_offline`, insert `OfflineReport { secs, earned }`, set the next state
   - autosave timer (real time)
   - focus-lost / close / `AppExit` saves in `Last` (§3)
   - write `Saved`
   - a `CollectOffline` handler: on `OnExit(OfflineReport)`, save
3. **(M3)** `dev.rs`: the hooks in §4.7. The screenshot uses §3. Gate the cheats behind `cfg(debug_assertions)`.

### A3 UI tasks
1. **(M1)** `theme.rs`:
   - tokens
   - `Fonts` resource loaded from embedded bytes
   - `fn accent(tier) -> Color` from `TIERS[i].accent`
2. **(M1)** `widgets.rs` and `icons.rs`.
3. **(M1)** `mod.rs` + `hud.rs` + `tier_card.rs`:
   - spawn the full screen once in `Startup` (after `SaveSystems::Load`)
   - sync systems in `GameSet::Ui`: cash roll-up, income, owned count, cost, button affordability (insert/remove `Affordable`), progress fill width, timer, `FastCycle` marker
   - buttons write `BuyRequested` / `StartCycleRequested` / `HireRequested` / `SetBuyMode` via `observe(On<Activate>)`
   - keys 1–4 set the buy mode
4. **(M2)**
   - Card variants for `TierView` (Owned / Buildable / Hidden), switched in place by toggling child `Node.display`; never respawn.
   - `side_panel.rs` tabs.
   - `offline.rs` modal on `OnEnter(OfflineReport)`, despawned `OnExit`. **Collect** sets `NextState(Playing)`.
   - `UiScale` from window size.
   - Responsive columns: card width 100% or `calc` via `percent(50)` minus the gap. Recompute on window resize only.
5. **(M3)** Visual review pass against §6: screenshot via `F12` and compare with the wireframe.

### A4 FX tasks
1. **(M1)** `ease.rs`, then `tween.rs` (`Tween` + `drive_tweens` system, using `Res<Time>` delta). Then the button feel for all `Button`s (hover and press scale via `Hovered` / `Has<Pressed>`).
2. **(M2)** `effects.rs`. Every effect in §6.5 except the progress fill width and the cash roll-up (both UI). Read the result messages and the markers.
   - Spawn the `FxLayer` root in `Startup`.
   - Toast queue resource.
   - Rate-limit floating text: at most 4 per second per tier.
   - Cap live FX at 200 entities.
   - Spin `WindRotor` (marker in `ui/markers.rs`) while tier 4 is running.
3. **(M3)** Tune timings. Check no FX entity leaks: the entity count stays flat over 5 minutes, using F3.

### A5 QA tasks
1. **(M1)** `src/sim.rs`: a greedy bot over `GameState` using only `math::*`.
   - Fixed step 0.1 s, plus a click-reaction delay parameter.
   - Each step it buys the best action by payback = cost ÷ Δincome/s, choosing among units, operators and upgrades.
   - It records unlock, operator, milestone and upgrade times and income at 1/5/15/30/60/90 min, plus the longest dead zone (no purchase that raises income ≥ 1%).
2. **(M1)** `examples/sim.rs` prints that report as a table.
3. **(M2)** `tests/pacing.rs` (§11.2) and `tests/app_smoke.rs` (§11.3). `scripts/smoke.sh`.
4. **At each checkpoint:** run the gates in §10. Report failures to the owning agent with the exact failing assertion or output.

---

## 10. Integration and testing checkpoints

The LEAD runs each gate, merges, and commits `CPn: ...`. A red gate blocks the next wave only for the agent who owns the failing code.

| Checkpoint | Automated gate | Manual / visual smoke (desktop, or xvfb screenshot) |
|---|---|---|
| **CP0** (after M0) | `cargo build`, `cargo clippy --all-targets -- -D warnings` (allow `todo!` / dead code via crate-level `#![allow]` until CP2), `cargo test` (none yet) | The window opens titled "Power Tycoon" with a navy background and closes cleanly |
| **CP1** Core loop | `cargo test` (all §11.1 economy + save io tests), `cargo run --release --example sim` prints the table | Click the solar badge and cash rises after 0.6 s. Buying ×1 deducts exactly the shown cost. An unaffordable button looks disabled and does nothing. Buttons squash on press |
| **CP2** Feature complete | the above + `tests/pacing.rs` + `tests/app_smoke.rs`; clippy with no allows except `dead_code` in `dev.rs` | Hire Installer Crew and the bar loops on its own. Reach ×25 and a toast appears and the cycle is visibly faster. Buy an upgrade and income/s ×3. Max mode shows the right ×k. Wind is locked, then BUILD, then the reveal plays. Quit and relaunch with `PT_SAVE_DIR`: state is restored. Edit `last_seen_unix` back 1 h: the modal shows capped earnings. Corrupt the save: it is quarantined and a fresh game starts |
| **CP3** = DoD | §13 in full, `scripts/smoke.sh` green | 10-minute play session: no visual glitches, flat entity count, 60 fps, nothing overlapping at 1024×640 and 1920×1080 |

**Headless verification in a container:**
1. The mandatory gates are `fmt`, `clippy` and `test` (no display needed).
2. The optional render check:

   ```bash
   PT_SAVE_DIR=/tmp/pt PT_SCREENSHOT=shot.png PT_EXIT_AFTER=4 \
     WGPU_BACKEND=gl LIBGL_ALWAYS_SOFTWARE=1 \
     timeout 120 xvfb-run -a -s "-screen 0 1280x800x24" cargo run --release
   ```
3. If no GPU adapter is available, mark the render check SKIPPED, not failed, and leave visual QA to a desktop run.
4. Wrap every run in `timeout`.

---

## 11. Test specification

### 11.1 Unit tests (A1 in `math.rs` / `format.rs`; A2 in `save/io.rs`)

**Costs and buying (A1):**

| Test | Asserts |
|---|---|
| `unit_cost_matches_formula` | n = 0, 1, 10 |
| `bulk_cost_equals_sum_of_singles` | relative error < 1e-9; k = 0 → 0 |
| `max_affordable_exact` | k affordable, k + 1 not; cash 0 → 0; cash 1e300 stays finite |
| `buy_is_atomic` | an unaffordable buy changes nothing; an affordable one deducts and increments |
| `buy_modes_quantities` | x1 / x10 / x100 / Max |

**Milestones and upgrades (A1):**

| Test | Asserts |
|---|---|
| `speed_milestones_thresholds` | 24, 25, 50, 400, 401 |
| `revenue_milestones_every_100_after_500` | revenue milestones every 100 from 500 |
| `global_milestone_needs_all_tiers` | the global milestone needs every tier |
| `multi_milestone_crossing_reports_each` | buying from 20 to 120 reports 25, 50 and 100 |
| `upgrade_applies_once_and_to_target_only` | the upgrade applies once, and only to its target |
| `all_upgrade_affects_every_tier` | an "All" upgrade affects every tier |

**Cycles and offline (A1):**

| Test | Asserts |
|---|---|
| `advance_closed_form_pays_exact_cycles` | dt = 10.25 × cycle → 10 cycles, p = 0.25 |
| `manual_tier_pays_once_then_idles` | a manual tier pays once, then idles |
| `continuous_tier_pays_income_times_dt` | a continuous tier pays income × dt |
| `offline_only_automated` | offline earnings come only from automated tiers |
| `offline_capped_at_8h` | 10 days → same as 8 h |
| `offline_negative_or_nan_is_zero` | negative or NaN offline time pays 0 |

**Formatting (A1):**

| Test | Asserts |
|---|---|
| `fmt_money_suffixes` | 999.99, 1000 → `$1.00K`, 999_999 → `$999.99K` (never `1000.00K`), 1e6, 1e33, 1e36 → scientific, inf → `∞` |
| `fmt_duration_cases` | 0.6 s, 59 s, 65 s, 2 h 3 m |

**Save io (A2):**

| Test | Asserts |
|---|---|
| `save_roundtrip_equal` | a saved state loads back equal |
| `missing_fields_default` | `{"cash": 5}` loads |
| `vec_lengths_normalized` | vectors are padded/truncated to table lengths |
| `future_version_quarantined` | a save from a newer version is quarantined |
| `garbage_quarantined_and_fresh` | an unparsable file is quarantined and a fresh game starts |
| `atomic_write_leaves_no_tmp` | no `.tmp` file is left behind |

### 11.2 Pacing test (`tests/pacing.rs`, A5)
The bot uses a 1.0 s reaction delay and runs for 150 simulated minutes. Assertions:
- tier 2 is bought in under 45 s
- the first operator is hired in under 120 s
- tier 9 is unlocked between **30 and 90 min**
- each gap between consecutive tier unlocks is at most 20 min (the design sim's largest gap is about 16 min, tier 7 to 8)
- no dead zone (no purchase raising income ≥ 1%) longer than 300 s before Fusion unlocks, or longer than 420 s before minute 60. After about 70 min the MVP content runs out by design (prestige is post-MVP), so that stretch is not asserted
- total income is non-decreasing
- every value is finite

On failure, print the sim table. Tuning goes through A1, by changing `data.rs` only.

### 11.3 ECS smoke test (`tests/app_smoke.rs`, A5)
1. Build an `App` with `MinimalPlugins`, `StatesPlugin`, the messages and `EconomyPlugin`.
2. Set `AppState::Playing`.
3. Send `StartCycleRequested { tier: 0 }`, then update 60 times with `TimeUpdateStrategy::ManualDuration(16ms)`. The economy uses the wall clock, so either sleep 1 s or expose `WallClock` as overridable: A1 adds `WallClock::manual(dt)` for tests.
4. Assert that `cash > 0`.
5. Send `BuyRequested { tier: 0 }` and assert that `owned == 2`.

---

## 12. Build and launch

**Linux system dependencies** (Debian/Ubuntu):
```bash
sudo apt-get install -y pkg-config libudev-dev libwayland-dev libxkbcommon-dev libx11-dev
```
Runtime (also needed for headless xvfb runs; verified in the dev container): `libxkbcommon-x11-0`, and for software rendering `libgl1-mesa-dri libegl1 mesa-vulkan-drivers`. A cold debug build of all dependencies took about 13 minutes on 4 cores.
macOS needs Xcode Command Line Tools, and Windows needs MSVC Build Tools; neither needs anything extra.

**`Cargo.toml`:**
```toml
[package]
name = "power_tycoon"
version = "0.1.0"
edition = "2024"
rust-version = "1.97.1"

[dependencies]
bevy = { version = "0.20.1", default-features = false, features = ["2d", "ui"] }
serde = { version = "1.0.229", features = ["derive"] }
serde_json = "1.0.157"
dirs = "7.0.0"

[profile.dev]
opt-level = 1
[profile.dev.package."*"]
opt-level = 3

[profile.release]
codegen-units = 1
lto = "thin"
strip = true
```
`rust-toolchain.toml`: `[toolchain]` then `channel = "stable"`. For optional faster linking on Linux, `.cargo/config.toml` can set `linker = "clang"` with `-C link-arg=-fuse-ld=lld`. Use it only if both are installed. Don't enable Bevy `dynamic_linking`.

**Commands:**

Update the toolchain:
```bash
rustup update stable
```

Run the game (debug build, with dev cheats F1–F3, F12):
```bash
cargo run
```

Run the game (release):
```bash
cargo run --release
```

Run with an isolated save directory:
```bash
PT_SAVE_DIR=/tmp/pt cargo run
```

Run the tests:
```bash
cargo test
```

Run the pacing report:
```bash
cargo run --release --example sim
```

Lint:
```bash
cargo clippy --all-targets -- -D warnings
```

Check formatting:
```bash
cargo fmt --check
```

Run every gate in sequence:
```bash
./scripts/smoke.sh
```

The first build takes a few minutes, and incremental builds take seconds. The save lives at:
- Linux: `~/.local/share/power_tycoon/save.json`
- macOS: `~/Library/Application Support/power_tycoon/save.json`
- Windows: `%APPDATA%\power_tycoon\save.json`

---

## 13. Definition of Done (MVP acceptance)

- **Functional**
  - All 9 tiers can be bought.
  - Manual cycles, operators and buy modes work.
  - All three milestone kinds work.
  - All 16 upgrades work.
  - Locked and hidden tiers work.
  - Offline earnings work, with the cap shown in the modal.
  - Autosave every 10 s and on exit; corrupt-save quarantine.
  - The pacing test is green.
- **Visual**
  - Matches §6: palette, fonts, procedural icons, glows, every §6.5 effect.
  - Every number goes through `fmt_*`.
  - Layout never jumps.
  - Nothing overlaps at 1024×640 or 1920×1080.
  - Animations never block input.
- **Performance**
  - A steady 60 fps with every tier on fast cycles.
  - RSS under 150 MB after 10 minutes.
  - The release build shows its window in under 3 s.
  - No per-frame spawns at steady state; the entity count is flat.
- **Quality**
  - `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings` and `cargo test` pass.
  - No `unwrap()`/`expect()` on IO or serde paths.
  - No panics in a 150-minute sim.

---

## 14. Top risks and mitigations

| # | Risk | Mitigation |
|---|---|---|
| 1 | Agents write pre-0.20 Bevy APIs | §3 cheat sheet, the compiled reference file, and registry grep as the source of truth. Run `cargo check` after every edit |
| 2 | Merge conflicts or broken builds from parallel edits | Exclusive file ownership, contracts frozen in M0, stub-first, only the LEAD commits |
| 3 | Cold Bevy compile stalls the agents | M0 warms `target/`, slim feature set, dev `opt-level` tuned, one shared `target/` |
| 4 | Pacing off (dead zones, or too fast or slow) | Simulated pacing gate. All numbers live in `data.rs`. Only A1 tunes them |
| 5 | Large dt or very fast cycles (lost income, message spam) | Wall clock + closed-form `advance`, continuous mode below 0.1 s, at most one `CycleCompleted` per tier per frame, FX rate limits |
| 6 | f64 overflow or NaN shown to the player | `exp`/`ln` costs, non-finite → unaffordable, `normalize()` on load, `debug_assert` finiteness, `∞` formatting |
| 7 | Save corruption or clock tampering | Atomic rename, quarantine, offline time clamped to `[0, 8h]` |
| 8 | UI churn (respawning every frame) | Spawn once; text updated only on change; variants switched with `Display` |
| 9 | No GPU in the container | Logic fully testable headless; render check marked SKIPPED, not failed |
| 10 | FX entity leaks | 200-entity cap, despawn-on-end tweens, entity-count overlay check at CP3 |

---

## 15. Optional post-MVP features (by value per effort)

> **Status (2026-12-27):** items 2 (prestige), 3 (demand events), 5 (achievements), 6 (NEXT buying) and the autosave part of 4 are in the game, along with contracts, research, regions, markets, Orbital Solar and export tenders. Current status and priorities: `docs/OVERNIGHT_BACKLOG.md`.

1. **Audio:** CC0 sound effects (Kenney UI/Interface packs) for buy, cycle tick, milestone and unlock. Enable the bevy `audio` feature; this needs `libasound2-dev`. Add a mute toggle.
2. **Prestige: "Carbon Credits."** Credits $= \lfloor 150\sqrt{\text{lifetime}/10^{15}}\rfloor$, each worth +2% global revenue. Resetting clears tiers, cash, operators and upgrades. `lifetime_earned` is already tracked.
3. **Demand events:** "Heatwave: Cooling demand ×2 for 30 s" banners with a click-to-claim bonus.
4. **Settings panel:** notation (suffix / scientific), UI scale, reset save, autosave interval.
5. **Achievements** with small permanent multipliers.
6. A "Next milestone" buy mode.
7. **Web build** (wasm + webgl2; Bevy's `web` feature) with a `localStorage` save backend.
8. More tiers (Orbital Solar, Dyson Swarm) plus a second currency for late game.

---

## 16. Execution status (2026-12-08)

M0 through CP3 were executed by the lead and five parallel agents with exclusive file ownership.

| Check | Result |
|---|---|
| `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings` | clean (no crate-level allows) |
| `cargo test` | 54 passed: 46 unit, 1 ECS smoke, 7 pacing |
| Pacing (bot, 1.0 s reaction) | tier 2 at 0:35, first operator at 1:25, Fusion at 36:36, largest unlock gap 12:11 |
| `scripts/smoke.sh` | green, including the xvfb render check |
| Offline flow | 2 h 14 m away paid $1.07M = $133.33/s × 8042 s; modal shown, Collect works |
| Corrupt save | quarantined to `save.corrupt-<unix>.json`, fresh game starts |
| Release launch | window plus first screenshot within about 1.8 s |
| Memory | flat over 60 s (no leak). 343 MB RSS under Mesa software rendering (214 MB of it shared driver memory), so the 150 MB target could not be measured on real hardware |
| Not verified in the container | real mouse hover/press (no input injection under xvfb; covered by unit tests), 60 fps on a GPU |

Deviations from this plan:
- The pacing dead-zone check is scoped to the designed content (§11.2).
- `fmt_money` prints `MAX` for non-finite values, because the digit font has no ∞ glyph.
- The tab switch uses a 10 px slide-in instead of an alpha fade, because alpha tweens do not cascade to child nodes.
- `normalize()` guarantees at least 1 Rooftop Solar unit.
- `try_buy` refuses Hidden tiers.
