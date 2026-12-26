# mod.rs design contract

**Contract:** TRUST7-021 · **Owner lane:** Database adapter · **Status:** Proposed · **Acceptance:** NotRun

**Source:** [Pinned Rust file](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/adapters/database/tests/conformance/mod.rs). Pinned path verified. Not a full source, call-site, profile, or runtime review.

## Owned behavior

Exercise backend profile with independent oracle and record skipped/unqualified cases separately.

## Boundary and compatibility

The adapter enforces approved scoped persistence and conditional barriers. It cannot mint authority, decide accounting policy, or author a financial effect independently. Preserve existing exported meaning and accepted data during implementation. Check pinned behavior and consumer fixtures before altering any compatibility interface. Proposed outcome names are semantic labels, not new public Rust or wire types. Implement in Safe Rust with qualified dependency contracts; no claim about the current transitive dependency closure.

## Failure and recovery

ConformanceQualificationMissing cannot be passed via mock. Distinguish operation failure from unknown effect after handoff; when relevant, resolve exact original scoped intent and durable receipt without reissuing under a new identity.

## Acceptance fixture TRUST7-021-A1

Absent durability capability permits shape tests only, not durable qualification. Record build/profile, exact input revisions, result classification and independently observed owner effects. Keep this fixture NotRun until matching execution evidence is available.


## Mod compatibility fixture

### Ownership

This file owns the pinned mod test boundary and isolated readback evidence. Retain the existing compatibility behavior at pinned source line 34.

### Does not own

This file does not own live provider qualification, real business effects, cross-Book decisions, or authorization of a repository change.

### Invariants

Shared conformance exercises portable independently observed invariants without qualifying backend-specific guarantees.

### Integration

~~~text
Pinned isolated fixture and the exact selected provider
   ↓
Mod compatibility fixture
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

**Proposed; NotRun.** For each available isolated backend, retain the same scoped record and relation assertions; a backend that cannot start is blocked or unrun rather than implicitly conforming.

---

## Reconciled contract: Cross-backend semantic conformance corpus

> Merged unchanged from the former design overlay. It names no source revision, so check its statements about existing behaviour against the current code first. Its requirements add to those above. If the two disagree, a binding ADR decides; without one, record the conflict before implementing.



## Cross-backend semantic conformance corpus

### 14.1 Document identity

**Work package** Cross-backend semantic conformance corpus · P8, P3

**Status and readiness** D2 candidate, proposed local design for review. Target D4.

**Source path** `rust/crates/adapters/database/tests/conformance/mod.rs` · **Design path** `rust/crates/adapters/database/tests/conformance/mod.rs.md`

**Source revision** `0801fdb6807c99f985a6a8ace878cf9de42345c6` · **Git object** `2a8d0094388dab9a58fea20b50bac7f0decbf7cf` · **Review** complete

**Authority and responsible component** Database adapter. ADR-007 and ADR-011 govern storage and schema. ADR-002 governs posting integrity.

The accepted repository ADRs govern this supplement. Proposed interfaces and test names below describe future work.

### 14.2 Purpose and scope

Own shared expectations and comparable evidence for supported backends. The store contract governs semantics. The test corpus evaluates those semantics without deciding which persistence profile a deployment authorizes.

### 14.3 Existing implementation

`every_rule` covers create/read, scope and kind selection, updates, ID seek and deletion. Its exact-money assertion checks the create return, rather than rereading stored bytes. Newest list IDs are sorted before comparison, so the assertion checks membership rather than sequence. `edges_are_data_or_refused` uses unrestricted IDs and an edge tuple. The runner covers MemoryGraph, FileGraph, SQLite and optional PostgreSQL. The PostgreSQL test returns when VIMBAI_TEST_POSTGRES is missing. Library CI declares a PostgreSQL service and sets this variable.

### 14.4 Architectural design

