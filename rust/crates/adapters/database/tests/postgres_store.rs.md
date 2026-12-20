# postgres_store.rs design contract

**Contract:** TRUST7-025 · **Owner lane:** Database adapter · **Status:** Proposed · **Acceptance:** NotRun

**Source:** [Pinned Rust file](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/adapters/database/tests/postgres_store.rs). Pinned path verified. Not a full source, call-site, profile, or runtime review.

## Owned behavior

Use explicit isolated real database for rollback, scope and commit uncertainty proof.

## Boundary and compatibility

The adapter enforces approved scoped persistence and conditional barriers. It cannot mint authority, decide accounting policy, or author a financial effect independently. Preserve existing exported meaning and accepted data during implementation. Check pinned behavior and consumer fixtures before altering any compatibility interface. Proposed outcome names are semantic labels, not new public Rust or wire types. Implement in Safe Rust with qualified dependency contracts; no claim about the current transitive dependency closure.

## Failure and recovery

PostgresNotRun when unavailable or unqualified. Distinguish operation failure from unknown effect after handoff; when relevant, resolve exact original scoped intent and durable receipt without reissuing under a new identity.

## Acceptance fixture TRUST7-025-A1

Lose connection after commit and resolve atomic effect plus original receipt. Record build/profile, exact input revisions, result classification and independently observed owner effects. Keep this fixture NotRun until matching execution evidence is available.


## Postgres store compatibility fixture

### Ownership

This file owns the pinned postgres store test boundary and isolated readback evidence. Retain the existing compatibility behavior at pinned source line 148.

### Does not own

This file does not own live provider qualification, real business effects, cross-Book decisions, or authorization of a repository change.

### Invariants

Exact owner-scoped decimal representation survives the PostgreSQL adapter without covert float conversion; missing fixture availability is not a passing result.

### Integration

~~~text
Pinned isolated fixture and the exact selected provider
   ↓
Postgres store compatibility fixture
   ↓
Independent test report and expected original owner observations
~~~

### Scalability

Use configured synthetic workload and preserve incomplete results; no domain limit is inferred from test fixture size.

### Determinism

Freeze scoped IDs, backend edition, input record cut and exact owner expectations; isolate each run.

### Resource safety

Use safe Rust, disposable fixtures and bounded provider work; stop or teardown without touching live services.

### Errors

Report unavailable prerequisite, unresolved evidence, failed assertion and successful observed equality separately.

### Serialization

Retain fixture edition, selected provider, owner scope, expected and observed state and explicit test disposition without changing existing wire formats.

### Testing

**Proposed; NotRun.** Round-trip the pinned 39-digit amount on isolated PostgreSQL and compare exact original representation. If the isolated provider is unavailable record NotRun, not a qualified result.
