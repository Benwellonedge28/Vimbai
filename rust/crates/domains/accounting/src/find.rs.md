# find.rs design contract

**Contract:** TRUST7-045 · **Owner lane:** Accounting · **Status:** Proposed · **Acceptance:** NotRun

**Source:** [Pinned Rust file](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/accounting/src/find.rs). Pinned path verified. Not a full source, call-site, profile, or runtime review.

## Owned behavior

Search authorized scoped identities and stable exact cut; no silent latest fallback or foreign aggregation.

## Boundary and compatibility

Accounting owns interpretation and posting proposals. Reuse Common Money and Calculations contracts; no duplicate posting authority. Preserve existing exported meaning and accepted data during implementation. Check pinned behavior and consumer fixtures before altering any compatibility interface. Proposed outcome names are semantic labels, not new public Rust or wire types. Implement in Safe Rust with qualified dependency contracts; no claim about the current transitive dependency closure.

## Failure and recovery

AccountingQueryCutExpired leaves no page and no wider query. Distinguish operation failure from unknown effect after handoff; when relevant, resolve exact original scoped intent and durable receipt without reissuing under a new identity.

## Acceptance fixture TRUST7-045-A1

Expire continuation before next page and retain original cut semantics. Record build/profile, exact input revisions, result classification and independently observed owner effects. Keep this fixture NotRun until matching execution evidence is available.


## Search results are evidence pointers only

### Ownership

This file owns Scoped search projection.

### Does not own

This file does not own Certifying document acceptance, matches or posting.

### Invariants

Same reference can match distinct allowed documents. Present identities separately and require qualified source readback before making matching or commitment claims.

### Integration

~~~text
Scoped Book records
   ↓
Search results are evidence pointers only
   ↓
Authorized search users
~~~

### Scalability

Stable cursor across admissible sections.

### Determinism

Pin query scope and snapshot.

### Resource safety

No disclosure by reference across Books.

### Errors

ScopeDenied, IncompleteIndex.

### Serialization

Record kind, reference and source ID separately.

### Testing

**Proposed; NotRun.** Two USD30 records with same reference remain distinct; search does not select first as match.
