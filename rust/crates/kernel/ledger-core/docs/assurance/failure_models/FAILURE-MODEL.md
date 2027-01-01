# Vimbai Ledger Core — Failure Model

## As built, 2027-01-01

This section states what the code and tests show today. The design below it is kept as written.

### Purpose

What happens to the ledger when something breaks, and which guarantee belongs to which part. Requirements: sections 24 to 30, 55 to 58
and 67 of [RECONCILED-REQUIREMENTS.md](../../../RECONCILED-REQUIREMENTS.md). Pure verification is the kernel's; physical durability,
isolation and recovery are the store's and are tested there.

| Failure | Expected outcome | Owner | Status |
| --- | --- | --- | --- |
| Crash before the store commits | Nothing was posted; the request can be made again and posts once | Database | Held elsewhere: `check_expense_receipt_rollback` and the other rollback checks in `rust/crates/adapters/database/tests/journal_append.rs` |
| Crash after commit, before the answer | Uncertain; a read by operation or receipt finds the entry; a second request is answered with it | Accounting, Database | Held elsewhere: posting receipts |
| Two posts racing for the same tip | One links to the tip; the other is validated again against the new tip | Database, Accounting | Held elsewhere: `check_conflicting_appends` and `check_authoritative_tip` in `rust/crates/adapters/database/tests/journal_append.rs` |
| Corrupted entry on disk | Verification breaks at that entry and names its position | Kernel | Held (`a_changed_entry_breaks_the_chain_where_it_changed`) |
| Missing entries at the end | Found short against a trusted checkpoint | Kernel | Held in the kernel (CHK-01) |
| Work budget runs out mid-check | `BudgetExhausted`; no partial result is reported as success (LC-020) | Kernel | Held in code; no test drives it yet |
| Kept balance disagrees with entries | `BalanceDiscrepancy`; the entries win | Kernel | Held |
| Network partition between devices | Provisional on the device; final only when the server accepts | Offline Sync | Open |
| Restore from a backup | Verified against its own chain and a checkpoint before use | Recovery contracts, Database | Open |

The kernel never reports that an entry is durable; only a store receipt does.

## The design

**Status:** proposed normative design; implementation and independent qualification pending.

**Authority:** `LEDGER-DESIGN.md`, sections 24–30, 55–58, 67; latest alias dispositions control physical paths.

## Purpose and scope

Specify crash, partition, corruption, exhaustion, uncertain commit and recovery outcomes; distinguish pure verification from physical guarantees.

## Specific contract and counterexample

Failure matrix: crash before commit → no durable effects; crash after commit before reply → resolve by operation identity; partition without authority → provisional or refused; corrupt history → failed verification; exhausted budget → incomplete; missing recovery evidence → no activation. Database and runtime execute recovery; kernel verifies evidence.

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

## 26. Distributed financial integrity

No Raft, Paxos, networking, leader election or consensus implementation in Core. Application and approved infrastructure coordinate distributed workflows. Financial scope and authority lineage remain explicit; no assumption of global atomicity across independent databases.

| File under distributed_contracts/ | Exclusive contract |
|---|---|
| mod.rs | Export distributed financial evidence. |
| authority_reference.rs | Bind approved authority and epoch; no election. |
| replica_reference.rs | Identify supplied replica evidence. |
| ledger_identity.rs | Bind permanent ledger lineage and Book scope. |
| partition_reference.rs | Identify declared partition context without network discovery. |
| sequence_binding.rs | Reuse authoritative sequence and predecessor checks. |
| causal_evidence.rs | Bind supplied causal dependencies, not infer from wall clocks. |
| ordering_requirements.rs | Require approved lineage ordering and reject ambiguous finality. |
| fencing_requirements.rs | Delegate fence binding to concurrency contracts. |
| checkpoint_agreement.rs | Compare verified checkpoints under the same scope/profile. |
| conflicting_history.rs | Identify incompatible authoritative branches without selecting a winner. |
| finality_evidence.rs | Require approved authority evidence and durable participant receipts. |
| replication/mod.rs | Export financial segment contracts. |
| replication/segment_contract.rs | Bind segment scope, start/end and format. |
| replication/completeness.rs | Reuse integrity completeness checks. |
| replication/predecessor_binding.rs | Verify segment joins against trusted head. |
| replication/verification.rs | Compose segment checks; no transfer. |
| cross_ledger/mod.rs | Export participant effect contracts. |
| cross_ledger/transaction_binding.rs | Bind workflow identity and declared participant set. |
| cross_ledger/participant_reference.rs | Identify independently authoritative ledgers. |
| cross_ledger/effect_commitment.rs | Bind each participant's exact financial effects. |
| cross_ledger/outcome_evidence.rs | Verify declared outcome against required receipts. |
| cross_ledger/partial_commit.rs | Identify committed subset without false atomicity. |
| cross_ledger/verification.rs | Compose participant verification results. |

