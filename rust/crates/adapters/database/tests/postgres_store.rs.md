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

---

## Reconciled contract: Postgres storage provider verification

> Merged unchanged from the former design overlay. It names no source revision, so check its statements about existing behaviour against the current code first. Its requirements add to those above. If the two disagree, a binding ADR decides; without one, record the conflict before implementing.



## Postgres storage provider verification

### 14.1 Document identity

**Work package** Postgres storage provider verification · P3 and P8

**Status and readiness** D2 candidate, proposed local design for review. Target D4.

**Source path** `rust/crates/adapters/database/tests/postgres_store.rs` · **Design path** `rust/crates/adapters/database/tests/postgres_store.rs.md`

**Source revision** `0801fdb6807c99f985a6a8ace878cf9de42345c6` · **Git object** `5a34b5158e04a62dd675b11dfde7d759894f8bb2` · **Review** Scope, posting, refusal, exact amount and concurrent writer tests reviewed. Remaining test bodies inventoried.

**Authority and responsible component** Database test owner. Shared conformance defines portable semantics, this file verifies provider-specific failure and transaction behavior.

The accepted repository ADRs govern this supplement. Proposed interfaces and test names below describe future work.

### 14.2 Purpose and scope

Verify scope, atomicity, deterministic exact projections, contested updates and durable receipt recovery against this actual provider.

### 14.3 Existing implementation

TestSchema creates isolated schemas and missing env skips cases. The malformed child is rejected in Records before backend mutation. Concurrent account creates do not exercise competing updates or post revisions.

### 14.4 Architectural design

Use portable cases for observable contract and native cases for durability and backend-specific connection behavior. Inject failures at clearly observed transaction boundaries.

### 14.5 Directory and file structure

Keep provider-specific test fixtures here, reuse the database conformance corpus and context from database/src/lib.rs.

### 14.6 File-level specifications

Drive typed scoped commands through the production adapter. Fixtures capture before/after projections, durable receipts, audit evidence, actual provider versions and operation outcomes.

### 14.7 Behavioural contracts

Use isolated schemas on a verified real PostgreSQL instance. Coordinate concurrent transaction barriers rather than sleep. A skipped or unexecuted provider gate cannot qualify a release. Assert no partial state on an interrupted write, precisely one winner under a shared expected revision, and provider-specific replay resolution after confirmed commit.

### 14.8 Data contracts

Synthetic deterministic domain IDs, role proofs, integer sequences and exact decimal strings. Use test-only credential secret fixture and independent actual deployment scope keys.

### 14.9 Financial invariants

Reread exact monetary values. Assert one parent/ordinal-child set, expected account edges, stable posting sequence, and zero ledger mutation on refusal.

### 14.10 Error handling

Distinguish validation, rollback-confirmed, stale revision, uncertain outcome and environment unavailable in all assertions. No report of a pass when fixture setup fails.

### 14.11 Integration

Use the normal provider facade, tested against the approved target and CI profile. Qualify separately from default unit, mock and storage-independent tests.

### 14.12 Migration

Retain existing compatibility tests. Add migration fixtures with attached and standalone Book data and duplicate/malformed legacy indexes. Verify immutable digests across successful staged migration.

### 14.13 Security and privacy

Ensure cross-scope requests cannot modify or expose storage. Failpoints and injected credentials remain test-only and do not enter deployment.

### 14.14 Resource management

Use configured fixture budgets, stable worker barriers, redacted timeout diagnostics and exact observed resource counters where applicable.

### 14.15 Implementation sequence

Set provider/receipt contracts → build fixture and fault injection → exercise normal read/write/durable replay → integrate release evidence record.

### 14.16 Verification

Plan serializable_retry_revalidates_authority, lost_commit_ack_uses_fenced_writer, exact_line_order_matches_sqlite. One fixture should validate actual persisted state and at least one protected refusal with unchanged evidence.

### 14.17 Acceptance criteria

D4 needs approved failpoint and provider profile. Implementation acceptance requires pass evidence against the named real engine and appropriate fault boundaries.

### 14.18 Outstanding decisions

Runtime tests not executed. Provider and migration designs are still under integration review.
