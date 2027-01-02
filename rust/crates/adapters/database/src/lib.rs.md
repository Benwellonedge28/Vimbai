# lib.rs design contract

## As built, 2027-01-01

Every record of a kind can now be read, however many there are. `Graph::store_page_platform` answers one page in the order of the ids, after the id
given, and `Graph::store_count_platform` counts a kind in the store. `PlatformRecords::every` pages through a kind, and `every_newest_first` gives the
same records newest first. `Records::all_or_page` reads every record in a Book when the caller is not following a cursor, and the next page when it
is. 227 reads across the engine that read a fixed number of records and then searched or added them up use these now; listings shown a page at a time
keep their page.

People have a label of their own, `PERSON` (`Person`). They were written under `Account`, the label of a ledger account, so reading the people read every
ledger account with them. Migration `0007_people_apart` moves them on SQLite and Postgres, and the file and memory stores move them when they are
read back.

| Rule | Where it is tested |
| --- | --- |
| Every record of a kind is read past the first page, in the order of the ids, each once, on memory, file, SQLite and Postgres | `every_store_reads_every_record_and_keeps_people_apart`, `postgres_reads_every_record_and_keeps_people_apart` (`tests/every_store_keeps_the_same_rules.rs`) |
| Reading the people reads no ledger account, and the chart reads no person | the same two tests |
| People written under the old label are moved on opening, and ledger accounts stay | `people_written_under_the_old_shared_label_are_moved_to_their_own` in `tests/sqlite_store.rs` and `tests/postgres_store.rs` |
| A listing followed by cursor still reaches every row once, in order | `every_row_of_a_book_bigger_than_the_cap_is_reachable` (`apps/api-server/tests/paging_past_the_cap.rs`) |

## As built, 2026-12-26

This section describes the current code. Everything below it is the earlier design; where it says no Rust file exists, it is out of date.

This covers the reads for code that adds up. `Records::every` reads every record of one kind in a Book, in the order they were written, in one read. It is for code that
adds up; `list` stops at its limit without saying so.

| Rule | Where it is tested |
| --- | --- |
| `Records::every_with_children` does the same for records with lines, such as journal entries, newest first | `every_entry_is_read_with_its_own_lines` in `tests/postgres_store.rs` |
| A new id is the time, a count and eighty random bits, so ids ascend and two devices do not share one | `two_records_written_in_the_same_instant_do_not_share_an_id`, `ids_minted_at_the_same_instant_by_eight_hands_are_all_different` in `src/lib.rs` |
| All records come back in the order they were written, whatever cursor the request carries | `a_page_seeks_from_a_place_rather_than_counting_from_the_top` in `tests/sqlite_store.rs` and `tests/postgres_store.rs` |

It has not been run against a real Neo4j. There, records written in the same second have no fixed order.

**Contract:** TRUST7-013 · **Owner lane:** Database adapter · **Status:** Proposed · **Acceptance:** NotRun

**Source:** [Pinned Rust file](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/adapters/database/src/lib.rs). Pinned path verified. Not a full source, call-site, profile, or runtime review.

## Owned behavior

Expose qualified backend capabilities and scoped operations only; helpers cannot bypass gates.

## Boundary and compatibility

The adapter enforces approved scoped persistence and conditional barriers. It cannot mint authority, decide accounting policy, or author a financial effect independently. Preserve existing exported meaning and accepted data during implementation. Check pinned behavior and consumer fixtures before altering any compatibility interface. Proposed outcome names are semantic labels, not new public Rust or wire types. Implement in Safe Rust with qualified dependency contracts; no claim about the current transitive dependency closure.

## Failure and recovery

PersistenceProfileUnsupported does not fall back to mock. Distinguish operation failure from unknown effect after handoff; when relevant, resolve exact original scoped intent and durable receipt without reissuing under a new identity.

## Acceptance fixture TRUST7-013-A1

Unqualified durable configuration starts no journal work. Record build/profile, exact input revisions, result classification and independently observed owner effects. Keep this fixture NotRun until matching execution evidence is available.


## Scoped page continuation under a verified snapshot

### Ownership

This file owns adapter-wide stable scoped record traversal contract.

### Does not own

This file does not own grant ownership, page-dependent business limits or deriving postings from reads.

### Invariants

Legacy adapter provides a scope plus after ID traversal. A qualified cursor binds actual scope, stable total order and source generation; tied timestamps use scoped record identity as tiebreaker. Revocation, filter change or expired generation invalidates cursor, not a silent restart. An end marker requires full coverage of the pinned range.

### Integration

~~~text
Authorized scoped query and pinned snapshot
   ↓
Scoped page continuation under a verified snapshot
   ↓
Database consumers and resumed exports
~~~

### Scalability

Return bounded pages and resumable owner position, with explicit incomplete coverage at budgets.

### Determinism

Frozen filter and order, physical/logical generation mapping, last emitted tuple and scope determine continuation.

### Resource safety

Recheck authority before exposing counts, IDs or content on each continuation.

### Errors

CursorGenerationExpired, QueryChanged, ScopeUnavailable.

### Serialization

Opaque versioned cursor, snapshot and scope identity, last order tuple and completeness status.

### Testing

**Proposed; NotRun.** Two Books share local ID and timestamp. Their independent cursors never join; equal timestamp within one authorized Book produces no omission across a page boundary.

---

## Reconciled contract: lib.rs — production design contract

> Merged unchanged from the former design overlay. The source has changed since it was written, so check its statements about existing behaviour against the code first. Its requirements add to those above. If the two disagree, a binding ADR decides; without one, record the conflict before implementing.

## lib.rs — production design contract

Status: D2 candidate; target D4; not frozen. Local unclaimed design draft.

