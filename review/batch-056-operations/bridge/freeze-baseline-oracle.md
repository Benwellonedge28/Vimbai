# Freeze baseline oracle

**Design contract, synthetic, NotRun.** [Handoff](../../BATCH-056-COMMUNITY-BUDGET-CONTROL-HANDOFF.md) · [Source trace](../../BATCH-056-SOURCE-TRACE.md).

**Scope and design owners:** [LEDGER-SERVICES-DESIGN.md](../../../rust/crates/kernel/ledger-services/LEDGER-SERVICES-DESIGN.md) · [PLATFORM-EVENTS-DESIGN.md](../../../rust/crates/platform/events/PLATFORM-EVENTS-DESIGN.md) · [VIMBAI-DOCUMENTS-DESIGN.md](../../../rust/crates/platform/documents/VIMBAI-DOCUMENTS-DESIGN.md)

**Typed input / prestate:** BudgetKey, Cut0, AvailableMoney

**Decision / exact output:** Authority USD100, held0, actual0, available100

**Qualification and no-effect condition:** Non-authoritative plan or unqualified legacy drift blocks admission

**Legacy compatibility:** Preserve imported rows as observations

## Acceptance cases

### B056-bridge-freeze-baseline-oracle-01: nominal-contract

Use the typed input and independently verify the stated output. For a write, read the state and journal at its returned revision.

### B056-bridge-freeze-baseline-oracle-02: scope-failure

Change one dimension of Book, project, fund, period or currency while retaining all matching display labels and amounts. Require rejection or explicitly nonauthoritative read.

### B056-bridge-freeze-baseline-oracle-03: owner-evidence

Replace qualified evidence with draft, delivery, approval, transport ACK or report from a different owner; validate the gate without promoting substitute evidence.

### B056-bridge-freeze-baseline-oracle-04: boundary-amount

Use exact full residual and then one supported currency unit beyond, or a missing amount for an amount-free operation. No partial mutation unless the contract explicitly defines it.

### B056-bridge-freeze-baseline-oracle-05: replay-conflict

Replay the same scoped identity and digest, then mutate its semantic digest. Ensure no additional mutation; mismatch does not overwrite original evidence.

### B056-bridge-freeze-baseline-oracle-06: cut-or-race

Arrange two inputs against the same authoritative version with both arrival orders and one stale read; inspect resulting revisions, not wall-clock order.

### B056-bridge-freeze-baseline-oracle-07: interrupted-outcome

Interrupt before durable write and after possible commit before delivery. Validate original-id lookup and no duplicate effects with either outcome.

### B056-bridge-freeze-baseline-oracle-08: historical-compatibility

Run against pinned legacy shape or imported legacy history, and show historical observations and keys are not rewritten to fit pilot invariants.

### B056-bridge-freeze-baseline-oracle-09: owner-effect-isolation

Verify Accounting fiscal close, Ledger journal, supplier balance, bank movement and stock change only with their own qualified evidence; a budget observation proves none of them.
