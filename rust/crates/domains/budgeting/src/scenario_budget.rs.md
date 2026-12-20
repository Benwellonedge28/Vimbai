# scenario_budget.rs design contract

**Contract:** TRUST8-055 · **Owner lane:** Budgeting · **Status:** Proposed · **Acceptance:** NotRun

**Source:** [Pinned Rust file](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/budgeting/src/scenario_budget.rs). Pinned path verified. Not a full source, call-site, profile, or runtime review.

## Owned behavior

Pin parent plan, scenario ID, assumption revision and scope before publishing derived forecast.

## Boundary and compatibility

Budgeting owns plan and forecast revisions, not actual results or ledger posting. Preserve existing exported meaning and accepted data during implementation. Check pinned behavior and consumer fixtures before altering any compatibility interface. Proposed outcome names are semantic labels, not new public Rust or wire types. Implement in Safe Rust with qualified dependency contracts; no claim about the current transitive dependency closure.

## Failure and recovery

ScenarioParentStale retains prior baseline. Distinguish operation failure from unknown effect after handoff; when relevant, resolve exact original scoped intent and durable receipt without reissuing under a new identity.

## Acceptance fixture TRUST8-055-A1

Moving price in scenario A leaves base plan and scenario B unchanged. Record build/profile, exact input revisions, result classification and independently observed owner effects. Keep this fixture NotRun until matching execution evidence is available.


## Reconciled implementation contract: Legacy scenario expense multipliers and qualified projection

### Ownership

This file owns Worst/likely/best projections for one Book and scenario edition using explicit revenue and expense assumptions.

### Does not own

This file does not own Actual financial statements, approval, release or accounting postings.

### Invariants

Pinned analyze_scenarios uses expense factors 0.9 and 1.1 independent of requested revenue multipliers. Preserve legacy presentation, but do not silently carry those defaults to the evidence-qualified result.

### Integration

~~~text
Budgeting assumptions and exact Money inputs
   ↓
Legacy scenario expense multipliers and qualified projection
   ↓
Versioned scenario report reader
~~~

### Scalability

Bound number of compared scenarios and decimal costs at admission

### Determinism

Freeze input edition, labels and rounding; compare only equal basis/currency

### Resource safety

Missing or invalid factor fails the qualified scenario without publishing a partial edition

### Errors

MissingAssumption, IncompatibleBasis, or ResourceLimit; no changes to booked amounts

### Serialization

Store exact factors and scenario basis as versioned data separate from legacy risk label

### Testing

**Proposed; NotRun.** USD100 revenue and USD60 expenses, revenue factors 0.8 and 1.2 give projected legacy profits USD26, USD40, USD54 across worst/likely/best; a missing expense factor in a qualified request leaves that projection unresolved.
