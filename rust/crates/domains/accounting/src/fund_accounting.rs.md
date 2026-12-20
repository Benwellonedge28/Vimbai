# fund_accounting.rs design contract

**Batch 065 implementation handoff reconciliation.** Existing fund records and transfers retain their legacy semantics; the proposed restricted-capacity calculation requires independent basis and authority. See [operation contracts](../../../../../review/BATCH-065-OPERATION-INDEX.md) and [acceptance method](../../../../../review/BATCH-065-ACCEPTANCE-METHOD.md). Existing master requirements remain intact. No runtime verification performed.

**Contract:** TRUST7-046 · **Owner lane:** Accounting · **Status:** Proposed · **Acceptance:** NotRun

**Source:** [Pinned Rust file](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/accounting/src/fund_accounting.rs). Pinned path verified. Not a full source, call-site, profile, or runtime review.

## Owned behavior

Bind fund, restriction, exact amount and source evidence; distinguish transfers from newly recognized resources.

## Boundary and compatibility

Accounting owns interpretation and posting proposals. Reuse Common Money and Calculations contracts; no duplicate posting authority. Preserve existing exported meaning and accepted data during implementation. Check pinned behavior and consumer fixtures before altering any compatibility interface. Proposed outcome names are semantic labels, not new public Rust or wire types. Implement in Safe Rust with qualified dependency contracts; no claim about the current transitive dependency closure.

## Failure and recovery

FundRestrictionViolation refuses reclassification. Distinguish operation failure from unknown effect after handoff; when relevant, resolve exact original scoped intent and durable receipt without reissuing under a new identity.

## Acceptance fixture TRUST7-046-A1

Restricted to unrestricted transfer requires independent release approval. Record build/profile, exact input revisions, result classification and independently observed owner effects. Keep this fixture NotRun until matching execution evidence is available.


## Fund projection does not create spendable funds

### Ownership

This file owns Exact restricted-fund presentation.

### Does not own

This file does not own Holding, transferring or assigning funds.

### Invariants

Compute admitted scope only. Unassigned amount is a distinct projection and restriction remains separate from balance.

### Integration

~~~text
Fund transactions plus approved coverage
   ↓
Fund projection does not create spendable funds
   ↓
Fund reports
~~~

### Scalability

Page source transactions by fund and cut.

### Determinism

Pin attribution and status filters.

### Resource safety

No virtual income for missing evidence.

### Errors

UnassignedFunding, CoverageIncomplete.

### Serialization

Source and exact totals with restriction references.

### Testing

**Proposed; NotRun.** Of USD100, USD80 evidenced and USD20 unassigned; never publish USD20 as applied.
