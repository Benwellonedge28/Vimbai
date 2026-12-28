# fake.rs design contract

## As built, 2026-12-27

This section describes the current code. Everything below it is the earlier design; where it says no Rust file exists, it is out of date.

The stores used in tests only.

| Rule | Where it is tested |
| --- | --- |
| A read with children stops at its limit, as the real stores do | `a_read_with_children_stops_at_its_limit_as_the_real_stores_do` |
| The scripted fake answers the question whether a Book changed its money with nothing, and does not count it | The tests that use it |

**Contract:** TRUST6-008 · **Owner lane:** Database adapter · **Status:** Proposed · **Acceptance:** NotRun

**Source:** [Pinned Rust file](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/adapters/database/src/fake.rs). Pinned path verified. Not a full source, call-site, profile, or runtime review.

## Owned behavior

Represent test-only semantics with explicit deterministic fault outcomes and declared limitations.

## Boundary and compatibility

The adapter enforces approved scoped persistence and conditional barriers. It cannot mint authority, decide accounting policy, or author a financial effect independently. Preserve existing exported meaning and accepted data during implementation. Check pinned behavior and consumer fixtures before altering any compatibility interface. Proposed outcome names are semantic labels, not new public Rust or wire types. Implement in Safe Rust with qualified dependency contracts; no claim about the current transitive dependency closure.

## Failure and recovery

TestBackendCannotQualifyProduction cannot certify durability. Distinguish operation failure from unknown effect after handoff; when relevant, resolve exact original scoped intent and durable receipt without reissuing under a new identity.

## Acceptance fixture TRUST6-008-A1

Injected exception covered by mock proves classification only, no portable durability claim. Record build/profile, exact input revisions, result classification and independently observed owner effects. Keep this fixture NotRun until matching execution evidence is available.


## Inert provider receipt-failure fixture evidence

### Ownership

This file owns deterministic simulated outcomes and provenance of test evidence.

### Does not own

This file does not own qualifying real provider durability or handling production records.

### Invariants

Legacy FakeGraph queues statements and fixture rows. New synthetic fault scenarios must explicitly model the transition before/after durable effect and retain fixture-only provenance. A replay test demonstrates logical behavior under its model, not filesystem, SQLite or PostgreSQL guarantees.

### Integration

~~~text
Synthetic operation and configured failure phase
   ↓
Inert provider receipt-failure fixture evidence
   ↓
Provider contract tests and test reports
~~~

### Scalability

Bound fixture scripts and fail explicitly on exhaustion so an empty fallback cannot accidentally pass.

### Determinism

Freeze inputs, fault phase and operation IDs; scripted order must reproduce one application.

### Resource safety

Use inert stores only, no real connections or business writes.

### Errors

FixtureScriptExhausted, UnexpectedEffectCount, ProviderQualificationNotRun.

### Serialization

Fixture version, scripted phase, observed logical effect count and simulated receipt status.

### Testing

**Proposed; NotRun.** Simulated commit then lost reply resolves original effect once; provider qualification remains NotRun even if fake test passes.

---

## Reconciled contract: rust/crates/adapters/database/src/fake.rs — implementation contract

> Merged unchanged from the former design overlay. The source has changed since it was written, so check its statements about existing behaviour against the code first. Its requirements add to those above. If the two disagree, a binding ADR decides; without one, record the conflict before implementing.

## rust/crates/adapters/database/src/fake.rs — implementation contract

Commit `0801fdb6807c99f985a6a8ace878cf9de42345c6`, blob `f66f3963d44f4e3fdfce6409f22bacf095ebd709`. Review: complete source. D2 candidate; proposed interfaces, unclaimed local draft.

### Authority and observed defects
FakeGraph repeats last script, reports edge support while discarding edges. MemoryGraph holds nodes and edges under separate locks; snapshot can mix revisions, restore silently drops malformed rows, parent creation releases node lock before adding edges, and edge traversal and creation acquire locks in opposite order. Index-based mutations release and reacquire locks, risking stale indexes. Child collection matches any field equal to parent ID, without explicit edge or Book validation. Delete leaves edges. Listing does not implement its claimed ordering consistently. FileGraph depends on this implementation; do not treat it as test-only until that consumer migrates.

### Proposed interfaces and algorithm
`ExpectedOperation { operation, scope, arguments_digest, outcome }`; `StrictScript::execute(op) -> Result<Outcome, SimulationError>` consumes exactly one matching expectation; unexpected operation fails, finish rejects unused expectations. Explicit repeat only by test declaration. Redact captured secrets. `MemoryState` holds revision, scoped record map, edge map, receipts and audit outbox under one synchronization authority. `apply(plan: AuthorizedMutation, expected_revision) -> Result<CommitReceipt, StoreError>` validates all identities, membership revision, parent/child edges, exact financial constraints and resource budget before publishing candidate state. Use immutable snapshots or one lock for entire state; never retain vector offsets across unlock. Delete follows schema-defined restrict/cascade policy atomically. Snapshot captures one revision; restore validates every row and edge before replacing state, returns Result, no filtering malformed data. Reads use composite deployment/Book/kind/id keys and actual edges; sort by declared stable key and cursor. Do not claim durability or transaction capability beyond tested semantics. FileGraph must persist candidate before publishing or migrate to SQLite. Graph lib owns authorization and transaction types; no independent security authority here.

### Security, resilience and testing
Inject clock, entropy and deterministic fault schedule. Failure points before validation, before publication, after publication before response; receipt lookup distinguishes ambiguous outcomes. Resource budgets govern snapshots, records, scripts and operations, no arbitrary total business ceiling. Safe Rust, checked indexing, lock poison becomes typed unavailable error. Compare same semantic test vectors against SQLite/Postgres; scripted success alone cannot certify real persistence. Offline operation independent of network.

### Acceptance criteria
1. Unexpected script operation fails.
2. Unconsumed expectations fail completion.
3. Unsupported edge operation cannot report success.
4. Snapshot nodes and edges share revision.
5. Invalid restore leaves prior state unchanged.
6. Concurrent delete/update cannot use stale indexes.
7. Parent and children publish atomically.
8. Cross-Book child references fail.
9. Deletion cannot leave dangling edges.
10. Concurrent traversal and creation terminate without lock inversion.
11. Pagination matches declared ordering.
12. Failure injection and backend differential tests distinguish simulation from durability.
