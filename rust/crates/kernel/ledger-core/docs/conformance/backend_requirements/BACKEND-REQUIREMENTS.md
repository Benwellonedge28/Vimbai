# Vimbai Ledger Core — Backend Requirements

## As built, 2027-01-01

This section states what the code and tests show today. The design below it is kept as written.

### Purpose

What a store must guarantee for the ledger's rules to hold once entries are written. Requirements: sections 24, 25, 38 and 83 of
[RECONCILED-REQUIREMENTS.md](../../../RECONCILED-REQUIREMENTS.md). Database (`rust/crates/adapters/database`) owns the executable tests;
this page states what they must show, for Postgres and SQLite alike (ADR-007, ADR-011).

| Requirement | Meaning | Test in Database |
| --- | --- | --- |
| Atomic effect | An entry and all its lines are written together or not at all | rollback checks in `tests/journal_append.rs` |
| One tip | Two appends racing for the same predecessor: one wins, the other is refused | `check_conflicting_appends` |
| Authoritative tip | The tip read for a new stamp is the store's, not a cache's | `check_authoritative_tip` |
| Uniqueness | A reference taken once in a source is refused a second time | `check_posting_identity` |
| Append only | No update or delete of a posted entry or line | Accounting offers no change to a posted entry; a store-level refusal test is open for P18 |
| Durability | An acknowledged write survives a restart | Postgres and SQLite commit semantics; a restart test is open for P18 |
| Isolation | A reader sees a whole entry or none of it | open for P18 |
| Uncertain outcome | A write whose answer was lost is found by reading, never assumed | posting receipts; a lost-answer test is open for P18 |

A backend that cannot meet a row is not used for a Book's journal.

## The design

**Status:** proposed normative design; implementation and independent qualification pending.

**Authority:** `LEDGER-DESIGN.md`, sections 24–25, 38, 83; latest alias dispositions control physical paths.

## Purpose and scope

Specify atomic effects, uniqueness, isolation, durability and uncertain outcome contracts; Database owns executable backend tests.

## Specific contract and counterexample

Backend transaction must atomically persist journal, effects, sequence/head, reversal uniqueness and idempotency outcome. Isolation must prevent conflicting plans from both succeeding. Durable success is returned only after commit. Inject failures at every persistence boundary and verify no partial effects; resolve uncertain commit by scoped operation identity. SQL and storage execution remain Database responsibilities.

## Ownership and assumptions

Common owns exact primitives; ledger-core owns financial predicates and commitment semantics; Database owns durable execution; Application composes authoritative context. External policy, identity, transport and replication are not reimplemented here. Historical evidence is interpreted using its original approved profile.

## Detailed normative requirements

The following retained source sections provide the complete applicable parent requirements. Their original numbering is intentional for traceability; later parent reconciliation decisions take precedence over superseded physical paths.

## 24. Concurrency integrity contracts

The kernel defines financial read dependencies and commit-time conditions, not locks, MVCC, scheduling or distributed locking. Database must enforce invariant-preserving isolation; Runtime coordinates bounded operational retries. Independent Books may execute concurrently; no global ledger lock is required. A validated plan is not an indefinitely reusable authority.

| File under concurrency_contracts/ | Exclusive contract |
|---|---|
| mod.rs | Export concurrency evidence contracts. |
| state_version.rs | Typed authoritative state revision using Common primitives. |
| expected_state.rs | Bind expected head, sequence and relevant state revisions. |
| preconditions.rs | Compose required commit predicates; reuse posting preconditions. |
| read_dependencies.rs | Identify account, period, policy, authority and history facts relied upon. |
| write_effects.rs | Reference transaction effect set, not a second write plan. |
| conflict.rs | Represent observed mismatch without financial success. |
| conflict_classification.rs | Distinguish stale state, duplicate, authority change and divergent history. |
| compare_and_swap.rs | Define expected-state equality and required atomic outcome. |
| fencing.rs | Bind externally issued authority epoch/fence to the plan. |
| isolation_requirements.rs | Specify protected financial dependencies and prohibited anomalies. |
| serialisation_requirements.rs | Require equivalent invariant-preserving serial execution where needed. |
| snapshot_binding.rs | Bind all context facts to compatible authoritative snapshots. |
| atomic_group.rs | Reference transaction/atomic_group.rs; no duplicate group implementation. |
| stale_validation.rs | Reject plans whose required state has changed. |
| retry_equivalence.rs | Delegate payload identity to transaction/idempotency; require fresh validation when state changes. |
| concurrent_reversal.rs | Require atomic uniqueness of full reversal and applicable remaining-effect checks. |
| concurrent_period_closure.rs | Require period revision and eligibility at commit. |
| verification.rs | Verify supplied commit evidence against preconditions. |

