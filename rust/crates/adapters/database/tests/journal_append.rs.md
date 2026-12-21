# journal_append.rs design contract

**Contract:** TRUST7-024 · **Owner lane:** Database adapter · **Status:** Proposed · **Acceptance:** NotRun

**Source:** [Pinned Rust file](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/adapters/database/tests/journal_append.rs). Pinned path verified. Not a full source, call-site, profile, or runtime review.

## Owned behavior

Assert append-only semantics, current fence and exact replay under faults.

## Boundary and compatibility

The adapter enforces approved scoped persistence and conditional barriers. It cannot mint authority, decide accounting policy, or author a financial effect independently. Preserve existing exported meaning and accepted data during implementation. Check pinned behavior and consumer fixtures before altering any compatibility interface. Proposed outcome names are semantic labels, not new public Rust or wire types. Implement in Safe Rust with qualified dependency contracts; no claim about the current transitive dependency closure.

## Failure and recovery

JournalImmutabilityFailure on historical mutation or corrupt duplicate. Distinguish operation failure from unknown effect after handoff; when relevant, resolve exact original scoped intent and durable receipt without reissuing under a new identity.

## Acceptance fixture TRUST7-024-A1

Interrupt after commit, resolve once and reject same original key with changed digest. Record build/profile, exact input revisions, result classification and independently observed owner effects. Keep this fixture NotRun until matching execution evidence is available.


## Journal append compatibility fixture

### Ownership

This file owns the pinned journal append test boundary and isolated readback evidence. Retain the existing compatibility behavior at pinned source line 107.

### Does not own

This file does not own live provider qualification, real business effects, cross-Book decisions, or authorization of a repository change.

### Invariants

One original scoped posting identity maps to one independently observed journal result, and similar data with a distinct valid identity is not a replay.

### Integration

~~~text
Pinned isolated fixture and the exact selected provider
   ↓
Journal append compatibility fixture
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

**Proposed; NotRun.** In each available disposable backend, exercise same operation twice and read exact stored result once; count matched journal identity and preserve separate stale or conflict outcome.
