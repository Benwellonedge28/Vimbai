# Distinguish amended gross total

**Design contract, synthetic, NotRun.** [Handoff](../../BATCH-064-INVENTORY-COST-CORRECTION-HANDOFF.md) · [Source trace](../../BATCH-064-SOURCE-TRACE.md).

**Scope and design owners:** [PROCUREMENT_INTEGRATION.md](../../../rust/crates/domains/inventory/docs/PROCUREMENT_INTEGRATION.md) · [purchases-ledger-model.md](../../../rust/crates/domains/payables/docs/architecture/purchases-ledger-model.md) · [PAYABLES-DESIGN.md](../../../rust/crates/domains/payables/PAYABLES-DESIGN.md)

**Typed input / prestate:** Original USD25, qualified delta USD5, OutstandingBasisRef

**Decision / exact output:** Corrected total USD30; open liability independently resolved

**Qualification and no-effect condition:** Do not sum original USD25 and amended total USD30

**Legacy compatibility:** Keep original invoice total

## Acceptance cases

### B064-vendor-distinguish-amended-gross-total-01: control

Run the exact contract at the named cut and prove conserved quantities and exact valuation separately.

### B064-vendor-distinguish-amended-gross-total-02: scope

Swap Book, supplier, location, item, lot, currency, divisor unit or fiscal period with matching labels. No unqualified link or exposure.

### B064-vendor-distinguish-amended-gross-total-03: weak-proof

Replace required owner proof with supplier note, receipt, sale, approval, report DTO or ACK. Show which independent effect remains pending.

### B064-vendor-distinguish-amended-gross-total-04: numerical-boundary

Exercise missing amount versus zero, wrong sign, currency mismatch, one minor unit or inconsistent quantities according to the typed contract. No silent plug.

### B064-vendor-distinguish-amended-gross-total-05: replay

Replay identical scoped operation, then changed digest under original identity. Avoid duplicate price delta, posting or consumption.

### B064-vendor-distinguish-amended-gross-total-06: interleaving

Race corrected valuation with issue/return/transfer and assert actual durable order, original cut and successor projections.

### B064-vendor-distinguish-amended-gross-total-07: interruption

Interrupt before and after possible authoritative commit; resolve original owner outcome without a fresh operation identity.

### B064-vendor-distinguish-amended-gross-total-08: legacy

Retain pinned route, DTOs, IDs and history; no reinterpretation of stock count or legacy candidate as corrected COGS.

### B064-vendor-distinguish-amended-gross-total-09: owner-isolation

Assert cost changes do not alter physical quantity, automatically admit payable, pay supplier, reopen fiscal periods or prove Ledger posting.