Outcomes: Proposed (no commitment), Prepared (protocol preconditions established), Partially committed (some effects durable), Committed (all required participant receipts verified), Aborted (no committed effects under the declared abort contract), Compensated (new corrective effects recorded), Indeterminate (insufficient evidence). Compensation is not rollback of immutable history. Acceptance: partition, delayed receipt, duplicate participant, conflicting epoch, incomplete participant set and compensation all preserve truthful outcomes. No finality inferred merely from a remote acknowledgement.

### 26. Requirement-preservation clarification

Participant finality is relative to the declared coordination protocol, participant set and authority epoch. A compensated workflow retains original committed effects and separately verified corrective effects; neither compensation nor an abort label can erase a partial commit. Core verifies evidence only; Application and approved distributed infrastructure own coordination.

## 27. Offline financial integrity

Independent offline Books can commit locally under their own authority. Disconnected shared replicas require explicit delegated authority and synchronization rules; absent authority, effects remain provisional. Offline Sync owns replication, transport and conflict workflows. Last-write-wins cannot overwrite committed financial history.

| File under offline_contracts/ | Exclusive contract |
|---|---|
| mod.rs | Export offline financial contracts. |
| authority_model.rs | Distinguish independent authority, delegated authority and provisional replica. |
| local_ledger_identity.rs | Reuse permanent ledger lineage identity. |
| replica_identity.rs | Bind replica reference from distributed contracts. |
| device_reference.rs | Bind authoritative device identity evidence. |
| delegated_authority_evidence.rs | Verify supplied scope, epoch and applicable validity constraints. |
| local_sequence.rs | Bind local sequence to approved lineage; no invented global order. |
| provisional_effect.rs | Represent uncommitted intent distinctly from final journal. |
| authoritative_effect.rs | Require normal commitment plan and durable receipt for local finality. |
| origin_binding.rs | Preserve origin and operation identity across synchronization. |
| duplicate_equivalence.rs | Reuse transaction idempotency equivalence. |
| conflict_classification.rs | Reuse concurrency and distributed conflict categories. |
| history_segment.rs | Reuse distributed segment contract. |
| reconciliation_evidence.rs | Bind verified imported history and externally resolved conflict outcome. |
| rejection_evidence.rs | Preserve refusal reason without inventing financial effects. |
| recovery_evidence.rs | Reference recovery verification evidence. |
| verification.rs | Compose offline authority and financial integrity checks. |

Acceptance: offline standalone posting works without central service; disconnected shared intent cannot masquerade as committed; replayed import is idempotent; expired or revoked delegation is handled according to approved authority policy; conflicting final branches are surfaced, not merged. Runtime and Security establish applicable trusted time and revocation semantics; Core cannot promise online revocation knowledge while disconnected.

### 27. Requirement-preservation clarification

Imported provisional intents must pass the normal authoritative posting path before becoming final. Imported already-final records must retain identity and original commitment and must not be reposted. Offline Sync owns conflict resolution and transfer; Identity, Tenancy and Security own delegation and revocation decisions. Core must not infer current online authority from stale offline evidence.

