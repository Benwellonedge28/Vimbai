# Protect owner cash observation reversal

**Design contract, synthetic, NotRun.** [Handoff](../../BATCH-071-CONSIGNMENT-STOCK-HANDOFF.md) · [Source trace](../../BATCH-071-SOURCE-TRACE.md).

**Scope and design owners:** [ACCOUNTING-DESIGN.md](../../../rust/crates/domains/accounting/ACCOUNTING-DESIGN.md) · [PAYABLES-DESIGN.md](../../../rust/crates/domains/payables/PAYABLES-DESIGN.md) · [LEDGER-SERVICES-DESIGN.md](../../../rust/crates/kernel/ledger-services/LEDGER-SERVICES-DESIGN.md)

**Typed input / prestate:** OriginalRemittanceRef, IndependentlyVerifiedReturn, CurrentCut

**Decision / exact output:** Linked reversal evidence candidate

**Qualification and no-effect condition:** Do not silently restore due or commission

**Legacy compatibility:** Preserve native reversal line

## Acceptance cases

### B071-acct-protect-owner-cash-observation-reversal-01: control

Check exact custody quantities and separately qualified cash, owner entitlement, commission and journal evidence.

### B071-acct-protect-owner-cash-observation-reversal-02: scope

Swap Book, supplier, agreement, title class, ItemId, location or currency despite matching labels; no unqualified match or information disclosure.

### B071-acct-protect-owner-cash-observation-reversal-03: weak-proof

Use shipping notice, printed sale receipt, balance forecast, owner statement or payment ACK in place of authoritative proof. Keep pending status.

### B071-acct-protect-owner-cash-observation-reversal-04: boundary

Use missing/zero amount, one-unit overage, wrong polarity or cent difference as applicable. Never switch from consigned to owned stock automatically.

### B071-acct-protect-owner-cash-observation-reversal-05: replay

Replay same scoped identity then altered digest, checking no double intake, issue, entitlement, commission or debit match.

### B071-acct-protect-owner-cash-observation-reversal-06: interleaving

Reorder receipt, sale, return, term revision and fee/settlement qualification. Require durable version and named cut.

### B071-acct-protect-owner-cash-observation-reversal-07: interruption

Interrupt before and after possible commit. Look up the original owner outcome, never repeat a fresh operation by guess.

### B071-acct-protect-owner-cash-observation-reversal-08: legacy

Verify old views, scope and status independently; do not upgrade legacy unknown ownership into a newly qualified lot.

### B071-acct-protect-owner-cash-observation-reversal-09: owner-isolation

Prove no implied sale/ownership transfer, automatic payout, refund, tax or Ledger posting solely from a custody or sale event.
