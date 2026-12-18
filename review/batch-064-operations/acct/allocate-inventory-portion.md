# Allocate inventory portion

**Design contract, synthetic, NotRun.** [Handoff](../../BATCH-064-INVENTORY-COST-CORRECTION-HANDOFF.md) · [Source trace](../../BATCH-064-SOURCE-TRACE.md).

**Scope and design owners:** [ACCOUNTING-DESIGN.md](../../../rust/crates/domains/accounting/ACCOUNTING-DESIGN.md) · [stock_adjustments.rs.md](../../../rust/crates/domains/accounting/src/stock_adjustments.rs.md) · [LEDGER-SERVICES-DESIGN.md](../../../rust/crates/kernel/ledger-services/LEDGER-SERVICES-DESIGN.md)

**Typed input / prestate:** QualifiedCorrection, six residual units, LotVersion

**Decision / exact output:** Additional inventory USD3

**Qualification and no-effect condition:** No movement or inferred second receipt

**Legacy compatibility:** Keep prior USD15 cut

## Acceptance cases

### B064-acct-allocate-inventory-portion-01: control

Run the exact contract at the named cut and prove conserved quantities and exact valuation separately.

### B064-acct-allocate-inventory-portion-02: scope

Swap Book, supplier, location, item, lot, currency, divisor unit or fiscal period with matching labels. No unqualified link or exposure.

### B064-acct-allocate-inventory-portion-03: weak-proof

Replace required owner proof with supplier note, receipt, sale, approval, report DTO or ACK. Show which independent effect remains pending.

### B064-acct-allocate-inventory-portion-04: numerical-boundary

Exercise missing amount versus zero, wrong sign, currency mismatch, one minor unit or inconsistent quantities according to the typed contract. No silent plug.

### B064-acct-allocate-inventory-portion-05: replay

Replay identical scoped operation, then changed digest under original identity. Avoid duplicate price delta, posting or consumption.

### B064-acct-allocate-inventory-portion-06: interleaving

Race corrected valuation with issue/return/transfer and assert actual durable order, original cut and successor projections.

### B064-acct-allocate-inventory-portion-07: interruption

Interrupt before and after possible authoritative commit; resolve original owner outcome without a fresh operation identity.

### B064-acct-allocate-inventory-portion-08: legacy

Retain pinned route, DTOs, IDs and history; no reinterpretation of stock count or legacy candidate as corrected COGS.

### B064-acct-allocate-inventory-portion-09: owner-isolation

Assert cost changes do not alter physical quantity, automatically admit payable, pay supplier, reopen fiscal periods or prove Ledger posting.
