# Track partial arrival

**Design contract, synthetic, NotRun.** [Handoff](../../BATCH-070-OWN-ACCOUNT-FX-TRANSFERS-HANDOFF.md) · [Source trace](../../BATCH-070-SOURCE-TRACE.md).

**Scope and design owners:** [RECONCILIATION-MATHEMATICS.md](../../../rust/crates/domains/banking/docs/RECONCILIATION-MATHEMATICS.md) · [reconciliation-model.md](../../../rust/crates/domains/payments/docs/architecture/reconciliation-model.md) · [bank_reconciliation.rs.md](../../../rust/crates/domains/accounting/src/bank_reconciliation.rs.md)

**Typed input / prestate:** EUR98 observed, pair scope, verified split basis

**Decision / exact output:** Partial receipt and unresolved remainder

**Qualification and no-effect condition:** Never classify unexplained EUR2 as fee

**Legacy compatibility:** Retain actual EUR98

## Acceptance cases

### B070-clear-track-partial-arrival-01: control

Check native source debit, destination credit, approved functional valuation and independently itemized fees as separate exact facts.

### B070-clear-track-partial-arrival-02: scope

Substitute a different Book, account, ownership cut, provider identity, currency or polarity with equal visible figures; no unauthorized match or disclosure.

### B070-clear-track-partial-arrival-03: weak-proof

Use quote, provider success, Treasury completed DTO, stamp or statement descriptor instead of required owner evidence. Never promote.

### B070-clear-track-partial-arrival-04: amount-boundary

Test one minor-unit difference, reciprocal-rate orientation, unmatched remainder or missing component as applicable. Do not infer fee or clip.

### B070-clear-track-partial-arrival-05: replay

Repeat original canonical operation and changed-digest variant; verify no duplicate matched leg, fee, clearing or journal.

### B070-clear-track-partial-arrival-06: interleaving

Reorder debit, credit, valuation, fee or reversal qualification and keep older owner cuts immutable.

### B070-clear-track-partial-arrival-07: interruption

Interrupt before and after possible durable admission; resolve original scoped identity, not a speculative fresh transfer.

### B070-clear-track-partial-arrival-08: legacy

Verify legacy cash management DTOs and fixed-rate previews independently; keep their shapes without adopting them as execution evidence.

### B070-clear-track-partial-arrival-09: no-unintended-financial-effect

Verify no payment execution, second debits, sales/revenue, unauthorized gain/loss, or posting on matching alone.