MVCC and snapshot isolation are backend mechanisms, not proof of correctness: write skew, phantoms and stale reads must be prevented where they affect financial invariants. Optimistic CAS, pessimistic locks and serializable transactions are acceptable only if they satisfy the same contract. Deadlock retry must not duplicate a committed effect. If A validates while a period is open and B closes it first, A must be refused or revalidated under an explicitly permitted adjustment policy. Acceptance: competing head updates, reversal races, period closure, authority revocation, uncertain commits and independent Book execution tested against SQLite and PostgreSQL. No backend success claim based solely on pure kernel tests.

### 24. Requirement-preservation clarification

For every predicate read during validation, the commit contract must identify its protected revision or equivalent predicate protection, including absence checks and range reads. Database chooses the isolation mechanism; Core does not implement locking or retries. An unrelated Book update must not invalidate a plan unless an explicitly declared shared dependency changes.

## 25. Persistence integrity contracts

Database is the persistence authority. No SQL, SQLite/PostgreSQL connections, pools, migrations, WAL, storage engines or filesystem persistence in Core. Future supported backends must satisfy the same financial contract; unsupported capabilities fail closed. Neo4j remains legacy read-only under ADR-007.

| File under persistence_contracts/ | Exclusive contract |
|---|---|
| mod.rs | Export backend-neutral requirements. |
| immutable_record.rs | Reference immutable model and prohibit destructive updates. |
| append_contract.rs | Require append-only authoritative financial history. |
| atomic_commit.rs | Require all effects, head, uniqueness and idempotency outcome in one atomic boundary. |
| durability_requirements.rs | Specify declared failure model and evidence required before final acknowledgement. |
| uniqueness_requirements.rs | Require scoped journal, operation and reversal uniqueness. |
| sequence_requirements.rs | Require checked progression under the approved sequence profile. |
| predecessor_requirements.rs | Delegate predecessor verification to integrity history. |
| commit_receipt.rs | Reference canonical transaction receipt; no competing receipt type. |
| snapshot_contract.rs | Bind snapshot scope, revision and completeness evidence. |
| history_completeness.rs | Delegate completeness proof to integrity verification. |
| projection_consistency.rs | Require derived views to identify source head and freshness. |
| migration_requirements.rs | Require historical meaning and commitment preservation. |
| corruption_evidence.rs | Represent malformed or inconsistent persisted financial records. |
| verification.rs | Check supplied persistence evidence, not perform storage operations. |

A durable receipt must bind operation identity, scope, exact effects, committed sequence/head and format version. It must originate from the authoritative commit boundary; a prepared plan or fabricated caller receipt is insufficient. Database must atomically persist provisional account creation where applicable under ADR-015. Acceptance: backend conformance for rollback, duplicate retries, power loss, migration, concurrent updates and receipt lookup. A projection failure cannot undo a committed journal or cause reposting; rebuild from authoritative history.

### 25. Requirement-preservation clarification

A receipt verifier must distinguish evidence of a durable authoritative commit from a structurally valid receipt supplied by an untrusted party. Backend capability declarations alone are insufficient. Database owns durable outcome lookup and atomic uniqueness; the canonical transaction receipt is reused throughout persistence, offline and distributed contracts.

## 38. Testing architecture

The following existing proposed test inventory is retained. Each file is an executable integration test target or shared test support module, not an alternative production implementation. All financial fixtures use exact decimal strings and the Common Money constructor; no floating-point fixtures enter authoritative paths. Test failures must identify invariant, contract version and reproducible seed without disclosing customer data.