## 28. Financial security contracts

Core binds financial records to authoritative security evidence. Identity, RBAC, ABAC, Security, Tenancy and Application own authentication, permissions, MFA, policy evaluation, encryption and key custody. A valid signature is neither financial balance nor permission. A balanced journal is not proof of authority.

| File under security_contracts/ | Exclusive contract |
|---|---|
| mod.rs | Export financial evidence bindings. |
| actor_reference.rs | Bind authenticated principal reference supplied by authority. |
| authorisation_binding.rs | Bind authoritative permission result to operation and scope. |
| policy_binding.rs | Bind applicable security policy revision and decision evidence. |
| approval_binding.rs | Bind maker-checker or multi-person approval to exact canonical intent. |
| transaction_binding.rs | Reuse operation fingerprint and financial effect binding. |
| source_binding.rs | Bind originating document/event evidence without storing documents. |
| signature_evidence.rs | Consume approved signature verification evidence; no signature engine. |
| key_reference.rs | Preserve historical key identity and verification profile. |
| evidence_freshness.rs | Validate supplied authority revision and applicable time constraints. |
| scope_constraints.rs | Reuse financial scope predicates; no tenancy membership engine. |
| replay_constraints.rs | Reuse operation identity and idempotency checks. |
| disclosure_constraints.rs | Minimise financial diagnostic disclosure; no encryption implementation. |
| integrity_requirements.rs | Require exact binding of evidence to canonical payload. |
| commit_requirements.rs | Include authority and approval preconditions in commitment plan. |
| verification.rs | Compose evidence binding checks; missing or indeterminate evidence is not permission. |

Session revocation and key rotation require external authority evidence; historical verification uses the original applicable profile. Encryption at rest and end-to-end encryption remain external. Security audit receives financial evidence references. Acceptance: modified approved amount, wrong Book, wrong principal, stale policy, missing MFA evidence where required, replay and invalid signature evidence cannot pass authoritative posting. Do not trust client assertions as authoritative evidence.

### 28. Requirement-preservation clarification

Approval and permission evidence must bind the operation identity, exact intent, scope, relevant authority revision and applicable validity conditions. A verified signature alone is insufficient. External security authorities determine approval quorum, MFA, revocation and trust; the kernel checks binding and required evidence presence, not those policies independently.

## 29. Reconciliation integrity

Ledger Services owns ledger reading, matching, discrepancy reporting and reconciliation workflows. Core provides pure predicates only. Common owns generic arithmetic; no second balance authority or reconciliation service.

| File under reconciliation_contracts/ | Exclusive contract |
|---|---|
| mod.rs | Export pure reconciliation evidence contracts. |
| balance_evidence.rs | Bind supplied balance to scope, cutoff and source head. |
| movement_evidence.rs | Bind exact committed movement set. |
| control_total.rs | Delegate exact total comparison to balance integrity. |
| subsidiary_reference.rs | Identify subsidiary journal evidence. |
| control_account_reference.rs | Bind externally resolved account-purpose identity under ADR-018. |
| discrepancy.rs | Represent exact difference and evidence gaps without automatic adjustment. |
| matching_evidence.rs | Verify supplied match identities and amount conservation; no matching workflow. |
| completeness.rs | Require declared coverage and reuse history completeness predicates. |
| intercompany_evidence.rs | Bind independently verified participant evidence without cross-currency summation. |
| projection_evidence.rs | Bind derived projection to authoritative source head. |
| history_comparison.rs | Compare canonical history commitments under compatible profiles. |
| verification.rs | Compose checks and distinguish mismatch from incomplete evidence. |

Acceptance: stale projection, missing subsidiary movements, wrong control account, mismatched currency and partial history are distinguishable. Corrective entries follow ordinary Accounting and posting contracts; no reconciliation operation directly changes committed history.

### 29. Requirement-preservation clarification

