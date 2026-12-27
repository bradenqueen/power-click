# Power Tycoon development backlog

Branch `dot/development`, from `c5a487a`. Preserve old saves and keep gameplay local. No signing, deployment, releases or sync changes.

## Newly approved expansions, in implementation order

These four ideas came from Braden after the original roadmap. Each slice includes saved progress, economy and UI tests, plus desktop and phone layout checks.

1. **Contracts and objectives** · Delivered. Complete customer jobs, track the current requirement in Stats, and claim each payout once. Credit existing grids and guide the player to their next grid milestone.
2. **Technology research tree** · Delivered. Use points earned from contracts to choose manual or automated production bonuses. Gate advanced technologies by prerequisites and persist the chosen branches.
3. **Regional utility expansion** · Delivered. Unlock a region by meeting capacity and service requirements, invest in a connection and see the resulting regional benefit.
4. **Energy market pricing** · Delivered. Show a changing quote and let the player decide when to sell a limited surplus. Keep guaranteed income and offline earnings predictable.

## Original PLAN.md §15, in source order

1. Audio effects and mute control. Deferred.
2. Carbon Credits prestige. Delivered with a reset preview, confirmation, retained awards and atomic save.
3. Demand events. Delivered as 30-second orders on the grid, paying a one-time bonus based on automation.
4. Settings. Autosave delivered in Stats with 5, 10, 30 and 60-second options. Notation, scale and full save reset remain pending.
5. Achievements. Delivered in `5a330fb` with ten goals and permanent profit bonuses.
6. Next milestone buying. Delivered in `e7d7f3d` with older-reader fallback in `9877351`.
7. Web build with local storage. Deferred.
8. Orbital Solar delivered as a permanent three-stage project using reserve credits. Dyson Swarm and further production tiers remain open.

MOBILE_PLAN.md §12a keeps cloud sync and the server deferred. Prioritize playable, tested loops over completing every item in one night.

## UI polish

- **Distinguish Hire from Buy** · Delivered in `691783d`. Hire is a violet pill with a crew icon, Buy a green block. Both keep 44 px touch targets.
- **Market tab** · Delivered. Regions were below nine operators on the Crew page.
- **Tab dots** · Delivered. A dot marks tabs where something can be bought, claimed or sold.
- **Payout popups** · Delivered. They rise over the tier badge and no longer cover names, timers or prices.

## iOS

- **Launch refusal with Xcode 27** · Fixed in `1ee73c0`. The iOS 27 SDK requires the UIScene life cycle, which winit 0.30 lacks. No earlier commit on any branch handled this. `9e2c189` fixed a different launch failure (the Rust dylib was linked by a build-machine path) and is still in place.
- **App icon** · Delivered in `1ee73c0`, drawn by `scripts/make_icon.py`. Android uses the same bolt.
- Not yet confirmed on a real iPhone: launch, notch and home bar spacing, scrolling, saving when the app is swiped closed.

## Integrated progression

- Delivered an earned-cash campaign simulation in `tests/campaign.rs`. Run `cargo test --test campaign -- --nocapture` to inspect the 150-minute report. The initial completionist strategy reached Fusion in 19:56 and bought the last upgrade at 41:54. It completes every job, technology, region and achievement before testing prestige.
- Delivered PLAN §11.2 checks for optional play alongside the base pacing gates. After tuning, Fusion unlocks at 31:48, the final job pays at 42:37 and the last upgrade arrives at 62:49. See the repeat-grid comparison below.

## Repeat grids and Orbital Solar

- Run `cargo test --test replay -- --nocapture`. Both paths fund three grids with normal gameplay, serialize the prestige result and reload between grids. The manual-first route plays 75 minutes at a 1-second reaction delay. Automation-first plays 70 minutes with 1.5-second reactions and two hours away per grid. Both use 0.2-second steps.
- Before balancing, Fusion on grid three took 21.6 and 18.4 seconds respectively. With the first 100 credits applying to profit, repeat Fusion takes about 11 minutes. Earlier saves retain all earned credits. Credits above 100 now fund Orbital Solar instead of increasing revenue.
- The Launch complex, Collector array and Orbital relay require a mature grid, cash and full regional stores. Each raises capacity permanently by two lots per region. The two later projects spend reserve credits without rolling back lifetime entitlement.

## Late game

- **Export tenders** · Delivered. Holding lots for a tender (200% of par) beats selling at the 160% peak, and order sizes of 4, 6, 8 and 10 lots need the Orbital Solar stages. The simulated player delivers 14 tenders on the first grid and about 40 by the third.
- **Late research** · Delivered. Long watch, Fast loading and Demand desk use points from every fifth tender.
- **Lot prices** · Fixed. A Capital corridor lot stayed at $15B while income reached hundreds of trillions per second. Prices now follow income in ten steps, one per tender. Indexing them from the start brought the last upgrade forward from 63 to 56 minutes and broke the pacing target.
- Current pacing: Fusion at 31:48, last upgrade at 60:16, repeat Fusion after 9 to 10 minutes.

## Next, in priority order

1. **Confirm the IPA on a real iPhone**, using the list under iOS.
2. **Goal after the last upgrade.** Simulated income is nearly flat from minute 60 to 150 of a grid. Add a second tier of upgrades or another production tier (Dyson Swarm). A tenth tier touches fixed arrays of 9 in `src/ui/tier_card.rs` and the achievement targets, so plan it as its own milestone.
3. **Guided prestige.** The Stats dot suggests a first reset at 100 credits. Measure shorter sessions and earlier resets, and say what the next grid will feel like.
4. **Settings page.** Number notation, UI scale and a confirmed full reset. Autosave moves there from Stats.
5. **Sound and mute.** No audio exists yet.
6. **Android back gesture** and tablets: check the Market tab on a large screen.
7. Replace the UIScene shim once Bevy ships a winit with scene support.