| Test file under `tests/` | Required coverage |
|---|---|
| foundation.rs | Typed identifiers, scope, version dispatch, evidence completeness and structured errors. |
| exact_money.rs | Arbitrary supported scale and magnitude, strict parsing, exact equality, rejected precision loss and no default zero. |
| double_entry.rs | Positive single-sided lines, minimum structure, exact totals, invalid references and imbalance. |
| compound_journals.rs | Multiple debit and credit lines, permutation semantics, conservation and indivisible effects. |
| journal_integrity.rs | Immutable payload, unique line identity, provenance and lifecycle bindings. |
| posting_contracts.rs | Intent-to-effect binding, stale preconditions, rejection and durable receipt distinction. |
| transaction_identity.rs | Scope-bound operation identity, canonical fingerprint and atomic group completeness. |
| idempotency.rs | Equivalent retry, conflicting reuse, existing outcome and uncertain outcome resolution contract. |
| currency_integrity.rs | Historical/current/future currency identifiers, denomination versions, functional currency and explicit conversion evidence. |
| allocation_conservation.rs | Exact residual assignment, split conservation and refusal of implicit rounding. |
| dimensions.rs | Versioned dimension references, scope, extensibility and canonical order. |
| accounting_constraints.rs | Applicable policy evidence, unsupported policy refusal and account-purpose bindings. |
| period_constraints.rs | Open/closed/adjustment periods, backdating and concurrent closure preconditions. |
| balance_integrity.rs | Exact signed movements, opening/closing conservation and derived projection discrepancies. |
| exact_reversals.rs | Exact multiset matching including duplicate lines, currency, dimensions, scope and original identity. |
| adjustments.rs | Append-only correction, reclassification conservation and restatement linkage. |
| canonicalisation.rs | Versioned bytes, type boundaries, optional fields, exact decimals and deterministic ordering. |
| hash_chains.rs | Historical vectors, genesis, predecessor continuity, duplicates, forks and altered records. |
| merkle_proofs.rs | Inclusion and consistency, malformed proofs and unsupported algorithms, conditional on approved format. |
| checkpoints.rs | Trusted reference binding, sequence/scope mismatch and untrusted checkpoint refusal. |
| temporal_integrity.rs | Effective versus recorded time, corrections and historical policy binding. |
| concurrency_contracts.rs | Expected state, read dependencies, fencing and stale validation refusal. |
| persistence_contracts.rs | Pure atomicity, uniqueness, durability evidence and receipt verification contracts. |
| distributed_contracts.rs | Participant completeness, partial outcomes, authority epochs and finality evidence. |
| offline_contracts.rs | Standalone authority, delegated shared authority, provisional effects and divergent history. |
| security_contracts.rs | Exact approved intent, scope, evidence freshness, replay and modified payload refusal. |
| reconciliation_contracts.rs | Movement/control totals, completeness and discrepancy evidence; no independent reconciliation engine. |
| recovery_contracts.rs | Replay equivalence, snapshot/checkpoint binding, missing history and activation refusal. |
| interoperability.rs | Portable identities, versioned manifests, import/export equivalence and unsupported versions. |
| resource_exhaustion.rs | Explicit budget refusal, bounded working sets, cancellation and no partial success. |
| deterministic_execution.rs | Same input/context/version yields same output across supported targets and execution orders. |
| compatibility.rs | Historical hash and receipt vectors, deprecated facade delegation and migration equivalence. |
| property_tests.rs | Generated balanced journals, conservation, exact reversal involution and mutation rejection. |
| regression_tests.rs | Every confirmed historical defect with a minimal reproducer and corrected expected result. |

### 38.1 Shared test support

`tests/support/` retains `mod.rs` (controlled test exports), `fixtures.rs` (versioned synthetic fixtures), `journals.rs` (valid and deliberately invalid journal builders), `amounts.rs` (exact decimal constructors), `policies.rs` (explicit synthetic policy evidence), `snapshots.rs` (state and period snapshots), `histories.rs` (ordered and corrupted histories), `checkpoints.rs` (trusted and untrusted reference fixtures), `generators.rs` (reproducible property generators), and `assertions.rs` (invariant-aware assertions). Builders must call production constructors for valid values; malformed fixtures must be isolated at the actual decoding or validation boundary. No test helper may be linked as a production authority.

### 38.2 Required adversarial tests

Extremely large and tiny amounts must remain exact within explicit budgets; unsupported scale at a versioned interchange boundary must be rejected, not rounded. Unbalanced compound journals, duplicate reversal multiplicity mismatch, changed approved payload, altered predecessor, invalid currency combination, conflicting operation identity, stale period evidence, unauthorised cross-Book effects, malformed proofs and unsupported versions must fail. Truncation and full history replacement must be detected against independently trusted evidence; without it completeness and authenticity remain unestablished. Excessive input must yield explicit exhaustion. Historical migration must preserve original meaning and commitments. Add cases for invalid decimal becoming zero, historical redenomination ambiguity, missing receipt evidence, duplicate concurrent reversal, partial distributed finality, stale delegated authority and cancellation during streaming verification.