A reconciliation comparison must declare scope, currency, cutoff, source head and coverage before equality is meaningful. Operational tolerances belong to Ledger-services or Accounting and cannot relax exact posting invariants. Missing coverage is indeterminate, not a zero discrepancy. Reuse balance and history predicates rather than creating new aggregators.

## 30. Recovery and resilience contracts

Database and Runtime own backup execution, disaster recovery, repair, failover and infrastructure health. Core verifies financial restoration and never claims recovery from missing evidence. Historical replay preserves original canonical bytes and financial meaning; it does not repost transactions.

| File under recovery_contracts/ | Exclusive contract |
|---|---|
| mod.rs | Export financial recovery requirements. |
| failure_classification.rs | Distinguish missing, corrupt, divergent and uncertain financial evidence. |
| recovery_boundary.rs | Bind declared recovery scope and target commitment. |
| last_verified_state.rs | Reference trusted checkpoint and verified head. |
| history_reconstruction.rs | Validate supplied reconstructed sequence using integrity predicates. |
| replay_requirements.rs | Require original identities, formats and order; no new financial effects. |
| replay_equivalence.rs | Compare reconstructed financial effects and original commitments. |
| snapshot_verification.rs | Reuse snapshot and history evidence contracts. |
| backup_manifest_binding.rs | Bind supplied backup manifest to ledger scope and expected head; no backup I/O. |
| checkpoint_verification.rs | Delegate to integrity checkpoint verifier. |
| missing_history.rs | Identify missing ranges against declared trusted coverage. |
| corrupted_history.rs | Report invalid canonical records or commitment mismatches. |
| divergent_history.rs | Reuse conflicting-history predicates. |
| restoration_requirements.rs | Require verified history, receipts, uniqueness and authoritative scope. |
| migration_verification.rs | Delegate historical compatibility and migration checks. |
| activation_verification.rs | Produce financial verification evidence for external activation decision. |

Required failure behaviour: power outage must not yield invalid committed history; application crash requires deterministic replay; corruption must be detected where trusted evidence permits; interrupted posting must not fabricate effects; storage exhaustion must not leave partial authoritative records; memory exhaustion must produce controlled refusal; replication failure must expose gaps or divergence; failed migration must preserve financial meaning and commitments; invalid backup must not receive verified status; ransomware restoration must be checked against independently trusted evidence. A valid hash chain alone does not prove completeness. Unknown commit outcomes require durable lookup before retry. Acceptance: crash injection at every commit boundary, corrupted/truncated backup, stale checkpoint, unsupported historical format, divergent history, duplicate replay and restoration of idempotency records. Operational tests belong to backend and runtime suites; pure Core tests verify evidence semantics.

### 30. Requirement-preservation clarification

Recovery activation requires verification against a trusted reference covering the intended restoration scope, including durable operation identities and reversal uniqueness evidence where applicable. An incomplete or unverifiable restoration must remain non-authoritative. Database and Runtime own restoration and activation execution; Core supplies the financial verification result.

## 55. Financial threat modelling

Trust boundaries: untrusted client/import, authenticated application context, pure kernel, durable backend, replication transport, independent verifier and external trust anchor. Threat actors include unauthorized users, authorized insiders, compromised devices, malicious storage administrators and compromised signing authorities. Assets include journal integrity, scope, historical policy meaning, operation identity and confidential evidence. Security owns threat mitigation policy; kernel owns financial binding checks.

| Threat | Kernel detection/contract | External containment and evidence |
|---|---|---|
| Forged actor or approval | Reject absent/unbound trusted evidence | Identity/Security authenticate and revoke |
| Modified approved amount | Intent digest mismatch | Application reapproval |
| Replay or cross-Book substitution | Scope and operation binding | DB uniqueness and access enforcement |
| Entire chain replacement | Trusted checkpoint mismatch; otherwise assurance limited | Independent anchor custody |
| Compromised signing key | Verify historical key status evidence, distinguish unknown | Security revocation and incident review |
| Malicious import or proof | Strict parsing, version and budget checks | Wire/import isolation |
| Confidential evidence leakage | Minimal redacted diagnostic output | Security access and telemetry controls |

