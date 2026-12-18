# Propose application journal

**Design contract, synthetic, NotRun.** [Handoff](../../BATCH-067-CUSTOMER-DEPOSITS-HANDOFF.md) · [Source trace](../../BATCH-067-SOURCE-TRACE.md).

**Scope and design owners:** [revenue_recognition.rs.md](../../../rust/crates/domains/accounting/src/revenue_recognition.rs.md) · [ACCOUNTING-DESIGN.md](../../../rust/crates/domains/accounting/ACCOUNTING-DESIGN.md) · [LEDGER-SERVICES-DESIGN.md](../../../rust/crates/kernel/ledger-services/LEDGER-SERVICES-DESIGN.md)

**Typed input / prestate:** AuthorizedOffset30 OriginalLiabilityRef OpenARRef

**Decision / exact output:** Candidate Dr Customer Deposits30 Cr AR30

**Qualification and no-effect condition:** Reject wrong customer or exceeding capacity

**Legacy compatibility:** Original receipt remains

## Acceptance cases

### B067-acct-propose-application-journal-01: control

Run typed contract against exact advance, receivable, unused funds and signed cash observations. Check owner scopes independently.

### B067-acct-propose-application-journal-02: scope

Change Book, party, obligation, receipt account, currency or cut while preserving visible labels. No unintended assignment or information disclosure.

### B067-acct-propose-application-journal-03: proof

Substitute order, invoice, provider callback, approval, projection or printed receipt for actual qualified owner result. Keep provisional.

### B067-acct-propose-application-journal-04: amount-boundary

Test missing vs zero, incompatible units/currency, exact headroom and one minor unit above when relevant. No implicit rounding or clipping.

### B067-acct-propose-application-journal-05: replay

Replay unchanged owner command then submit changed digest under same original identity. Enforce no duplicate receipt, allocation, or refund effect.

### B067-acct-propose-application-journal-06: race

Interleave apply against invoice, refund hold, independently observed debit or correction. Verify durable order and original snapshots.

### B067-acct-propose-application-journal-07: interruption

Interrupt before and after possible commit; resolve same independently authorized identity. Unknown is not failure or permission for a fresh key.

### B067-acct-propose-application-journal-08: legacy

Keep pinned read shapes and one-transaction behavior separate; do not use default amount, reconciliation tolerance or status as stronger proof.

### B067-acct-propose-application-journal-09: no-automatic-economic-effect

Verify no duplicate cash, invented revenue, unrequested collection, automatic refund, period reopening, or synthetic posting.
