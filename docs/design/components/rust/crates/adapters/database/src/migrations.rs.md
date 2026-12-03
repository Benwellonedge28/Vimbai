# migrations.rs — production design contract

Status: D2 candidate; target D4; not frozen. Local unclaimed design draft.

Source: `rust/crates/adapters/database/src/migrations.rs` at `0801fdb6807c99f985a6a8ace878cf9de42345c6`, blob `8f8d74f87026729f440757ccd42bdedab2cdf265`. Inspection: complete.

## Authority and ownership
Own migration planning, version compatibility and schema mode validation. Backend modules own SQL execution and locking; domain owners own semantic data transformations. No migration may change ledger meaning, resurrect credentials or weaken access controls. Existing Step, Plan, SchemaMode, plan, decide and mode_from_env are compatibility surfaces, not independent authorities.

## Proposed interfaces
`SchemaState = Empty | Known { version: u64, history_digest: Digest } | Unknown | Corrupt | Newer { version: u64 }`. `MigrationId` is a stable ordered identifier, not an array index. `MigrationStep` carries ID, predecessor, backend-specific content digest, compatibility range, reversibility classification and validation contract. `plan_checked(state, manifest, mode) -> Result<MigrationPlan, MigrationError>` is pure. `parse_mode(Option<&str>, deployment_policy) -> Result<SchemaMode, MigrationError>` accepts only declared modes; absent mode is resolved by deployment policy, never by malformed input. Digest and revision types must reuse canonical types once audited. No secrets in diagnostics.

## Algorithm and transaction contract
Validate manifest uniqueness, predecessor chain and recorded history checksums before planning. Only positively verified empty storage can initialize. Unknown metadata or checksum mismatch quarantines writes. Verify mode performs no DDL. Apply mode requires explicit authority, exclusive migration lease/fencing, compatible backup and capacity preflight. Re-read schema history under lock. Apply each transactional step with its history record and invariant checks in the same transaction; on failure roll back and preserve prior committed prefix. Nontransactional steps require explicit resumable journal, maintenance fencing and recovery procedure; unsupported steps refuse. Validate ledger totals, relationships, scope and credential revocation watermarks before opening service. Downgrade only when proven lossless; otherwise forward repair or verified restore with security epoch advancement. Never silently downgrade newer schema.

## Resilience, integration and budgets
SQLite and PostgreSQL consume the same planner with backend-specific SQL. Neo4j and other adapters must declare equivalent capability or refuse unsupported migrations. Concurrent startup must not execute the same step twice. Time, lock wait, storage and batch budgets are configurable; exhaustion leaves a resumable state, not a partially advertised healthy store. Offline deployment uses local authority and backup; no cloud dependency. Safe Rust, checked conversions, no panics on malformed metadata. Migration history is durable and audit-visible without SQL credentials or personal data.

## Acceptance criteria
M01 verified empty initializes once. M02 negative version refuses. M03 unreadable metadata refuses. M04 unknown mode refuses. M05 verify mode performs zero writes. M06 newer schema refuses. M07 modified historical checksum refuses. M08 concurrent migrators commit one history entry. M09 crash between DDL and history leaves neither committed. M10 lossy downgrade refuses. M11 restored revocation watermark cannot decrease. M12 budget exhaustion preserves committed prefix. M13 ledger balances and scope survive upgrade. M14 backend conformance produces equivalent planner decisions.

## Freeze gate
Inspect actual migration SQL, history schemas, backend lock semantics, deployment configuration and consumers; execute crash, restore and concurrency tests. Existing negative-version test must be replaced, not preserved as normative behaviour. No implementation or test execution in this batch.


## Batch 390 — Strict schema version and verify-mode planning

### 14.1 Document identity

**Work package** Strict schema version and verify-mode planning · P2, P8 and P9

**Status and readiness** D4 implementation-ready, isolated strict planner, proposed local design for review. Target D4.

**Source path** `rust/crates/adapters/database/src/migrations.rs` · **Design path** `docs/design/components/rust/crates/adapters/database/src/migrations.rs.md`