Threat model must record residual risks: colluding authorities, compromised anchors and false source facts cannot be ruled out by balance or hash checks alone. Reassess after protocol, authority or dependency changes.

## 56. Failure modelling and containment

| Failure | Required outcome | Recovery acceptance |
|---|---|---|
| Power loss/crash before durable commit | No partial authoritative effects | Replay proves absence or full commit |
| Response lost after commit | Indeterminate client outcome | Original durable receipt recovered |
| Disk full / memory budget exhausted | Explicit failure or unknown if commit submitted | No fabricated success; verify durable state |
| Clock rollback | No sequence regression or inferred ordering from wall time | Trusted sequence and time evidence |
| Concurrent reversal/period change | One valid protected outcome or retry | Exact multiplicity and current period verified |
| Corruption/missing history | Incomplete or failed assurance | Trusted anchor and complete reconstruction |
| Replica divergence | No silent merge of authoritative histories | Explicit authority and conflict disposition |
| Interrupted migration/downgrade | Refuse incompatible activation | Historical bytes and semantic equivalence verified |
| Credential compromise | Evidence validity assessed under applicable policy | Security incident disposition; no destructive rewrite |

For every failure record detection point, affected scope, safe refusal/degradation, recovery owner, required evidence and test oracle. Runtime and infrastructure execute containment and restoration; kernel verifies financial consequences. Do not assume an interrupted write is absent.

## 57. Financial consistency models

Authoritative posting requires invariant-preserving serialization of conflicting effects, not necessarily a global serializable database mode. Snapshot isolation alone is insufficient when disjoint writes depend on shared predicates. Bind account existence and role, period state, predecessor, reversal uniqueness, opening-balance uniqueness, scope and any policy-dependent read set to the commit. Database must protect predicate reads against phantoms and write skew using supported mechanisms and prove equivalence through conformance tests. Independent Books may progress concurrently. Read projections identify snapshot/head and lag; eventual consistency is acceptable only for explicitly labelled projections or provisional replicas, not final posting invariants. No claim of linearizable distributed reads without evidence. Test concurrent account deletion, role reassignment, period closure, duplicate operation and predecessor races.

## 58. Transaction linearisation and finality

The linearisation point for a local authoritative posting is the backend atomic commit that establishes the complete effect set, predecessor, protected state changes, operation index and durable receipt. Kernel preparation is not this point. Backend durability acknowledgement must match the declared deployment durability contract. A timeout, disconnect or crash after submission produces unknown outcome until resolved by operation identity. An identical retry must not append another entry. A conflicting retry is rejected. Distributed workflows require participant-bound outcome evidence and authority epochs; partial commit and compensation are distinct from atomic finality. Compensation is a new financial effect, not rollback of already committed history. No consensus implementation belongs here. Verify receipt-to-effect bijection and concurrent retry schedules, including lost acknowledgement and authority fencing.

## 67. Fault-injection and adversarial qualification

Inject failures before/after every durable write boundary, receipt creation, transaction commit, response delivery, migration step and replication activation. Test process kill, power-loss simulation, disk exhaustion, corrupted pages, malformed bundles, duplicate requests, stale epochs, concurrent reversals, phantom reads, clock rollback and missing history. Database and runtime own actual fault harnesses; kernel tests pure contracts and error classifications. For each run capture seed, schedule, fault point, backend configuration, expected invariant, recovered head and receipt outcome. Oracle: either complete valid committed effect set or proven absence, with unknown explicitly retained until resolved. Fuzz parsing and resource accounting with bounded budgets; no panics or false successful validation on malformed input. Benchmark exact workloads with declared hardware, no unsupported throughput claims.

## Acceptance and evidence

Apply the acceptance criteria in the retained sections and the parent sections 88.11–88.18. Record canonical path, test revision, exact input, expected and observed outcome, evidence artifact and reviewer. No test or proof execution is claimed by this document.

## Revision history

- Initial supporting design: derived from Semantic Review 4 and the frozen 300-finding master reconciliation. Open source-level qualification remains binding.

