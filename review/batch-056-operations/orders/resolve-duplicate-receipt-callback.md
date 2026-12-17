# Resolve duplicate receipt callback

**Design contract, synthetic, NotRun.** [Handoff](../../BATCH-056-COMMUNITY-BUDGET-CONTROL-HANDOFF.md) · [Source trace](../../BATCH-056-SOURCE-TRACE.md).

**Scope and design owners:** [PROCUREMENT_INTEGRATION.md](../../../rust/apps/api-server/docs/integration/domains/PROCUREMENT_INTEGRATION.md) · [PROCUREMENT_INTEGRATION.md](../../../rust/crates/domains/inventory/docs/PROCUREMENT_INTEGRATION.md) · [PROCUREMENT_DOCUMENTS.md](../../../rust/apps/api-server/docs/documents/commercial/PROCUREMENT_DOCUMENTS.md)

**Typed input / prestate:** ReceiptEventId, OriginalDigest, Scope

**Decision / exact output:** Prior consumption reference

**Qualification and no-effect condition:** Changed digest conflicts

**Legacy compatibility:** Legacy delivery ID remains correlation

## Acceptance cases

### B056-orders-resolve-duplicate-receipt-callback-01: nominal-contract

Use the typed input and independently verify the stated output. For a write, read the state and journal at its returned revision.

### B056-orders-resolve-duplicate-receipt-callback-02: scope-failure

Change one dimension of Book, project, fund, period or currency while retaining all matching display labels and amounts. Require rejection or explicitly nonauthoritative read.

### B056-orders-resolve-duplicate-receipt-callback-03: owner-evidence

Replace qualified evidence with draft, delivery, approval, transport ACK or report from a different owner; validate the gate without promoting substitute evidence.

### B056-orders-resolve-duplicate-receipt-callback-04: boundary-amount

Use exact full residual and then one supported currency unit beyond, or a missing amount for an amount-free operation. No partial mutation unless the contract explicitly defines it.

### B056-orders-resolve-duplicate-receipt-callback-05: replay-conflict

Replay the same scoped identity and digest, then mutate its semantic digest. Ensure no additional mutation; mismatch does not overwrite original evidence.

### B056-orders-resolve-duplicate-receipt-callback-06: cut-or-race

Arrange two inputs against the same authoritative version with both arrival orders and one stale read; inspect resulting revisions, not wall-clock order.

### B056-orders-resolve-duplicate-receipt-callback-07: interrupted-outcome

Interrupt before durable write and after possible commit before delivery. Validate original-id lookup and no duplicate effects with either outcome.

### B056-orders-resolve-duplicate-receipt-callback-08: historical-compatibility

Run against pinned legacy shape or imported legacy history, and show historical observations and keys are not rewritten to fit pilot invariants.

### B056-orders-resolve-duplicate-receipt-callback-09: owner-effect-isolation

Verify Accounting fiscal close, Ledger journal, supplier balance, bank movement and stock change only with their own qualified evidence; a budget observation proves none of them.
