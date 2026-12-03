

# Postgres storage provider verification

## 14.1 Document identity

**Work package** Postgres storage provider verification · P3 and P8

**Status and readiness** D2 candidate, proposed local design for review. Target D4.

**Source path** `rust/crates/adapters/database/tests/postgres_store.rs` · **Design path** `docs/design/components/rust/crates/adapters/database/tests/postgres_store.rs.md`

**Source revision** `0801fdb6807c99f985a6a8ace878cf9de42345c6` · **Git object** `5a34b5158e04a62dd675b11dfde7d759894f8bb2` · **Review** Scope, posting, refusal, exact amount and concurrent writer tests reviewed. Remaining test bodies inventoried.

**Authority and responsible component** Database test owner. Shared conformance defines portable semantics, this file verifies provider-specific failure and transaction behavior.

The accepted repository ADRs govern this supplement. Proposed interfaces and test names below describe future work.

## 14.2 Purpose and scope

Verify scope, atomicity, deterministic exact projections, contested updates and durable receipt recovery against this actual provider.

## 14.3 Existing implementation

TestSchema creates isolated schemas and missing env skips cases. The malformed child is rejected in Records before backend mutation. Concurrent account creates do not exercise competing updates or post revisions.

## 14.4 Architectural design

Use portable cases for observable contract and native cases for durability and backend-specific connection behavior. Inject failures at clearly observed transaction boundaries.

## 14.5 Directory and file structure

Keep provider-specific test fixtures here, reuse the database conformance corpus and context from database/src/lib.rs.

## 14.6 File-level specifications

Drive typed scoped commands through the production adapter. Fixtures capture before/after projections, durable receipts, audit evidence, actual provider versions and operation outcomes.

## 14.7 Behavioural contracts

Use isolated schemas on a verified real PostgreSQL instance. Coordinate concurrent transaction barriers rather than sleep. A skipped or unexecuted provider gate cannot qualify a release. Assert no partial state on an interrupted write, precisely one winner under a shared expected revision, and provider-specific replay resolution after confirmed commit.

## 14.8 Data contracts

Synthetic deterministic domain IDs, role proofs, integer sequences and exact decimal strings. Use test-only credential secret fixture and independent actual deployment scope keys.

## 14.9 Financial invariants

Reread exact monetary values. Assert one parent/ordinal-child set, expected account edges, stable posting sequence, and zero ledger mutation on refusal.

## 14.10 Error handling

Distinguish validation, rollback-confirmed, stale revision, uncertain outcome and environment unavailable in all assertions. No report of a pass when fixture setup fails.

## 14.11 Integration

Use the normal provider facade, tested against the approved target and CI profile. Qualify separately from default unit, mock and storage-independent tests.

## 14.12 Migration

Retain existing compatibility tests. Add migration fixtures with attached and standalone Book data and duplicate/malformed legacy indexes. Verify immutable digests across successful staged migration.

## 14.13 Security and privacy

Ensure cross-scope requests cannot modify or expose storage. Failpoints and injected credentials remain test-only and do not enter deployment.

## 14.14 Resource management

Use configured fixture budgets, stable worker barriers, redacted timeout diagnostics and exact observed resource counters where applicable.

## 14.15 Implementation sequence

Set provider/receipt contracts → build fixture and fault injection → exercise normal read/write/durable replay → integrate release evidence record.

## 14.16 Verification

Plan serializable_retry_revalidates_authority, lost_commit_ack_uses_fenced_writer, exact_line_order_matches_sqlite. One fixture should validate actual persisted state and at least one protected refusal with unchanged evidence.

## 14.17 Acceptance criteria

D4 needs approved failpoint and provider profile. Implementation acceptance requires pass evidence against the named real engine and appropriate fault boundaries.

## 14.18 Outstanding decisions

Runtime tests not executed. Provider and migration designs are still under integration review.
