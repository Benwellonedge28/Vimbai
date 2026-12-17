# Record source-only cut

**Design contract, synthetic, NotRun.** [Handoff](../../BATCH-070-OWN-ACCOUNT-FX-TRANSFERS-HANDOFF.md) · [Source trace](../../BATCH-070-SOURCE-TRACE.md).

**Scope and design owners:** [BANKING-DESIGN.md](../../../rust/crates/domains/banking/BANKING-DESIGN.md) · [cash_management.rs.md](../../../rust/crates/domains/treasury/src/cash_management.rs.md) · [CASH_MANAGEMENT.md](../../../rust/crates/domains/treasury/docs/CASH_MANAGEMENT.md)

**Typed input / prestate:** DebitUSD122, MissingDestination

**Decision / exact output:** Pending destination

**Qualification and no-effect condition:** No implied failure, return or credit

**Legacy compatibility:** Retain provisional view

## Acceptance cases

### B070-legs-record-source-only-cut-01: control

Check native source debit, destination credit, approved functional valuation and independently itemized fees as separate exact facts.

### B070-legs-record-source-only-cut-02: scope

Substitute a different Book, account, ownership cut, provider identity, currency or polarity with equal visible figures; no unauthorized match or disclosure.

### B070-legs-record-source-only-cut-03: weak-proof

Use quote, provider success, Treasury completed DTO, stamp or statement descriptor instead of required owner evidence. Never promote.

### B070-legs-record-source-only-cut-04: amount-boundary

Test one minor-unit difference, reciprocal-rate orientation, unmatched remainder or missing component as applicable. Do not infer fee or clip.

### B070-legs-record-source-only-cut-05: replay

Repeat original canonical operation and changed-digest variant; verify no duplicate matched leg, fee, clearing or journal.

### B070-legs-record-source-only-cut-06: interleaving

Reorder debit, credit, valuation, fee or reversal qualification and keep older owner cuts immutable.

### B070-legs-record-source-only-cut-07: interruption

Interrupt before and after possible durable admission; resolve original scoped identity, not a speculative fresh transfer.

### B070-legs-record-source-only-cut-08: legacy

Verify legacy cash management DTOs and fixed-rate previews independently; keep their shapes without adopting them as execution evidence.

### B070-legs-record-source-only-cut-09: no-unintended-financial-effect

Verify no payment execution, second debits, sales/revenue, unauthorized gain/loss, or posting on matching alone.
