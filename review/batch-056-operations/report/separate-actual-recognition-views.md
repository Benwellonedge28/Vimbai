# Separate actual recognition views

**Design contract, synthetic, NotRun.** [Handoff](../../BATCH-056-COMMUNITY-BUDGET-CONTROL-HANDOFF.md) · [Source trace](../../BATCH-056-SOURCE-TRACE.md).

**Scope and design owners:** [REPORTING-DESIGN.md](../../../rust/crates/domains/reporting/REPORTING-DESIGN.md) · [ACCOUNTING-DESIGN.md](../../../rust/crates/domains/accounting/ACCOUNTING-DESIGN.md) · [COMMUNITY_DOCUMENTS.md](../../../rust/apps/api-server/docs/documents/organisational/COMMUNITY_DOCUMENTS.md)

**Typed input / prestate:** BudgetActualId, optional LedgerOutcomeId

**Decision / exact output:** Budget actual and ledger posted indicators shown independently

**Qualification and no-effect condition:** Unknown ledger outcome cannot become booked or unbooked definitively

**Legacy compatibility:** Existing posted reports still key on ledger proof

## Acceptance cases

### B056-report-separate-actual-recognition-views-01: nominal-contract

Use the typed input and independently verify the stated output. For a write, read the state and journal at its returned revision.

### B056-report-separate-actual-recognition-views-02: scope-failure

Change one dimension of Book, project, fund, period or currency while retaining all matching display labels and amounts. Require rejection or explicitly nonauthoritative read.

### B056-report-separate-actual-recognition-views-03: owner-evidence

Replace qualified evidence with draft, delivery, approval, transport ACK or report from a different owner; validate the gate without promoting substitute evidence.

### B056-report-separate-actual-recognition-views-04: boundary-amount

Use exact full residual and then one supported currency unit beyond, or a missing amount for an amount-free operation. No partial mutation unless the contract explicitly defines it.

### B056-report-separate-actual-recognition-views-05: replay-conflict

Replay the same scoped identity and digest, then mutate its semantic digest. Ensure no additional mutation; mismatch does not overwrite original evidence.

### B056-report-separate-actual-recognition-views-06: cut-or-race

Arrange two inputs against the same authoritative version with both arrival orders and one stale read; inspect resulting revisions, not wall-clock order.

### B056-report-separate-actual-recognition-views-07: interrupted-outcome

Interrupt before durable write and after possible commit before delivery. Validate original-id lookup and no duplicate effects with either outcome.

### B056-report-separate-actual-recognition-views-08: historical-compatibility

Run against pinned legacy shape or imported legacy history, and show historical observations and keys are not rewritten to fit pilot invariants.

### B056-report-separate-actual-recognition-views-09: owner-effect-isolation

Verify Accounting fiscal close, Ledger journal, supplier balance, bank movement and stock change only with their own qualified evidence; a budget observation proves none of them.
