# Reject wrong destination currency

**Design contract, synthetic, NotRun.** [Handoff](../../BATCH-070-OWN-ACCOUNT-FX-TRANSFERS-HANDOFF.md) · [Source trace](../../BATCH-070-SOURCE-TRACE.md).

**Scope and design owners:** [BANKING-DESIGN.md](../../../rust/crates/domains/banking/BANKING-DESIGN.md) · [cash_management.rs.md](../../../rust/crates/domains/treasury/src/cash_management.rs.md) · [CASH_MANAGEMENT.md](../../../rust/crates/domains/treasury/docs/CASH_MANAGEMENT.md)

**Typed input / prestate:** DestinationAccountId, CreditUSD100, ExpectedEUR100

**Decision / exact output:** Unqualified destination

**Qualification and no-effect condition:** No nominal cross-currency comparison

**Legacy compatibility:** Keep original currency

## Acceptance cases

### B070-legs-reject-wrong-destination-currency-01: control

Check native source debit, destination credit, approved functional valuation and independently itemized fees as separate exact facts.

### B070-legs-reject-wrong-destination-currency-02: scope

Substitute a different Book, account, ownership cut, provider identity, currency or polarity with equal visible figures; no unauthorized match or disclosure.

### B070-legs-reject-wrong-destination-currency-03: weak-proof

Use quote, provider success, Treasury completed DTO, stamp or statement descriptor instead of required owner evidence. Never promote.

### B070-legs-reject-wrong-destination-currency-04: amount-boundary

Test one minor-unit difference, reciprocal-rate orientation, unmatched remainder or missing component as applicable. Do not infer fee or clip.

### B070-legs-reject-wrong-destination-currency-05: replay

Repeat original canonical operation and changed-digest variant; verify no duplicate matched leg, fee, clearing or journal.

### B070-legs-reject-wrong-destination-currency-06: interleaving

Reorder debit, credit, valuation, fee or reversal qualification and keep older owner cuts immutable.

### B070-legs-reject-wrong-destination-currency-07: interruption

Interrupt before and after possible durable admission; resolve original scoped identity, not a speculative fresh transfer.

### B070-legs-reject-wrong-destination-currency-08: legacy

Verify legacy cash management DTOs and fixed-rate previews independently; keep their shapes without adopting them as execution evidence.

### B070-legs-reject-wrong-destination-currency-09: no-unintended-financial-effect

Verify no payment execution, second debits, sales/revenue, unauthorized gain/loss, or posting on matching alone.