Separate common semantic cases from capability-gated durability, concurrency and recovery cases. An unqualified backend must visibly fail the relevant production capability check. Reuse a single provider-neutral assertion set with a fixture factory supplying independent writers, scoped keys, a swappable clock and a fault boundary tied to each provider. Use a contract-level oracle and provider-specific harnesses only for operations the contract cannot observe directly.

### 14.5 Directory and file structure

`tests/conformance/mod.rs` owns the cases. `tests/every_store_keeps_the_same_rules.rs` owns scheduling/fixture construction. `tests/sqlite_store.rs` and `tests/postgres_store.rs` own DB-native fault verification. `rust/apps/api-server/tests/postgres_engine_http.rs` proves representative entry-point integration.

### 14.6 File-level specifications

Define fixture functions for create/lookup under signed or internal grants, two independent writers, reopening, and controlled failure before commit and after accepted commit before acknowledgement. Compare typed results and ordered lists directly. Use unique per-test database/schema paths or fixtures to isolate concurrent runs.

### 14.7 Behavioural contracts

Test filter type distinctions, row revisions, relationship endpoints and snapshot semantics under a concurrent change. Assert both state and returned error. Replay equal/different digests, as well as ambiguous outcomes. Separate legacy ID seek from immutable snapshot export. Record unsupported or missing environments explicitly and fail release verification when a required case didn't execute.

### 14.8 Data contracts

Use literal canonical values from approved fixtures, stable scope scenarios, collisions, multiple currencies and values beyond the precision of binary floating point. Verify exact amounts through reread, dump and restore. Store expected ID order separately from input order and use a fixed snapshot generation in pagination tests.

### 14.9 Financial invariants

Verify posted line completeness, exact amount, stable ordinal, parent/child/edge reachability and one sequence successor per Book after concurrency. Assert zero mutation and unchanged prior ledger evidence when any prerequisite fails.

### 14.10 Error handling

Report provider, capability, test node and typed observed result. Clean only ephemeral test data. A missing PostgreSQL service is a missing result, even if ordinary local development reports a skip.

### 14.11 Integration

Fixture interfaces are owned by the backend harnesses; application fixtures assert deployment authorization without using internal bypass APIs. Runtime tests require actual services and dependency/toolchain resolution. Evidence must identify exact source, schema and server versions.

### 14.12 Migration

Retain compatibility tests separately while introducing scoped grants and keys. Run migration corpus from previous schema fixtures, validate contents/edges/receipts after transition, and preserve expected revision semantics after restart.

### 14.13 Security and privacy

Use generated credentials and isolated disposable instances. Fixtures have no production data. Prove denial for cross-Book, cross-tenant, stale-grant and credential-material paths. Restrict diagnostic fixtures to redacted response comparisons.

### 14.14 Resource management

Set fixture budgets and deadlines so stressed systems report typed outcomes. Generated property cases scale within runner budgets. Keep benchmark performance thresholds in deployment baselines with recorded measurements.

### 14.15 Implementation sequence

Expand typed fixtures → assert exact projectable state → add multi-connection cases → isolate faults/reopen → bind release evidence to required capability results.

### 14.16 Verification

Plan `ordered_lists_match_without_resorting`, `exact_decimal_survives_reread_and_reopen`, `snapshot_pages_include_every_row_once`, `concurrent_update_has_one_winner`, `mismatched_scope_has_no_side_effects`, `crash_preserves_previous_generation`, `failed_receipt_resolution_prevents_reposting` and `required_provider_cannot_skip_release_run`.

### 14.17 Acceptance criteria

Accept when both SQL engines pass the same typed scenario results and provider-specific durability cases. Reject a CI result missing required provider evidence. Simulation case passes never count as crash or durability proof.

### 14.18 Outstanding decisions

D4 depends on the wire and query contract, grant issuance, verified fixture backend profiles and an approved per-capability release matrix. Tests were reviewed as source. No product tests executed.
