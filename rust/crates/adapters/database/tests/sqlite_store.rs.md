# sqlite_store.rs design contract

**Contract:** TRUST7-027 · **Owner lane:** Database adapter · **Status:** Proposed · **Acceptance:** NotRun

**Source:** [Pinned Rust file](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/adapters/database/tests/sqlite_store.rs). Pinned path verified. Not a full source, call-site, profile, or runtime review.

## Owned behavior

Check real on-disk admitted transactional settings; controlled failure around coherent state/receipt publication.

## Boundary and compatibility

The adapter enforces approved scoped persistence and conditional barriers. It cannot mint authority, decide accounting policy, or author a financial effect independently. Preserve existing exported meaning and accepted data during implementation. Check pinned behavior and consumer fixtures before altering any compatibility interface. Proposed outcome names are semantic labels, not new public Rust or wire types. Implement in Safe Rust with qualified dependency contracts; no claim about the current transitive dependency closure.

## Failure and recovery

SQLiteDurabilityUnqualified cannot use in-memory substitute. Distinguish operation failure from unknown effect after handoff; when relevant, resolve exact original scoped intent and durable receipt without reissuing under a new identity.

## Acceptance fixture TRUST7-027-A1

Reopen after crash and observe old or coherent new pair, never half state. Record build/profile, exact input revisions, result classification and independently observed owner effects. Keep this fixture NotRun until matching execution evidence is available.


## Sqlite store compatibility fixture

### Ownership

This file owns the pinned sqlite store test boundary and isolated readback evidence. Retain the existing compatibility behavior at pinned source line 194.

### Does not own

This file does not own live provider qualification, real business effects, cross-Book decisions, or authorization of a repository change.

### Invariants

Schema lifecycle checkpoints preserve scoped fixture data separately from migration status and must remain observable after reapplication.

### Integration

~~~text
Pinned isolated fixture and the exact selected provider
   ↓
Sqlite store compatibility fixture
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

**Proposed; NotRun.** Apply, roll back and re-apply the pinned disposable schema migration; independently read the same Book's fixture and record full exact data, stage order and unexpected effects.