### 38.3 Cross-repository test ownership

Core owns exact accounting properties and financial proof semantics; Common owns monetary representation; Database owns actual races, deadlocks, isolation, atomicity, durable uniqueness and power-loss tests; Security/Application own authorization bypass and commit enforcement; Tenancy/Application own tenant isolation; distributed infrastructure and Offline Sync own network partitions and replication; Local Runtime and Offline Sync own device recovery; backup and persistence components own restoration execution; Application owns complete accounting workflows; Accounting owns regulatory conformance. Approved cryptographic providers own primitive conformance, with Core testing financial commitment bindings. Shared conformance vectors shall be consumed rather than independently redefined. SQLite and PostgreSQL must pass the same applicable financial contract cases, with backend-specific failure injection and explicit capability refusal. A pure test cannot establish physical durability.

### 38.4 Qualification evidence register

Retain the original 25 qualification gates, each initially unestablished for this replacement design until actual evidence is attached:

1. Exact monetary arithmetic.
2. Double-entry property tests.
3. Compound journal conservation.
4. Currency and rounding integrity.
5. Exact reversal multiplicity.
6. Accounting constraint validation.
7. Canonical encoding determinism.
8. Historical hash compatibility.
9. Trusted checkpoint verification.
10. Merkle inclusion and consistency (if approved and enabled).
11. History replacement detection.
12. Independent evidence verification.
13. SQLite conformance.
14. PostgreSQL conformance.
15. Concurrent period closure.
16. Idempotency and replay.
17. Security evidence binding.
18. Offline history reconciliation.
19. Distributed outcome verification.
20. Crash and power-loss integration tests.
21. Corruption and restoration tests.
22. Schema migration verification.
23. Fuzz and resource exhaustion tests.
24. Performance and endurance tests.
25. Complete accounting workflow verification.

Each gate records owning component, invariant IDs, test identifier, commit, toolchain, configuration, reproducible command, result and evidence location. Conditional capabilities may be marked not applicable only with explicit rationale and proof that unavailable capabilities cannot be advertised or used. Existing tests are not presumed absent. No gate is marked passed by this document alone.

## 83. Database boundary and atomic commitment conformance

Evidence: complete `rust/crates/adapters/database/DATABASE-DESIGN.md` retrieved at the same revision (123,123 characters). Sections 28–52 and especially 40–43 define financial persistence boundaries. ADR-007, ADR-010 and ADR-011 remain binding.

| Database capability | Core contract | Required acceptance |
|---|---|---|
| Scope and authority (28–29) | Bind authoritative Book and state revision | Cross-Book substitutions rejected before durable write |
| Encoding and Money (30–32) | Canonical financial commitment schema; Common exact types | SQLite/PostgreSQL preserve exact values and canonical evidence; no float coercion |
| Schema and transactions (33–36) | Validated effect set and preconditions | Journal, head, reversal uniqueness and receipt commit atomically or not at all |
| Concurrency (37–38) | State dependencies and conflict semantics | Concurrent writers cannot commit stale heads, duplicate reversals or invalid effects |
| Idempotency (39) | Operation identity and canonical payload equivalence | Same intent returns original durable result; conflicting payload rejected |
| Commitment (40–43) | Single pure validator and commitment plan | No generic writer bypass; revalidate or reject changed authoritative state |
| Immutability (44) | Historical transition invariants | No update/delete path rewrites posted effects |
| Queries/indexes/streaming (45–47) | Completeness verification contract | Pagination has stable cutoff and no silent truncation |
| Temporal/snapshot/continuous (48–50) | Effective versus recorded semantics | Consistent snapshot evidence binds all relevant records |
| Migration (51–52) | Historical semantic and commitment verification | Migration preserves original commitments; unsupported versions fail closed |

Database implements locks, isolation, durable uniqueness, transactions, retry coordination, physical storage and recovery. Core must not implement SQL, connection pools, locks across processes, replication, schema migrations or transaction managers. A pure precondition check is not isolation; a prepared commitment is not a receipt; a timeout is not rollback. After ambiguous outcome, the database resolves durable operation identity before any retry. The application must not publish a successful financial result before authoritative commit evidence. SQLite and PostgreSQL must run the same conformance vectors against real backends; fake backend success is insufficient. Backend capability gaps refuse unsupported guarantees. No new storage backend is authorised by this specification.

