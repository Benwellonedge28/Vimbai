# zero_based_budget.rs design contract

**Contract:** TRUST8-057 · **Owner lane:** Budgeting · **Status:** Proposed · **Acceptance:** NotRun

**Source:** [Pinned Rust file](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/budgeting/src/zero_based_budget.rs). Pinned path verified. Not a full source, call-site, profile, or runtime review.

## Owned behavior

Start new plan with no implicit carry-forward and require rationale and approval for each adoption.

## Boundary and compatibility

Budgeting owns plan and forecast revisions, not actual results or ledger posting. Preserve existing exported meaning and accepted data during implementation. Check pinned behavior and consumer fixtures before altering any compatibility interface. Proposed outcome names are semantic labels, not new public Rust or wire types. Implement in Safe Rust with qualified dependency contracts; no claim about the current transitive dependency closure.

## Failure and recovery

BudgetJustificationMissing prevents adoption. Distinguish operation failure from unknown effect after handoff; when relevant, resolve exact original scoped intent and durable receipt without reissuing under a new identity.

## Acceptance fixture TRUST8-057-A1

Prior-year 100 remains historic; unproposed current line has no authorized amount. Record build/profile, exact input revisions, result classification and independently observed owner effects. Keep this fixture NotRun until matching execution evidence is available.


## Reconciled implementation contract: Versioned zero-based package contents

### Ownership

This file owns Versioned zero-based package contents as an exact, scoped administrative record.

### Does not own

This file does not own Ledger posting, external actions, ownership change or live authority.

### Invariants

Adding an item recomputes totals from the package items. The qualified package must separate draft successor and prior reviewed revision, and use source identity to suppress a replay.

### Integration

~~~text
Budgeting owner evidence
   ↓
Versioned zero-based package contents
   ↓
Versioned zero-based package contents consumer with a pinned Book scope
~~~

### Scalability

Admit bounded source rows and exact-unit work before processing; keep explicit incomplete coverage

### Determinism

Pin scope, policy version and source ordering; original source IDs survive replay

### Resource safety

Use checked arithmetic and cancellation without partial qualified publication

### Errors

Missing or mismatched evidence yields a typed unresolved state without downstream business effects

### Serialization

Version amount, currency, unit, snapshot and provenance separately from compatibility presentation

### Testing

**Proposed; NotRun.** Approved package revision 1 has USD30. Add a USD20 item to draft revision 2 and retry using original ID. New draft total stays USD50; old approved revision remains USD30 and does not approve its successor.
