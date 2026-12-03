# rust/crates/adapters/database/src/fake.rs — implementation contract

Commit `0801fdb6807c99f985a6a8ace878cf9de42345c6`, blob `f66f3963d44f4e3fdfce6409f22bacf095ebd709`. Review: complete source. D2 candidate; proposed interfaces, unclaimed local draft.

## Authority and observed defects
FakeGraph repeats last script, reports edge support while discarding edges. MemoryGraph holds nodes and edges under separate locks; snapshot can mix revisions, restore silently drops malformed rows, parent creation releases node lock before adding edges, and edge traversal and creation acquire locks in opposite order. Index-based mutations release and reacquire locks, risking stale indexes. Child collection matches any field equal to parent ID, without explicit edge or Book validation. Delete leaves edges. Listing does not implement its claimed ordering consistently. FileGraph depends on this implementation; do not treat it as test-only until that consumer migrates.

## Proposed interfaces and algorithm
`ExpectedOperation { operation, scope, arguments_digest, outcome }`; `StrictScript::execute(op) -> Result<Outcome, SimulationError>` consumes exactly one matching expectation; unexpected operation fails, finish rejects unused expectations. Explicit repeat only by test declaration. Redact captured secrets. `MemoryState` holds revision, scoped record map, edge map, receipts and audit outbox under one synchronization authority. `apply(plan: AuthorizedMutation, expected_revision) -> Result<CommitReceipt, StoreError>` validates all identities, membership revision, parent/child edges, exact financial constraints and resource budget before publishing candidate state. Use immutable snapshots or one lock for entire state; never retain vector offsets across unlock. Delete follows schema-defined restrict/cascade policy atomically. Snapshot captures one revision; restore validates every row and edge before replacing state, returns Result, no filtering malformed data. Reads use composite deployment/Book/kind/id keys and actual edges; sort by declared stable key and cursor. Do not claim durability or transaction capability beyond tested semantics. FileGraph must persist candidate before publishing or migrate to SQLite. Graph lib owns authorization and transaction types; no independent security authority here.

## Security, resilience and testing
Inject clock, entropy and deterministic fault schedule. Failure points before validation, before publication, after publication before response; receipt lookup distinguishes ambiguous outcomes. Resource budgets govern snapshots, records, scripts and operations, no arbitrary total business ceiling. Safe Rust, checked indexing, lock poison becomes typed unavailable error. Compare same semantic test vectors against SQLite/Postgres; scripted success alone cannot certify real persistence. Offline operation independent of network.

## Acceptance criteria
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
