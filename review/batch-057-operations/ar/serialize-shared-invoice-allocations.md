# Serialize shared invoice allocations

**Design contract, synthetic, NotRun.** [Handoff](../../BATCH-057-MULTI-CURRENCY-RECEIPTS-HANDOFF.md) · [Source trace](../../BATCH-057-SOURCE-TRACE.md).

**Scope and design owners:** [RECEIVABLES-DESIGN.md](../../../rust/crates/domains/receivables/RECEIVABLES-DESIGN.md) · [INVOICING-DESIGN.md](../../../rust/crates/domains/invoicing/INVOICING-DESIGN.md) · [BOOKS-DESIGN.md](../../../rust/crates/platform/books/BOOKS-DESIGN.md)

**Typed input / prestate:** OneInvoiceId TwoReceiptIds TwoIntentIds ExpectedVersions

**Decision / exact output:** Ordered admission within open invoice balance

**Qualification and no-effect condition:** Reject stale expected revision before changing receipt capacity

**Legacy compatibility:** No legacy last-write overwrite

## Acceptance cases

### B057-ar-serialize-shared-invoice-allocations-01: control

Run the typed contract and prove exact original, invoice and functional amounts separately.

### B057-ar-serialize-shared-invoice-allocations-02: scope-mismatch

Change one of Book, customer, receipt account, currency pair or effective cut; do not join on same amount or reference alone.

### B057-ar-serialize-shared-invoice-allocations-03: uncertified-input

Substitute estimated rate, identity fallback, draft allocation, provider acknowledgement or provisional journal for required owner proof.

### B057-ar-serialize-shared-invoice-allocations-04: exactness-and-rounding

Exercise non-terminating ratio, off-by-one minor unit, or no-amount case; forbid hidden rounding, negative residual and fabricated source cash.

### B057-ar-serialize-shared-invoice-allocations-05: retry-and-conflict

Replay identical operation and then altered digest under same scope; retain original result, no duplicate use of source value.

### B057-ar-serialize-shared-invoice-allocations-06: concurrent-or-later-cut

Interleave two allocations or introduce late corrected rate or receipt; preserve frozen cuts and report missing or stale state.

### B057-ar-serialize-shared-invoice-allocations-07: durability

Interrupt before durable effect and after possible commit but before reply; use original owner identity to distinguish outcomes.

### B057-ar-serialize-shared-invoice-allocations-08: legacy

Observe prior response shape, reference, balances, fallback and status; keep compatibility separate from admission.

### B057-ar-serialize-shared-invoice-allocations-09: negative-scope-of-effect

Independently confirm no unqualified exchange, refund, fees, revenue, posting, or paid state from valuation alone.
