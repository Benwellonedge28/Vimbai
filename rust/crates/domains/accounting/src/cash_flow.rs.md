# cash_flow.rs design contract

**Contract:** TRUST7-036 · **Owner lane:** Accounting · **Status:** Proposed · **Acceptance:** NotRun

**Source:** [Pinned Rust file](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/accounting/src/cash_flow.rs). Pinned path verified. Not a full source, call-site, profile, or runtime review.

## Owned behavior

Classify verified cash/cash-equivalent movements under qualified method; reconcile opening plus exact movement to closing.

## Boundary and compatibility

Accounting owns interpretation and posting proposals. Reuse Common Money and Calculations contracts; no duplicate posting authority. Preserve existing exported meaning and accepted data during implementation. Check pinned behavior and consumer fixtures before altering any compatibility interface. Proposed outcome names are semantic labels, not new public Rust or wire types. Implement in Safe Rust with qualified dependency contracts; no claim about the current transitive dependency closure.

## Failure and recovery

CashFlowReconciliationFailed preserves unresolved residual. Distinguish operation failure from unknown effect after handoff; when relevant, resolve exact original scoped intent and durable receipt without reissuing under a new identity.

## Acceptance fixture TRUST7-036-A1

Noncash exchange changes no cash movement. Missing closing amount blocks report. Record build/profile, exact input revisions, result classification and independently observed owner effects. Keep this fixture NotRun until matching execution evidence is available.


## Preserve immutable cash-flow statement revisions

### Ownership

This file owns Typed exact statement projection.

### Does not own

This file does not own Creating external cash movement.

### Invariants

Generated section totals come from exact admitted amounts; new correction cannot overwrite earlier statement or supply an unproved balancing row.

### Integration

~~~text
Frozen covered cash evidence
   ↓
Preserve immutable cash-flow statement revisions
   ↓
Reporting and audit
~~~

### Scalability

Page exact movements by cut.

### Determinism

Pin opening and effective role.

### Resource safety

No synthetic reconciliation entry.

### Errors

CoverageIncomplete, UnclassifiedFlow.

### Serialization

Opening, exact sections and original refs.

### Testing

**Proposed; NotRun.** Retain USD20 unassigned when USD80 allocation of USD100 is evidenced.
