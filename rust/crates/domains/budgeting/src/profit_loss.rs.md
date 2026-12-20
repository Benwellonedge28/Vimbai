# profit_loss.rs design contract

**Contract:** TRUST8-054 · **Owner lane:** Budgeting · **Status:** Proposed · **Acceptance:** NotRun

**Source:** [Pinned Rust file](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/budgeting/src/profit_loss.rs). Pinned path verified. Not a full source, call-site, profile, or runtime review.

## Owned behavior

Model exact forecast income and costs at aligned scope without labelling outcomes actual.

## Boundary and compatibility

Budgeting owns plan and forecast revisions, not actual results or ledger posting. Preserve existing exported meaning and accepted data during implementation. Check pinned behavior and consumer fixtures before altering any compatibility interface. Proposed outcome names are semantic labels, not new public Rust or wire types. Implement in Safe Rust with qualified dependency contracts; no claim about the current transitive dependency closure.

## Failure and recovery

BudgetPeriodBasisMismatch precludes comparability. Distinguish operation failure from unknown effect after handoff; when relevant, resolve exact original scoped intent and durable receipt without reissuing under a new identity.

## Acceptance fixture TRUST8-054-A1

Modeled 100 less 30 gives 70 and no ledger change. Record build/profile, exact input revisions, result classification and independently observed owner effects. Keep this fixture NotRun until matching execution evidence is available.


## Reconciled implementation contract: Projected profit baseline comparison

### Ownership

This file owns Projected profit baseline comparison as an exact, scoped administrative record.

### Does not own

This file does not own Ledger posting, external actions, ownership change or live authority.

### Invariants

Legacy net income comparison uses absolute prior income and emits display zero for a zero denominator; qualified projection preserves signed exact difference, typed missing and undefined denominator separately.

### Integration

~~~text
Budgeting owner evidence
   ↓
Projected profit baseline comparison
   ↓
Projected profit baseline comparison consumer with a pinned Book scope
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

**Proposed; NotRun.** Prior −USD50, current USD10 yields +USD60 and +120% on an absolute denominator. Prior exact zero yields +USD10 and undefined percentage, while missing prior gives unresolved comparison.