Source: `rust/crates/adapters/database/src/lib.rs` at `0801fdb6807c99f985a6a8ace878cf9de42345c6`, blob `b580d226d0d5bc4027d13eba17136b2f475035cc`. Inspection: partial: character chunks 1–12000 and 48001–84000; selected Graph and Records interfaces.

### Authority and observed contract
Own canonical persistence interfaces, record kind registry, storage capabilities and scoped record access. Do not own financial calculations, identity verification or authorization policy. Graph exposes run(Statement), capabilities, semantic record operations, shared and platform operations, edge import/export. Default Cypher methods are transitional. BookScope has public user_id, book_id and after. Several default read methods filter book_id only, despite introductory comments describing both identifiers. This is not proof of a deployed leak: membership and intended ownership semantics require consumer review. Do not blindly add user filtering to shared Book data.

### Proposed authority boundary
Separate RequestedScope from opaque AuthorizedBookScope issued by enforcement after membership and action checks. Distinguish personal, shared Book and platform record classes in a validated registry; each class defines ownership, allowed fields, query predicates and migration identity. Preserve existing labels/edges until explicit data migration. Only trusted registry entries may construct query identifiers; parameterize values. Separate PageRequest from scope; bind cursor to scope, record class, ordering and snapshot revision. No global token lookup exposed to ordinary domain callers; authentication-specific lookup uses protected verifier and explicit authority.

### Transaction protocol
Extend the existing Graph authority, not a second persistence engine. Proposed object-safe semantic `commit(plan: &ValidatedMutationPlan) -> Result<CommitReceipt, CommitError>` and `resolve_receipt(scope, operation_id) -> Result<ReceiptState, StoreError>`; exact types pending full Graph/consumer audit. Plan binds scope, principal, operation digest, expected revisions, validated mutations, idempotency key and audit intent. Backend verifies capabilities before accepting work. Within one durable transaction recheck membership/policy revision, uniqueness and expected record revisions; apply all mutations, consume replay markers, append audit outbox and persist receipt. On conflict roll back. Unknown commit outcome returns indeterminate, never success or blind retry; resolve by scoped operation ID and digest. Same key/digest returns prior receipt, different digest refuses. Cross-store operations cannot claim atomicity without a verified protocol; deny security-critical unsupported operations.

### Isolation and compatibility
Book ownership and personal visibility are separate concepts. Use explicit per-kind policy; enforce same predicates for reads, writes, children, edges and exports. Platform records require narrow service capability. Raw run and legacy wrappers are migration-only trusted internals; inventory every caller before visibility changes. Preserve legacy read compatibility without retaining insecure authorization paths. All new first-party code Safe Rust; bounded queries, checked limit conversion, deterministic ordering, no arbitrary total record cap. Per-deployment isolation, offline local transactions, durable backup and recovery; no mandatory central service. Do not expose credentials through generic record serialization or audit payloads.

### Acceptance criteria
G01 fabricated requested scope cannot authorize. G02 shared members see authorized shared rows. G03 personal rows remain isolated. G04 cross-Book child/edge substitution refuses. G05 unknown record kind refuses. G06 identifier injection refuses. G07 cursor scope substitution refuses. G08 snapshot traversal is complete or explicitly invalidated. G09 unsupported atomic capability refuses before mutation. G10 revision change prevents commit. G11 concurrent duplicate operation commits once. G12 same key different digest refuses. G13 crash leaves mutation and receipt both present or both absent. G14 ambiguous commit resolves without duplicate posting. G15 platform lookup requires service authority. G16 backend parity tests enforce ownership and transaction semantics.

### Freeze gate
Read remaining source, capability definitions, all implementations and consumers; reconcile actual record classes and schema constraints, canonical types, authorization revision ownership and transaction APIs. Verify nested instructions and execute conformance. Proposed interfaces are not existing APIs. No runtime tests performed.


### Batch 380 evidence reconciliation
Characters 24001-48000 confirm distinct journal drafts, posted entries, draft lines and posted lines; CLOSED_PERIOD is separate. Edge labels are reused across kinds (OWNS_CASH_FLOW and OWNS_TRANSACTION). StoreError exposes string details through Display; Statement derives Debug with params. Capabilities declares only edges and transactions. See ../DESIGN.md for the proposed registry, transactional posting/closure protocol and verified capability requirements. These are candidate contracts, not evidence of existing enforcement.


### Batch 381 source reconciliation
The inspected range 60001–72000 shows unscoped token lookup, account-line traversal scoped only at the Account endpoint, shared cross-Book property lookup, platform first-row lookup, unconditional true on platform removal, and first-row store_one. Shared deletion checks row presence rather than affected count. These are legacy observations, not proof of exploitability through current public routes. The source directory DESIGN.md defines proposed cardinality, scope, revision and receipt contracts; consumer and backend verification remains required.


### Batch 382 — Record lifecycle reconciliation
Evidence: pinned blob b580d226d0d5bc4027d13eba17136b2f475035cc, characters 72001–84000. Proposed D2 contract, not frozen. Existing Records accepts caller-selected kind, scope and parent_key; clean_fields rejects only user_id/book_id. child_fields stamps ownership and ID before inserting parent_key, which can overwrite those fields. by_token accepts arbitrary property and returns a whole record. stamped preserves caller timestamps even nonstrings. shareholder_record defaults malformed quantities to zero and uses f64 percentages. with_children drops nulls and defaults malformed collections to empty. These observations do not establish reachable exploits.

#### Typed lifecycle boundary
Use the existing proposed AuthorizedBookScope and ValidatedMutationPlan contracts. Kind registry supplies schema revision, lifecycle, mutable field allowlist, relationship descriptor and projection policy. Create accepts validated business fields and optional explicitly authorized imported identity; update accepts expected revision and typed patch; delete accepts expected revision and domain deletion policy. Reject reserved keys (id, book_id, user_id, created_at, updated_at, revision, kind, audit linkage) on ordinary mutation. Import is a separate grant with provenance. Derive parent property from registered relationship descriptor, never arbitrary input; reject registry collisions at initialization. Child IDs use common sovereign ID authority, with uniqueness enforced in transaction. Validate parent and every child before any write; commit parent, children, edges, audit and receipt together. Posted entries are immutable; corrections use ledger-owned reversal workflows.

