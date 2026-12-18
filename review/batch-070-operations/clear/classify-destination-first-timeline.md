# Classify destination-first timeline

**Design contract, synthetic, NotRun.** [Handoff](../../BATCH-070-OWN-ACCOUNT-FX-TRANSFERS-HANDOFF.md) · [Source trace](../../BATCH-070-SOURCE-TRACE.md).

**Scope and design owners:** [RECONCILIATION-MATHEMATICS.md](../../../rust/crates/domains/banking/docs/RECONCILIATION-MATHEMATICS.md) · [reconciliation-model.md](../../../rust/crates/domains/payments/docs/architecture/reconciliation-model.md) · [bank_reconciliation.rs.md](../../../rust/crates/domains/accounting/src/bank_reconciliation.rs.md)

**Typed input / prestate:** EUR100 credit, missing source, cut

**Decision / exact output:** Inbound observed with outbound pending

**Qualification and no-effect condition:** Never invent source principal or fee

**Legacy compatibility:** Keep original observed date

## Acceptance cases

### B070-clear-classify-destination-first-timeline-01: control

Check native source debit, destination credit, approved functional valuation and independently itemized fees as separate exact facts.

### B070-clear-classify-destination-first-timeline-02: scope

Substitute a different Book, account, ownership cut, provider identity, currency or polarity with equal visible figures; no unauthorized match or disclosure.

### B070-clear-classify-destination-first-timeline-03: weak-proof

Use quote, provider success, Treasury completed DTO, stamp or statement descriptor instead of required owner evidence. Never promote.

### B070-clear-classify-destination-first-timeline-04: amount-boundary

Test one minor-unit difference, reciprocal-rate orientation, unmatched remainder or missing component as applicable. Do not infer fee or clip.

### B070-clear-classify-destination-first-timeline-05: replay

Repeat original canonical operation and changed-digest variant; verify no duplicate matched leg, fee, clearing or journal.

### B070-clear-classify-destination-first-timeline-06: interleaving

Reorder debit, credit, valuation, fee or reversal qualification and keep older owner cuts immutable.

### B070-clear-classify-destination-first-timeline-07: interruption

Interrupt before and after possible durable admission; resolve original scoped identity, not a speculative fresh transfer.

### B070-clear-classify-destination-first-timeline-08: legacy

Verify legacy cash management DTOs and fixed-rate previews independently; keep their shapes without adopting them as execution evidence.

### B070-clear-classify-destination-first-timeline-09: no-unintended-financial-effect

Verify no payment execution, second debits, sales/revenue, unauthorized gain/loss, or posting on matching alone.
