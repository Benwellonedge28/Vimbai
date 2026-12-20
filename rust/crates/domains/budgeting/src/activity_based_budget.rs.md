# activity_based_budget.rs design contract

**Contract:** TRUST8-051 · **Owner lane:** Budgeting · **Status:** Proposed · **Acceptance:** NotRun

**Source:** [Pinned Rust file](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/budgeting/src/activity_based_budget.rs). Pinned path verified. Not a full source, call-site, profile, or runtime review.

## Owned behavior

Bind activity units and approved rate edition to exact plan inputs and driver provenance.

## Boundary and compatibility

Budgeting owns plan and forecast revisions, not actual results or ledger posting. Preserve existing exported meaning and accepted data during implementation. Check pinned behavior and consumer fixtures before altering any compatibility interface. Proposed outcome names are semantic labels, not new public Rust or wire types. Implement in Safe Rust with qualified dependency contracts; no claim about the current transitive dependency closure.

## Failure and recovery

ActivityUnitMismatch withholds proposed result. Distinguish operation failure from unknown effect after handoff; when relevant, resolve exact original scoped intent and durable receipt without reissuing under a new identity.

## Acceptance fixture TRUST8-051-A1

10 hours at 3 per hour gives 30; item quantity cannot fill time driver. Record build/profile, exact input revisions, result classification and independently observed owner effects. Keep this fixture NotRun until matching execution evidence is available.


## Activity approval binds exact budget edition

### Ownership

This file owns approval evidence over immutable scoped basis.

### Does not own

This file does not own granting permissions, posting or editing Accounting.

### Invariants

Legacy approval matches ID then status. Qualified gate pins driver evidence, amount, dimension and exact edition. Changed amount/driver needs successor approval; old report and approval are never upgraded in place.

### Integration

~~~text
Approved basis and scoped reviewer proof
   ↓
Activity approval binds exact budget edition
   ↓
Budget readiness view
~~~

### Scalability

Page full immutable line manifest.

### Determinism

Pin edition and approval cut.

### Resource safety

Conditional publish before changing active pointer.

### Errors

BudgetRevisionChanged, DecisionScopeMismatch, BasisMissing.

### Serialization

Budget edition, driver set and separate approval status.

### Testing

**Proposed; NotRun.** R1 USD100 approval cannot qualify R2 USD101; original remains.