#### Public verification
Replace arbitrary property lookup with VerifyDocument(kind, credential). Issue high-entropy opaque credential, store keyed verifier scoped to deployment and purpose, bind expiry/revocation revision and approved projection. Lookup must return at most one eligible record; duplicates are integrity failures. Return only explicitly public fields, not internal identifiers, addresses, balances or Book membership. Apply configurable abuse budgets and uniform invalid response. Offline verification may use signed minimal attestations with explicit freshness and revocation limitations; never claim current validity from stale evidence.

#### Financial and temporal normalization
Shareholder schema belongs to equity domain, not storage. Require scoped company identity, validated share class, exact quantity and effective date; derive percentage from exact numerator and denominator at pinned capitalization snapshot. Reject conflicting aliases, missing required fields and malformed values. Preserve unknown optional attributes as unknown, not false or zero. Legacy defaults require reconciliation before authoritative migration. Separate business effective date, imported source timestamp and trusted commit time; commit sequence is storage authority, wall time carries uncertainty. Never accept payload as trusted audit timestamp.

#### Result validation and recovery
Decode backend result against operation-specific schema; only a documented outer-join null sentinel may mean no children. Missing collection, wrong type, foreign child, duplicate ID or malformed parent is IntegrityViolation. A committed receipt must include scoped ID, revision, operation digest and durable outcome; bare ID test fixtures are legacy only. On unknown commit resolve receipt before retry. Apply deployment-scoped budgets to child count, bytes and work; stage large imports without publishing partial postings. Redact errors and credentials; isolate failed Books; preserve authorized offline snapshot reads with explicit freshness. Safe Rust application boundary; driver assurance separate.

#### Acceptance criteria
1. parent_key collision with id or book_id rejected before writes.
2. Reserved ID update rejected even with valid Book grant.
3. Caller timestamp cannot replace commit evidence.
4. Invalid share quantity never becomes zero.
5. Conflicting shareholder aliases rejected.
6. Exact ownership percentage reconciles with pinned capitalization.
7. Revoked verification credential returns no private data.
8. Duplicate verifier match fails closed.
9. Arbitrary token property lookup unavailable to domain callers.
10. Malformed children response cannot appear as empty successful posting.
11. Foreign child rejected and evidence redacted.
12. Child insertion failure rolls back parent and receipt.
13. Lost acknowledgement resolves existing receipt.
14. Posted journal generic patch/delete denied.
Freeze requires consumer inventory, backend conformance, registry schemas, migration fixtures and nested instruction reconciliation.

### Batch 383 — Platform authority and restoration contract

Evidence: pinned commit 0801fdb6807c99f985a6a8ace878cf9de42345c6, database/src/lib.rs blob b580d226d0d5bc4027d13eba17136b2f475035cc, characters 84001–96000 inspected. Remaining source not claimed reviewed. Status D2 candidate, unclaimed local draft.

#### Ownership and interfaces (proposed)
PlatformRecords currently accepts arbitrary RecordKind and exposes reinstate, which preserves ownership fields without ordinary cleaning. Creation requires a string ID but accepts an empty string. Platform scope must mean a specific sovereign deployment, never a global unbounded namespace. Identity owns credential lookup; storage owns persistence and atomicity. Introduce opaque PlatformGrant bound to deployment, operation, kind, policy revision and expiry; CredentialLookupGrant permits only normalized identity-key lookup, returning a restricted credential verification projection to identity, not generic JSON. RestoreGrant is distinct and cannot be converted from a request grant. All constructors private to their issuing authorities. Keep Graph object-safe; generic domain services receive only typed repositories, not raw driver handles.

#### Restore protocol
Begin with authorized target, signed or locally authenticated manifest, source scope mapping, schema revision, expected record and edge digests and explicit resource budget. Allocate isolated staging generation; validate nonempty typed IDs, uniqueness, allowed record kinds, ownership, schema, references, and accounting invariants. Stream chunks with durable sequence and digest; identical replay returns prior receipt, conflicting replay fails. No staged data visible to ordinary queries. Validate complete counts and digests, credential and revocation watermarks, ledger balances and links before activation. Activate using compare-and-swap on target generation under exclusive recovery fence; atomically publish audit receipt. Interrupted restore resumes from verified checkpoint or discards staging; uncertain activation resolves durable receipt before retry. Never silently restore revoked sessions or roll back security epochs. Cross-deployment restore requires explicit mapping and authority; no network dependency for local recovery. Encrypt staging and backups under deployment keys; redact diagnostics. Resource exhaustion aborts or suspends staging without harming live Books.

#### Test reconciliation and migration
Existing platform tests use MemoryGraph and a placeholder password hash. Preserve pre-authentication lookup semantics but replace generic account access with identity-only lookup. The newest-first test repeats length assertion rather than asserting order; require descending trusted commit sequence with scoped ID tie-break. Existing source substring scan is useful regression evidence only, not proof of isolation; add compile-fail tests for inaccessible constructors and integration tests for driver boundary. Migrate legacy reinstate callers through dump restore adapter; disable public request reachability before activation. Inventory actual consumers before removing compatibility API. Safe Rust for first-party code; native dependency boundary independently verified.

