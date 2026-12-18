# Expose stale inventory projection

**Design contract, synthetic, NotRun.** [Handoff](../../BATCH-064-INVENTORY-COST-CORRECTION-HANDOFF.md) · [Source trace](../../BATCH-064-SOURCE-TRACE.md).

**Scope and design owners:** [REPORTING-DESIGN.md](../../../rust/crates/domains/reporting/REPORTING-DESIGN.md) · [DATA-DESIGN.md](../../../rust/crates/domains/data/DATA-DESIGN.md) · [OFFLINE-SYNC-DESIGN.md](../../../rust/crates/platform/offline-sync/OFFLINE-SYNC-DESIGN.md)

**Typed input / prestate:** Inventory revision behind cost revision

**Decision / exact output:** Stale marker or blocked composed view

**Qualification and no-effect condition:** Never mix incompatible cuts as certified

**Legacy compatibility:** Previous valid view remains selectable

## Acceptance cases

### B064-qual-expose-stale-inventory-projection-01: control

Run the exact contract at the named cut and prove conserved quantities and exact valuation separately.

### B064-qual-expose-stale-inventory-projection-02: scope

Swap Book, supplier, location, item, lot, currency, divisor unit or fiscal period with matching labels. No unqualified link or exposure.

### B064-qual-expose-stale-inventory-projection-03: weak-proof

Replace required owner proof with supplier note, receipt, sale, approval, report DTO or ACK. Show which independent effect remains pending.

### B064-qual-expose-stale-inventory-projection-04: numerical-boundary

Exercise missing amount versus zero, wrong sign, currency mismatch, one minor unit or inconsistent quantities according to the typed contract. No silent plug.

### B064-qual-expose-stale-inventory-projection-05: replay

Replay identical scoped operation, then changed digest under original identity. Avoid duplicate price delta, posting or consumption.

### B064-qual-expose-stale-inventory-projection-06: interleaving

Race corrected valuation with issue/return/transfer and assert actual durable order, original cut and successor projections.

### B064-qual-expose-stale-inventory-projection-07: interruption

Interrupt before and after possible authoritative commit; resolve original owner outcome without a fresh operation identity.

### B064-qual-expose-stale-inventory-projection-08: legacy

Retain pinned route, DTOs, IDs and history; no reinterpretation of stock count or legacy candidate as corrected COGS.

### B064-qual-expose-stale-inventory-projection-09: owner-isolation

Assert cost changes do not alter physical quantity, automatically admit payable, pay supplier, reopen fiscal periods or prove Ledger posting.
