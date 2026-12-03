# Database adapter — consolidated architecture

Status: D2 candidate, local unclaimed design; not frozen. Source baseline: 0801fdb6807c99f985a6a8ace878cf9de42345c6. Evidence: src/lib.rs blob b580d226d0d5bc4027d13eba17136b2f475035cc, characters 24001–48000 inspected in batch 380; earlier inspections and individual backend specifications remain authoritative for their respective details. Full source and consumer reconciliation remain required.

## Authority and integration
The adapter owns durable scoped record persistence, transaction execution, schema migration, snapshot export and receipt resolution. It does not own accounting policy, authentication, role evaluation, currency definitions or external transfers. Common owns exact amounts; ledger kernel owns posting semantics; identity and access control own verified principals and authorization decisions. See src/lib.rs.md, src/migrations.rs.md, src/shared.rs.md, src/sqlite.rs.md, src/postgres.rs.md, src/dump.rs.md and src/fake.rs.md. No new competing monetary or authorization authority is introduced.

## Record-kind authority
Observed JOURNAL_DRAFT and JOURNAL_DRAFT_LINE are distinct from JOURNAL_ENTRY and JOURNAL_LINE. CLOSED_PERIOD is separate. CASH_FLOW_ENTRY and CASH_FLOW_SUMMARY share an edge label; FUND_TRANSACTION and INTERCOMPANY_TRANSACTION also share an edge label. Labels therefore cannot be used as globally unique kind identifiers. Preserve existing labels as migration aliases, not authority. Proposed registry entry: KindId(namespace, stable_name), schema_revision, scope_class, owner_component, allowed_operations, parent_kind, edge_schema, retention_class, legacy_aliases. Validate uniqueness of KindId and unambiguous legacy mapping per schema version. Reject unknown or ambiguous mappings; quarantine rather than guess. Registry revisions are immutable and locally available offline.

## Transaction protocol
Proposed interface (subject to consumer reconciliation): execute(plan: ValidatedMutationPlan, permit: BoundPermit) -> Result<CommitReceipt, StoreFailure>; resolve(operation: ScopedOperationId) -> Result<ReceiptState, StoreFailure>. Plan binds deployment, Book, actor, operation digest, kind registry revision, expected record revisions and ledger policy revision. Begin transaction; check scope and authorization epoch; check idempotency key and digest; lock or compare-and-swap relevant revisions; check period state; validate parent/child kinds and exact financial invariants supplied by ledger authority; write records, edges, audit outbox and receipt; commit. Return only durable receipt. On ambiguous commit resolve before retry. Same key with different digest is conflict. Generic mutation rejects posted journals and lines. Corrections use ledger-authorized compensating postings. Draft edits use revision checks; posting consumes draft revision exactly once. Period reopen requires separate authorization and audit. Concurrent closure and posting must serialize or conflict.

## Backend capability and failure domains
Observed Capabilities contains name, edges and transactions booleans; lacking returns first missing feature. Statement constructor is crate-only but Graph implementations can inspect parameters. Neither fact proves tenant isolation or transaction semantics. Proposed VerifiedCapabilities binds backend identity, schema digest, isolation mode, durable receipt support, scoped snapshot support and conformance evidence. Reject deployment requiring unavailable guarantees; never silently downgrade to file or memory storage. SQLite and PostgreSQL must implement equivalent logical contracts; legacy Neo4j is migration-only pending verification. MemoryGraph is simulation, not durability evidence. Each Book receives independently enforced resource budgets, bounded queues and cancellation; shared database outage remains an explicit shared failure domain. No arbitrary business-record ceilings. Scoped export, restore staging and generation fencing follow dump contract. Offline operation uses locally authoritative policy revisions and explicitly bounded delegation; remote revocation cannot be guaranteed while disconnected.

## Security and diagnostics
Only verified scope and bound permits reach mutation execution. Raw headers and caller JSON cannot mint authority. Parameterized queries, registry-controlled identifiers, scoped indexes and foreign keys are required. Statement Debug currently includes parameters; replace with redacted diagnostics. Existing StoreError variants carry strings and Display exposes them; public errors must contain stable code, retry classification and correlation ID, with protected diagnostic detail separately retained. NotFound remains indistinguishable from unauthorized cross-scope lookup where appropriate. Encryption and key lifecycle are deployment security responsibilities; authorized processing plaintext boundaries must be documented. Backups preserve exact decimal and registry revisions; restore cannot resurrect revoked authority.

## Acceptance criteria
1. Every legacy kind resolves uniquely or is quarantined; repeated edge labels do not merge records.
2. Cross-Book parent, child and edge mutations are refused without side effects.
3. Generic update/delete of posted entries and lines is refused.
4. Draft posting is atomic and idempotent under concurrent requests.
5. Concurrent period closure/posting produces a valid serial outcome.
6. Inject failure after each mutation step; no partial posting or orphan line survives.
7. Lost commit response resolves to the original durable receipt; changed digest conflicts.
8. Backend missing required verified capability fails readiness without fallback.
9. SQLite and PostgreSQL pass identical scoped mutation and restore vectors.
10. Public errors and debug logs contain no secret parameters or cross-Book identifiers.
11. Resource exhaustion in one Book is contained within configured budgets; shared risks are measured.
12. Restore preserves exact amounts and kind revisions, and rejects stale authorization generations.

## Freeze blockers
Remaining lib.rs ranges, complete backend and wire review, registry consumer inventory, nested instructions, migration SQL and runtime conformance. D4 requires exact agreed interfaces and integration evidence; D5 requires explicit freeze approval. No implementation or runtime tests performed.
