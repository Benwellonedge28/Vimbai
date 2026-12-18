# Carry rounding across partial release

**Design contract, synthetic, NotRun.** [Handoff](../../BATCH-057-MULTI-CURRENCY-RECEIPTS-HANDOFF.md) · [Source trace](../../BATCH-057-SOURCE-TRACE.md).

**Scope and design owners:** [ACCOUNTING-DESIGN.md](../../../rust/crates/domains/accounting/ACCOUNTING-DESIGN.md) · [LEDGER-SERVICES-DESIGN.md](../../../rust/crates/kernel/ledger-services/LEDGER-SERVICES-DESIGN.md) · [REPORTING-DESIGN.md](../../../rust/crates/domains/reporting/REPORTING-DESIGN.md)

**Typed input / prestate:** LotBasis, PriorRelease, CurrentFaceRelease, RoundingRuleRevision

**Decision / exact output:** Exact quantized releases with deterministic terminal residue assignment

**Qualification and no-effect condition:** Stay bounded by carrying basis; never round each slice independently without preserving remainder

**Legacy compatibility:** Import records exact historical releases

## Acceptance cases

### B057-acct-carry-rounding-across-partial-release-01: control

Run the typed contract and prove exact original, invoice and functional amounts separately.

### B057-acct-carry-rounding-across-partial-release-02: scope-mismatch

Change one of Book, customer, receipt account, currency pair or effective cut; do not join on same amount or reference alone.

### B057-acct-carry-rounding-across-partial-release-03: uncertified-input

Substitute estimated rate, identity fallback, draft allocation, provider acknowledgement or provisional journal for required owner proof.

### B057-acct-carry-rounding-across-partial-release-04: exactness-and-rounding

Exercise non-terminating ratio, off-by-one minor unit, or no-amount case; forbid hidden rounding, negative residual and fabricated source cash.

### B057-acct-carry-rounding-across-partial-release-05: retry-and-conflict

Replay identical operation and then altered digest under same scope; retain original result, no duplicate use of source value.

### B057-acct-carry-rounding-across-partial-release-06: concurrent-or-later-cut

Interleave two allocations or introduce late corrected rate or receipt; preserve frozen cuts and report missing or stale state.

### B057-acct-carry-rounding-across-partial-release-07: durability

Interrupt before durable effect and after possible commit but before reply; use original owner identity to distinguish outcomes.

### B057-acct-carry-rounding-across-partial-release-08: legacy

Observe prior response shape, reference, balances, fallback and status; keep compatibility separate from admission.

### B057-acct-carry-rounding-across-partial-release-09: negative-scope-of-effect

Independently confirm no unqualified exchange, refund, fees, revenue, posting, or paid state from valuation alone.
