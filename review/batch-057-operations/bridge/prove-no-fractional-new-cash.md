# Prove no fractional new cash

**Design contract, synthetic, NotRun.** [Handoff](../../BATCH-057-MULTI-CURRENCY-RECEIPTS-HANDOFF.md) · [Source trace](../../BATCH-057-SOURCE-TRACE.md).

**Scope and design owners:** [VIMBAI-DOCUMENTS-DESIGN.md](../../../rust/crates/platform/documents/VIMBAI-DOCUMENTS-DESIGN.md) · [ACCESS-CONTROL-DESIGN.md](../../../rust/crates/platform/access-control/ACCESS-CONTROL-DESIGN.md) · [SECURITY-DESIGN.md](../../../rust/crates/domains/security/SECURITY-DESIGN.md)

**Typed input / prestate:** Receipt EUR45, nonterminating implied source split, valuation policy

**Decision / exact output:** Keep original cash exact and allocation in valuation units

**Qualification and no-effect condition:** Do not serialize implied rational as cash line

**Legacy compatibility:** Legacy source minor units unchanged

## Acceptance cases

### B057-bridge-prove-no-fractional-new-cash-01: control

Run the typed contract and prove exact original, invoice and functional amounts separately.

### B057-bridge-prove-no-fractional-new-cash-02: scope-mismatch

Change one of Book, customer, receipt account, currency pair or effective cut; do not join on same amount or reference alone.

### B057-bridge-prove-no-fractional-new-cash-03: uncertified-input

Substitute estimated rate, identity fallback, draft allocation, provider acknowledgement or provisional journal for required owner proof.

### B057-bridge-prove-no-fractional-new-cash-04: exactness-and-rounding

Exercise non-terminating ratio, off-by-one minor unit, or no-amount case; forbid hidden rounding, negative residual and fabricated source cash.

### B057-bridge-prove-no-fractional-new-cash-05: retry-and-conflict

Replay identical operation and then altered digest under same scope; retain original result, no duplicate use of source value.

### B057-bridge-prove-no-fractional-new-cash-06: concurrent-or-later-cut

Interleave two allocations or introduce late corrected rate or receipt; preserve frozen cuts and report missing or stale state.

### B057-bridge-prove-no-fractional-new-cash-07: durability

Interrupt before durable effect and after possible commit but before reply; use original owner identity to distinguish outcomes.

### B057-bridge-prove-no-fractional-new-cash-08: legacy

Observe prior response shape, reference, balances, fallback and status; keep compatibility separate from admission.

### B057-bridge-prove-no-fractional-new-cash-09: negative-scope-of-effect

Independently confirm no unqualified exchange, refund, fees, revenue, posting, or paid state from valuation alone.