## Acceptance and evidence

Apply the acceptance criteria in the retained sections and the parent sections 88.11–88.18. Record canonical path, test revision, exact input, expected and observed outcome, evidence artifact and reviewer. No test or proof execution is claimed by this document.

## Revision history

- Initial supporting design: derived from Semantic Review 4 and the frozen 300-finding master reconciliation. Open source-level qualification remains binding.


## Individual qualification — batch 3

These obligations refine the controlling design; they do not establish executed evidence or transfer external ownership.

### BR-Q01 — Persistence boundary

**Parent invariants:** LC-039, LC-043.

**Normative requirement:** Database alone executes durable writes; core supplies pure plans and predicates. Require all writer paths to use the approved commitment boundary.

**Minimum acceptance scenario:** A generic writer bypassing validation blocks qualification.

**Evidence status:** pending execution and independent review.

### BR-Q02 — Atomic protection

**Parent invariants:** LC-021, LC-024.

**Normative requirement:** Protect operation identity, expected head, dependency versions and full effect set in one atomic transaction or equivalent proven mechanism.

**Minimum acceptance scenario:** Concurrent stale plan must fail without partial effects.

**Evidence status:** pending execution and independent review.

### BR-Q03 — Durable receipts

**Parent invariants:** LC-022, LC-023.

**Normative requirement:** Persist operation identity and outcome binding atomically with effects; resolve uncertainty using authoritative storage.

**Minimum acceptance scenario:** A transport acknowledgement is not a durable receipt.

**Evidence status:** pending execution and independent review.

### BR-Q04 — Scoped storage

**Parent invariants:** LC-010, LC-041.

**Normative requirement:** Enforce book and organization scope on reads, writes and uniqueness constraints with authoritative context.

**Minimum acceptance scenario:** Same identifier in another book must not resolve as local evidence.

**Evidence status:** pending execution and independent review.

### BR-Q05 — Recovery and migration

**Parent invariants:** LC-025, LC-030, LC-049.

**Normative requirement:** Require crash-safe migration steps, historical commitment preservation and replay equivalence before activation.

**Minimum acceptance scenario:** Interrupted migration cannot expose a mixed schema as qualified.

**Evidence status:** pending execution and independent review.

### BR-Q06 — Capability disclosure

**Parent invariants:** LC-035, LC-036, LC-050.

**Normative requirement:** Declare isolation, durability and recovery capabilities per configuration; refuse unsupported guarantees and record fault tests.

**Minimum acceptance scenario:** A weaker configuration cannot inherit qualification from a stronger one.

**Evidence status:** pending execution and independent review.

## Cross-document consistency qualification — pass 1

The controlling physical inventory is LEDGER-DESIGN.md sections 88.14–88.18 and 88.23. Earlier paths are historical requirement references, not instructions to create additional files. Resolve the following aliases before assigning implementation or verification work. All original obligations remain binding.

No explicit reference to the 32 reconciled source aliases was detected in this document by literal path matching.

The parent design controls ownership; approved ADRs control compatibility. This review does not certify semantic equivalence or executed conformance.

## Cross-document consistency qualification — pass 2

Apply the controlling interpretations in LEDGER-DESIGN.md section 88.24, including protected absence before retry, current authorization for receipt disclosure, observational verification and external activation authority. The following minimum evidence dependencies supplement, not replace, the local acceptance scenarios. Historical test references resolve through the canonical inventory. Execution remains pending.

| Local obligation | Parent LC dependencies | Minimum verification targets |
|---|---|---|
| BR-Q01 | LC-039, LC-043 | `tests/regression_tests.rs` |
| BR-Q02 | LC-021, LC-024 | `tests/concurrency_contracts.rs`, `tests/posting_contracts.rs` |
| BR-Q03 | LC-022, LC-023 | `tests/idempotency.rs`, `tests/persistence_contracts.rs` |
| BR-Q04 | LC-010, LC-041 | `tests/foundation.rs`, `tests/security_contracts.rs` |
| BR-Q05 | LC-025, LC-030, LC-049 | `tests/compatibility.rs`, `tests/hash_chains.rs`, `tests/recovery_contracts.rs` |
| BR-Q06 | LC-035, LC-036, LC-050 | `tests/regression_tests.rs`, `tests/resource_exhaustion.rs` |

## Cross-document consistency qualification — pass 3

Persist only validated effect sets; enforce protected account dependencies atomically, including approved provisional account creation. Do not implement a second financial validator.

