# Observe owner debit out-of-band

**Design contract, synthetic, NotRun.** [Handoff](../../BATCH-071-CONSIGNMENT-STOCK-HANDOFF.md) · [Source trace](../../BATCH-071-SOURCE-TRACE.md).

**Scope and design owners:** [SALES_INTEGRATION.md](../../../rust/crates/domains/inventory/docs/SALES_INTEGRATION.md) · [pos.rs.md](../../../rust/crates/domains/payments/src/pos.rs.md) · [BANKING-DESIGN.md](../../../rust/crates/domains/banking/BANKING-DESIGN.md)

**Typed input / prestate:** OwnerSettlementRef, VerifiedDebit12, Cut

**Decision / exact output:** Debit observation

**Qualification and no-effect condition:** Confirmation text insufficient

**Legacy compatibility:** Native statement retained

## Acceptance cases

### B071-sale-observe-owner-debit-out-of-band-01: control

Check exact custody quantities and separately qualified cash, owner entitlement, commission and journal evidence.

### B071-sale-observe-owner-debit-out-of-band-02: scope

Swap Book, supplier, agreement, title class, ItemId, location or currency despite matching labels; no unqualified match or information disclosure.

### B071-sale-observe-owner-debit-out-of-band-03: weak-proof

Use shipping notice, printed sale receipt, balance forecast, owner statement or payment ACK in place of authoritative proof. Keep pending status.

### B071-sale-observe-owner-debit-out-of-band-04: boundary

Use missing/zero amount, one-unit overage, wrong polarity or cent difference as applicable. Never switch from consigned to owned stock automatically.

### B071-sale-observe-owner-debit-out-of-band-05: replay

Replay same scoped identity then altered digest, checking no double intake, issue, entitlement, commission or debit match.

### B071-sale-observe-owner-debit-out-of-band-06: interleaving

Reorder receipt, sale, return, term revision and fee/settlement qualification. Require durable version and named cut.

### B071-sale-observe-owner-debit-out-of-band-07: interruption

Interrupt before and after possible commit. Look up the original owner outcome, never repeat a fresh operation by guess.

### B071-sale-observe-owner-debit-out-of-band-08: legacy

Verify old views, scope and status independently; do not upgrade legacy unknown ownership into a newly qualified lot.

### B071-sale-observe-owner-debit-out-of-band-09: owner-isolation

Prove no implied sale/ownership transfer, automatic payout, refund, tax or Ledger posting solely from a custody or sale event.
