# chart.rs design contract

**Contract:** TRUST7-038 · **Owner lane:** Accounting · **Status:** Proposed · **Acceptance:** NotRun

**Source:** [Pinned Rust file](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/accounting/src/chart.rs). Pinned path verified. Not a full source, call-site, profile, or runtime review.

## Owned behavior

Resolve stable chart/account identity and exact revision at stated effective date, preserving historical alias meaning.

## Boundary and compatibility

Accounting owns interpretation and posting proposals. Reuse Common Money and Calculations contracts; no duplicate posting authority. Preserve existing exported meaning and accepted data during implementation. Check pinned behavior and consumer fixtures before altering any compatibility interface. Proposed outcome names are semantic labels, not new public Rust or wire types. Implement in Safe Rust with qualified dependency contracts; no claim about the current transitive dependency closure.

## Failure and recovery

ChartAccountRevisionUnavailable prevents latest fallback. Distinguish operation failure from unknown effect after handoff; when relevant, resolve exact original scoped intent and durable receipt without reissuing under a new identity.

## Acceptance fixture TRUST7-038-A1

Account display code reused: old report resolves former stable ID or explicitly refuses. Record build/profile, exact input revisions, result classification and independently observed owner effects. Keep this fixture NotRun until matching execution evidence is available.


## Qualified opening chart receipt

### Ownership

This file owns Versioned standard seeds.

### Does not own

This file does not own Posting balances.

### Invariants

Preserve pre-existing customized account identities; equal account labels do not prove intended seed identity.

### Integration

~~~text
Book kind and exact catalogue revision
   ↓
Qualified opening chart receipt
   ↓
Ledger accounts and UI
~~~

### Scalability

Page qualified account set.

### Determinism

Pin stable chart identities.

### Resource safety

No overwrite of customized accounts.

### Errors

ChartConflict, CoverageIncomplete.

### Serialization

Account IDs and template revision.

### Testing

**Proposed; NotRun.** Same count with mismatched account IDs fails on configured backend.