## Individual qualification — batch 2

These proposed obligations refine the retained requirements. They do not create a second implementation authority. Acceptance scenarios are mandatory future evidence, not executed tests.

### FM-Q01 — Precommit crash

**Parent invariants:** LC-024, LC-030.

**Normative obligation:** Database recovery must prove absence of authoritative effects or a complete committed outcome; kernel cannot infer rollback from process termination.

**Acceptance scenario:** Crash at each precommit write boundary; inspect recovered effects and head.

**Evidence:** record canonical owner, revision, input and observed result; status pending.

### FM-Q02 — Postcommit reply loss

**Parent invariants:** LC-022, LC-023.

**Normative obligation:** Persist outcome identity atomically with effects; Application resolves uncertainty before retry and does not publish fabricated receipt.

**Acceptance scenario:** Crash after commit before response; repeated request returns same outcome.

**Evidence:** record canonical owner, revision, input and observed result; status pending.

### FM-Q03 — Concurrent conflicting effects

**Parent invariants:** LC-021, LC-024.

**Normative obligation:** Database isolation protects all financial dependencies, including predicate reads; retry uses fresh validation where dependencies changed.

**Acceptance scenario:** Race two full reversals of one entry; at most one commits.

**Evidence:** record canonical owner, revision, input and observed result; status pending.

### FM-Q04 — Partition and fencing

**Parent invariants:** LC-031, LC-032.

**Normative obligation:** Shared replica without valid authority remains provisional or refused. Independent local authority is allowed only within its declared scope.

**Acceptance scenario:** Two disconnected replicas claim same authority; stale epoch cannot finalize.

**Evidence:** record canonical owner, revision, input and observed result; status pending.

### FM-Q05 — Corruption and restoration

**Parent invariants:** LC-025, LC-028, LC-030.

**Normative obligation:** Verify restored scope, trusted anchor, complete history and replay equivalence before activation. Quarantine or refuse incomplete evidence; never reset genesis silently.

**Acceptance scenario:** Restore snapshot missing committed suffix; activation blocked.

**Evidence:** record canonical owner, revision, input and observed result; status pending.

### FM-Q06 — Exhaustion and interruption

**Parent invariants:** LC-020, LC-035, LC-036.

**Normative obligation:** Resource exhaustion, cancellation and interrupted verification are explicit incomplete outcomes; continuation binds prior state and cumulative budget.

**Acceptance scenario:** Interrupt streaming verification and resume with changed input; reject continuation.

**Evidence:** record canonical owner, revision, input and observed result; status pending.

## Cross-document consistency qualification — pass 1

The controlling physical inventory is LEDGER-DESIGN.md sections 88.14–88.18 and 88.23. Earlier paths are historical requirement references, not instructions to create additional files. Resolve the following aliases before assigning implementation or verification work. All original obligations remain binding.

No explicit reference to the 32 reconciled source aliases was detected in this document by literal path matching.

The parent design controls ownership; approved ADRs control compatibility. This review does not certify semantic equivalence or executed conformance.

## Cross-document consistency qualification — pass 2

Apply the controlling interpretations in LEDGER-DESIGN.md section 88.24, including protected absence before retry, current authorization for receipt disclosure, observational verification and external activation authority. The following minimum evidence dependencies supplement, not replace, the local acceptance scenarios. Historical test references resolve through the canonical inventory. Execution remains pending.

| Local obligation | Parent LC dependencies | Minimum verification targets |
|---|---|---|
| FM-Q01 | LC-024, LC-030 | `tests/posting_contracts.rs`, `tests/recovery_contracts.rs` |
| FM-Q02 | LC-022, LC-023 | `tests/idempotency.rs`, `tests/persistence_contracts.rs` |
| FM-Q03 | LC-021, LC-024 | `tests/concurrency_contracts.rs`, `tests/posting_contracts.rs` |
| FM-Q04 | LC-031, LC-032 | `tests/distributed_contracts.rs`, `tests/offline_contracts.rs` |
| FM-Q05 | LC-025, LC-028, LC-030 | `tests/checkpoints.rs`, `tests/hash_chains.rs`, `tests/recovery_contracts.rs` |
| FM-Q06 | LC-020, LC-035, LC-036 | `tests/resource_exhaustion.rs` |


