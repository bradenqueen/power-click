# Power Tycoon

An idle tycoon game about electricity. You start with a single rooftop solar panel and build up to fusion reactors. Written in Rust with [Bevy](https://bevyengine.org) 0.20.

![Power Tycoon screenshot](docs/screenshot.png)

## Download

Ready-to-run builds for Windows, macOS (Apple Silicon) and Linux, plus an unsigned iPhone app, are on the [Releases page](https://github.com/bradenqueen/power-click/releases). The builds aren't code-signed, so the first launch shows a warning:
- **Windows:** click **More info**, then **Run anyway**.
- **macOS:** right-click the app and choose **Open**.

To publish a new release, open **Actions → Release → Run workflow** on GitHub and enter a version such as `v0.2.0`, or push a version tag from the command line. Pick the `main` branch in the same menu. GitHub Actions builds every platform and attaches them to the release.

```bash
git tag v0.2.0
```
```bash
git push origin v0.2.0
```

## Mobile (in testing)

Android and iOS builds are made by the **Mobile** workflow on GitHub. They aren't in the app stores yet, and each device keeps its own save (there is no cloud sync).

**Android:**
1. On GitHub, open **Actions → Mobile** and pick the latest successful run.
2. Download `power-tycoon-android-debug-apk` and unzip it.
3. Copy the APK to your phone and open it. Allow installs from unknown sources when asked.

Test builds may be signed with a different key each time. If an update won't install over the old one, uninstall it first, which **deletes that phone's save**.

**iPhone and iPad (iOS 16 or newer):**
1. Download `power-tycoon-ios.ipa` from the [Releases page](https://github.com/bradenqueen/power-click/releases) (v0.2.0 or newer). For a test build, download `power-tycoon-ios-unsigned-ipa` from a **Mobile** run and unzip it.
2. Install it with a sideloading tool that signs apps with your Apple ID, such as atvloadly (v0.8.3 or newer for iPhone), Sideloadly, AltStore or SideStore. The IPA is unsigned, so it can't be installed directly. In atvloadly you can also choose **Source → GitHub** and enter `https://github.com/bradenqueen/power-click`, which fetches it from the newest release and can install updates.
3. On the phone, turn on **Settings → Privacy & Security → Developer Mode**, and trust your Apple ID under **Settings → General → VPN & Device Management**.

With a free Apple ID the app stops opening after 7 days until the tool refreshes it. Refresh or update it without deleting it, because deleting the app deletes the save.

See `MOBILE_PLAN.md` for the plan and current status.

## Build from source

```bash
rustup update stable   # Rust 1.97.1 or newer
cargo run --release
```

On Linux, install these packages first:

```bash
sudo apt-get install -y pkg-config libudev-dev libwayland-dev libxkbcommon-dev libx11-dev libxkbcommon-x11-0
```

**How to play:**
- Click a tier's icon or progress bar to run one production cycle.
- Buy more units to earn more per cycle.
- Hire an operator to run a tier's cycles automatically.
- Owning 25, 50, 100, 200, 300 and 400 units of a tier doubles its speed each time.
- Upgrades triple revenue.
- When you close the game, automated tiers keep earning for up to 8 hours (12 with the Long watch technology).

Complete ten **Contracts** in Stats, from powering a school to connecting the whole grid. Tap CLAIM when the displayed goal is met. Each job pays once. The grid report also shows which tier to expand next and how much it will cost.

Every paid contract also grants **1 research point (RP)**. Scroll down in Upgrades to learn technologies. Choose Field kits for manual play or Smart relays for automation. The two branches converge at Superconductors and Unified dispatch. The ten contracts fund the first six technologies. Every fifth export tender adds another point for the last three: **Long watch** (earn for 12 hours away), **Fast loading** (a lot every 24 seconds) and **Demand desk** (demand events pay double). Research bonuses add together before multiplying achievement and upgrade bonuses.

Open **Market** to connect three regions. Each adds +1% to all profits, even offline. A connected region stores one export lot every 30 seconds of active play, up to four initially. The market cycles through 100%, 75%, 125% and 160% every four minutes. The forecast shows when the next quote arrives. Sell all stored lots in a region or hold them for a higher price.

In **Stats**, review a new grid to earn Carbon Credits. The lifetime total is floor(150 × √(lifetime earnings / 10¹⁵)). Only new credits can be claimed. The first 100 each add +2% global profit. The rest go into your Orbital Solar reserve. This limit also applies to existing saves, which retain every earned credit. A confirmed reset clears cash, tiers, crew, upgrades, connections and lots. It keeps lifetime earnings, play time, best achievement progress, contracts, research, credits and completed Orbital Solar stages.

**Export tenders** open in Market once all ten contracts are paid and all three regions are connected. Each takes the same number of lots from every region, pays 200% of par and adds +0.5% to all profits for good (up to +30%, after 60 tenders). Orders grow from 4 lots to 6, 8 and 10 after 10, 25 and 45 tenders, so later ones need Orbital Solar storage. Your first ten tenders also raise lot prices until they follow your income. Tenders delivered survive prestige.

A yellow dot on a tab means something there can be bought, claimed or sold.

**Orbital Solar** replaces the contract card in Stats once all ten jobs are paid. On each grid, buy every upgrade, own at least 100 of each tier, connect all three regions and let their stores fill. BUILD spends the listed cash and reserve credits plus all stored lots. Each completed stage permanently adds two storage slots to every region. Selling exports delays construction. Reserve credits come from confirmed prestige resets, and spending them never makes them claimable again.

| Stage | Cash | Reserve cost | New capacity per region |
|---|---:|---:|---:|
| Launch complex | $1 Qa | 0 | 6 lots |
| Collector array | $200 Qa | 1,500 | 8 lots |
| Orbital relay | $800 Qa | 5,000 | 10 lots |

The grid shows your current contract. Once you automate a tier, a **demand event** can replace the contract for 30 seconds every three minutes of play. Accept to earn a one-time bonus equal to 9 seconds of automated production at your current rate. Time away does not consume this window.

Open **Stats** to track ten achievements across construction, expansion, staffing and research. Each earned achievement automatically adds one percentage point to all profits, including offline earnings. Existing grids receive credit immediately.

In **Stats**, tap **CHANGE** to cycle the autosave interval through 10, 30, 60 and 5 seconds. This preference survives prestige. Closing or backgrounding the game still triggers its usual save.

**Controls:**

| Key | Action |
|---|---|
| `1` to `5` | Buy amount: x1, x10, x100, Max, Next |
| Mouse wheel | Scroll the tier list |

**NEXT** buys exactly enough units for the next speed or profit milestone. If you cannot afford the full batch, you keep your cash. New tiers still unlock one unit at a time.

Debug builds also have these keys:

| Key | Action |
|---|---|
| `F1` | Add cash |
| `F2` | Add 25 units to each owned tier |
| `F3` | Show FPS and entity count |
| `F12` | Take a screenshot |

**Where the save file lives:**

| OS | Location |
|---|---|
| Linux | `~/.local/share/power_tycoon/save.json` |
| macOS | `~/Library/Application Support/power_tycoon/save.json` |
| Windows | `%APPDATA%\power_tycoon\save.json` |

Set `PT_SAVE_DIR=/some/dir` to use a separate save folder.

## Develop

Run the tests:

```bash
cargo test
```

Run the pacing simulator, a bot that plays the economy:

```bash
cargo run --example sim
```

Run every check (formatting, lint, tests, simulator, optional screenshot):

```bash
./scripts/smoke.sh
```

`PLAN.md` describes the design and architecture.

## Credits

The Rajdhani font is by Indian Type Foundry and is used under the SIL Open Font License 1.1 (see `assets/fonts/OFL.txt`).
