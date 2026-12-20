# bad_debts.rs design contract

**Batch 073 implementation handoff reconciliation.** Preserve current direct write-off and debtor/day compatibility path; bounded allowance utilization and incremental loss require a separately qualified pilot scope. See [operation contracts](../../../../../review/BATCH-073-OPERATION-INDEX.md) and [acceptance method](../../../../../review/BATCH-073-ACCEPTANCE-METHOD.md). Existing master requirements remain intact. No runtime verification performed.

**Contract:** TRUST7-034 · **Owner lane:** Accounting · **Status:** Proposed · **Acceptance:** NotRun

**Source:** [Pinned Rust file](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/accounting/src/bad_debts.rs). Pinned path verified. Not a full source, call-site, profile, or runtime review.

## Owned behavior

Propose exact eligible write-off from approved decision, prior receipts and outstanding revision; recovery remains new fact.

## Boundary and compatibility

Accounting owns interpretation and posting proposals. Reuse Common Money and Calculations contracts; no duplicate posting authority. Preserve existing exported meaning and accepted data during implementation. Check pinned behavior and consumer fixtures before altering any compatibility interface. Proposed outcome names are semantic labels, not new public Rust or wire types. Implement in Safe Rust with qualified dependency contracts; no claim about the current transitive dependency closure.

## Failure and recovery

WriteOffExceedsEligibleBalance blocks effect. Distinguish operation failure from unknown effect after handoff; when relevant, resolve exact original scoped intent and durable receipt without reissuing under a new identity.

## Acceptance fixture TRUST7-034-A1

Partial settlement after approval fences stale full write-off. Record build/profile, exact input revisions, result classification and independently observed owner effects. Keep this fixture NotRun until matching execution evidence is available.


## Write-off is not a sale reversal

### Ownership

This file owns Approved scoped AR write-off.

### Does not own

This file does not own Editing sales or moving cash.

### Invariants

Retain underlying sale and debt lineage. Resolve original qualified write-off receipt after uncertain outcome, not another adjustment.

### Integration

~~~text
Qualified debt and approval
   ↓
Write-off is not a sale reversal
   ↓
AR and Ledger
~~~

### Scalability

Page source debt IDs.

### Determinism

Pin exact eligible balance and period.

### Resource safety

No silent deletion.

### Errors

OutcomeUnknown, DebtUnqualified.

### Serialization

Original debt and corrective receipt.

### Testing

**Proposed; NotRun.** Loss of response must not duplicate USD30 write-off or modify sale.
