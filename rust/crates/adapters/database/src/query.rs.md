# query.rs design contract

**Contract:** TRUST6-017 · **Owner lane:** Database adapter · **Status:** Proposed · **Acceptance:** NotRun

**Source:** [Pinned Rust file](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/adapters/database/src/query.rs). Pinned path verified. Not a full source, call-site, profile, or runtime review.

## Owned behavior

Bind typed query parameters, approved scoped predicates and stable order; classify terminal result separately from transport.

## Boundary and compatibility

The adapter enforces approved scoped persistence and conditional barriers. It cannot mint authority, decide accounting policy, or author a financial effect independently. Preserve existing exported meaning and accepted data during implementation. Check pinned behavior and consumer fixtures before altering any compatibility interface. Proposed outcome names are semantic labels, not new public Rust or wire types. Implement in Safe Rust with qualified dependency contracts; no claim about the current transitive dependency closure.

## Failure and recovery

QueryProfileUnsupported refuses broad fallback. Distinguish operation failure from unknown effect after handoff; when relevant, resolve exact original scoped intent and durable receipt without reissuing under a new identity.

## Acceptance fixture TRUST6-017-A1

Two colliding tenant object IDs filtered to authorized tenant only. Record build/profile, exact input revisions, result classification and independently observed owner effects. Keep this fixture NotRun until matching execution evidence is available.


## Request page budgets versus dataset coverage

### Ownership

This file owns transport pagination request normalization and explicit bounded behavior.

### Does not own

This file does not own claiming a complete durable dataset or choosing a user's business quota.

### Invariants

Legacy query_page applies caller fallback and maximum. Qualified readers communicate actual applied budget, returned count and continuation independent of requested limit; never infer completeness from fewer rows if provider reports incomplete coverage. Invalid query fields should be classified before evaluating provider results.

### Integration

~~~text
Query request and scoped resource policy
   ↓
Request page budgets versus dataset coverage
   ↓
Adapter paging contract and read clients
~~~

### Scalability

Cap per-request work while allowing arbitrary total qualifying records over multiple scoped pages.

### Determinism

Pin applied budget policy revision to reported response metadata; use query identity and stable order to resume.

### Resource safety

Reject unsupported limits and avoid silent unlimited scans or cross-scope result leaks.

### Errors

InvalidPageBudget, PageBudgetExhausted, CoverageUnknown.

### Serialization

Effective page budget, returned count, terminal coverage reason and opaque continuation.

### Testing

**Proposed; NotRun.** At quota eight a nine-row result yields continuation and incomplete state; it cannot claim an eight-row dataset.
