# scenario_analysis.rs design contract

## As built, 2026-12-27

This section describes the current code. Everything below it is the earlier design; where it says no Rust file exists, it is out of date.

Best, base and worst case from one set of figures.

| Rule | Where it is tested |
| --- | --- |
| A rate that is left out has the shipped value; one that cannot be read is refused | `a_rate_that_cannot_be_read_is_refused_and_not_taken_for_zero` |
| A stored projection that cannot be read is an error when scenarios are compared | Not tested in this file; `amount_on` itself is tested in the database part |
| Amounts are read and changed in the money the Book keeps now | No test of its own yet; tested in `rust/crates/platform/books/src/configuration/figures.rs` |

**Contract:** TRUST7-067 · **Owner lane:** Consumer-facing adapters and domains · **Status:** Proposed · **Acceptance:** NotRun

**Source:** [Pinned Rust file](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/budgeting/src/scenario_analysis.rs). Pinned path verified. Not a full source, call-site, profile, or runtime review.

## Owned behavior

Compare only aligned scope, period and valuation units; preserve exact deltas and methods.

## Boundary and compatibility

The named service owns its own evidence and orchestration only; no new payment custody, permission, or ledger authority. Preserve existing exported meaning and accepted data during implementation. Check pinned behavior and consumer fixtures before altering any compatibility interface. Proposed outcome names are semantic labels, not new public Rust or wire types. Implement in Safe Rust with qualified dependency contracts; no claim about the current transitive dependency closure.

## Failure and recovery

ScenarioBasisMismatch refuses implicit zero-padding. Distinguish operation failure from unknown effect after handoff; when relevant, resolve exact original scoped intent and durable receipt without reissuing under a new identity.

## Acceptance fixture TRUST7-067-A1

Six versus twelve months requires named alignment. Record build/profile, exact input revisions, result classification and independently observed owner effects. Keep this fixture NotRun until matching execution evidence is available.


## Reconciled implementation contract: Scenario assumption admission

### Ownership

This file owns Scenario assumption admission as an exact, scoped administrative record.

### Does not own

This file does not own Ledger posting, external actions, ownership change or live authority.

### Invariants

The legacy scenario adapter supplies shipped assumption rates if requests omit an assumption. Preserve that compatibility case as a labelled simulation only; keep qualified exact default values distinct from unknown or inherited defaults.

### Integration

~~~text
Budgeting owner evidence
   ↓
Scenario assumption admission
   ↓
Scenario assumption admission consumer with a pinned Book scope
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

**Proposed; NotRun.** Caller omits an expense assumption: legacy graph shows an illustrative result with shipped values; qualified comparison reports MissingAssumption and never treats the result as verified actual.
