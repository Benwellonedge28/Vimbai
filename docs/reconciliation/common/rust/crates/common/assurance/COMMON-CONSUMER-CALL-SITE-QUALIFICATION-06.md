# Batch 233 — Aggregation and dimensional consistency
Pinned commit 20489782b237c1f0b01303cb5a7a3be3f03eb7d7.
## Evidence
Costing src/cost_calculations.rs blob a5f3f26a3b9ce5b6521ca3d2b40e28177a67a6ad, characters 9001–15360; overhead_absorption.rs blob ea00bf4ad2a0d917eee7743a112839040d45dbbc, characters 9001–17662. Both complete across B232–233.
## Findings
summary averages recorded unit costs by record count, not quantity. Preserve arithmetic mean as explicitly labelled legacy measure; weighted cost requires compatible product, currency and units, and positive total quantity. Example 100/10 and 500/100: mean 7.5 versus weighted 600/110. Existing tests assert arithmetic mean, zero quantity coerced to one, numeric empty-summary zeros; changes require versioned compatibility, not silent test replacement. Eight tests inspected, not executed.
blanket_rate stores budget as absorbed overhead; absorbed_overhead multiplies actual units by rate without rate-kind discrimination. Percentage-point rate 25 applied to cost 50000 would return 1250000 instead of 12500 if passed directly; caller convention not verified. Preserve monetary-per-unit versus percentage-point versus fractional ratio semantics. Seven existing tests inspected, including zero base returns zero, percentage 25, blanket budget stored as absorbed, and per-hour multiplication. Preserve legacy evidence, distinguish budget/actual, never infer missing rate kind. Lists capped at 500; adapter and Costing own pagination.
## Proposed acceptance
Unequal quantities, mixed dimensions rejected or grouped, empty aggregate, zero denominator, exact decimal inputs, percentage and per-unit conversion, signed adjustments under approved policy, legacy fixtures and versioned migration, budget versus actual, scoped pagination. No tests executed.
## Boundary
WP01/WP02/WP09 candidate obligations only. No new dependency edges, no source edits, Common architecture frozen, Accounting independent, Ledger Core unchanged. Existing 487 contracts and 126 routes retained. G1–G7 open. CVP test tail, price_reduction and statement pending; workspace search incomplete.
