# Power Tycoon development backlog

Local branch `dot/progression` from `c5a487a657154bc4d657ad2bf0277d3035f35a10`. Preserve old saves and keep gameplay local. No native launch, signing, packaging, deployment or sync changes.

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

## UI polish requested by Braden

- **Distinguish Hire from Buy** · Assigned to Braden’s separate UI worker. No styling changes on this branch. Give operator automation a distinct secondary treatment, explicit Hire label and clear hired state on both grid and crew pages. Keep quantity purchases primary. Check desktop and phone touch targets, affordable and locked states.

## Integrated progression

- Delivered an earned-cash campaign simulation in `tests/campaign.rs`. Run `cargo test --test campaign -- --nocapture` to inspect the 150-minute report. The initial completionist strategy reached Fusion in 19:56 and bought the last upgrade at 41:54. It completes every job, technology, region and achievement before testing prestige.
- Delivered PLAN §11.2 checks for optional play alongside the base pacing gates. After tuning, Fusion unlocks at 31:48, the final job pays at 42:37 and the last upgrade arrives at 62:49. See the repeat-grid comparison below.

## Repeat grids and Orbital Solar

- Run `cargo test --test replay -- --nocapture`. Both paths fund three grids with normal gameplay, serialize the prestige result and reload between grids. The manual-first route plays 75 minutes at a 1-second reaction delay. Automation-first plays 70 minutes with 1.5-second reactions and two hours away per grid. Both use 0.2-second steps.
- Before balancing, Fusion on grid three took 21.6 and 18.4 seconds respectively. With the first 100 credits applying to profit, repeat Fusion takes about 11 minutes. Earlier saves retain all earned credits. Credits above 100 now fund Orbital Solar instead of increasing revenue.
- The Launch complex, Collector array and Orbital relay require a mature grid, cash and full regional stores. Each raises capacity permanently by two lots per region. The two later projects spend reserve credits without rolling back lifetime entitlement.

## Recommended next work

1. Evaluate a repeatable late-game export order that rewards using the larger stores after the Orbital relay. Test when holding for the order beats selling at the peak quote.
2. Exercise early prestige and mixed manual play with shorter sessions. Measure player guidance when an orbital build still needs regions or upgrades.
3. Continue saved notation preferences, coordinating shared UI work separately.
