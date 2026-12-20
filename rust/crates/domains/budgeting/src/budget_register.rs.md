# budget_register.rs design contract

**Contract:** TRUST7-064 · **Owner lane:** Consumer-facing adapters and domains · **Status:** Proposed · **Acceptance:** NotRun

**Source:** [Pinned Rust file](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/budgeting/src/budget_register.rs). Pinned path verified. Not a full source, call-site, profile, or runtime review.

## Owned behavior

Maintain scoped revisioned plan identity and exact approvals, not live balance ownership.

## Boundary and compatibility

The named service owns its own evidence and orchestration only; no new payment custody, permission, or ledger authority. Preserve existing exported meaning and accepted data during implementation. Check pinned behavior and consumer fixtures before altering any compatibility interface. Proposed outcome names are semantic labels, not new public Rust or wire types. Implement in Safe Rust with qualified dependency contracts; no claim about the current transitive dependency closure.

## Failure and recovery

BudgetRevisionConflict retains prior state. Distinguish operation failure from unknown effect after handoff; when relevant, resolve exact original scoped intent and durable receipt without reissuing under a new identity.

## Acceptance fixture TRUST7-064-A1

One of two competing amendments wins at same predecessor. Record build/profile, exact input revisions, result classification and independently observed owner effects. Keep this fixture NotRun until matching execution evidence is available.


## Budget variance preserves department lines and explicit zero

### Ownership

This file owns dimensional budget line identity and variance.

### Does not own

This file does not own recognizing actuals or editing Accounting reports.

### Invariants

Legacy map keys actuals by account and missing can become zero. Qualified lines separate stable department, account, Book, currency, period and edition. Actual counts once under qualified allocation; measured zero and unknown actual are distinct.

### Integration

~~~text
Approved budget and measured actual snapshot
   ↓
Budget variance preserves department lines and explicit zero
   ↓
Variance review
~~~

### Scalability

Page complete evidence without account-only dedupe.

### Determinism

Pin original line/department and actual cut.

### Resource safety

Use exact Money, never fill protected absent actual.

### Errors

CoverageUnknown, DimensionMismatch, DuplicateAllocation.

### Serialization

Plan/line/account/department IDs plus amount and qualification.

### Testing

**Proposed; NotRun.** Two departments share account 4000, keep distinct actual and explicit zero plan after update.