#### Acceptance criteria
1. Empty or whitespace ID rejected before persistence.
2. Ordinary Book grant cannot mint platform or restore grant.
3. Identity lookup cannot enumerate accounts or disclose password hashes outside verifier.
4. Identical usernames in independent deployments cannot cross-resolve.
5. Restore rejects unknown kind and invalid ownership before activation.
6. Duplicate scoped ID with different content fails staging.
7. Interrupted chunk replay is idempotent and digest-bound.
8. Missing edge or manifest count mismatch prevents activation.
9. Restore cannot reactivate revoked credentials.
10. Concurrent activation fails revision fence without partial publication.
11. Lost activation acknowledgement resolves durable receipt.
12. Listing tests assert order including equal timestamps.
13. Compile-fail tests reject unauthorized grant construction.
14. Resource exhaustion in staging leaves live Books unchanged.
Freeze blocked by remaining source, actual consumer inventory, nested instructions, backend conformance and authority reconciliation. No runtime tests executed.

### Batch 384 — Identity, ordering and platform mutation reconciliation
Evidence: pinned commit 0801fdb6807c99f985a6a8ace878cf9de42345c6, blob b580d226d0d5bc4027d13eba17136b2f475035cc, characters 96001–109700 inspected. Earlier partial inspections remain recorded; this does not certify complete review of every earlier range. Status: D2 candidate, proposed contracts.

#### Ownership and interfaces
Common ids.rs owns generation of opaque RecordId; storage owns scoped uniqueness, immutable persisted identity and durable commit order. The ledger owns canonical posting semantics and chain encoding. Platform authorization owns grant issuance; storage verifies grants and revisions at commit. No new independent ID generator or wall-clock ordering authority is permitted. Proposed interfaces (reconcile with existing contracts before freeze): reserve_record_id(scope, kind, operation_id) -> Result<ReservedId, StoreError>; conditional_remove(grant, key, expected_revision, operation_id) -> Result<RemovalReceipt, StoreError>; resolve_receipt(scope, operation_id) -> Result<ReceiptState, StoreError>. ReservedId is bound to scope, kind and operation; reservation alone is not proof of posting. RemovalReceipt distinguishes removed, absent and revision conflict, with external disclosure governed by grant. ReceiptState distinguishes committed, definitely aborted and unresolved.

#### Algorithms and invariants
Existing remove performs get then remove; a concurrent deletion or replacement can invalidate the result. Replace with one transaction: verify grant and kind lifecycle; lock or compare-and-swap scoped key and expected revision; delete only eligible ephemeral records; persist outcome and audit with idempotency key; commit. No deletion of posted ledger records; credential revocation and claim expiration follow their owning policies. A repeated operation with identical digest returns the original receipt; a different digest conflicts. Unknown commit outcome requires receipt resolution, never blind replay. Platform matching and list require typed predicates, projection, deployment scope and snapshot cursor; checked page size, stable order and explicit continuation. No arbitrary property interpolation.

Existing uuid_like uses wall time, wrapping atomic counter and RandomState hash truncated to u32. Its formatted widths are minimum widths, not maximum widths; neither process uniqueness nor chronological order across clock rollback is guaranteed. Replace new record allocation with common cryptographic ID provider and unique scoped index. Entropy failure is typed and aborts creation. Existing IDs remain opaque strings and are not rewritten. On collision before commitment, retry under configured budget; never change an ID after its hash has been committed. Bind reservation and request digest to the transaction. Separate per-chain durable sequence from record ID and timestamp. For posting: acquire chain-head revision, verify period and grant, validate balanced lines, allocate checked next sequence, encode versioned canonical posting including ID, sequence and previous digest, commit entry, lines, head, receipt and audit atomically. Concurrent conflict restarts validation; no silent gaps or forks. Offline branches retain local provenance and explicit reconciliation; do not infer global order from clocks. Existing chains retain their original verification rules and migrate by explicit versioned checkpoint linking verified old head to new chain; unresolved historical ordering is quarantined, not silently repaired. Sequence exhaustion fails closed or uses an explicitly versioned wider representation; no arbitrary business ceiling.

#### Security, resilience and integration
Identity values are not bearer secrets. Scope keys include deployment, Book and kind as appropriate. Grant checks, protected fields and lifecycle restrictions apply equally to SQLite, PostgreSQL and legacy adapters. Backend capabilities must be proven by conformance, not assumed from a boolean. Use Safe Rust in first-party implementation; native libraries are separately assessed. No network dependency for local allocation or posting. Diagnostics redact credentials and record payloads; audit records carry operation ID, policy revision, outcome and scoped evidence. Resource budgets are deployment configured; bounded retries and cancellation preserve atomicity. Recovery resolves committed receipts after crash or lost acknowledgement. Existing callers of minted_id, Records, PlatformRecords and hash-chain code require inventory and migration before removing compatibility entry points.

#### Acceptance criteria (not executed)
1. Concurrent removal of the same revision yields exactly one removed outcome.
2. Replacement between read and removal cannot delete the replacement.
3. Posted records reject generic removal regardless of grant.
4. Lost commit acknowledgement resolves the original removal receipt.
5. Same operation ID with changed payload is rejected.
6. Platform listing rejects unregistered predicates and unauthorized projections.
7. Equal timestamps yield stable paginated ordering without omission or duplication.
8. Injected entropy failure creates no record or posting.
9. Forced ID collision never overwrites an existing record.
10. Multi-process and multi-device allocation preserves scoped uniqueness.
11. Clock rollback and restart do not change posting sequence order.
12. Concurrent postings produce one contiguous verified chain per authority.
13. Crash between entry and line writes leaves neither partially visible.
14. Legacy IDs and historical chain digests remain unchanged after migration.
15. Ambiguous historical chain ordering blocks automatic migration.
16. SQLite and PostgreSQL pass identical behavioral tests, including adversarial scope and revision cases.
Existing tests for 1000 same-instant IDs and 1600 threaded IDs are retained as regressions where applicable, not proof of global uniqueness. Query-text assertions remain supplementary; real engine tests must verify isolation, ordering and rollback. Freeze blocked by consumer inventory, backend source and execution evidence, nested instructions and earlier partially inspected ranges.


