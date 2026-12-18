# Handle duplicate import aliases

**Design contract, synthetic, NotRun.** [Handoff](../../BATCH-067-CUSTOMER-DEPOSITS-HANDOFF.md) · [Source trace](../../BATCH-067-SOURCE-TRACE.md).

**Scope and design owners:** [BANKING-DESIGN.md](../../../rust/crates/domains/banking/BANKING-DESIGN.md) · [PAYMENTS-DESIGN.md](../../../rust/crates/domains/payments/PAYMENTS-DESIGN.md) · [INTEGRATIONS-DESIGN.md](../../../rust/crates/platform/integrations/INTEGRATIONS-DESIGN.md)

**Typed input / prestate:** OldStatementId NewSourceId VerifiedEconomicMap

**Decision / exact output:** One evidence lineage with both IDs

**Qualification and no-effect condition:** No duplicate cash or matches

**Legacy compatibility:** Legacy ID mapped, not rewritten

## Acceptance cases

### B067-bank-handle-duplicate-import-aliases-01: control

Run typed contract against exact advance, receivable, unused funds and signed cash observations. Check owner scopes independently.

### B067-bank-handle-duplicate-import-aliases-02: scope

Change Book, party, obligation, receipt account, currency or cut while preserving visible labels. No unintended assignment or information disclosure.

### B067-bank-handle-duplicate-import-aliases-03: proof

Substitute order, invoice, provider callback, approval, projection or printed receipt for actual qualified owner result. Keep provisional.

### B067-bank-handle-duplicate-import-aliases-04: amount-boundary

Test missing vs zero, incompatible units/currency, exact headroom and one minor unit above when relevant. No implicit rounding or clipping.

### B067-bank-handle-duplicate-import-aliases-05: replay

Replay unchanged owner command then submit changed digest under same original identity. Enforce no duplicate receipt, allocation, or refund effect.

### B067-bank-handle-duplicate-import-aliases-06: race

Interleave apply against invoice, refund hold, independently observed debit or correction. Verify durable order and original snapshots.

### B067-bank-handle-duplicate-import-aliases-07: interruption

Interrupt before and after possible commit; resolve same independently authorized identity. Unknown is not failure or permission for a fresh key.

### B067-bank-handle-duplicate-import-aliases-08: legacy

Keep pinned read shapes and one-transaction behavior separate; do not use default amount, reconciliation tolerance or status as stronger proof.

### B067-bank-handle-duplicate-import-aliases-09: no-automatic-economic-effect

Verify no duplicate cash, invented revenue, unrequested collection, automatic refund, period reopening, or synthetic posting.