| Obligation | Parent invariant | Canonical predicate | Minimum test |
|---|---|---|---|
| JG-01 | LC-005 | `src/invariants/double_entry/non_negative.rs` | `tests/double_entry.rs` |
| JG-02 | LC-006 | `src/invariants/double_entry/line_structure.rs` | `tests/double_entry.rs` |
| JG-03 | LC-007 | `src/invariants/double_entry/line_structure.rs` | `tests/compound_journals.rs` |
| JG-04 | LC-011 | `src/invariants/scope/account.rs` | `tests/posting_contracts.rs` |

#### JG-01 — LC-005

For conventional debit/credit representation both exact amounts must be nonnegative. Reject a negative side even if net totals balance. A signed external movement must be explicitly normalized by its owning adapter before validation; never take absolute values silently.

Negative acceptance: Debit -1, credit 0; debit 0, credit -1; balanced journal containing negative lines: all refuse.

#### JG-02 — LC-006

Exactly one side of a monetary line must be strictly positive and the other exactly zero. Do not net two positive sides into one or accept them because the journal balances.

Negative acceptance: Debit 10 and credit 10 on one line refuses; separate debit and credit lines may pass this predicate only.

#### JG-03 — LC-007

A monetary line with both sides zero is invalid; an empty monetary journal cannot establish a financial posting. Nonmonetary metadata belongs outside monetary lines. Do not discard invalid lines to manufacture a successful validation.

Negative acceptance: Zero-only line among valid lines, empty journal, and decimal zero with trailing zeros refuse as monetary movements.

#### JG-04 — LC-011

Every monetary line requires authoritative account evidence bound to its identifier, book, applicable effective policy and protected dependency version. Missing, foreign or mismatched evidence cannot verify; stale evidence requires revalidation or refusal. Account creation and lifecycle remain external; approved provisional creation must be bound to the same atomic effect set.

Negative acceptance: Unknown account, same identifier in another book, stale account version and unbound provisional account all prevent verified commitment.

Execution evidence remains pending.


## Cross-crate ownership qualification (88.26)

The controlling interface contracts are in `LEDGER-DESIGN.md` section 88.26. The following acceptance scenarios are mandatory for this document’s scope; evidence remains pending.

- XO-05 (Database): Crash after commit before response resolves the original outcome without duplicate effects.
- XO-06 (Application): Concurrent policy change invalidates a prepared plan before durable commitment.
- XO-07 (Security and access control): A valid authorization for a different book cannot authorize commitment.
- XO-09 (Books): Changing book configuration cannot reinterpret an existing committed entry.
- XO-10 (Runtime): Cancellation after submission is not reported as durable failure without outcome evidence.
- XO-11 (Offline-sync): Two divergent provisional histories cannot both become final by local validation alone.


## Comprehensive semantic consistency — section 88.39

These controlling interpretations refine existing obligations; no prior requirement is removed. Acceptance remains pending execution.

- **SC-05:** Validation certificate binds intent and preconditions, not durability. Only authoritative persistence execution can supply durable receipt evidence; Core verifies its binding. Acceptance: Crash after validation but before persistence must not return committed status.
- **SC-06:** Unknown outcome is not rejection. Retry requires authoritative outcome resolution or atomic idempotency enforcement; receipt disclosure requires current authorization. Acceptance: Lost response plus revoked actor must not duplicate effects or disclose receipt.


## Interface and ownership consistency — section 88.40

Controlling design interpretations; executable acceptance pending.

- **SC-15 — Commitment interface:** Pure preparation binds the validated effect set and expected state. Database executes the complete plan atomically; receipt verification checks evidence rather than minting a receipt. Final signature names remain subject to consumer review. Acceptance: A caller with only a prepared plan cannot obtain a committed outcome without authoritative persistence evidence. (Main design: 41.2; 75; 83.)
- **SC-20 — Concurrency interface:** Plan binds all financial read dependencies and effect set; persistence protects them through invariant-preserving isolation. Core specifies predicates, not locks or MVCC. Fresh context is required when dependencies change. Acceptance: Concurrent period closure and posting cannot both succeed in an ordering that violates period eligibility. (Main design: 24; 25; 83.)
- **SC-21 — Retry and resource interface:** Runtime owns scheduling and cancellation; Core receives explicit deterministic budgets and context. Retry equivalence uses the canonical idempotency predicate. Cancellation does not establish rollback or reset cumulative verification budget. Acceptance: Cancel after possible commit, retry same identity and resolve outcome without duplicate effects or falsely reporting rollback. (Main design: 13; 24; 32; 41.)
- **SC-22 — Trust boundary:** External identity and policy decisions are evidence bound to actor, operation, scope and applicable revision. Core does not implement policy evaluation; Application and persistence enforce authoritative context and commit-time conditions. Acceptance: A valid decision for another operation or obsolete authority revision cannot authorize this plan. (Main design: 28; 42.4; 77.)