**Source revision** `0801fdb6807c99f985a6a8ace878cf9de42345c6` · **Git object** `8f8d74f87026729f440757ccd42bdedab2cdf265` · **Review** Complete planner source and both provider discovery/application call paths reviewed.

**Authority and responsible component** Database adapter owns pure migration planning. Provider discovery and migration execution are separately qualified.

The accepted repository ADRs govern this supplement. Proposed interfaces and test names below describe future work.

### 14.2 Purpose and scope

Define a pure checked migration decision that distinguishes fresh, known and corrupt stores. Preserve legacy wrappers while provider adoption is qualified.

### 14.3 Existing implementation

plan treats all negative values as fresh and casts nonnegative i64 to usize. decide splits apply versus verify after planning. mode_from_env defaults any unrecognized value to Apply. Existing tests assert legacy handling of -1.

### 14.4 Architectural design

Introduce additive strict types and a pure strict decision. Provider discovers or verifies source facts, planner owns only transition choice. Preserve existing exported variants and tests during migration.

### 14.5 Directory and file structure

Keep the isolated functions and tests in migrations.rs. SQLite and PostgreSQL own source probes, locks and transactions. Startup sets explicit policy.

### 14.6 File-level specifications

Define SchemaObservation::{VerifiedFresh, Recorded(i64), Invalid}, StrictSchemaMode::{Apply, Verify}, StrictSchemaDecision::{UpToDate, Apply {from:usize,to:usize}}, and StrictSchemaError::{InvalidObservation, NewerSchema {found:i64,known:usize}, VerifyRequiresMigration {from:usize,to:usize}, InvalidMode}. Inputs use the existing step slice length. Expose parse_strict_mode(Option<&str>) and decide_strict(observation, known:usize, mode).

### 14.7 Behavioural contracts

Mode None selects Verify. Trim ASCII whitespace and compare apply or verify using ASCII case-insensitive equality; empty and anything else return InvalidMode. VerifiedFresh maps to version 0. Invalid or any negative Recorded yields InvalidObservation. Compare nonnegative Recorded as a wide unsigned integer against known without truncation, then convert only after bounds check. At equality return UpToDate. Behind in Apply returns half-open [from,to). Behind in Verify returns VerifyRequiresMigration. Ahead always returns NewerSchema. No mutation or environment access.

### 14.8 Data contracts

Versions are exact counters of applied steps. VerifiedFresh is supplied only from an actual provider data/metadata probe. Invalid includes duplicated or inconsistent metadata. Provider runtime decisions do not deserialize observation from request payloads.

### 14.9 Financial invariants

Planner does not read a ledger or permit a write. A planner result is input to authorized migration execution, with schema and persisted financial evidence protected separately.

### 14.10 Error handling

Structured failures carry only required version numbers. The input mode text stays out of production logs by default. Unknown version does not trigger downgrade or silent import.

### 14.11 Integration

Provider integration remains additive. Move SQLite and PostgreSQL individually to verified probes, explicit startup profiles and distinct runtime/migration permissions. Preserve compatibility until adopters are qualified.

### 14.12 Migration

Existing writes and previous migration numbers stay unchanged when the strict functions are introduced. Provider switching to strict mode needs documented rollout, verified backup and managed deployment configuration.

### 14.13 Security and privacy

Do not infer Apply from malformed or missing profiles. Never treat an arbitrary negative provider response as verified fresh in the strict path.

### 14.14 Resource management

Constant work apart from bounded mode string parsing. No schema scans, data allocations or I/O inside planner.

### 14.15 Implementation sequence

Add strict types and pure logic → qualify deterministic cases → stage provider adoption under separate contracts.

### 14.16 Verification

Plan verify_is_default, malformed_mode_refuses, negative_recorded_is_invalid, verified_fresh_applies_only_in_apply, equal_is_up_to_date, and version_above_usize_does_not_truncate. Run across supported pointer widths.

### 14.17 Acceptance criteria

D4 is limited to new pure functions and types. All inputs, output variants, range and refusal decisions are specified. Integration requires provider proof and actual tests.

### 14.18 Outstanding decisions

Provider bootstrap, verify-mode activation and rollback changes remain D2. No project tests or freeze.
