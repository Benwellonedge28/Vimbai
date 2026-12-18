# Qualify destination settlement plan

**Design contract, synthetic, NotRun.** [Handoff](../../BATCH-070-OWN-ACCOUNT-FX-TRANSFERS-HANDOFF.md) · [Source trace](../../BATCH-070-SOURCE-TRACE.md).

**Scope and design owners:** [ACCOUNTING-DESIGN.md](../../../rust/crates/domains/accounting/ACCOUNTING-DESIGN.md) · [LEDGER-SERVICES-DESIGN.md](../../../rust/crates/kernel/ledger-services/LEDGER-SERVICES-DESIGN.md) · [FINANCE-DESIGN.md](../../../rust/crates/domains/finance/FINANCE-DESIGN.md)

**Typed input / prestate:** EUR100 exact USD120 QualifiedMatch SourceLedgerReceipt

**Decision / exact output:** Dr destination USD120 Cr clearing USD120 candidate

**Qualification and no-effect condition:** No local liability or revenue implied

**Legacy compatibility:** Keep EUR100 metadata

## Acceptance cases

### B070-acct-qualify-destination-settlement-plan-01: control

Check native source debit, destination credit, approved functional valuation and independently itemized fees as separate exact facts.

### B070-acct-qualify-destination-settlement-plan-02: scope

Substitute a different Book, account, ownership cut, provider identity, currency or polarity with equal visible figures; no unauthorized match or disclosure.

### B070-acct-qualify-destination-settlement-plan-03: weak-proof

Use quote, provider success, Treasury completed DTO, stamp or statement descriptor instead of required owner evidence. Never promote.

### B070-acct-qualify-destination-settlement-plan-04: amount-boundary

Test one minor-unit difference, reciprocal-rate orientation, unmatched remainder or missing component as applicable. Do not infer fee or clip.

### B070-acct-qualify-destination-settlement-plan-05: replay

Repeat original canonical operation and changed-digest variant; verify no duplicate matched leg, fee, clearing or journal.

### B070-acct-qualify-destination-settlement-plan-06: interleaving

Reorder debit, credit, valuation, fee or reversal qualification and keep older owner cuts immutable.

### B070-acct-qualify-destination-settlement-plan-07: interruption

Interrupt before and after possible durable admission; resolve original scoped identity, not a speculative fresh transfer.

### B070-acct-qualify-destination-settlement-plan-08: legacy

Verify legacy cash management DTOs and fixed-rate previews independently; keep their shapes without adopting them as execution evidence.

### B070-acct-qualify-destination-settlement-plan-09: no-unintended-financial-effect

Verify no payment execution, second debits, sales/revenue, unauthorized gain/loss, or posting on matching alone.