### Batch 386 — Storage authority and semantic operation boundaries

#### 14.1 Document identity

**Work package** Storage authority and semantic operation boundaries · P8, P3

**Status and readiness** D2 candidate, proposed local design for review. Target D4.

**Source path** `rust/crates/adapters/database/src/lib.rs` · **Design path** `rust/crates/adapters/database/src/lib.rs.md`

**Source revision** `0801fdb6807c99f985a6a8ace878cf9de42345c6` · **Git object** `b580d226d0d5bc4027d13eba17136b2f475035cc` · **Review** Core interface and missing transaction and scope ranges reviewed. Legacy kind declarations structurally inventoried. Exhaustive per-kind semantic ownership and test-body reconciliation pending.

**Authority and responsible component** Database adapter. ADR-007 and ADR-011 govern storage and schema. ADR-002 governs posting integrity.

The accepted repository ADRs govern this supplement. Proposed interfaces and test names below describe future work.

#### 14.2 Purpose and scope

Own provider-neutral scope, mutation and result contracts. Domain services decide when an operation may post, the ledger core validates the posting, and the adapter commits the authorized evidence.

#### 14.3 Existing implementation

`BookScope::new` and its public fields hold caller and Book selectors. `RecordKind::new` accepts static labels and edges. The Graph defaults assemble Cypher and expose a low-level semantic surface. The crate-only Statement constructor protects its own token, while `Graph::store_one` currently takes raw Cypher. Several defaults format property and kind identifiers. `Records::clean_fields` protects two ownership fields; generic paths can still name other protected fields. The Neo4j defaults select the first row for some singleton queries, and default platform remove reports success independently of affected count. Existing tests cover scope stamping, some Book predicates and claim basic ordering. Review evidence includes the Graph interface and previously incomplete source ranges from local checkout, plus a machine-extracted catalogue of legacy kind declarations.

#### 14.4 Architectural design

Keep the existing request-path facades while migrating their authority to service-resolved, opaque scope grants. Store owns validation of grant binding, declared lifecycle and resource plan. The identity issuer and tenancy platform own authentication and membership. Register distinct deployment, organisation, standalone Book and platform contexts with explicitly resolved hierarchy. Give public verification, recovery, cross-Book administration and sync isolated operation families with independent constructors.

#### 14.5 Directory and file structure

`lib.rs` owns the compatibility facade and semantic vocabulary. `shared.rs` owns shared Book facades. `migrations.rs` owns the version decision. `sqlite.rs` and `postgres.rs` own provider-specific operations. `dump.rs` owns export and staged restore projection. Retain `Statement` inside the legacy driver seam and preserve object safety for `records::GraphHandle`. Record-kind declarations stay in the existing crate until the schema owner is assigned for each legacy shape.

#### 14.6 File-level specifications

Proposed interface shape, using the names established by preceding batches.

```rust
fn commit(&self, plan: &ValidatedMutationPlan)
    -> Result<CommitReceipt, CommitFailure>;
fn resolve_commit(&self, lookup: &CommitLookupGrant, operation: &OperationId)
    -> Result<CommitResolution, StoreError>;
fn read_page(&self, grant: &ScopedReadGrant, query: &RegisteredQuery,
             cursor: Option<&ReadCursor>, budget: &ReadBudget)
    -> Result<ReadPage, StoreError>;
```

These are object-safe semantic methods. Constructors and fields for plans and grants are private to their issuing boundaries. Plans carry normalized operation kind, scoped record keys, expected resource and authorization revisions, operation identity and canonical digest. Grants are server-side proof checked on entry and fenced at commit. Keep query identifiers closed over a registry. Make legacy statement helpers crate-private through the existing default implementation seam. Remove test/external driver usage only after an inventory and conversion to explicit semantic operations.

#### 14.7 Behavioural contracts

Resolve operation outcome under authenticated receipt lookup. Under the write fence, validate scope and authority revisions before returning any replay result. An existing matching receipt returns the stored outcome, a mismatched digest conflicts, and a new operation atomically writes mutation, registered relationships, audit outbox, optional posting sequence, and receipt. Unknown commit status permits resolution only. Provide an explicit safe retry distinction once authoritative evidence establishes a rollback. A committed receipt remains valid for recording history after revocation, while use of the read endpoint still requires current receipt access.

#### 14.8 Data contracts

Key all records and edges by deployment plus canonical scope class/key, kind and logical record ID. Carry actor separately from ownership. Bind cursors to query, visibility revision and snapshot generation, with separately authorized export. Compare registered filter types and separate missing, explicit null and malformed values. Decode singleton rows as exactly one with schema validation. Keep stable kind identifiers independent of legacy labels; preserve documented aliases that name the same shape and quarantine ambiguous rows.

#### 14.9 Financial invariants

Persist exact monetary representations and preserve trusted Book and period scopes. Ledger-core owns balanced entries, immutable evidence, reversal and hash-chain semantics. Domain policy owns period and account eligibility. Commit validates the policy or period revision under the same fence as the durable chain-head and sequence change. Keep existing posting IDs and verified historical ordering when introducing a new sequence.

#### 14.10 Error handling

Map absent scoped object to the normal scoped miss, denied access to the service refusal envelope, stale revision and divergent replay to conflict, invalid data to typed validation, corruption to a protected diagnostic, and ambiguous acknowledgements to an operation reference. Reject unsupported record kinds and malformed projections prior to financial use. Never derive recovery from a textual driver error.

#### 14.11 Integration