## Comprehensive semantic consistency — section 88.39

These controlling interpretations refine existing obligations; no prior requirement is removed. Acceptance remains pending execution.

- **SC-06:** Unknown outcome is not rejection. Retry requires authoritative outcome resolution or atomic idempotency enforcement; receipt disclosure requires current authorization. Acceptance: Lost response plus revoked actor must not duplicate effects or disclose receipt.
- **SC-09:** Digest validity, completeness, trusted anchor and activation are distinct claims. Core verifies evidence; external recovery owns restoration and activation. Acceptance: Valid digest of incomplete history cannot establish complete trusted recovery.


## Interface and ownership consistency — section 88.40

Controlling design interpretations; executable acceptance pending.

- **SC-19 — Error propagation:** Core exposes typed deterministic failures; Wire and Application map them to the existing error envelope without losing refusal, incomplete verification or uncertain commitment semantics. Proposed codes require existing convention review. Acceptance: A backend timeout after possible commit is not mapped to definite rejection or successful commitment. (Main design: 36; 41.3; ADR-004.)
- **SC-21 — Retry and resource interface:** Runtime owns scheduling and cancellation; Core receives explicit deterministic budgets and context. Retry equivalence uses the canonical idempotency predicate. Cancellation does not establish rollback or reset cumulative verification budget. Acceptance: Cancel after possible commit, retry same identity and resolve outcome without duplicate effects or falsely reporting rollback. (Main design: 13; 24; 32; 41.)
- **SC-26 — Diagnostics boundary:** Core returns safe structured diagnostic values and stable semantic categories; external monitoring owns collection and alerts. Detailed evidence disclosure requires external authorization; no raw confidential journal in public errors. Acceptance: Trigger cross-scope validation failure and inspect public error and telemetry for leaked financial data. (Main design: 36; 28; 42.)


## Physical responsibility uniqueness — section 88.41

- **SC-30:** `transaction/idempotency/receipt_binding.rs` / `transaction/verification/outcome.rs`. Retain distinct composition candidate: bind prior outcome to original operation and payload using canonical receipt verification; do not implement receipt checks again. Acceptance (pending): Valid receipt for a different operation fails retry equivalence.
- **SC-32:** `recovery_contracts/snapshot_verification.rs` / `persistence_contracts/snapshot_contract.rs`. Retain composition candidate only for recovery-specific history coverage and snapshot linkage; delegate snapshot predicates. Do not equate a valid snapshot with activation eligibility. Acceptance (pending): Valid snapshot with missing subsequent history cannot establish complete recovery.
- **SC-33:** `resource_management/streaming_budget.rs` / `resource_management/consumption.rs`. Retain streaming composition candidate: cumulative accounting across chunks uses one consumption mechanism; no separate resettable budget. Acceptance (pending): Split identical work into chunks; total consumption and exhaustion semantics remain equivalent.


## Monetary and distributed responsibility uniqueness — section 88.42

- **SC-44:** `src/persistence_contracts/predecessor_requirements.rs` / `src/integrity/history/predecessor.rs`. Retain backend obligation boundary for atomic predecessor protection; delegate actual predecessor comparison. Acceptance (pending): A valid predecessor at preparation but stale at commit must conflict.
- **SC-46:** `src/offline_contracts/duplicate_equivalence.rs` / `src/transaction/idempotency/duplicate_equivalence.rs`. Consolidate delegation-only path; offline origin binding supplies canonical scoped identity and payload, without redefining equivalence. Acceptance (pending): Same offline operation with changed payload is conflicting reuse, not a retry.
- **SC-49:** `src/offline_contracts/conflict_classification.rs` / `src/concurrency_contracts/conflict_classification.rs`. Retain composition candidate only for combining canonical concurrency and divergent-history categories with offline authority status; no independent conflict resolver. Acceptance (pending): A divergent committed branch cannot be resolved by treating it as a stale draft.


