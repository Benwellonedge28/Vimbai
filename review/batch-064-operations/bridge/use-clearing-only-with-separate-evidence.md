# Use clearing only with separate evidence

**Design contract, synthetic, NotRun.** [Handoff](../../BATCH-064-INVENTORY-COST-CORRECTION-HANDOFF.md) · [Source trace](../../BATCH-064-SOURCE-TRACE.md).

**Scope and design owners:** [STOCK_VALUATION_DOCUMENTS.md](../../../rust/apps/api-server/docs/documents/operational/STOCK_VALUATION_DOCUMENTS.md) · [PLATFORM-EVENTS-DESIGN.md](../../../rust/crates/platform/events/PLATFORM-EVENTS-DESIGN.md) · [RUNTIME-DESIGN.md](../../../rust/crates/platform/runtime/RUNTIME-DESIGN.md)

**Typed input / prestate:** USD5 price delta, existing qualified clearing basis and source proof

**Decision / exact output:** Possible approved clearing plan instead of AP

**Qualification and no-effect condition:** Do not credit both or guess balancing side

**Legacy compatibility:** Retain original liability and references

## Acceptance cases

### B064-bridge-use-clearing-only-with-separate-evidence-01: control

Run the exact contract at the named cut and prove conserved quantities and exact valuation separately.

### B064-bridge-use-clearing-only-with-separate-evidence-02: scope

Swap Book, supplier, location, item, lot, currency, divisor unit or fiscal period with matching labels. No unqualified link or exposure.

### B064-bridge-use-clearing-only-with-separate-evidence-03: weak-proof

Replace required owner proof with supplier note, receipt, sale, approval, report DTO or ACK. Show which independent effect remains pending.

### B064-bridge-use-clearing-only-with-separate-evidence-04: numerical-boundary

Exercise missing amount versus zero, wrong sign, currency mismatch, one minor unit or inconsistent quantities according to the typed contract. No silent plug.

### B064-bridge-use-clearing-only-with-separate-evidence-05: replay

Replay identical scoped operation, then changed digest under original identity. Avoid duplicate price delta, posting or consumption.

### B064-bridge-use-clearing-only-with-separate-evidence-06: interleaving

Race corrected valuation with issue/return/transfer and assert actual durable order, original cut and successor projections.

### B064-bridge-use-clearing-only-with-separate-evidence-07: interruption

Interrupt before and after possible authoritative commit; resolve original owner outcome without a fresh operation identity.

### B064-bridge-use-clearing-only-with-separate-evidence-08: legacy

Retain pinned route, DTOs, IDs and history; no reinterpretation of stock count or legacy candidate as corrected COGS.

### B064-bridge-use-clearing-only-with-separate-evidence-09: owner-isolation

Assert cost changes do not alter physical quantity, automatically admit payable, pay supplier, reopen fiscal periods or prove Ledger posting.