Primary consumers include API server `records`, tenancy and identity, offline sync, store-move, ledger-services and domain stores. Inventory direct Graph method usage before removing compatibility interfaces. Every provider must declare and prove required features before accepting authoritative financial operations. Keep platform policy dependencies above the adapter so authorization integration introduces no cycle.

#### 14.12 Migration

Register deployed kind labels and edge shapes, including known aliases. Audit storage evidence for scopes, IDs, revisions and historical posting links in a source snapshot. Stage migrations with complete per-kind verification, verify trial balances/digests and switch writers under a generation fence. An older writer may read only a mutually approved schema as defined by ADR-011. Rollback after accepting new writes requires a verified replay into the recovery generation.

#### 14.13 Security and privacy

Reject payload identity, scope, protected timestamps, posting lifecycle and revision changes through generic writes. Use parameter binding for values and harden identifier selection through registered mappings. Grant constructors remain outside transport deserialization. Restrict driver handles at composition boundaries and redact token, credential and raw financial payload fields. Restore fencing and deployment identity prevent data and authorization epochs crossing deployments implicitly.

#### 14.14 Resource management

Use configurable page budgets, typed cursor continuation, bounded projection allocation and structured backpressure. Compute provider-specific numeric limits using checked conversions before querying. An expired snapshot is explicitly stale and owned by the deployment. Release connections and cursors on cancellation.

#### 14.15 Implementation sequence

Inventory operations, kinds and callers → settle the canonical scope and lifecycle registry → introduce grant-bearing facades and strict projections → implement SQL parity → migrate sync, restore and remaining legacy callers → retire bypass paths after real-engine conformance.

#### 14.16 Verification

Plan `singleton_rejects_ambiguous_rows`, `trait_object_preserves_semantic_surface`, `protected_fields_cannot_rebind_scope`, `unknown_commit_resolves_without_reposting`, `scope_grants_cannot_be_deserialized`, `legacy_registered_alias_has_one_shape` and `legacy_provider_cannot_claim_unproven_posting`. Property tests generate scoped edge sets and conflicts. Fuzz typed selectors and projections with deployment limits. Crash-reopen fixtures keep old ledger evidence available.

#### 14.17 Acceptance criteria

Specification clears D4 when kind ownership and actual consumers are reconciled and the legacy provider support matrix and grant interfaces are approved. Implementation requires one atomic receipt and no partial mutation in every injected failure case. Integration requires exact normal entry-point behavior and direct-boundary refusal. Operational readiness requires real backend result, migration and restore evidence.

#### 14.18 Outstanding decisions

Settle legacy kinds with ambiguous ownership, complete consumer inspection and confirm scope resolution with ADR-010. Security freeze requires authority-constructor and boundary review. Resilience freeze requires verified receipts after interruption and power-loss recovery. No tests executed for this contract.


### Batch 398 — Protected sync live key authority

#### 14.1 Document identity

**Work package** Protected sync live key authority · P8 prerequisite for P9

**Status and readiness** D2 candidate, proposed local design for review. Target D4.

**Source path** `rust/crates/adapters/database/src/lib.rs` · **Design path** `rust/crates/adapters/database/src/lib.rs.md`

**Source revision** `0801fdb6807c99f985a6a8ace878cf9de42345c6` · **Git object** `b580d226d0d5bc4027d13eba17136b2f475035cc` · **Review** Graph semantic operations and capabilities reviewed, with existing v2 authority, session and receipt specimens reconciled.

**Authority and responsible component** The protected store owns definitive key ordering. Identity owns verification proof. Deployment key authority owns publication.

The accepted repository ADRs govern this supplement. Proposed interfaces and test names below describe future work.

#### 14.2 Purpose and scope

Define a typed provider gate for Batch 397 live verification-key eligibility. The same protected operation must order key state, session authority and its write or bounded read. The gate fills the gap between a locally verified signature and definitive eligibility.

#### 14.3 Existing implementation

Graph exposes baseline transactions and semantic operations. Its generic transactions capability gives no proof that key revocation and receipt access share a fence. The canonical sync design already orders deployment policy, subject, session, Book, membership and device.

#### 14.4 Architectural design

The route hands the store privately constructed VerifiedProtectedCredential evidence. The store establishes a definitive transaction on the authoritative writer, resolves the deployment policy and locks the scoped key row. It checks proof against live state then qualifies the remainder of the authority chain with no untrusted callback. The key publisher uses the same authority writer and conflicting scope locks. A caller cannot reach the protected writer through generic Graph CRUD.

#### 14.5 Directory and file structure

Use the existing lib.rs port and the SQLite and Postgres adapter contracts. Updating migrations uses the existing managed schema owners in those adapter files, with version identifiers subject to migration review. Add provider conformance to the existing tests/sqlite_store.rs and tests/postgres_store.rs. The existing Book sync architecture remains the authority for transaction ordering.

#### 14.6 File-level specifications

Proposed pure store check `check_live_sync_key(proof: &VerifiedKeyBinding, row: Option<&LiveSyncKeyRow>, now: TrustedUnixSeconds) -> Result<(), LiveKeyError>`. The proof projects exact deployment, profile, kid, immutable key identity and authenticated iat from Batch 397. A row is constructed from validated typed storage with those scope fields, matching immutable key identity, issue_from, optional exclusive issue_until and verify_until, irreversible revocation and checked revision. A missing row fails closed. The provider separately proves live configured profile qualification and Batch 397 verifies signed expiry. Compare trusted time and issue time only on nonnegative signed 64-bit seconds.

#### 14.7 Behavioural contracts

Apply in this order: missing row → UnknownKey, exact tuple or identity mismatch → BindingMismatch, revoked row → Revoked, now at or after verify_until → Retired, signed iat outside [issue_from,issue_until) → IssueOutsideWindow, otherwise Eligible. A malformed row fails provider validation before entering the selector. A usable row with no verify_until has no additional retirement deadline. Revisions are provider concurrency and recovery evidence, not a requirement for snapshot revision equality. A normal rotation may keep two keys admissible. A revision rollback is a provider qualification failure.

