# Separate rate dates

**Design contract, synthetic, NotRun.** [Handoff](../../BATCH-070-OWN-ACCOUNT-FX-TRANSFERS-HANDOFF.md) · [Source trace](../../BATCH-070-SOURCE-TRACE.md).

**Scope and design owners:** [FOREIGN_EXCHANGE.md](../../../rust/crates/domains/treasury/docs/FOREIGN_EXCHANGE.md) · [foreign_exchange.rs.md](../../../rust/crates/domains/treasury/src/foreign_exchange.rs.md) · [fx_revaluation.rs.md](../../../rust/crates/domains/accounting/src/fx_revaluation.rs.md)

**Typed input / prestate:** ExpectedExecutionTime, BankValueDate, ObservationCut, RatePolicyRev

**Decision / exact output:** Explicit eligible valuation instant

**Qualification and no-effect condition:** No substitution from device or import time

**Legacy compatibility:** Preserve original timestamps

## Acceptance cases

### B070-rate-separate-rate-dates-01: control

Check native source debit, destination credit, approved functional valuation and independently itemized fees as separate exact facts.

### B070-rate-separate-rate-dates-02: scope

Substitute a different Book, account, ownership cut, provider identity, currency or polarity with equal visible figures; no unauthorized match or disclosure.

### B070-rate-separate-rate-dates-03: weak-proof

Use quote, provider success, Treasury completed DTO, stamp or statement descriptor instead of required owner evidence. Never promote.

### B070-rate-separate-rate-dates-04: amount-boundary

Test one minor-unit difference, reciprocal-rate orientation, unmatched remainder or missing component as applicable. Do not infer fee or clip.

### B070-rate-separate-rate-dates-05: replay

Repeat original canonical operation and changed-digest variant; verify no duplicate matched leg, fee, clearing or journal.

### B070-rate-separate-rate-dates-06: interleaving

Reorder debit, credit, valuation, fee or reversal qualification and keep older owner cuts immutable.

### B070-rate-separate-rate-dates-07: interruption

Interrupt before and after possible durable admission; resolve original scoped identity, not a speculative fresh transfer.

### B070-rate-separate-rate-dates-08: legacy

Verify legacy cash management DTOs and fixed-rate previews independently; keep their shapes without adopting them as execution evidence.

### B070-rate-separate-rate-dates-09: no-unintended-financial-effect

Verify no payment execution, second debits, sales/revenue, unauthorized gain/loss, or posting on matching alone.
