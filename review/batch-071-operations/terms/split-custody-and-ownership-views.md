# Split custody and ownership views

**Design contract, synthetic, NotRun.** [Handoff](../../BATCH-071-CONSIGNMENT-STOCK-HANDOFF.md) · [Source trace](../../BATCH-071-SOURCE-TRACE.md).

**Scope and design owners:** [CONTRACTS_INTEGRATION.md](../../../rust/crates/domains/inventory/docs/CONTRACTS_INTEGRATION.md) · [BOOKS-DESIGN.md](../../../rust/crates/platform/books/BOOKS-DESIGN.md) · [ACCESS-CONTROL-DESIGN.md](../../../rust/crates/platform/access-control/ACCESS-CONTROL-DESIGN.md)

**Typed input / prestate:** LotId, TitleProof, ViewerScope, Cut

**Decision / exact output:** Ten held, zero owned by merchant

**Qualification and no-effect condition:** Do not sum merchant-owned inventory and custody valuation

**Legacy compatibility:** Existing owned view unchanged

## Acceptance cases

### B071-terms-split-custody-and-ownership-views-01: control

Check exact custody quantities and separately qualified cash, owner entitlement, commission and journal evidence.

### B071-terms-split-custody-and-ownership-views-02: scope

Swap Book, supplier, agreement, title class, ItemId, location or currency despite matching labels; no unqualified match or information disclosure.

### B071-terms-split-custody-and-ownership-views-03: weak-proof

Use shipping notice, printed sale receipt, balance forecast, owner statement or payment ACK in place of authoritative proof. Keep pending status.

### B071-terms-split-custody-and-ownership-views-04: boundary

Use missing/zero amount, one-unit overage, wrong polarity or cent difference as applicable. Never switch from consigned to owned stock automatically.

### B071-terms-split-custody-and-ownership-views-05: replay

Replay same scoped identity then altered digest, checking no double intake, issue, entitlement, commission or debit match.

### B071-terms-split-custody-and-ownership-views-06: interleaving

Reorder receipt, sale, return, term revision and fee/settlement qualification. Require durable version and named cut.

### B071-terms-split-custody-and-ownership-views-07: interruption

Interrupt before and after possible commit. Look up the original owner outcome, never repeat a fresh operation by guess.

### B071-terms-split-custody-and-ownership-views-08: legacy

Verify old views, scope and status independently; do not upgrade legacy unknown ownership into a newly qualified lot.

### B071-terms-split-custody-and-ownership-views-09: owner-isolation

Prove no implied sale/ownership transfer, automatic payout, refund, tax or Ledger posting solely from a custody or sale event.
