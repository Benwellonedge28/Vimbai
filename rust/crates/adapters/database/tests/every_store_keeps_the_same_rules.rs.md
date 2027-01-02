# every_store_keeps_the_same_rules.rs design contract

## As built, 2027-01-01

| Test | What it shows |
| --- | --- |
| `a_full_copy_is_taken_restored_and_compared` | Three records of every kind and two edges, each written twice, are taken from memory into SQLite and from SQLite into a file store, written out as text, read back, restored and compared by count, digest, record and edge |
| `a_full_copy_is_taken_restored_and_compared_between_sqlite_and_postgres` | The same from SQLite into PostgreSQL, from PostgreSQL into SQLite, and between two PostgreSQL schemas; needs `VIMBAI_TEST_POSTGRES` |
| `every_store_reads_every_record_and_keeps_people_apart`, `postgres_reads_every_record_and_keeps_people_apart` | Every record is read past the first page, and a person is never a ledger account |

The records carry amounts of 23 significant digits, quotes, a tab, letters outside ASCII and nested values, so a store that rounds, escapes
or reorders is caught.

**Contract:** TRUST7-023 · **Owner lane:** Database adapter · **Status:** Proposed · **Acceptance:** NotRun

**Source:** [Pinned Rust file](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/adapters/database/tests/every_store_keeps_the_same_rules.rs). Pinned path verified. Not a full source, call-site, profile, or runtime review.

## Owned behavior

Feed same scoped exact-Money, duplicate and stale vectors to equivalent named providers.

## Boundary and compatibility

The adapter enforces approved scoped persistence and conditional barriers. It cannot mint authority, decide accounting policy, or author a financial effect independently. Preserve existing exported meaning and accepted data during implementation. Check pinned behavior and consumer fixtures before altering any compatibility interface. Proposed outcome names are semantic labels, not new public Rust or wire types. Implement in Safe Rust with qualified dependency contracts; no claim about the current transitive dependency closure.

## Failure and recovery

BackendSemanticDrift fails suite; declared unsupported remains distinct. Distinguish operation failure from unknown effect after handoff; when relevant, resolve exact original scoped intent and durable receipt without reissuing under a new identity.

## Acceptance fixture TRUST7-023-A1

Live and mock share verified typed classification; mock does not qualify crash persistence. Record build/profile, exact input revisions, result classification and independently observed owner effects. Keep this fixture NotRun until matching execution evidence is available.


## Every store keeps the same rules compatibility fixture

### Ownership

This file owns the pinned every store keeps the same rules test boundary and isolated readback evidence. Retain the existing compatibility behavior at pinned source line 43.

### Does not own

This file does not own live provider qualification, real business effects, cross-Book decisions, or authorization of a repository change.

### Invariants

Portable conformance results are recorded per provider, configuration and exact fixture, without inferring pass for unavailable providers.

### Integration

~~~text
Pinned isolated fixture and the exact selected provider
   ↓
Every store keeps the same rules compatibility fixture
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

**Proposed; NotRun.** Run the pinned portable fixture on each available disposable backend; an unavailable PostgreSQL fixture retains NotRun separately from any passing SQLite observation.
