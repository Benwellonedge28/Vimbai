# Authenticate alternate location

**Design contract, synthetic, NotRun.** [Handoff](../../BATCH-064-INVENTORY-COST-CORRECTION-HANDOFF.md) · [Source trace](../../BATCH-064-SOURCE-TRACE.md).

**Scope and design owners:** [INVENTORY-DESIGN.md](../../../rust/crates/domains/inventory/INVENTORY-DESIGN.md) · [valuation-model.md](../../../rust/crates/domains/inventory/docs/architecture/valuation-model.md) · [INVENTORY-VALUATION.md](../../../rust/crates/domains/inventory/specifications/INVENTORY-VALUATION.md)

**Typed input / prestate:** LotId, DestinationId, ScopeGrant

**Decision / exact output:** Qualified lineage or denial

**Qualification and no-effect condition:** No matching by SKU display

**Legacy compatibility:** Original location history readable

## Acceptance cases

### B064-lot-authenticate-alternate-location-01: control

Run the exact contract at the named cut and prove conserved quantities and exact valuation separately.

### B064-lot-authenticate-alternate-location-02: scope

Swap Book, supplier, location, item, lot, currency, divisor unit or fiscal period with matching labels. No unqualified link or exposure.

### B064-lot-authenticate-alternate-location-03: weak-proof

Replace required owner proof with supplier note, receipt, sale, approval, report DTO or ACK. Show which independent effect remains pending.

### B064-lot-authenticate-alternate-location-04: numerical-boundary

Exercise missing amount versus zero, wrong sign, currency mismatch, one minor unit or inconsistent quantities according to the typed contract. No silent plug.

### B064-lot-authenticate-alternate-location-05: replay

Replay identical scoped operation, then changed digest under original identity. Avoid duplicate price delta, posting or consumption.

### B064-lot-authenticate-alternate-location-06: interleaving

Race corrected valuation with issue/return/transfer and assert actual durable order, original cut and successor projections.

### B064-lot-authenticate-alternate-location-07: interruption

Interrupt before and after possible authoritative commit; resolve original owner outcome without a fresh operation identity.

### B064-lot-authenticate-alternate-location-08: legacy

Retain pinned route, DTOs, IDs and history; no reinterpretation of stock count or legacy candidate as corrected COGS.

### B064-lot-authenticate-alternate-location-09: owner-isolation

Assert cost changes do not alter physical quantity, automatically admit payable, pay supplier, reopen fiscal periods or prove Ledger posting.
