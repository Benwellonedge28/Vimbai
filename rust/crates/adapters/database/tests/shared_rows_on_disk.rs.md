# shared_rows_on_disk.rs design contract

**Contract:** TRUST7-026 · **Owner lane:** Database adapter · **Status:** Proposed · **Acceptance:** NotRun

**Source:** [Pinned Rust file](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/adapters/database/tests/shared_rows_on_disk.rs). Pinned path verified. Not a full source, call-site, profile, or runtime review.

## Owned behavior

Verify persisted codec and scoped identities after reopen, with truncated tail explicitly handled.

## Boundary and compatibility

The adapter enforces approved scoped persistence and conditional barriers. It cannot mint authority, decide accounting policy, or author a financial effect independently. Preserve existing exported meaning and accepted data during implementation. Check pinned behavior and consumer fixtures before altering any compatibility interface. Proposed outcome names are semantic labels, not new public Rust or wire types. Implement in Safe Rust with qualified dependency contracts; no claim about the current transitive dependency closure.

## Failure and recovery

PersistentRowDamaged cannot synthesize defaults or discard prior accepted records. Distinguish operation failure from unknown effect after handoff; when relevant, resolve exact original scoped intent and durable receipt without reissuing under a new identity.

## Acceptance fixture TRUST7-026-A1

Very large exact amount remains intact; corrupted tail reports qualified refusal/recovery only. Record build/profile, exact input revisions, result classification and independently observed owner effects. Keep this fixture NotRun until matching execution evidence is available.


## Shared rows on disk compatibility fixture

### Ownership

This file owns the pinned shared rows on disk test boundary and isolated readback evidence. Retain the existing compatibility behavior at pinned source line 80.

### Does not own

This file does not own live provider qualification, real business effects, cross-Book decisions, or authorization of a repository change.

### Invariants

A reopened disk-backed shared record preserves the original scoped identity and qualified evidence rather than rebuilding from a display label.

### Integration

~~~text
Pinned isolated fixture and the exact selected provider
   ↓
Shared rows on disk compatibility fixture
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

**Proposed; NotRun.** Write the pinned harmless fixture record, reopen its isolated store, then observe matching scope and exact object data still present at the expected cut.
