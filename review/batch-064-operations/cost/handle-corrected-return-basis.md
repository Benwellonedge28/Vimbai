# Handle corrected return basis

**Design contract, synthetic, NotRun.** [Handoff](../../BATCH-064-INVENTORY-COST-CORRECTION-HANDOFF.md) · [Source trace](../../BATCH-064-SOURCE-TRACE.md).

**Scope and design owners:** [COSTING-DESIGN.md](../../../rust/crates/domains/costing/COSTING-DESIGN.md) · [landed-cost-model.md](../../../rust/crates/domains/inventory/docs/architecture/landed-cost-model.md) · [valuation-operations.md](../../../rust/crates/domains/inventory/docs/operations/valuation-operations.md)

**Typed input / prestate:** ReturnFact, OriginalIssueRef, AdjustmentChain, OwnerPolicy

**Decision / exact output:** Qualified reinstatement basis or blocked

**Qualification and no-effect condition:** Do not use current retail price or duplicate issued adjustment

**Legacy compatibility:** Original receipt and issue remain intact

## Acceptance cases

### B064-cost-handle-corrected-return-basis-01: control

Run the exact contract at the named cut and prove conserved quantities and exact valuation separately.

### B064-cost-handle-corrected-return-basis-02: scope

Swap Book, supplier, location, item, lot, currency, divisor unit or fiscal period with matching labels. No unqualified link or exposure.

### B064-cost-handle-corrected-return-basis-03: weak-proof

Replace required owner proof with supplier note, receipt, sale, approval, report DTO or ACK. Show which independent effect remains pending.

### B064-cost-handle-corrected-return-basis-04: numerical-boundary

Exercise missing amount versus zero, wrong sign, currency mismatch, one minor unit or inconsistent quantities according to the typed contract. No silent plug.

### B064-cost-handle-corrected-return-basis-05: replay

Replay identical scoped operation, then changed digest under original identity. Avoid duplicate price delta, posting or consumption.

### B064-cost-handle-corrected-return-basis-06: interleaving

Race corrected valuation with issue/return/transfer and assert actual durable order, original cut and successor projections.

### B064-cost-handle-corrected-return-basis-07: interruption

Interrupt before and after possible authoritative commit; resolve original owner outcome without a fresh operation identity.

### B064-cost-handle-corrected-return-basis-08: legacy

Retain pinned route, DTOs, IDs and history; no reinterpretation of stock count or legacy candidate as corrected COGS.

### B064-cost-handle-corrected-return-basis-09: owner-isolation

Assert cost changes do not alter physical quantity, automatically admit payable, pay supplier, reopen fiscal periods or prove Ledger posting.
