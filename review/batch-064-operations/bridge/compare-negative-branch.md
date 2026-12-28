# Compare negative branch

**Design contract, synthetic, NotRun.** [Handoff](../../BATCH-064-INVENTORY-COST-CORRECTION-HANDOFF.md) · [Source trace](../../BATCH-064-SOURCE-TRACE.md).

**Scope and design owners:** [STOCK_VALUATION_DOCUMENTS.md](../../../rust/apps/api-server/docs/documents/operational/STOCK_VALUATION_DOCUMENTS.md) · [PLATFORM-EVENTS-DESIGN.md](../../../rust/crates/platform/events/PLATFORM-EVENTS-DESIGN.md) · [RUNTIME-DESIGN.md](../../../rust/crates/platform/runtime/RUNTIME-DESIGN.md)

**Typed input / prestate:** Approved negative USD0.50 per unit, same cut and lineage

**Decision / exact output:** Issued −USD2 and retained −USD3 candidate

**Qualification and no-effect condition:** Require eligible negative carrying policy and direction

**Legacy compatibility:** No unsigned magnitude substitution

## Acceptance cases

### B064-bridge-compare-negative-branch-01: control

Run the exact contract at the named cut and prove conserved quantities and exact valuation separately.

### B064-bridge-compare-negative-branch-02: scope

Swap Book, supplier, location, item, lot, currency, divisor unit or fiscal period with matching labels. No unqualified link or exposure.

### B064-bridge-compare-negative-branch-03: weak-proof

Replace required owner proof with supplier note, receipt, sale, approval, report DTO or ACK. Show which independent effect remains pending.

### B064-bridge-compare-negative-branch-04: numerical-boundary

Exercise missing amount versus zero, wrong sign, currency mismatch, one minor unit or inconsistent quantities according to the typed contract. No silent plug.

### B064-bridge-compare-negative-branch-05: replay

Replay identical scoped operation, then changed digest under original identity. Avoid duplicate price delta, posting or consumption.

### B064-bridge-compare-negative-branch-06: interleaving

Race corrected valuation with issue/return/transfer and assert actual durable order, original cut and successor projections.

### B064-bridge-compare-negative-branch-07: interruption

Interrupt before and after possible authoritative commit; resolve original owner outcome without a fresh operation identity.

### B064-bridge-compare-negative-branch-08: legacy

Retain pinned route, DTOs, IDs and history; no reinterpretation of stock count or legacy candidate as corrected COGS.

### B064-bridge-compare-negative-branch-09: owner-isolation

Assert cost changes do not alter physical quantity, automatically admit payable, pay supplier, reopen fiscal periods or prove Ledger posting.
