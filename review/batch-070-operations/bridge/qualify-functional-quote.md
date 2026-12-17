# Qualify functional quote

**Design contract, synthetic, NotRun.** [Handoff](../../BATCH-070-OWN-ACCOUNT-FX-TRANSFERS-HANDOFF.md) · [Source trace](../../BATCH-070-SOURCE-TRACE.md).

**Scope and design owners:** [REPORTING-DESIGN.md](../../../rust/crates/domains/reporting/REPORTING-DESIGN.md) · [AUDIT-DESIGN.md](../../../rust/crates/domains/audit/AUDIT-DESIGN.md) · [PLATFORM-EVENTS-DESIGN.md](../../../rust/crates/platform/events/PLATFORM-EVENTS-DESIGN.md)

**Typed input / prestate:** EUR quote base, USD quote units, exact 6/5 USD per EUR, approved cut

**Decision / exact output:** EUR100 measures USD120 in fixture

**Qualification and no-effect condition:** Unsupported orientation or stale cut blocked

**Legacy compatibility:** Retain quote provenance

## Acceptance cases

### B070-bridge-qualify-functional-quote-01: control

Check native source debit, destination credit, approved functional valuation and independently itemized fees as separate exact facts.

### B070-bridge-qualify-functional-quote-02: scope

Substitute a different Book, account, ownership cut, provider identity, currency or polarity with equal visible figures; no unauthorized match or disclosure.

### B070-bridge-qualify-functional-quote-03: weak-proof

Use quote, provider success, Treasury completed DTO, stamp or statement descriptor instead of required owner evidence. Never promote.

### B070-bridge-qualify-functional-quote-04: amount-boundary

Test one minor-unit difference, reciprocal-rate orientation, unmatched remainder or missing component as applicable. Do not infer fee or clip.

### B070-bridge-qualify-functional-quote-05: replay

Repeat original canonical operation and changed-digest variant; verify no duplicate matched leg, fee, clearing or journal.

### B070-bridge-qualify-functional-quote-06: interleaving

Reorder debit, credit, valuation, fee or reversal qualification and keep older owner cuts immutable.

### B070-bridge-qualify-functional-quote-07: interruption

Interrupt before and after possible durable admission; resolve original scoped identity, not a speculative fresh transfer.

### B070-bridge-qualify-functional-quote-08: legacy

Verify legacy cash management DTOs and fixed-rate previews independently; keep their shapes without adopting them as execution evidence.

### B070-bridge-qualify-functional-quote-09: no-unintended-financial-effect

Verify no payment execution, second debits, sales/revenue, unauthorized gain/loss, or posting on matching alone.
