# Implementation handoff gates
1. Freeze the reconciled design and ownership boundaries; use upstream design contracts only for Common and Calculations.
2. Inventory call sites in confirmed consumers using their actual aliases; retain signatures through compatibility adapters until migration tests pass. Complete API-server manifest and inspect remaining workspace manifests.
3. Implement neutral commands, facts, policy resolution, outcomes and evidence interfaces first. No dependency on named consumers.
4. Resolve canonical type and calculation contracts; record missing capabilities as blockers, never duplicate.
5. Bind posting intent to Ledger Core validation, durable adapter receipt and Ledger Services evidence. Unknown outcome is not success.
6. Migrate treatments and statement semantics with historical fixtures; distinguish valid legacy behavior from defects.
7. Test authorized unknown consumer, retry identity, correction linkage, offline provisional state, exact amounts, scope isolation, historical reproducibility and caller compatibility.
8. Cutover only after compiler, integration, migration and recovery evidence. No tests executed here; no D4 certification.
Known remaining gaps: full caller/type/method inventory, skipped files, dependency interface verification, execution tests. These gates permit staged implementation planning, not unconditional production approval.
