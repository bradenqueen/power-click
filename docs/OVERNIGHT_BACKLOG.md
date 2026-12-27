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
4. Settings for notation, scale, reset and autosave. Pending.
5. Achievements. Delivered in `5a330fb` with ten goals and permanent profit bonuses.
6. Next milestone buying. Delivered in `e7d7f3d` with older-reader fallback in `9877351`.
7. Web build with local storage. Deferred.
8. Extra tiers and a second currency. Reassess after regions and prestige.

MOBILE_PLAN.md §12a keeps cloud sync and the server deferred. Prioritize playable, tested loops over completing every item in one night.

## UI polish requested by Braden

- **Distinguish Hire from Buy** · Assigned to Braden’s separate UI worker. No styling changes on this branch. Give operator automation a distinct secondary treatment, explicit Hire label and clear hired state on both grid and crew pages. Keep quantity purchases primary. Check desktop and phone touch targets, affordable and locked states.
