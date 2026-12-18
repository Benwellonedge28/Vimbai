# Observe owner disbursement externally

**Design contract, synthetic, NotRun.** [Handoff](../../BATCH-071-CONSIGNMENT-STOCK-HANDOFF.md) · [Source trace](../../BATCH-071-SOURCE-TRACE.md).

**Scope and design owners:** [REPORTING-DESIGN.md](../../../rust/crates/domains/reporting/REPORTING-DESIGN.md) · [CHAIN-OF-CUSTODY.md](../../../rust/crates/domains/audit/docs/CHAIN-OF-CUSTODY.md) · [PLATFORM-EVENTS-DESIGN.md](../../../rust/crates/platform/events/PLATFORM-EVENTS-DESIGN.md)

**Typed input / prestate:** Actual independent debit USD12, correct owner scope

**Decision / exact output:** Settlement observation

**Qualification and no-effect condition:** Request or supplier statement insufficient

**Legacy compatibility:** Original bank line remains

## Acceptance cases

### B071-bridge-observe-owner-disbursement-externally-01: control

Check exact custody quantities and separately qualified cash, owner entitlement, commission and journal evidence.

### B071-bridge-observe-owner-disbursement-externally-02: scope

Swap Book, supplier, agreement, title class, ItemId, location or currency despite matching labels; no unqualified match or information disclosure.

### B071-bridge-observe-owner-disbursement-externally-03: weak-proof

Use shipping notice, printed sale receipt, balance forecast, owner statement or payment ACK in place of authoritative proof. Keep pending status.

### B071-bridge-observe-owner-disbursement-externally-04: boundary

Use missing/zero amount, one-unit overage, wrong polarity or cent difference as applicable. Never switch from consigned to owned stock automatically.

### B071-bridge-observe-owner-disbursement-externally-05: replay

Replay same scoped identity then altered digest, checking no double intake, issue, entitlement, commission or debit match.

### B071-bridge-observe-owner-disbursement-externally-06: interleaving

Reorder receipt, sale, return, term revision and fee/settlement qualification. Require durable version and named cut.

### B071-bridge-observe-owner-disbursement-externally-07: interruption

Interrupt before and after possible commit. Look up the original owner outcome, never repeat a fresh operation by guess.

### B071-bridge-observe-owner-disbursement-externally-08: legacy

Verify old views, scope and status independently; do not upgrade legacy unknown ownership into a newly qualified lot.

### B071-bridge-observe-owner-disbursement-externally-09: owner-isolation

Prove no implied sale/ownership transfer, automatic payout, refund, tax or Ledger posting solely from a custody or sale event.