## Physical responsibility uniqueness — section 88.41

- **SC-29:** `posting/verification/receipt_binding.rs` / `transaction/verification/outcome.rs`. Consolidate delegation-only path. Posting supplies expected intent and effects to canonical outcome verification; never infer durability from preparation. Acceptance (pending): Receipt for a different effect set or scope fails.
- **SC-32:** `recovery_contracts/snapshot_verification.rs` / `persistence_contracts/snapshot_contract.rs`. Retain composition candidate only for recovery-specific history coverage and snapshot linkage; delegate snapshot predicates. Do not equate a valid snapshot with activation eligibility. Acceptance (pending): Valid snapshot with missing subsequent history cannot establish complete recovery.


## Monetary and distributed responsibility uniqueness — section 88.42

- **SC-43:** `src/concurrency_contracts/write_effects.rs` / `src/posting/effect_set.rs`. Retain only for concurrency-specific write footprint and dependency binding; no second effect set or plan. Acceptance (pending): A changed write footprint invalidates the expected-state evidence.
- **SC-44:** `src/persistence_contracts/predecessor_requirements.rs` / `src/integrity/history/predecessor.rs`. Retain backend obligation boundary for atomic predecessor protection; delegate actual predecessor comparison. Acceptance (pending): A valid predecessor at preparation but stale at commit must conflict.


## Portable, recovery and integrity ownership — section 88.43

- **SC-52:** `src/interoperability/migration_equivalence.rs` / `src/compatibility/verification.rs`. Consolidate. Use canonical pre/post migration comparison; portable transport supplies evidence without a second equivalence algorithm. Acceptance (pending): Equal totals with changed record identity fail equivalence.
- **SC-62:** `src/recovery_contracts/backup_manifest_binding.rs` / `src/interoperability/integrity_manifest.rs`. Retain conditional. Bind backup manifest to restoration scope and trusted history; reuse integrity manifest types and checks. Acceptance (pending): Manifest from another lineage cannot establish restoration eligibility.


## Canonical inventory baseline — section 88.44

Resolve physical references through the 46 terminal aliases and 617-path register in LEDGER-DESIGN.md §88.44. All existing obligations remain binding at canonical destinations. This document does not authorize separate delegation-only files, new compatibility facades, or source-level readiness claims. Distinct composition, module exports, test coverage and dependency order remain subject to qualification.


## Module hierarchy qualification — section 88.45

Apply MH-01–MH-06 in LEDGER-DESIGN.md §88.45 to this specification. Resolve historical aliases before assigning implementation ownership. Candidate module paths do not authorize public exports or bypasses of validated types. Source declarations, consumer compatibility and executable coverage remain unverified.


## Implementation prerequisite alignment (88.46)

G4 persistence interfaces are pure contracts; Database owns execution and must prove atomicity, isolation and durable outcomes. This is a proposed qualification prerequisite, not a verified import graph. Existing obligations remain binding.


## G0/G1 prerequisite qualification (main design 88.47)

Apply the canonical prerequisite register to this specification. Common owns exact monetary primitives; ledger vocabulary binds scope, currency, version and evidence without a competing representation. Resource budgets are cumulative; diagnostics cannot determine financial success. Historical currency and effective/recorded time must remain distinct. Verify this document’s applicable predicates against their existing acceptance obligations before dependent gates qualify. The register is a proposed semantic dependency subset, not a verified import graph. No new path or public export is approved by this update.


## G2 financial predicate prerequisites (main design 88.48)

Apply the G2 register to the applicable obligations in this document. Reuse exact Common monetary primitives and canonical scope, double-entry and conservation predicates. Corrections preserve original history and full reversal uniqueness; partial reversal remains unapproved. Period evidence is revision-bound and atomic enforcement belongs to persistence, not pure validation. Unsupported policy evidence must not be represented as verified. Qualification requires negative cases for mismatched scope, amounts, multiplicity and stale revisions. The proposed semantic prerequisites do not establish actual imports or executable conformance.


