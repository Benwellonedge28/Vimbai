# sensitivity_analysis.rs design contract

**Contract:** TRUST8-056 · **Owner lane:** Budgeting · **Status:** Proposed · **Acceptance:** NotRun

**Source:** [Pinned Rust file](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/budgeting/src/sensitivity_analysis.rs). Pinned path verified. Not a full source, call-site, profile, or runtime review.

## Owned behavior

Change one named assumption, pin baseline and all other inputs and record exact delta.

## Boundary and compatibility

Budgeting owns plan and forecast revisions, not actual results or ledger posting. Preserve existing exported meaning and accepted data during implementation. Check pinned behavior and consumer fixtures before altering any compatibility interface. Proposed outcome names are semantic labels, not new public Rust or wire types. Implement in Safe Rust with qualified dependency contracts; no claim about the current transitive dependency closure.

## Failure and recovery

SensitivityInputsDrift prevents single-variable claim. Distinguish operation failure from unknown effect after handoff; when relevant, resolve exact original scoped intent and durable receipt without reissuing under a new identity.

## Acceptance fixture TRUST8-056-A1

Rate moves by 2 at exact quantity 3, delta 6; multiple changed inputs invalidate claim. Record build/profile, exact input revisions, result classification and independently observed owner effects. Keep this fixture NotRun until matching execution evidence is available.


## Reconciled implementation contract: Sensitivity coefficient provenance

### Ownership

This file owns Sensitivity coefficient provenance as an exact, scoped administrative record.

### Does not own

This file does not own Ledger posting, external actions, ownership change or live authority.

### Invariants

The legacy adapter chooses sensitivity from substrings in the display name; qualified sensitivity requires a typed variable and explicitly versioned coefficient, and renaming preserves variable identity.

### Integration

~~~text
Budgeting owner evidence
   ↓
Sensitivity coefficient provenance
   ↓
Sensitivity coefficient provenance consumer with a pinned Book scope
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

**Proposed; NotRun.** Base USD100, revenue-labelled variable and 10% step gives USD106 in the legacy profit estimate. Rename the same qualified variable: no effect; remove its coefficient: unresolved rather than adopting the display-name fallback.
