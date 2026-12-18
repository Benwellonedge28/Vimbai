# Freeze historical term snapshot

**Design contract, synthetic, NotRun.** [Handoff](../../BATCH-071-CONSIGNMENT-STOCK-HANDOFF.md) · [Source trace](../../BATCH-071-SOURCE-TRACE.md).

**Scope and design owners:** [CONTRACTS_INTEGRATION.md](../../../rust/crates/domains/inventory/docs/CONTRACTS_INTEGRATION.md) · [BOOKS-DESIGN.md](../../../rust/crates/platform/books/BOOKS-DESIGN.md) · [ACCESS-CONTROL-DESIGN.md](../../../rust/crates/platform/access-control/ACCESS-CONTROL-DESIGN.md)

**Typed input / prestate:** SaleRef, TermsRev, ApprovalDigest, EffectiveCut

**Decision / exact output:** Immutable provenance for that sale

**Qualification and no-effect condition:** New terms cannot overwrite original calculation inputs

**Legacy compatibility:** Keep predecessor relationship

## Acceptance cases

### B071-terms-freeze-historical-term-snapshot-01: control

Check exact custody quantities and separately qualified cash, owner entitlement, commission and journal evidence.

### B071-terms-freeze-historical-term-snapshot-02: scope

Swap Book, supplier, agreement, title class, ItemId, location or currency despite matching labels; no unqualified match or information disclosure.

### B071-terms-freeze-historical-term-snapshot-03: weak-proof

Use shipping notice, printed sale receipt, balance forecast, owner statement or payment ACK in place of authoritative proof. Keep pending status.

### B071-terms-freeze-historical-term-snapshot-04: boundary

Use missing/zero amount, one-unit overage, wrong polarity or cent difference as applicable. Never switch from consigned to owned stock automatically.

### B071-terms-freeze-historical-term-snapshot-05: replay

Replay same scoped identity then altered digest, checking no double intake, issue, entitlement, commission or debit match.

### B071-terms-freeze-historical-term-snapshot-06: interleaving

Reorder receipt, sale, return, term revision and fee/settlement qualification. Require durable version and named cut.

### B071-terms-freeze-historical-term-snapshot-07: interruption

Interrupt before and after possible commit. Look up the original owner outcome, never repeat a fresh operation by guess.

### B071-terms-freeze-historical-term-snapshot-08: legacy

Verify old views, scope and status independently; do not upgrade legacy unknown ownership into a newly qualified lot.

### B071-terms-freeze-historical-term-snapshot-09: owner-isolation

Prove no implied sale/ownership transfer, automatic payout, refund, tax or Ledger posting solely from a custody or sale event.