Acquire and hold deployment policy → exact profile key → subject → session → applicable namespace → Book → membership → device → subordinate rows. Lock exact scoped identity without filtering eligibility. A key publisher takes policy and key in that order. Reject qualification mismatches and discard prior authorization on restart. Evaluate the same clock for effective gates after authority locks, with the trusted time sample taken as close as practical to the protected decision. For a write hold through commit. For bounded data retrieval materialize under the same locks and return data only after successful completion. Abort with no returned protected bytes on uncertainty. A completed read precedes a later revocation in this order even if its response reaches the client later. No transport streaming while holding this transaction.

#### 14.8 Data contracts

The proposed ES256 immutable key identity is the 32-byte SHA-256 digest of the validated canonical uncompressed SEC1 point encoding for P-256 (65 bytes including the format byte). Algorithm fixed by the compiled profile. Compare exact UTF-8 bytes for scoped identifiers and exact digest bytes. A change of public key requires a different kid. Store a monotonic authority revision. No policy revision or key identity becomes a new part of the immutable batch key. Closed issuance cannot reopen. Revocation is irreversible. Normal retirement only sets a finite cutoff consistent with the qualified issued lifetime. For recovery retain non-reuse and acknowledged revocation evidence. Only bound publishers may change fence fields.

#### 14.9 Financial invariants

Revocation orders use of a key. It neither deletes prior receipts nor reverses posted entries. If an eligible reauthenticated caller with a new key is authorized for the same batch, receipt recovery returns the original result. Aborted work leaves sequence and balances unchanged.

#### 14.10 Error handling

Failure shapes are internal only. Mask invalid credentials, including definitive revocation and scope mismatches. Unqualified provider, invalid live row, stale authority recovery and uncertain commit are separately classifiable. Resolve uncertain mutation results with same-batch receipt lookup using current authority. Provider recovery must use a current writer. Do not disclose receipt presence on denial.

#### 14.11 Integration

The verifier supplies key identity, not a mutable key provider. Publication must be authenticated and serialized with sync operations. Receipt reads and push use the identical gate and no legacy cache. Provider qualification depends on authenticated control-plane recovery, required clocks and existing Book and session policy owners.

#### 14.12 Migration

Add a private key fence after deployment policy schema. Provision qualified first-party keys from authenticated publisher evidence. Do not infer key authority from legacy HS256 settings, external SSO keys or a copied snapshot. Restored data may activate only after reconciling durable revocation high-water and canonical receipt continuity. Never reverse revocation through downgrade. Legacy operation semantics remain governed by their own routes.

#### 14.13 Security and privacy

Keep bearer and signer private keys outside storage and diagnostics. Restrict key publisher rights and omit raw key IDs from caller-facing errors. Bind exact deployment and profile before querying key state. Keep accepted authority and failure outcomes scoped to their own Book or deployment.

#### 14.14 Resource management

Use exact indexed reads, bounded compare/lock budgets and checked revisions. Persist only identity metadata needed for gating. Apply existing retention and backpressure to receipts and publisher jobs. Keep checked lookup independent of receipt history length.

#### 14.15 Implementation sequence

Approve schema owner and key publication/recovery interface. Implement the isolated selector, then the semantic port and provider transactions. Exercise provider conformance, runtime admission and deployment failover before activation.

#### 14.16 Verification

Plan live_key_gate_exact_scope, live_key_gate_retirement_equality, live_key_gate_overlap, revoked_old_key_preserves_receipt, current_key_can_recover_original_receipt and recovered_authority_never_resurrects_key. Verify denied requests do not disclose receipt contents or sequence. Use independent sessions and backend-specific checks below.

#### 14.17 Acceptance criteria

The isolated selector over validated inputs reaches D4 with the checked reference vectors. Full D4 requires approved issuer and publisher interfaces, migration versions, replication and recovery evidence and closure of all key/session/policy publisher dependencies. Runtime and production conformance require actual exercised adapters.

#### 14.18 Outstanding decisions

Production key authority publication, connected provider migration and role ownership, trusted-clock conformance and provider qualification remain D2. The SQL specimen is not a registered migration.


### Batch 400 — Atomic protected key publication receipts

#### 14.1 Document identity

**Work package** Atomic protected key publication receipts · P8 prerequisite for P9

**Status and readiness** D2 candidate, proposed local design for review. Target D4.

**Source path** `rust/crates/adapters/database/src/lib.rs` · **Design path** `rust/crates/adapters/database/src/lib.rs.md`

**Source revision** `0801fdb6807c99f985a6a8ace878cf9de42345c6` · **Git object** `b580d226d0d5bc4027d13eba17136b2f475035cc` · **Review** Existing Graph semantic ports and current API idempotency layer compared with Batch 398 lock and fence design.

**Authority and responsible component** The protected database port owns resulting receipt and catalog transaction order. Identity owns publisher decision and typed intent.

The accepted repository ADRs govern this supplement. Proposed interfaces and test names below describe future work.

#### 14.2 Purpose and scope

Define the provider transaction that resolves publication replay deterministically. Maintain exact compare-and-set and no two issuer keys simultaneously eligible for new releases. Key publication is an internal protected operation.

#### 14.3 Existing implementation

Graph capabilities indicate generic transactions without an authority catalog. Existing API idempotency reserves a claim before executing the handler and stores its result separately. It does not certify atomic protected publication. Batch 398 defines ordered policy/key fences and a live-key row specimen.

#### 14.4 Architectural design

