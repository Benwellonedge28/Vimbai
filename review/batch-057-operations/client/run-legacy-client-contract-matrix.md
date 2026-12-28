# Run legacy client contract matrix

**Design contract, synthetic, NotRun.** [Handoff](../../BATCH-057-MULTI-CURRENCY-RECEIPTS-HANDOFF.md) · [Source trace](../../BATCH-057-SOURCE-TRACE.md).

**Scope and design owners:** [OFFLINE-SYNC-DESIGN.md](../../../rust/crates/platform/offline-sync/OFFLINE-SYNC-DESIGN.md) · [DATA-DESIGN.md](../../../rust/crates/domains/data/DATA-DESIGN.md) · [RUNTIME-DESIGN.md](../../../rust/crates/platform/runtime/RUNTIME-DESIGN.md)

**Typed input / prestate:** ClientVersion, ServerVersion, FeatureFlag, Captured DTOs

**Decision / exact output:** Compatibility per version with explicit Unsupported result

**Qualification and no-effect condition:** No skipped build reported as Pass

**Legacy compatibility:** Require old same-currency receipts to work unchanged

## Acceptance cases

### B057-client-run-legacy-client-contract-matrix-01: control

Run the typed contract and prove exact original, invoice and functional amounts separately.

### B057-client-run-legacy-client-contract-matrix-02: scope-mismatch

Change one of Book, customer, receipt account, currency pair or effective cut; do not join on same amount or reference alone.

### B057-client-run-legacy-client-contract-matrix-03: uncertified-input

Substitute estimated rate, identity fallback, draft allocation, provider acknowledgement or provisional journal for required owner proof.

### B057-client-run-legacy-client-contract-matrix-04: exactness-and-rounding

Exercise non-terminating ratio, off-by-one minor unit, or no-amount case; forbid hidden rounding, negative residual and fabricated source cash.

### B057-client-run-legacy-client-contract-matrix-05: retry-and-conflict

Replay identical operation and then altered digest under same scope; retain original result, no duplicate use of source value.

### B057-client-run-legacy-client-contract-matrix-06: concurrent-or-later-cut

Interleave two allocations or introduce late corrected rate or receipt; preserve frozen cuts and report missing or stale state.

### B057-client-run-legacy-client-contract-matrix-07: durability

Interrupt before durable effect and after possible commit but before reply; use original owner identity to distinguish outcomes.

### B057-client-run-legacy-client-contract-matrix-08: legacy

Observe prior response shape, reference, balances, fallback and status; keep compatibility separate from admission.

### B057-client-run-legacy-client-contract-matrix-09: negative-scope-of-effect

Independently confirm no unqualified exchange, refund, fees, revenue, posting, or paid state from valuation alone.
