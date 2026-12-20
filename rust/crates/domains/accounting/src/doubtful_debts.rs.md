# doubtful_debts.rs design contract

**Batch 073 implementation handoff reconciliation.** Change only the eligible posted allowance delta; distinguish an estimate from applied policy and gross receivable. See [operation contracts](../../../../../review/BATCH-073-OPERATION-INDEX.md) and [acceptance method](../../../../../review/BATCH-073-ACCEPTANCE-METHOD.md). Existing master requirements remain intact. No runtime verification performed.

**Contract:** TRUST7-042 · **Owner lane:** Accounting · **Status:** Proposed · **Acceptance:** NotRun

**Source:** [Pinned Rust file](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/accounting/src/doubtful_debts.rs). Pinned path verified. Not a full source, call-site, profile, or runtime review.

## Owned behavior

Bind allowance estimate to pinned exposures and qualified method; write-offs and later adjustment remain separate.

## Boundary and compatibility

Accounting owns interpretation and posting proposals. Reuse Common Money and Calculations contracts; no duplicate posting authority. Preserve existing exported meaning and accepted data during implementation. Check pinned behavior and consumer fixtures before altering any compatibility interface. Proposed outcome names are semantic labels, not new public Rust or wire types. Implement in Safe Rust with qualified dependency contracts; no claim about the current transitive dependency closure.

## Failure and recovery

AllowancePopulationIncomplete leaves output provisional. Distinguish operation failure from unknown effect after handoff; when relevant, resolve exact original scoped intent and durable receipt without reissuing under a new identity.

## Acceptance fixture TRUST7-042-A1

Required exposure band missing: no qualified final allowance. Record build/profile, exact input revisions, result classification and independently observed owner effects. Keep this fixture NotRun until matching execution evidence is available.


## Provision adjusts allowance, not debtor liability

### Ownership

This file owns Evidence-bound allowance intent.

### Does not own

This file does not own Write-off or collection.

### Invariants

Only approved difference from standing allowance is eligible; prior amount and new valuation must use same scope and cut.

### Integration

~~~text
Qualified prior allowance and estimate
   ↓
Provision adjusts allowance, not debtor liability
   ↓
Ledger and reporting
~~~

### Scalability

Page allowance history.

### Determinism

Pin current expected revision.

### Resource safety

No debt mutation.

### Errors

StaleAllowance, OutcomeUnknown.

### Serialization

Old and proposed allowance and receipt IDs.

### Testing

**Proposed; NotRun.** Lost USD30 adjustment reply must not apply change twice or reduce customer balance.
