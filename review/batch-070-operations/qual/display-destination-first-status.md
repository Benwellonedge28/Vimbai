# Display destination-first status

**Design contract, synthetic, NotRun.** [Handoff](../../BATCH-070-OWN-ACCOUNT-FX-TRANSFERS-HANDOFF.md) · [Source trace](../../BATCH-070-SOURCE-TRACE.md).

**Scope and design owners:** [OFFLINE-SYNC-DESIGN.md](../../../rust/crates/platform/offline-sync/OFFLINE-SYNC-DESIGN.md) · [DATA-DESIGN.md](../../../rust/crates/domains/data/DATA-DESIGN.md) · [RUNTIME-DESIGN.md](../../../rust/crates/platform/runtime/RUNTIME-DESIGN.md)

**Typed input / prestate:** EUR100 observed credit, source cut unavailable

**Decision / exact output:** Inbound observed, source unresolved

**Qualification and no-effect condition:** No guessed principal or fee

**Legacy compatibility:** Observe original EUR amount

## Acceptance cases

### B070-qual-display-destination-first-status-01: control

Check native source debit, destination credit, approved functional valuation and independently itemized fees as separate exact facts.

### B070-qual-display-destination-first-status-02: scope

Substitute a different Book, account, ownership cut, provider identity, currency or polarity with equal visible figures; no unauthorized match or disclosure.

### B070-qual-display-destination-first-status-03: weak-proof

Use quote, provider success, Treasury completed DTO, stamp or statement descriptor instead of required owner evidence. Never promote.

### B070-qual-display-destination-first-status-04: amount-boundary

Test one minor-unit difference, reciprocal-rate orientation, unmatched remainder or missing component as applicable. Do not infer fee or clip.

### B070-qual-display-destination-first-status-05: replay

Repeat original canonical operation and changed-digest variant; verify no duplicate matched leg, fee, clearing or journal.

### B070-qual-display-destination-first-status-06: interleaving

Reorder debit, credit, valuation, fee or reversal qualification and keep older owner cuts immutable.

### B070-qual-display-destination-first-status-07: interruption

Interrupt before and after possible durable admission; resolve original scoped identity, not a speculative fresh transfer.

### B070-qual-display-destination-first-status-08: legacy

Verify legacy cash management DTOs and fixed-rate previews independently; keep their shapes without adopting them as execution evidence.

### B070-qual-display-destination-first-status-09: no-unintended-financial-effect

Verify no payment execution, second debits, sales/revenue, unauthorized gain/loss, or posting on matching alone.