Use a protected profile catalog head ordered under deployment policy before per-key rows. Profile-wide changes take an exclusive deployment-policy fence, then the exact catalog and ordered key rows. Readers of definitive key authority take the shared policy fence per Batch 398 and cannot observe half-published state. A separately qualified provider may use equivalent serialization. Do not call signer or network while holding the transaction.

#### 14.5 Directory and file structure

Use database lib.rs for the port and shared logic, DB sqlite.rs and postgres.rs for transaction implementations and current migrations authority for schema. Authenticated publisher, verifier distribution, signer custody and restoration stay in their existing authority boundaries.

#### 14.6 File-level specifications

Propose `publish_key(intent: BoundPublicationIntent, actor: VerifiedPublisher, operation: PublicationOperation) -> Result<CommittedPublication, PublicationError>`. A scoped catalog tracks checked revision, exact head chain digest, eligible issuer kid or absent, and key lifecycle. Per-key state Staged → Issuing → Closed → Revoked, with Revoked reachable from any non-revoked state. Stage reserves identity and a nonreusable kid. The definitive live key row for an activated key is created on activation. Revocation of a staged key tombstones its catalog record without making it eligible. Internal code enforces model invariants; profile approval and migration version remain outstanding.

#### 14.7 Behavioural contracts

Authorize the current actor under definitive policy before locating an existing result. If the scoped operation is committed, equal intent digest returns exact persisted receipt bytes and unequal digest returns conflict. Do this before testing current catalog revision. If absent, check expected revision then legal transition. No result is persisted for refused or aborted publication. Known rolled-back work can restart within budget with fresh authority; ambiguous commit must resolve the same scoped operation on the definitive writer. Proven durable absence permits retry with the same digest and expected revision. Persist immutable receipt, catalog, live fence projection and redacted audit atomically.

Stage only a new kid, with validated key point and approved configured lifetime bound. Activation requires a staged key, separately qualified deployment verifier readiness and trusted decision time at or after the requested effective issue second. Refuse activation if any key remains eligible for new release. A closed current issuer may be displaced only at or after its exclusive issue cutoff. On activation, open the new key at the captured trusted decision second, which must be at or after the requested effective time; record this actual start in its receipt. Close fixes a future or current exclusive issuance cutoff, never a retroactive one. The catalog pointer is eligible for new releases in Issuing and, after closing, in Closed only while trusted time is strictly before that cutoff. No candidate may take the pointer during this remaining interval. Require verify_until at least issue_until plus the greatest usable lifetime with checked arithmetic. Revoke is unconditional on cutoff only for an authorized publisher and a known not-yet-revoked key, atomically ending eligibility. Later activation of a different staged key retains tombstones. Duplicate committed commands are handled solely by receipt replay.

#### 14.8 Data contracts

Store SHA-256 of the exact canonical command, scoped operation and derived immutable receipt. Proposed receipt domain is ASCII `vimbai.sync.key-publication.receipt.v1` plus zero. Append request digest (32 bytes), previous catalog head (32 bytes), committed catalog revision (u64 big-endian), resulting state byte (1 Staged, 2 Issuing, 3 Closed, 4 Revoked), three ordered optional times actual issue start, issue cutoff, verification cutoff. Optional time uses byte 0 absent or byte 1 and u64 big-endian. Times reflect resulting row fields, including retained historical cutoffs after revoke. Staged has no time fields. Enforce the same numeric range. The next head is SHA-256 of full receipt bytes. Use an authenticated deployment-specific genesis proof. A hash chain is meaningful only through an independently trusted head or publication signature.

#### 14.9 Financial invariants

No authority operation allocates financial sequence, alters receipts or edits the ledger. An eligible replacement session can recover existing authorized Book receipts after rotation.

#### 14.10 Error handling

Report unauthorized, conflict, stale revision, illegal transition, unknown status, committed pending continuity, and confirmed durable receipt separately. A commit can change live admission even when external acknowledgment has not succeeded. Acknowledgment failure cannot undo a committed revoke. Same-operation recovery uses read and authorization, not an inverse command.

#### 14.11 Integration

External continuity acknowledgment follows durable commit, never precedes it. Publish the current catalog as authority rather than replaying an old receipt as a fresh event. Out-of-order or repeated signer updates require reject or idempotent resolution against the current generation and revision. Fence signer release under existing Batch 397 requirements.

#### 14.12 Migration

Publish each valid state under a reviewed protected schema. Stage tombstones and non-reuse tracking before enabling registered routes. Produce compatible readers for earlier retained evidence when approved, without converting legacy claims into successful key publications.

#### 14.13 Security and privacy

Bind all identities, credential material and publication rights to exact local profile. Do not publish opaque audit details carrying sensitive tokens. Use least privilege and existing scope masking for lookup and replay. Recover against independently known trusted state.

#### 14.14 Resource management

Use indexed keys, bounded provider and acknowledgment budgets and checked arithmetic. Do not keep authority locks during external storage, distribution, publication acknowledgment or signer RPC. Enforce supported replay retention and refuse activation when identity non-reuse cannot be proven.

#### 14.15 Implementation sequence

Finish exact command codec and approve state projection and schema. Prove both provider transactions, then wire publisher and acknowledgment. Ensure prior-writer exclusion before replacement provisioning.

#### 14.16 Verification

Plan publication_revoked_is_terminal, publication_scope_isolated, publication_normal_overlap_preserves_verification, publication_old_revision_replay_returns_receipt, publication_changed_command_conflicts, publication_unknown_commit_recovered, and publication_ack_timeout_does_not_restore_access. Use both real adapters for ordering and fault cases.

#### 14.17 Acceptance criteria

Database D4 requires qualified authorization, schema and genesis proof, supported acknowledgment/cutover adapters and closed integration. No registration or database implementation is supplied in the archive.

#### 14.18 Outstanding decisions

Catalog schema, verifier qualification issuance proof, trusted time, protected receipt retention and witness approval remain D2.