## G3 canonical evidence prerequisites (main design 88.49)

Apply the G3 register to applicable obligations in this document. Preserve versioned canonical bytes and exact decimal amounts; bind cryptographic evidence to scope, lineage and algorithm version. Trusted checkpoints require independently established trust; inclusion does not establish completeness. Security evidence must bind the actor, operation, policy revision and freshness without duplicating external authorization or key custody. Reject unsupported algorithms, substituted evidence and incomplete verification. Conditional privacy proof providers require approved capabilities. Proposed prerequisites do not establish executable conformance.


## G4 posting and atomic commitment prerequisites (main design 88.50)

Apply the G4 register to applicable obligations in this document. Pure validation and commitment planning must not claim persistence. Bind exact effects, scope, operation identity, payload and expected revisions to the plan; Database must enforce atomic preconditions and return durable evidence. Reject partial effects, stale revisions, conflicting reuse and fabricated receipts. Resolve uncertain outcomes before retry. Preserve exact decimal amounts and immutable history. Proposed prerequisites do not establish executable conformance.


## G5 distributed processing and recovery prerequisites (main design 88.51)

Apply the G5 register to applicable obligations in this document. Bind evidence to ledger lineage, scope, operation, authority and historical version. Provisional effects and partial cross-ledger outcomes are not final commitments. Reject stale fencing, incomplete replication, lossy conversion and unsupported versions. Reconciliation does not post; recovery must preserve acknowledged effects and verify replay equivalence before activation. General recovery verification remains distinct from activation. External components execute replication, persistence and restoration. Proposed prerequisites do not establish executable conformance.


## G6/G7 verification and public integration prerequisites (main design 88.52)

Apply the canonical prerequisite register to applicable obligations in this document. Full and incremental results must agree on exact financial effects, coverage and canonical evidence; vary partitions and chunk boundaries, invalidate stale context and preserve cumulative budgets. Independent verification requires independently trusted inputs and explicit completeness and assurance. Legacy facades delegate to canonical predicates and cannot authorize lossy posting. Public export and consumer migration qualification remain pending; no new public API is approved by this register.


## Qualification artifact alignment (88.53)

Require actual backend isolation, durability and recovery evidence. All 70 G8 artifact contracts are registered in the main design; no executable evidence is claimed. Existing obligations remain binding.


## Public API boundary qualification (main design §88.54)

Backend receives opaque plans and returns raw durable evidence; no unchecked trusted receipt constructor. All PE-01–PE-12 rules apply; proposed visibility does not certify actual Rust exports. Preserve earlier obligations and require source-level qualification before release.


## Protected public contract qualification (main design §88.55)

Atomic precondition recheck and authoritative durable evidence are mandatory. PT-01–PT-08 apply in addition to earlier obligations. Actual symbol enforcement remains unverified.


## Legacy interface migration qualification (main design §88.56)

Atomic reversal uniqueness and durable commitments survive cutover. LM-01–LM-08 supplement earlier requirements; executable qualification remains pending.


## Physical inventory qualification (main design §88.57)

No physical file may introduce database execution inside ledger-core. All PI-01–PI-08 gates apply; actual physical approval and executable evidence remain pending.


## Dependency-derived implementation sequencing (main design §88.58)

Verify backend isolation and durable receipts before cutover. The semantic waves are planning aids only; actual dependencies, external approvals and applicable G0–G8 qualification gates remain mandatory. Tests accompany implementation; failed checks block promotion.


## Final cross-document consistency (main design §88.59)

Apply CC-01–CC-12 as controlling interpretations of retained historical proposals. This document has 24 distinct explicit Rust/JSON path references: 23 canonical and 1 historical aliases; none unresolved under the stated audit scope. Historical alias references do not authorize duplicate files. All applicable earlier obligations remain binding at their canonical destinations. Structural agreement does not establish executable conformance or D4 readiness.


## Final replacement candidate qualification (main design §88.60)

Apply FR-01–FR-12 and the controlling precedence in §88.60. This specification contributes SQLite and PostgreSQL atomicity and recovery to the release evidence. Retain all prior obligations and report missing or indeterminate evidence as pending, not passed. Record source revision, configuration, evidence digest and independent reviewer for applicable acceptance results. Owner approval of the documentation does not establish implementation or D4 readiness. No physical creation or incompatible contract change is authorized by this candidate.