## Portable, recovery and integrity ownership — section 88.43

- **SC-54:** `src/verification/recovery_verifier.rs` / `src/recovery_contracts/activation_verification.rs`. Consolidate. Route activation requests to canonical activation checks; general recovery requests compose recovery predicates through verification entry point, not activation alone. Acceptance (pending): Valid backup without complete replay cannot authorize activation.
- **SC-62:** `src/recovery_contracts/backup_manifest_binding.rs` / `src/interoperability/integrity_manifest.rs`. Retain conditional. Bind backup manifest to restoration scope and trusted history; reuse integrity manifest types and checks. Acceptance (pending): Manifest from another lineage cannot establish restoration eligibility.


## Canonical inventory baseline — section 88.44

Resolve physical references through the 46 terminal aliases and 617-path register in LEDGER-DESIGN.md §88.44. All existing obligations remain binding at canonical destinations. This document does not authorize separate delegation-only files, new compatibility facades, or source-level readiness claims. Distinct composition, module exports, test coverage and dependency order remain subject to qualification.


## Module hierarchy qualification — section 88.45

Apply MH-01–MH-06 in LEDGER-DESIGN.md §88.45 to this specification. Resolve historical aliases before assigning implementation ownership. Candidate module paths do not authorize public exports or bypasses of validated types. Source declarations, consumer compatibility and executable coverage remain unverified.


## Implementation prerequisite alignment (88.46)

G4 durable outcomes precede G5 recovery; cancellation or lost response cannot establish rollback. This is a proposed qualification prerequisite, not a verified import graph. Existing obligations remain binding.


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

Inject failures at owner-controlled durable boundaries and record outcomes. All 70 G8 artifact contracts are registered in the main design; no executable evidence is claimed. Existing obligations remain binding.


## Public API boundary qualification (main design §88.54)

Cancellation, lost response and recovery cannot mint successful outcomes. All PE-01–PE-12 rules apply; proposed visibility does not certify actual Rust exports. Preserve earlier obligations and require source-level qualification before release.


## Protected public contract qualification (main design §88.55)

Timeout and cancellation cannot establish noncommitment. PT-01–PT-08 apply in addition to earlier obligations. Actual symbol enforcement remains unverified.


## Legacy interface migration qualification (main design §88.56)

Block rollback to incompatible writers and preserve durable outcomes. LM-01–LM-08 supplement earlier requirements; executable qualification remains pending.


## Physical inventory qualification (main design §88.57)

Preserve failure coverage and recovery guarantees through consolidation. All PI-01–PI-08 gates apply; actual physical approval and executable evidence remain pending.


## Dependency-derived implementation sequencing (main design §88.58)

Exercise interruption, uncertain outcomes and replay before activation. The semantic waves are planning aids only; actual dependencies, external approvals and applicable G0–G8 qualification gates remain mandatory. Tests accompany implementation; failed checks block promotion.


## Final cross-document consistency (main design §88.59)

Apply CC-01–CC-12 as controlling interpretations of retained historical proposals. This document has 20 distinct explicit Rust/JSON path references: 18 canonical and 2 historical aliases; none unresolved under the stated audit scope. Historical alias references do not authorize duplicate files. All applicable earlier obligations remain binding at their canonical destinations. Structural agreement does not establish executable conformance or D4 readiness.


## Final replacement candidate qualification (main design §88.60)

Apply FR-01–FR-12 and the controlling precedence in §88.60. This specification contributes crash and partition evidence to the release evidence. Retain all prior obligations and report missing or indeterminate evidence as pending, not passed. Record source revision, configuration, evidence digest and independent reviewer for applicable acceptance results. Owner approval of the documentation does not establish implementation or D4 readiness. No physical creation or incompatible contract change is authorized by this candidate.
