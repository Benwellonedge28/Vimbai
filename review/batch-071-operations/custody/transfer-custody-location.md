# Transfer custody location

**Design contract, synthetic, NotRun.** [Handoff](../../BATCH-071-CONSIGNMENT-STOCK-HANDOFF.md) · [Source trace](../../BATCH-071-SOURCE-TRACE.md).

**Scope and design owners:** [INVENTORY-DESIGN.md](../../../rust/crates/domains/inventory/INVENTORY-DESIGN.md) · [custody-model.md](../../../rust/crates/domains/inventory/docs/architecture/custody-model.md) · [STOCK_CUSTODY_DOCUMENTS.md](../../../rust/apps/api-server/docs/documents/operational/STOCK_CUSTODY_DOCUMENTS.md)

**Typed input / prestate:** LotSlice, OwnershipRev, SourceDest, Handover

**Decision / exact output:** Scoped in-transit movement

**Qualification and no-effect condition:** No new ownership or duplicate count

**Legacy compatibility:** Movement lineage preserved

## Acceptance cases

### B071-custody-transfer-custody-location-01: control

Check exact custody quantities and separately qualified cash, owner entitlement, commission and journal evidence.

### B071-custody-transfer-custody-location-02: scope

Swap Book, supplier, agreement, title class, ItemId, location or currency despite matching labels; no unqualified match or information disclosure.

### B071-custody-transfer-custody-location-03: weak-proof

Use shipping notice, printed sale receipt, balance forecast, owner statement or payment ACK in place of authoritative proof. Keep pending status.

### B071-custody-transfer-custody-location-04: boundary

Use missing/zero amount, one-unit overage, wrong polarity or cent difference as applicable. Never switch from consigned to owned stock automatically.

### B071-custody-transfer-custody-location-05: replay

Replay same scoped identity then altered digest, checking no double intake, issue, entitlement, commission or debit match.

### B071-custody-transfer-custody-location-06: interleaving

Reorder receipt, sale, return, term revision and fee/settlement qualification. Require durable version and named cut.

### B071-custody-transfer-custody-location-07: interruption

Interrupt before and after possible commit. Look up the original owner outcome, never repeat a fresh operation by guess.

### B071-custody-transfer-custody-location-08: legacy

Verify old views, scope and status independently; do not upgrade legacy unknown ownership into a newly qualified lot.

### B071-custody-transfer-custody-location-09: owner-isolation

Prove no implied sale/ownership transfer, automatic payout, refund, tax or Ledger posting solely from a custody or sale event.
