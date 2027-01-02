# Vimbai Ledger Core — Requirement Traceability

## As built, 2027-01-01

This section states what the code and tests show today. The design below it is kept as written.

### Purpose

Where each requirement of the ledger design is met: the file that carries it, its owner, and the test that shows it. Requirements:
sections 43, 68 and 87 to 89 of [RECONCILED-REQUIREMENTS.md](../../../RECONCILED-REQUIREMENTS.md).

### Mandatory invariants

LC-001 to LC-050 are traced row by row in the [invariant catalogue](../../specifications/invariants/INVARIANT-CATALOGUE.md), which is
the one place they are traced; this page does not repeat them.

### Built files by design section

| Section | Requirement | File | Owner | Test |
| --- | --- | --- | --- | --- |
| 7 | Foundation vocabulary, identities, scope, versions, errors | `src/foundation/{types,identifiers,scope,versions,errors}.rs` | Ledger Core | tests in `types.rs`, `versions.rs`; `src/tests.rs` |
| 8 | Entry and line model | `src/model/{entry,line}.rs` | Ledger Core | `src/tests.rs` |
| 9 | Double entry | `src/invariants/double_entry/` | Ledger Core | `an_entry_balances_in_each_currency_within_six_places_or_is_refused` |
| 11, 22 | Journal integrity, hash chains | `src/integrity/hash_chains/`, `src/integrity/genesis.rs`, `src/integrity/digest.rs` | Ledger Core | `a_changed_entry_breaks_the_chain_where_it_changed`, golden vectors |
| 12 | Posting authority | `src/posting/validated_intent.rs`, `stored_journal::admit_stored` | Ledger Core; Accounting calls it | `rust/tests/financial-integrity/tests/posting_door.rs` |
| 13 | Idempotency | `src/transaction/idempotency/` | Ledger Core | `a_repeated_operation_posts_once_and_other_content_under_it_is_refused` |
| 14 | Exact money | `src/monetary/precision/` | Ledger Core, Common | `a_seventh_place_is_refused_and_trailing_zeros_are_not` |
| 19 | Balance integrity | `src/balance_integrity/` | Ledger Core | `rust/tests/scale/tests/long_chain.rs` |
| 20 | Reversals | `src/corrections/reversal/` | Ledger Core | `a_reversal_is_the_whole_mirror_once_and_never_a_part` |
| 21 | Canonical representation | `src/canonicalisation/` | Ledger Core | `the_same_facts_give_the_same_bytes_and_different_facts_different_bytes` |
| 22 | Checkpoints | `src/integrity/checkpoints/` | Ledger Core; Security signs | CHK-01 to CHK-07 |

### Sections not yet built

15 currency integrity, 16 dimensions (carried and committed only), 17 policy constraints, 18 period constraints (Accounting's periods
module holds today's rule), 23 temporal, 24 to 30 the contracts with other components, 31 interoperability, 33 performance, 35
compatibility beyond the legacy stamp, 36 diagnostics. Each is built in the waves of section 88.58.

### OVL findings

The 300 OVL findings of the reconciliation review are open in this page's sense: none has been traced to evidence from code yet. They
are closed as the files they name are built, and recorded here as they are.

## The design

**Status:** proposed normative design; implementation and independent qualification pending.

**Authority:** `LEDGER-DESIGN.md`, sections 43, 68, 87–89; latest alias dispositions control physical paths.

## Purpose and scope

Map every original requirement, LC/F and all 300 OVL dispositions to canonical file, owner, test and evidence; external ownership preserved.

## Specific contract and counterexample

Traceability is many-to-many: requirement → canonical path → owning crate → acceptance scenario → evidence. Alias paths resolve transitively to the latest disposition. The complete registers below preserve direct and external findings; external interface candidates are not verified call paths. Missing evidence blocks qualification.

## Ownership and assumptions

Common owns exact primitives; ledger-core owns financial predicates and commitment semantics; Database owns durable execution; Application composes authoritative context. External policy, identity, transport and replication are not reimplemented here. Historical evidence is interpreted using its original approved profile.

## Detailed normative requirements

The following retained source sections provide the complete applicable parent requirements. Their original numbering is intentional for traceability; later parent reconciliation decisions take precedence over superseded physical paths.

## 43. Enterprise requirements traceability

| Requirement | Core contribution | External authority |
|---|---|---|
| Advanced accounting | Financial invariants | Accounting |
| Arbitrary precision | Exact validation | Common |
| Multi-currency | Currency binding and integrity | Common Currency, Accounting, Banking for approved rates |
| Financial time machine | Effective and recorded time semantics | Ledger-services, database |
| Advanced concurrency | State preconditions | Database, runtime |
| Distributed ledger | Financial consistency and finality contracts | Distributed infrastructure, application |
| Offline-first | Authority and lineage contracts | Offline-sync, runtime |
| End-to-end security | Evidence binding | Security, identity, access control |
| Cryptographic integrity | Commitment semantics and verification | Common primitives, approved providers |
| Independent verification | Pure financial verifier | External verification tooling |
| Extreme resilience | Recovery verification | Persistence, infrastructure |
| Scalability | Resource-aware algorithms | Deployment infrastructure |
| High performance | Efficient pure validation | Database, execution layers |
| Consolidation | Effect integrity | Accounting |
| Regulatory extensibility | Policy constraint binding | Accounting, compliance |
| Multi-organisation sovereignty | Scope integrity | Tenancy, infrastructure |
| Intelligent financial integrity | Deterministic invariants | Intelligence, analytics |
| Observability | Structured diagnostics | Runtime telemetry |
| Interoperability | Portable financial verification | Wire, integration adapters |
| Confidentiality | Evidence minimisation | Security, cryptographic providers |

Each row requires an identified producer, consumer, versioned evidence contract, negative test and responsible reviewer. A target capability is not a demonstrated guarantee. Cross-component guarantees require integration evidence in addition to pure Core tests.

## 68. Requirement-level implementation traceability

Retain all 300 OVL dispositions in appendices B–D. Each directly applicable finding must map to normative section, source path, LC/F identifier, owner, test identifier, evidence reference and review status. External findings retain their owner and ledger-facing contract; do not transfer their implementation into the kernel. A mention or copied finding is not closure. Use statuses proposed, implemented-unverified, verified, blocked, not-applicable-with-reason. No verified status without executable evidence tied to commit and configuration. Per-file contracts follow section 45 and include typed interfaces, algorithms, error taxonomy, trust assumptions, concurrency, resource complexity, compatibility and acceptance oracle. The complete file-level traceability register and consumer inspection remain implementation prerequisites, not completed by this extension.

### 68.1 Proposed supporting specification hierarchy

```text
ledger-core/
├── specifications/
│   ├── formal/                 # bounded models and assumptions
│   ├── invariants/             # LC/F predicate definitions
│   ├── state_transitions/      # transition tables and forbidden actions
│   ├── protocols/              # versioned financial contracts
│   ├── mathematical_models/    # exact conservation and reversal relations
│   └── proof_obligations/      # refinement and evidence requirements
├── test_vectors/
│   ├── monetary/
│   ├── historical/
│   ├── canonicalisation/
│   ├── concurrency/
│   ├── distributed/
│   ├── adversarial/
│   └── recovery/
├── assurance/
│   ├── threat_models/
│   ├── failure_models/
│   ├── safety_cases/
│   ├── traceability/
│   └── qualification/
└── conformance/
    ├── contracts/
    ├── backend_requirements/
    ├── portable_verification/
    └── compatibility/
```

These are proposed documentation/vector locations, not new production crates. Reconcile with canonical repository documentation hierarchy before creating them. Existing test_vectors directories are extended, not duplicated. Each vector set has versioned manifest, input, expected result, applicable invariants and digest; each assurance document identifies assumptions and evidence gaps. No empty placeholder files count as implementation.

## 87. Resolve overlapping proposed file aliases before implementation

The 27 candidates in section 79 are not 27 mandatory new files. The following dispositions supersede their path suggestions. Preserve every stated responsibility while consolidating implementation. Existing production facades remain until callers migrate. Targets are design paths, not claims that the files already exist on disk.

| Section 79 candidate | Canonical design destination | Required disposition |
|---|---|---|
| `invariants/conservation.rs` | `monetary/conservation.rs` | Delegate; no second conservation predicate. |
| `invariants/composition.rs` | `invariants/composition.rs` | Retain. |
| `invariants/implication.rs` | `invariants/composition.rs` | Document proven dependencies; formal obligations external to evaluator. |
| `invariants/contradiction.rs` | `invariants/composition.rs` | Merge conflicting-constraint refusal. |
| `invariants/scope_integrity.rs` | `invariants/scope/` | Delegate scoped predicates. |
| `invariants/proof_obligations.rs` | `specifications/proof_obligations/` | Specification only; no runtime proof engine. |
| `transaction/effect_dependencies.rs` | `transaction/dependencies.rs` | Merge. |
| `transaction/effect_completeness.rs` | `posting/effect_set.rs` | Merge; validation/batch delegates. |
| `transaction/outcome_equivalence.rs` | `transaction/idempotency/duplicate_equivalence.rs` | Merge. |
| `transaction/ambiguous_commit.rs` | `transaction/outcome.rs` | Merge; durable resolution external. |
| `transaction/finality_binding.rs` | `distributed_contracts/finality_evidence.rs` | Merge. |
| `posting/validation_certificate.rs` | `posting/validated_intent.rs` | Merge opaque validated evidence. |
| `posting/commit_preconditions.rs` | `posting/preconditions.rs` | Merge. |
| `posting/commitment_plan.rs` | `posting/commitment_plan.rs` | Retain distinct pure plan assembly, reuse effects and preconditions. |
| `posting/receipt_verification.rs` | `transaction/verification/outcome.rs` | Delegate; receipt contract in transaction/receipt.rs. |
| `integrity/causal_binding.rs` | `distributed_contracts/causal_evidence.rs` | Merge dependency binding; transaction/dependencies owns graph. |
| `integrity/history_continuity.rs` | `integrity/history/continuity.rs` | Merge. |
| `integrity/evidence_binding.rs` | `integrity/commitment.rs` | Merge versioned digest binding; provenance remains typed. |
| `integrity/authority_epoch.rs` | `distributed_contracts/authority_reference.rs` | Merge; authority determination external. |
| `integrity/semantic_commitment.rs` | `integrity/commitment.rs` | Merge. |
| `verification/invariant_coverage.rs` | `verification/report.rs` | Merge coverage reporting. |
| `verification/assurance_level.rs` | `verification/assurance.rs` | Merge. |
| `verification/independent_conformance.rs` | `conformance/contracts/` | Specification only. |
| `verification/verification_completeness.rs` | `verification/completeness.rs` | Merge. |
| `recovery_contracts/commit_resolution.rs` | `transaction/verification/outcome.rs` | Delegate; database lookup external. |
| `recovery_contracts/reconstruction_equivalence.rs` | `recovery_contracts/replay_equivalence.rs` | Merge. |
| `recovery_contracts/activation_preconditions.rs` | `recovery_contracts/activation_verification.rs` | Merge; external activation decision. |

### 87.1 Canonical interface consolidation — frozen master reconciliation

This table resolves additional aliases in the original module inventory and section 88. It is normative for the proposed file plan, subject to accepted ADRs, and supersedes any earlier wording that treats an alias as an independent implementation. The destinations are design decisions, not verified existing source paths. Retain existing public facades until approved consumer migration. Do not create an alias file solely to satisfy the inventory.

| Candidate | Canonical destination under src/ | Disposition | Master trace |
|---|---|---|---|
| `journal/entry.rs` | `model/entry.rs` | Re-export or lifecycle view; no second entry schema | OVL-083, OVL-186 |
| `journal/line.rs` | `model/line.rs` | Re-export or view; no second movement schema | OVL-082, OVL-186 |
| `posting/context.rs` | `validation/context.rs` | Compose execution evidence into canonical context; no independent snapshot authority | OVL-214, OVL-248 |
| `transaction/intent.rs` | `posting/intent.rs` | Reference canonical intent; transaction envelope adds operation identity only | OVL-110, OVL-215 |
| `posting/receipt_contract.rs` | `transaction/receipt.rs` | Delegate receipt shape and evidence semantics | OVL-110, OVL-220 |
| `posting/batch/effect_set.rs` | `posting/effect_set.rs` | Compose canonical effect set; no independent completeness rule | OVL-236, OVL-253 |
| `concurrency_contracts/atomic_group.rs` | `transaction/atomic_group.rs` | Reference group identity and atomicity requirements | OVL-165, OVL-246 |
| `validation/financial/double_entry.rs` | `invariants/double_entry/balance.rs` | Delegate exact predicate through canonical validation engine; preserve existing double_entry.rs facade | OVL-082, OVL-124 |
| `invariants/double_entry/exact_totals.rs` | `monetary/exact_totals.rs` | Reuse exact accumulation with Common Money | OVL-082, OVL-086 |
| `performance/incremental_totals.rs` | `monetary/exact_totals.rs` | Use same exact accumulation semantics; no approximate fast path | OVL-082, OVL-086 |
| `foundation/limits.rs` | `resource_management/budget.rs` | Re-export budget; no second resource limit model | OVL-174, OVL-179 |
| `verification/invariant_verifier.rs` | `invariants/composition.rs` | Compose canonical predicates for production verification; independent test oracle is not production authority | OVL-084, OVL-192 |
| `invariants/history/continuity.rs` | `integrity/history/continuity.rs` | Delegate history continuity; do not substitute tip-only checks | OVL-089, OVL-247 |
| `invariants/history/correction_linkage.rs` | `corrections/original_binding.rs` | Reuse original identity binding and canonical reversal predicates | OVL-090, OVL-239 |

**Interface and ownership resolution.** Section 41 is the single illustrative public API contract. The existing exact validator and exact reversal implementation are the migration starting points, not additional engines. `validate_posting` is the orchestration boundary; any journal-only helper is a narrower invocation of the same predicates, never an alternative authorisation or commit path. `verify_exact_reversal` delegates to the existing exact predicate after binding the required context. `verify_history` reports checked coverage and independent trust separately. Commitment preparation is pure; receipt verification consumes evidence, not a database connection. Common supplies generic arithmetic and digest primitives; Core owns financial schemas and predicates. Database owns durable execution, including uniqueness, concurrency and uncertain-outcome lookup. No new read port is required merely to remove the ADR-009 Ledger Services exception (OVL-192).

**Consistency gates.** The six-decimal interchange contract remains in force until an approved versioned amendment; arbitrary precision internal Money is not a conflicting wire contract (OVL-082, OVL-213). Full reversal uniqueness remains in force; partial reversal is a deferred extension requiring approved policy and persistence amendments, not an alternative writer (OVL-090, OVL-219, OVL-227, OVL-239). A balanced journal is not authorization, a validated intent is not a durable receipt, and an encrypted synchronization acknowledgement is not financial commitment (OVL-124, OVL-249, OVL-264). A history tip check is not complete independently trusted history verification (OVL-089, OVL-247). These distinctions apply to all earlier tables, examples and future file contracts.

**Qualification.** This pass uses only the frozen master register and the cumulative replacement document. Fourteen additional proposed aliases have explicit dispositions; these are not fourteen mandatory new files or verified source-level duplicates. The existing 27 dispositions in section 87 remain in force. The 567-entry responsibility register remains a historical planning inventory, not an approved file count. No repository rescan, source execution, resolved dependency graph, exhaustive clause-level equivalence or architectural approval is claimed.

## 88. File-level responsibility register

Every file contract in the 30 module tables is indexed below. This is a design-level ownership screen, not a semantic audit of all source files. A facade is not a second implementation. All retained kernel responsibilities are limited to pure financial semantics; shared primitives and external operational behaviour remain in their owners. Any candidate whose unique responsibility cannot be demonstrated must be merged or removed from the production file plan, with its requirement preserved in the canonical owner. Section 87 takes precedence over earlier aliases.

| Proposed path under src/ | Responsibility | Implementation disposition |
|---|---|---|
| `foundation/mod.rs` | Controlled exports; private construction of validated evidence. | Exports only |
| `foundation/types.rs` | Ledger-specific vocabulary; reuse Common primitives. | Delegation/composition only; verify canonical target |
| `foundation/identifiers.rs` | Typed ledger identities wrapping Common identifiers; reject invalid scope bindings. | Pure financial evidence contract; no external service |
| `foundation/scope.rs` | Book and organisation binding; no membership lookup. | Pure financial evidence contract; no external service |
| `foundation/versions.rs` | Explicit supported contract and integrity versions; refuse unknown versions. | Pure financial evidence contract; no external service |
| `foundation/capabilities.rs` | Describe supported verification profiles, not commercial entitlements. | Candidate kernel responsibility; uniqueness review required |
| `foundation/errors.rs` | Single typed financial error taxonomy; distinguish invalid, conflict, incomplete, unsupported and exhausted. | Candidate kernel responsibility; uniqueness review required |
| `foundation/results.rs` | Exact validation and verification outcomes; no float totals or false success. | Candidate kernel responsibility; uniqueness review required |
| `foundation/evidence.rs` | Typed references and bindings; references alone do not establish trust. | Pure financial evidence contract; no external service |
| `foundation/limits.rs` | Re-export resource_management budget contract; no second budget implementation. | Delegation/composition only; verify canonical target |
| `foundation/contracts.rs` | Shared kernel contract vocabulary; no database or runtime dependencies. | Pure financial evidence contract; no external service |
| `model/mod.rs` | Controlled model exports. | Exports only |
| `model/account_reference.rs` | Stable account identity; reject absent or wrong-scope reference. | Pure financial evidence contract; no external service |
| `model/book_reference.rs` | Stable Book identity; no Book lifecycle. | Candidate kernel responsibility; uniqueness review required |
| `model/organisation_reference.rs` | Optional organisation binding consistent with authoritative tenancy evidence. | Pure financial evidence contract; no external service |
| `model/journal_reference.rs` | Stable journal identity. | Candidate kernel responsibility; uniqueness review required |
| `model/transaction_reference.rs` | Operation reference using transaction identity contract. | Pure financial evidence contract; no external service |
| `model/source_reference.rs` | Originating event/document reference; no document storage. | Pure financial evidence contract; no external service |
| `model/entry.rs` | Single authoritative financial entry representation. | Candidate kernel responsibility; uniqueness review required |
| `model/line.rs` | Single authoritative line representation with identity, account, movement and dimensions. | Candidate kernel responsibility; uniqueness review required |
| `model/movement.rs` | Exact Money and side binding; use direction.rs. | Pure financial evidence contract; no external service |
| `model/direction.rs` | Debit/credit vocabulary; no negative conventional movements. | Candidate kernel responsibility; uniqueness review required |
| `model/amount.rs` | Common Money re-export or validated binding, never another decimal engine. | Delegation/composition only; verify canonical target |
| `model/quantity.rs` | Optional exact quantity and versioned unit reference; no unit conversion engine. | Pure financial evidence contract; no external service |
| `model/provenance.rs` | Source and policy evidence associations. | Pure financial evidence contract; no external service |
| `model/metadata.rs` | Versioned metadata with explicit committed versus noncommitted fields. | Candidate kernel responsibility; uniqueness review required |
| `model/revision.rs` | Contract revision references, never mutable posted revisions. | Pure financial evidence contract; no external service |
| `model/immutable_record.rs` | Committed record wrapper with private construction and commitment evidence. | Pure financial evidence contract; no external service |
| `invariants/mod.rs` | Export predicates. | Exports only |
| `invariants/catalogue.rs` | Stable LC identifiers (retain LC-001–050). | Candidate kernel responsibility; uniqueness review required |
| `invariants/invariant_id.rs` | Typed invariant identifier. | Candidate kernel responsibility; uniqueness review required |
| `invariants/evaluation.rs` | Predicate result vocabulary. | Candidate kernel responsibility; uniqueness review required |
| `invariants/violations.rs` | Structured violation evidence. | Pure financial evidence contract; no external service |
| `invariants/composition.rs` | Deterministic composition, not a second validation engine. | Candidate kernel responsibility; uniqueness review required |
| `invariants/double_entry/mod.rs` | Expose exact double-entry predicates. | Exports only |
| `invariants/double_entry/balance.rs` | Compare exact totals for equality, no tolerance. | Candidate kernel responsibility; uniqueness review required |
| `invariants/double_entry/line_structure.rs` | Exactly one positive side per conventional monetary line. | Candidate kernel responsibility; uniqueness review required |
| `invariants/double_entry/minimum_structure.rs` | At least two monetary lines, an accounting invariant rather than capacity limit. | Candidate kernel responsibility; uniqueness review required |
| `invariants/double_entry/non_negative.rs` | Reject negative debit or credit. | Candidate kernel responsibility; uniqueness review required |
| `invariants/double_entry/exact_totals.rs` | Delegate to monetary/exact_totals.rs. | Delegation/composition only; verify canonical target |
| `invariants/double_entry/compound_entries.rs` | Apply the same predicates to arbitrary compound entries. | Candidate kernel responsibility; uniqueness review required |
| `invariants/identity/mod.rs` | Export identity predicates. | Exports only |
| `invariants/identity/journal_identity.rs` | Validate journal identity and supplied uniqueness evidence. | Pure financial evidence contract; no external service |
| `invariants/identity/transaction_identity.rs` | Delegate operation identity semantics to transaction/. | Delegation/composition only; verify canonical target |
| `invariants/identity/line_identity.rs` | Detect duplicate line identities. | Candidate kernel responsibility; uniqueness review required |
| `invariants/identity/source_identity.rs` | Validate source bindings under the applicable profile; do not assume one source means one journal. | Pure financial evidence contract; no external service |
| `invariants/scope/mod.rs` | Export scope checks. | Exports only |
| `invariants/scope/book.rs` | Enforce Book binding. | Pure financial evidence contract; no external service |
| `invariants/scope/organisation.rs` | Enforce organisation binding. | Pure financial evidence contract; no external service |
| `invariants/scope/account.rs` | Validate account scope evidence. | Pure financial evidence contract; no external service |
| `invariants/scope/cross_scope.rs` | Reject cross-scope postings absent approved coordination contract. | Pure financial evidence contract; no external service |
| `invariants/history/mod.rs` | Export history predicates. | Exports only |
| `invariants/history/immutability.rs` | Reject destructive committed-record changes. | Candidate kernel responsibility; uniqueness review required |
| `invariants/history/continuity.rs` | Delegate chain continuity to integrity/. | Delegation/composition only; verify canonical target |
| `invariants/history/uniqueness.rs` | Define uniqueness requirements; Database enforces atomically. | Candidate kernel responsibility; uniqueness review required |
| `invariants/history/correction_linkage.rs` | Delegate correction matching to corrections/. | Delegation/composition only; verify canonical target |
| `invariants/history/historical_consistency.rs` | Verify versioned historical meaning. | Candidate kernel responsibility; uniqueness review required |
| `invariants/conservation/mod.rs` | Export conservation checks. | Exports only |
| `invariants/conservation/monetary.rs` | Delegate to monetary/conservation.rs. | Delegation/composition only; verify canonical target |
| `invariants/conservation/currency.rs` | Delegate denomination checks to currency/. | Delegation/composition only; verify canonical target |
| `invariants/conservation/quantity.rs` | Check supplied like-unit conservation where applicable; no conversion engine. | Pure financial evidence contract; no external service |
| `invariants/conservation/batch.rs` | Check declared batch conservation without hiding an invalid individual journal. | Candidate kernel responsibility; uniqueness review required |
| `validation/mod.rs` | Public validation boundary. | Exports only |
| `validation/request.rs` | Typed input intent and profile. | Candidate kernel responsibility; uniqueness review required |
| `validation/report.rs` | Exact totals and stable violations. | Candidate kernel responsibility; uniqueness review required |
| `validation/context.rs` | Explicit authoritative snapshots and resource budget. | Candidate kernel responsibility; uniqueness review required |
| `validation/engine.rs` | Single orchestration of invariant predicates. | Candidate kernel responsibility; uniqueness review required |
| `validation/composition.rs` | Ordered check plan; reuse invariants/composition.rs. | Delegation/composition only; verify canonical target |
| `validation/completeness.rs` | Identify missing required evidence. | Pure financial evidence contract; no external service |
| `validation/determinism.rs` | Establish deterministic check ordering; no ambient time or randomness. | Candidate kernel responsibility; uniqueness review required |
| `validation/structural/mod.rs` | Structural checks. | Exports only |
| `validation/structural/journal.rs` | Validate entry structure using invariant predicates. | Candidate kernel responsibility; uniqueness review required |
| `validation/structural/lines.rs` | Delegate line checks. | Delegation/composition only; verify canonical target |
| `validation/structural/identifiers.rs` | Delegate identity checks. | Delegation/composition only; verify canonical target |
| `validation/structural/references.rs` | Validate required reference presence and binding. | Pure financial evidence contract; no external service |
| `validation/structural/metadata.rs` | Validate profile-specific metadata. | Candidate kernel responsibility; uniqueness review required |
| `validation/financial/mod.rs` | Financial check composition. | Exports only |
| `validation/financial/double_entry.rs` | Invoke single exact validator. | Delegation/composition only; verify canonical target |
| `validation/financial/amounts.rs` | Invoke monetary checks. | Delegation/composition only; verify canonical target |
| `validation/financial/currencies.rs` | Invoke currency checks. | Delegation/composition only; verify canonical target |
| `validation/financial/dimensions.rs` | Invoke dimension checks. | Delegation/composition only; verify canonical target |
| `validation/financial/periods.rs` | Invoke period evidence checks. | Delegation/composition only; verify canonical target |
| `validation/financial/conservation.rs` | Invoke conservation checks. | Delegation/composition only; verify canonical target |
| `validation/contextual/mod.rs` | Context evidence checks. | Exports only |
| `validation/contextual/account_snapshot.rs` | Bind authoritative account state/version. | Candidate kernel responsibility; uniqueness review required |
| `validation/contextual/policy_snapshot.rs` | Bind policy revision. | Candidate kernel responsibility; uniqueness review required |
| `validation/contextual/period_snapshot.rs` | Bind period state/version. | Candidate kernel responsibility; uniqueness review required |
| `validation/contextual/book_snapshot.rs` | Bind Book scope and version. | Candidate kernel responsibility; uniqueness review required |
| `validation/contextual/history_snapshot.rs` | Bind ledger head and history version. | Candidate kernel responsibility; uniqueness review required |
| `validation/batch/mod.rs` | Batch validation composition. | Exports only |
| `validation/batch/entries.rs` | Validate every entry individually. | Candidate kernel responsibility; uniqueness review required |
| `validation/batch/dependencies.rs` | Check declared dependency consistency. | Candidate kernel responsibility; uniqueness review required |
| `validation/batch/completeness.rs` | Refuse incomplete required effect sets. | Candidate kernel responsibility; uniqueness review required |
| `validation/batch/atomic_effects.rs` | Bind complete atomic group requirements. | Candidate kernel responsibility; uniqueness review required |
| `journal/mod.rs` | Journal contract exports. | Exports only |
| `journal/header.rs` | Header profile and required fields. | Candidate kernel responsibility; uniqueness review required |
| `journal/entry.rs` | Reuse model/entry.rs; no competing type. | Delegation/composition only; verify canonical target |
| `journal/line.rs` | Reuse model/line.rs. | Delegation/composition only; verify canonical target |
| `journal/compound.rs` | Compound journal structure using invariant predicates. | Candidate kernel responsibility; uniqueness review required |
| `journal/identity.rs` | Reuse model references and identity predicates. | Delegation/composition only; verify canonical target |
| `journal/source.rs` | Source binding rules. | Pure financial evidence contract; no external service |
| `journal/classification.rs` | Extensible versioned journal category references. | Pure financial evidence contract; no external service |
| `journal/metadata.rs` | Reuse model metadata; define journal-specific requirements. | Delegation/composition only; verify canonical target |
| `journal/sequence.rs` | Checked sequence contract; no wall-clock ordering assumption. | Pure financial evidence contract; no external service |
| `journal/linkage.rs` | Predecessor and correction references. | Pure financial evidence contract; no external service |
| `journal/lifecycle_contract.rs` | Financial intent/validated/prepared/committed distinctions. | Candidate kernel responsibility; uniqueness review required |
| `journal/immutable_payload.rs` | Bind exact canonical payload; delegate encoding. | Delegation/composition only; verify canonical target |
| `journal/draft_constraints.rs` | Draft eligibility only, not durable posting. | Candidate kernel responsibility; uniqueness review required |
| `journal/posted_constraints.rs` | Require commitment evidence and immutable record. | Pure financial evidence contract; no external service |
| `journal/batch.rs` | Journal grouping contract; reuse transaction atomic group. | Delegation/composition only; verify canonical target |
| `journal/verification.rs` | Compose authoritative journal predicates. | Candidate kernel responsibility; uniqueness review required |
| `posting/mod.rs` | Controlled posting API. | Exports only |
| `posting/request.rs` | Posting request contract. | Pure financial evidence contract; no external service |
| `posting/context.rs` | Reuse validation context with execution evidence. | Delegation/composition only; verify canonical target |
| `posting/intent.rs` | Exact financial intent; reuse model entry. | Delegation/composition only; verify canonical target |
| `posting/validated_intent.rs` | Private validated wrapper bound to request and state. | Candidate kernel responsibility; uniqueness review required |
| `posting/effect.rs` | Exact financial movement effect. | Candidate kernel responsibility; uniqueness review required |
| `posting/effect_set.rs` | Complete indivisible financial effects. | Candidate kernel responsibility; uniqueness review required |
| `posting/preconditions.rs` | Compose expected head, versions, uniqueness and authority bindings. | Pure financial evidence contract; no external service |
| `posting/postconditions.rs` | Required durable record, sequence and receipt relationships. | Candidate kernel responsibility; uniqueness review required |
| `posting/constraints.rs` | Compose existing invariant checks. | Candidate kernel responsibility; uniqueness review required |
| `posting/receipt_contract.rs` | Reuse transaction/receipt.rs; no competing receipt. | Delegation/composition only; verify canonical target |
| `posting/rejection.rs` | Typed rejection using foundation errors. | Candidate kernel responsibility; uniqueness review required |
| `posting/provenance.rs` | Bind source and authority evidence. | Pure financial evidence contract; no external service |
| `posting/batch/mod.rs` | Batch posting interface. | Exports only |
| `posting/batch/model.rs` | Reuse transaction atomic group. | Delegation/composition only; verify canonical target |
| `posting/batch/validation.rs` | Delegate to validation/batch. | Delegation/composition only; verify canonical target |
| `posting/batch/dependencies.rs` | Reuse transaction dependencies. | Delegation/composition only; verify canonical target |
| `posting/batch/effect_set.rs` | Compose complete effects. | Candidate kernel responsibility; uniqueness review required |
| `posting/batch/verification.rs` | Verify complete committed group. | Candidate kernel responsibility; uniqueness review required |
| `posting/verification/mod.rs` | Posting evidence checks. | Exports only |
| `posting/verification/intent_binding.rs` | Compare exact intent commitment. | Candidate kernel responsibility; uniqueness review required |
| `posting/verification/effect_binding.rs` | Verify effects correspond to intent. | Candidate kernel responsibility; uniqueness review required |
| `posting/verification/receipt_binding.rs` | Delegate receipt verification. | Delegation/composition only; verify canonical target |
| `posting/verification/committed_record.rs` | Verify durable record evidence and postconditions. | Pure financial evidence contract; no external service |
| `transaction/mod.rs` | Transaction contract exports. | Exports only |
| `transaction/identity.rs` | Scoped operation identity using Common identifiers. | Candidate kernel responsibility; uniqueness review required |
| `transaction/envelope.rs` | Versioned operation envelope. | Candidate kernel responsibility; uniqueness review required |
| `transaction/intent.rs` | Bind posting intent without duplicate model. | Candidate kernel responsibility; uniqueness review required |
| `transaction/effect.rs` | Reuse posting effects. | Delegation/composition only; verify canonical target |
| `transaction/atomic_group.rs` | Complete indivisible financial group. | Candidate kernel responsibility; uniqueness review required |
| `transaction/dependencies.rs` | Validate declared dependency graph; reject cycles where ordering is required. | Candidate kernel responsibility; uniqueness review required |
| `transaction/ordering.rs` | Deterministic group ordering. | Candidate kernel responsibility; uniqueness review required |
| `transaction/lifecycle.rs` | Prepared, committed, rejected, conflict and uncertain states. | Candidate kernel responsibility; uniqueness review required |
| `transaction/transition_constraints.rs` | Permitted transitions and evidence requirements. | Pure financial evidence contract; no external service |
| `transaction/outcome.rs` | Distinguish committed, rejected, conflict and unknown outcomes. | Candidate kernel responsibility; uniqueness review required |
| `transaction/receipt.rs` | Single durable receipt contract binding scope, identity, fingerprint, records and commitment. | Pure financial evidence contract; no external service |
| `transaction/provenance.rs` | Source and authority bindings. | Pure financial evidence contract; no external service |
| `transaction/idempotency/mod.rs` | Idempotency semantics. | Exports only |
| `transaction/idempotency/operation_identity.rs` | Reuse scoped transaction identity. | Delegation/composition only; verify canonical target |
| `transaction/idempotency/payload_binding.rs` | Versioned canonical fingerprint of operation and payload. | Candidate kernel responsibility; uniqueness review required |
| `transaction/idempotency/duplicate_equivalence.rs` | Exact same identity and payload equivalence. | Candidate kernel responsibility; uniqueness review required |
| `transaction/idempotency/conflicting_reuse.rs` | Reject same identity with different payload. | Candidate kernel responsibility; uniqueness review required |
| `transaction/idempotency/receipt_binding.rs` | Verify returned prior outcome corresponds to original request. | Candidate kernel responsibility; uniqueness review required |
| `transaction/verification/mod.rs` | Transaction evidence verification. | Exports only |
| `transaction/verification/transaction.rs` | Verify transaction bindings. | Pure financial evidence contract; no external service |
| `transaction/verification/atomic_group.rs` | Verify complete group evidence. | Pure financial evidence contract; no external service |
| `transaction/verification/dependencies.rs` | Verify required dependency outcomes. | Candidate kernel responsibility; uniqueness review required |
| `transaction/verification/outcome.rs` | Verify durable outcome evidence; never infer commit from timeout. | Pure financial evidence contract; no external service |
| `monetary/mod.rs` | Exact monetary contract exports. | Exports only |
| `monetary/contract.rs` | Common Money as sole authoritative representation. | Candidate kernel responsibility; uniqueness review required |
| `monetary/amount_validation.rs` | Reject malformed or unsupported monetary values; no default zero. | Candidate kernel responsibility; uniqueness review required |
| `monetary/exact_totals.rs` | Single authoritative exact accumulation using Common arithmetic. | Candidate kernel responsibility; uniqueness review required |
| `monetary/comparison.rs` | Exact equality and ordering using Common. | Candidate kernel responsibility; uniqueness review required |
| `monetary/sign.rs` | Conventional movement sign checks; reuse invariant rules. | Delegation/composition only; verify canonical target |
| `monetary/conservation.rs` | Verify exact equality of supplied totals. | Pure financial evidence contract; no external service |
| `monetary/precision/mod.rs` | Precision evidence checks. | Exports only |
| `monetary/precision/representation.rs` | Validate exact decimal representation via Common. | Candidate kernel responsibility; uniqueness review required |
| `monetary/precision/scale_constraints.rs` | Validate explicit versioned boundary constraints, not universal internal scale. | Candidate kernel responsibility; uniqueness review required |
| `monetary/precision/precision_loss.rs` | Detect loss at conversion or interchange boundary. | Candidate kernel responsibility; uniqueness review required |
| `monetary/precision/canonical_amount.rs` | Delegate generic decimal encoding to Common and ledger field rules to canonicalisation. | Delegation/composition only; verify canonical target |
| `monetary/precision/validation.rs` | Compose precision checks. | Candidate kernel responsibility; uniqueness review required |
| `monetary/rounding/mod.rs` | Rounding evidence contracts. | Exports only |
| `monetary/rounding/policy_reference.rs` | Bind applicable external rounding policy. | Pure financial evidence contract; no external service |
| `monetary/rounding/rounding_evidence.rs` | Verify supplied rounding evidence; Common owns arithmetic. | Pure financial evidence contract; no external service |
| `monetary/rounding/residual_validation.rs` | Require explicit residual assignment. | Candidate kernel responsibility; uniqueness review required |
| `monetary/rounding/conservation.rs` | Delegate to monetary/conservation.rs. | Delegation/composition only; verify canonical target |
| `monetary/allocation/mod.rs` | Allocation evidence contracts. | Exports only |
| `monetary/allocation/allocation_evidence.rs` | Bind source amount and supplied allocations. | Pure financial evidence contract; no external service |
| `monetary/allocation/residuals.rs` | Verify explicit residual treatment. | Candidate kernel responsibility; uniqueness review required |
| `monetary/allocation/verification.rs` | Verify sum of allocations equals source exactly. | Candidate kernel responsibility; uniqueness review required |
| `currency/mod.rs` | Export currency integrity contracts. | Exports only |
| `currency/reference.rs` | Consume versioned Common currency identity; reject unresolved references. | Pure financial evidence contract; no external service |
| `currency/denomination.rs` | Bind amount to denomination and definition revision. | Candidate kernel responsibility; uniqueness review required |
| `currency/functional_currency.rs` | Verify ledger functional currency against authoritative context. | Candidate kernel responsibility; uniqueness review required |
| `currency/transaction_currency.rs` | Preserve original transaction denomination and amount. | Candidate kernel responsibility; uniqueness review required |
| `currency/reporting_currency.rs` | Bind reporting denomination without treating presentation as posting. | Candidate kernel responsibility; uniqueness review required |
| `currency/amount_binding.rs` | Verify exact amount and currency association. | Candidate kernel responsibility; uniqueness review required |
| `currency/conversion_evidence.rs` | Bind supplied conversion result to source, rate and policy; delegate arithmetic to Common. | Delegation/composition only; verify canonical target |
| `currency/rate_reference.rs` | Identify authoritative rate evidence, not fetch rates. | Pure financial evidence contract; no external service |
| `currency/rate_version.rs` | Reject missing or mismatched rate revision. | Candidate kernel responsibility; uniqueness review required |
| `currency/balance_constraints.rs` | Invoke sole double-entry predicate on applicable functional amounts. | Delegation/composition only; verify canonical target |
| `currency/settlement_constraints.rs` | Verify supplied settlement evidence against applicable denomination contract. | Pure financial evidence contract; no external service |
| `currency/revaluation_constraints.rs` | Verify references and conservation of externally prepared revaluation effects. | Pure financial evidence contract; no external service |
| `currency/rounding_constraints.rs` | Delegate to monetary rounding evidence checks. | Delegation/composition only; verify canonical target |
| `currency/verification.rs` | Compose currency checks and report incomplete evidence explicitly. | Pure financial evidence contract; no external service |
| `dimensions/mod.rs` | Export dimension contracts. | Exports only |
| `dimensions/reference.rs` | Typed reference to authoritative dimension definition. | Pure financial evidence contract; no external service |
| `dimensions/assignment.rs` | Bind dimension value to movement identity. | Candidate kernel responsibility; uniqueness review required |
| `dimensions/dimension_set.rs` | Represent supplied assignments without silent deduplication. | Pure financial evidence contract; no external service |
| `dimensions/schema_reference.rs` | Identify applicable external schema. | Pure financial evidence contract; no external service |
| `dimensions/version.rs` | Bind schema revision to validation context. | Candidate kernel responsibility; uniqueness review required |
| `dimensions/scope.rs` | Verify Book and organisation scope using foundation checks. | Candidate kernel responsibility; uniqueness review required |
| `dimensions/cardinality.rs` | Verify supplied schema cardinality, not hardcoded limits. | Pure financial evidence contract; no external service |
| `dimensions/required_dimensions.rs` | Verify required assignments against authoritative evidence. | Pure financial evidence contract; no external service |
| `dimensions/combination_constraints.rs` | Verify supplied allowed combinations without owning classification policy. | Pure financial evidence contract; no external service |
| `dimensions/canonical_order.rs` | Delegate deterministic ordering to canonicalisation. | Delegation/composition only; verify canonical target |
| `dimensions/verification.rs` | Compose checks and return typed violations. | Candidate kernel responsibility; uniqueness review required |
| `accounting_constraints/mod.rs` | Export policy evidence contracts. | Exports only |
| `accounting_constraints/policy_reference.rs` | Identify applicable policy authority and record. | Candidate kernel responsibility; uniqueness review required |
| `accounting_constraints/policy_version.rs` | Bind immutable revision. | Candidate kernel responsibility; uniqueness review required |
| `accounting_constraints/policy_snapshot.rs` | Carry trusted policy facts and validity context. | Candidate kernel responsibility; uniqueness review required |
| `accounting_constraints/effective_period.rs` | Verify applicability to financial effective date. | Candidate kernel responsibility; uniqueness review required |
| `accounting_constraints/constraint_set.rs` | Represent approved typed constraints, not arbitrary executable policy. | Candidate kernel responsibility; uniqueness review required |
| `accounting_constraints/evaluation.rs` | Compose kernel predicates against supplied constraints; unknown kinds are unsupported. | Pure financial evidence contract; no external service |
| `accounting_constraints/evidence.rs` | Bind policy decision to exact intent and context. | Candidate kernel responsibility; uniqueness review required |
| `accounting_constraints/account_constraints.rs` | Verify supplied account eligibility and scope evidence. | Pure financial evidence contract; no external service |
| `accounting_constraints/recognition_constraints.rs` | Verify binding to external recognition decision. | Pure financial evidence contract; no external service |
| `accounting_constraints/classification_constraints.rs` | Verify supplied classification evidence. | Pure financial evidence contract; no external service |
| `accounting_constraints/measurement_constraints.rs` | Verify exact supplied amounts and measurement evidence. | Pure financial evidence contract; no external service |
| `accounting_constraints/basis_constraints.rs` | Bind cash/accrual or other approved basis evidence. | Pure financial evidence contract; no external service |
| `accounting_constraints/fund_constraints.rs` | Apply explicitly supplied fund conservation constraints. | Pure financial evidence contract; no external service |
| `accounting_constraints/commitment_constraints.rs` | Verify encumbrance-effect evidence without managing commitments. | Pure financial evidence contract; no external service |
| `accounting_constraints/consolidation_constraints.rs` | Verify supplied elimination and adjustment effects. | Pure financial evidence contract; no external service |
| `accounting_constraints/statistical_constraints.rs` | Distinguish nonmonetary records from authoritative monetary postings. | Candidate kernel responsibility; uniqueness review required |
| `accounting_constraints/verification.rs` | Report applicable, missing, invalid or unsupported evidence. | Pure financial evidence contract; no external service |
| `period_constraints/mod.rs` | Export period evidence contracts. | Exports only |
| `period_constraints/period_reference.rs` | Identify applicable period. | Candidate kernel responsibility; uniqueness review required |
| `period_constraints/period_snapshot.rs` | Carry authoritative state and revision. | Candidate kernel responsibility; uniqueness review required |
| `period_constraints/calendar_reference.rs` | Bind external calendar definition. | Pure financial evidence contract; no external service |
| `period_constraints/effective_date.rs` | Verify date applicability using Common temporal primitives. | Candidate kernel responsibility; uniqueness review required |
| `period_constraints/open_period.rs` | Verify evidence permitting ordinary posting. | Pure financial evidence contract; no external service |
| `period_constraints/closed_period.rs` | Reject ordinary posting where policy forbids it. | Candidate kernel responsibility; uniqueness review required |
| `period_constraints/adjustment_period.rs` | Verify explicit adjustment permission. | Candidate kernel responsibility; uniqueness review required |
| `period_constraints/backdating.rs` | Bind approved effective date without changing commit sequence. | Candidate kernel responsibility; uniqueness review required |
| `period_constraints/reopening_evidence.rs` | Verify authorised reopening evidence and revision. | Pure financial evidence contract; no external service |
| `period_constraints/closing_preconditions.rs` | Emit required state preconditions, not execute closure. | Candidate kernel responsibility; uniqueness review required |
| `period_constraints/concurrent_closure.rs` | Delegate revision conflict checks to concurrency contracts. | Delegation/composition only; verify canonical target |
| `period_constraints/verification.rs` | Compose period checks. | Candidate kernel responsibility; uniqueness review required |
| `balance_integrity/mod.rs` | Export pure balance verification contracts. | Exports only |
| `balance_integrity/balance_reference.rs` | Bind account, denomination, scope and history boundary. | Candidate kernel responsibility; uniqueness review required |
| `balance_integrity/movement.rs` | Interpret signed effect from authoritative movement model. | Candidate kernel responsibility; uniqueness review required |
| `balance_integrity/exact_delta.rs` | Use sole exact monetary accumulation for movement delta. | Candidate kernel responsibility; uniqueness review required |
| `balance_integrity/opening_balance.rs` | Verify supplied opening evidence against history boundary. | Pure financial evidence contract; no external service |
| `balance_integrity/closing_balance.rs` | Verify supplied closing value equals opening plus delta. | Pure financial evidence contract; no external service |
| `balance_integrity/running_balance.rs` | Verify supplied sequence of balances incrementally; no projection store. | Pure financial evidence contract; no external service |
| `balance_integrity/conservation.rs` | Delegate to monetary conservation predicate. | Delegation/composition only; verify canonical target |
| `balance_integrity/control_totals.rs` | Verify supplied control totals, not compute business reconciliation reports. | Pure financial evidence contract; no external service |
| `balance_integrity/trial_balance_constraints.rs` | Verify exact applicable debit/credit totals. | Candidate kernel responsibility; uniqueness review required |
| `balance_integrity/projection_contract.rs` | Specify evidence needed to verify derived views. | Pure financial evidence contract; no external service |
| `balance_integrity/snapshot_contract.rs` | Bind snapshot to ledger head and version. | Candidate kernel responsibility; uniqueness review required |
| `balance_integrity/discrepancy.rs` | Describe exact mismatch and affected evidence. | Pure financial evidence contract; no external service |
| `balance_integrity/verification.rs` | Compose pure balance checks. | Candidate kernel responsibility; uniqueness review required |
| `corrections/mod.rs` | Export correction contracts. | Exports only |
| `corrections/correction_reference.rs` | Identify correction and original commitment. | Candidate kernel responsibility; uniqueness review required |
| `corrections/reason.rs` | Bind supplied reason reference without interpreting business policy. | Pure financial evidence contract; no external service |
| `corrections/original_binding.rs` | Verify immutable original identity and digest. | Candidate kernel responsibility; uniqueness review required |
| `corrections/reversal/mod.rs` | Export exact reversal predicates. | Exports only |
| `corrections/reversal/exact_match.rs` | Single authoritative multiset comparison using exact Money. | Candidate kernel responsibility; uniqueness review required |
| `corrections/reversal/line_multiplicity.rs` | Preserve duplicate counts in matching; no aggregate-only equivalence. | Candidate kernel responsibility; uniqueness review required |
| `corrections/reversal/account_binding.rs` | Verify matching account references. | Pure financial evidence contract; no external service |
| `corrections/reversal/currency_binding.rs` | Verify original denomination and exact amount bindings. | Pure financial evidence contract; no external service |
| `corrections/reversal/dimension_binding.rs` | Verify applicable dimension identity and revision. | Candidate kernel responsibility; uniqueness review required |
| `corrections/reversal/full_reversal.rs` | Compose complete mirrored movement checks and uniqueness precondition. | Candidate kernel responsibility; uniqueness review required |
| `corrections/reversal/partial_reversal.rs` | Conditional approved extension; verify eligible residual and cumulative limits, otherwise unsupported. | Candidate kernel responsibility; uniqueness review required |
| `corrections/reversal/verification.rs` | Compose exact reversal evidence checks. | Pure financial evidence contract; no external service |
| `corrections/adjustment/mod.rs` | Export adjustment contracts. | Exports only |
| `corrections/adjustment/effect.rs` | Validate supplied new effects via normal posting rules. | Pure financial evidence contract; no external service |
| `corrections/adjustment/linkage.rs` | Bind original and adjustment identities. | Candidate kernel responsibility; uniqueness review required |
| `corrections/adjustment/constraints.rs` | Verify external adjustment policy evidence. | Pure financial evidence contract; no external service |
| `corrections/adjustment/verification.rs` | Compose adjustment checks. | Candidate kernel responsibility; uniqueness review required |
| `corrections/reclassification/mod.rs` | Export reclassification contracts. | Exports only |
| `corrections/reclassification/source.rs` | Bind supplied source movement evidence. | Pure financial evidence contract; no external service |
| `corrections/reclassification/destination.rs` | Bind destination account and scope evidence. | Pure financial evidence contract; no external service |
| `corrections/reclassification/conservation.rs` | Delegate exact conservation checks. | Delegation/composition only; verify canonical target |
| `corrections/reclassification/verification.rs` | Compose reclassification checks. | Candidate kernel responsibility; uniqueness review required |
| `corrections/restatement/mod.rs` | Export restatement evidence contracts. | Exports only |
| `corrections/restatement/historical_binding.rs` | Bind historical records without mutation. | Candidate kernel responsibility; uniqueness review required |
| `corrections/restatement/policy_revision.rs` | Bind externally authorised revised policy. | Pure financial evidence contract; no external service |
| `corrections/restatement/correction_chain.rs` | Verify linked correction continuity. | Candidate kernel responsibility; uniqueness review required |
| `corrections/restatement/verification.rs` | Compose restatement evidence checks. | Pure financial evidence contract; no external service |
| `canonicalisation/mod.rs` | Export canonical record encoding. | Exports only |
| `canonicalisation/contract.rs` | Define canonical bytes and supported schema contracts. | Pure financial evidence contract; no external service |
| `canonicalisation/version.rs` | Select explicit format version; reject unsupported versions. | Candidate kernel responsibility; uniqueness review required |
| `canonicalisation/encoding.rs` | Compose deterministic encoding using approved primitives. | Candidate kernel responsibility; uniqueness review required |
| `canonicalisation/ordering.rs` | Define ledger field and collection order; preserve meaningful sequence. | Candidate kernel responsibility; uniqueness review required |
| `canonicalisation/field_rules.rs` | Specify required, optional, absent and null distinctions. | Candidate kernel responsibility; uniqueness review required |
| `canonicalisation/amount_encoding.rs` | Encode exact Money without float, rounding or scale loss; delegate generic decimal rules. | Delegation/composition only; verify canonical target |
| `canonicalisation/identifier_encoding.rs` | Encode typed identifiers unambiguously. | Candidate kernel responsibility; uniqueness review required |
| `canonicalisation/date_encoding.rs` | Encode effective and recorded times with defined precision. | Candidate kernel responsibility; uniqueness review required |
| `canonicalisation/dimension_encoding.rs` | Encode dimension bindings under schema order. | Pure financial evidence contract; no external service |
| `canonicalisation/metadata_encoding.rs` | Encode only version-defined committed metadata. | Candidate kernel responsibility; uniqueness review required |
| `canonicalisation/journal_encoding.rs` | Encode journal fields and movement multiplicity. | Candidate kernel responsibility; uniqueness review required |
| `canonicalisation/transaction_encoding.rs` | Encode operation identity, effect set and relevant preconditions. | Candidate kernel responsibility; uniqueness review required |
| `canonicalisation/domain_separation.rs` | Distinguish journal, receipt, checkpoint and proof commitment purposes. | Candidate kernel responsibility; uniqueness review required |
| `canonicalisation/historical_formats.rs` | Dispatch immutable historical encoding implementations. | Candidate kernel responsibility; uniqueness review required |
| `canonicalisation/verification.rs` | Verify supplied bytes against applicable schema and test vectors. | Pure financial evidence contract; no external service |
| `integrity/mod.rs` | Export integrity contracts. | Exports only |
| `integrity/contract.rs` | Define financial commitment and evidence semantics. | Pure financial evidence contract; no external service |
| `integrity/digest.rs` | Typed digest binding using approved Common primitive. | Pure financial evidence contract; no external service |
| `integrity/commitment.rs` | Compose versioned financial commitment bytes and digest. | Candidate kernel responsibility; uniqueness review required |
| `integrity/algorithm_reference.rs` | Identify approved algorithm. | Candidate kernel responsibility; uniqueness review required |
| `integrity/algorithm_version.rs` | Bind algorithm revision and reject downgrade. | Candidate kernel responsibility; uniqueness review required |
| `integrity/genesis.rs` | Define lineage genesis, preserving legacy genesis. | Candidate kernel responsibility; uniqueness review required |
| `integrity/history/mod.rs` | Export history predicates. | Exports only |
| `integrity/history/predecessor.rs` | Verify predecessor binding. | Pure financial evidence contract; no external service |
| `integrity/history/continuity.rs` | Verify sequence continuity. | Candidate kernel responsibility; uniqueness review required |
| `integrity/history/ordering.rs` | Verify authoritative ordering, not wall-clock sorting. | Candidate kernel responsibility; uniqueness review required |
| `integrity/history/missing_entries.rs` | Detect gaps relative to supplied boundaries. | Pure financial evidence contract; no external service |
| `integrity/history/duplicate_entries.rs` | Detect duplicate identities or sequence positions. | Candidate kernel responsibility; uniqueness review required |
| `integrity/history/fork_detection.rs` | Identify incompatible commitments at same lineage position. | Candidate kernel responsibility; uniqueness review required |
| `integrity/history/verification.rs` | Compose history predicates. | Candidate kernel responsibility; uniqueness review required |
| `integrity/hash_chains/mod.rs` | Export chain contracts. | Exports only |
| `integrity/hash_chains/legacy.rs` | Preserve historical chain algorithm and canonical bytes. | Candidate kernel responsibility; uniqueness review required |
| `integrity/hash_chains/versioned_chain.rs` | Compose approved versioned chain links. | Candidate kernel responsibility; uniqueness review required |
| `integrity/hash_chains/entry_commitment.rs` | Delegate to integrity/commitment.rs. | Delegation/composition only; verify canonical target |
| `integrity/hash_chains/chain_head.rs` | Bind current head and sequence evidence. | Pure financial evidence contract; no external service |
| `integrity/hash_chains/chain_segment.rs` | Represent bounded history segment and endpoints. | Candidate kernel responsibility; uniqueness review required |
| `integrity/hash_chains/verification.rs` | Verify chain links using history predicates. | Candidate kernel responsibility; uniqueness review required |
| `integrity/merkle/mod.rs` | Conditional approved Merkle profile exports. | Exports only |
| `integrity/merkle/leaf.rs` | Bind financial commitment to domain-separated leaf. | Candidate kernel responsibility; uniqueness review required |
| `integrity/merkle/node.rs` | Compose domain-separated node digest. | Candidate kernel responsibility; uniqueness review required |
| `integrity/merkle/root.rs` | Bind root to ordered history and tree size. | Candidate kernel responsibility; uniqueness review required |
| `integrity/merkle/construction.rs` | Construct approved tree profile deterministically. | Candidate kernel responsibility; uniqueness review required |
| `integrity/merkle/incremental.rs` | Extend approved tree state without rewriting history. | Candidate kernel responsibility; uniqueness review required |
| `integrity/merkle/verification.rs` | Verify root and path using approved profile. | Candidate kernel responsibility; uniqueness review required |
| `integrity/checkpoints/mod.rs` | Export checkpoint evidence contracts. | Exports only |
| `integrity/checkpoints/model.rs` | Represent scope, lineage, head, sequence and format. | Candidate kernel responsibility; uniqueness review required |
| `integrity/checkpoints/history_binding.rs` | Bind checkpoint to committed history. | Candidate kernel responsibility; uniqueness review required |
| `integrity/checkpoints/sequence_binding.rs` | Verify covered sequence boundary. | Candidate kernel responsibility; uniqueness review required |
| `integrity/checkpoints/trusted_reference.rs` | Consume independently established trust evidence. | Pure financial evidence contract; no external service |
| `integrity/checkpoints/signed_evidence.rs` | Bind externally verified signature evidence; no key management. | Pure financial evidence contract; no external service |
| `integrity/checkpoints/verification.rs` | Verify checkpoint correspondence and distinguish untrusted anchors. | Candidate kernel responsibility; uniqueness review required |
| `integrity/proofs/mod.rs` | Export financial proof contracts. | Exports only |
| `integrity/proofs/inclusion.rs` | Verify entry inclusion using approved commitment profile. | Candidate kernel responsibility; uniqueness review required |
| `integrity/proofs/consistency.rs` | Verify append-only extension evidence. | Pure financial evidence contract; no external service |
| `integrity/proofs/completeness.rs` | Verify claimed coverage against trusted boundaries; inclusion alone is insufficient. | Candidate kernel responsibility; uniqueness review required |
| `integrity/proofs/history_segment.rs` | Verify segment endpoints and continuity. | Candidate kernel responsibility; uniqueness review required |
| `integrity/proofs/proof_version.rs` | Dispatch supported proof formats. | Candidate kernel responsibility; uniqueness review required |
| `integrity/proofs/verification.rs` | Compose proof predicates and report evidence limitations. | Pure financial evidence contract; no external service |
| `integrity/privacy_proofs/mod.rs` | Conditional privacy proof contracts, not a new cryptographic engine. | Exports only |
| `integrity/privacy_proofs/statement.rs` | Define financial statement being proven. | Candidate kernel responsibility; uniqueness review required |
| `integrity/privacy_proofs/public_inputs.rs` | Bind explicit public inputs with minimal disclosure. | Candidate kernel responsibility; uniqueness review required |
| `integrity/privacy_proofs/commitment_binding.rs` | Bind statement to authoritative financial commitment. | Candidate kernel responsibility; uniqueness review required |
| `integrity/privacy_proofs/provider_contract.rs` | Specify approved external proof verification evidence. | Pure financial evidence contract; no external service |
| `integrity/privacy_proofs/verification.rs` | Verify evidence binding; unsupported provider or profile refuses explicitly. | Pure financial evidence contract; no external service |
| `temporal/mod.rs` | Export temporal contracts. | Exports only |
| `temporal/effective_date.rs` | Bind supplied recognition date to the journal; validate using Common. | Pure financial evidence contract; no external service |
| `temporal/recording_time.rs` | Bind authoritative recording timestamp, not caller clock. | Candidate kernel responsibility; uniqueness review required |
| `temporal/transaction_time.rs` | Bind source occurrence time independently of commit order. | Candidate kernel responsibility; uniqueness review required |
| `temporal/approval_reference.rs` | Reference approval time evidence from security contracts. | Pure financial evidence contract; no external service |
| `temporal/synchronisation_reference.rs` | Preserve external replication occurrence evidence without changing financial dates. | Pure financial evidence contract; no external service |
| `temporal/valid_interval.rs` | Validate effective applicability interval using Common interval semantics. | Candidate kernel responsibility; uniqueness review required |
| `temporal/revision_interval.rs` | Bind historical revision applicability; do not mutate committed records. | Candidate kernel responsibility; uniqueness review required |
| `temporal/historical_policy.rs` | Reference policy revision effective for the financial event. | Pure financial evidence contract; no external service |
| `temporal/historical_classification.rs` | Bind historical dimension/classification revision. | Candidate kernel responsibility; uniqueness review required |
| `temporal/historical_rate.rs` | Delegate rate identity validation to currency contracts. | Delegation/composition only; verify canonical target |
| `temporal/bitemporal/mod.rs` | Export effective/recorded history contracts. | Exports only |
| `temporal/bitemporal/model.rs` | Represent the two temporal axes and sequence evidence. | Pure financial evidence contract; no external service |
| `temporal/bitemporal/effective_history.rs` | Validate supplied effective-history membership. | Pure financial evidence contract; no external service |
| `temporal/bitemporal/recorded_history.rs` | Validate supplied recording cutoff and commitment order. | Pure financial evidence contract; no external service |
| `temporal/bitemporal/correction_history.rs` | Bind subsequent corrections to original history without replacement. | Candidate kernel responsibility; uniqueness review required |
| `temporal/bitemporal/verification.rs` | Compose temporal evidence checks. | Pure financial evidence contract; no external service |
| `temporal/verification.rs` | Report temporal integrity or missing evidence. | Pure financial evidence contract; no external service |
| `concurrency_contracts/mod.rs` | Export concurrency evidence contracts. | Exports only |
| `concurrency_contracts/state_version.rs` | Typed authoritative state revision using Common primitives. | Candidate kernel responsibility; uniqueness review required |
| `concurrency_contracts/expected_state.rs` | Bind expected head, sequence and relevant state revisions. | Candidate kernel responsibility; uniqueness review required |
| `concurrency_contracts/preconditions.rs` | Compose required commit predicates; reuse posting preconditions. | Delegation/composition only; verify canonical target |
| `concurrency_contracts/read_dependencies.rs` | Identify account, period, policy, authority and history facts relied upon. | Candidate kernel responsibility; uniqueness review required |
| `concurrency_contracts/write_effects.rs` | Reference transaction effect set, not a second write plan. | Pure financial evidence contract; no external service |
| `concurrency_contracts/conflict.rs` | Represent observed mismatch without financial success. | Candidate kernel responsibility; uniqueness review required |
| `concurrency_contracts/conflict_classification.rs` | Distinguish stale state, duplicate, authority change and divergent history. | Candidate kernel responsibility; uniqueness review required |
| `concurrency_contracts/compare_and_swap.rs` | Define expected-state equality and required atomic outcome. | Candidate kernel responsibility; uniqueness review required |
| `concurrency_contracts/fencing.rs` | Bind externally issued authority epoch/fence to the plan. | Pure financial evidence contract; no external service |
| `concurrency_contracts/isolation_requirements.rs` | Specify protected financial dependencies and prohibited anomalies. | Candidate kernel responsibility; uniqueness review required |
| `concurrency_contracts/serialisation_requirements.rs` | Require equivalent invariant-preserving serial execution where needed. | Candidate kernel responsibility; uniqueness review required |
| `concurrency_contracts/snapshot_binding.rs` | Bind all context facts to compatible authoritative snapshots. | Candidate kernel responsibility; uniqueness review required |
| `concurrency_contracts/atomic_group.rs` | Reference transaction/atomic_group.rs; no duplicate group implementation. | Pure financial evidence contract; no external service |
| `concurrency_contracts/stale_validation.rs` | Reject plans whose required state has changed. | Candidate kernel responsibility; uniqueness review required |
| `concurrency_contracts/retry_equivalence.rs` | Delegate payload identity to transaction/idempotency; require fresh validation when state changes. | Delegation/composition only; verify canonical target |
| `concurrency_contracts/concurrent_reversal.rs` | Require atomic uniqueness of full reversal and applicable remaining-effect checks. | Candidate kernel responsibility; uniqueness review required |
| `concurrency_contracts/concurrent_period_closure.rs` | Require period revision and eligibility at commit. | Candidate kernel responsibility; uniqueness review required |
| `concurrency_contracts/verification.rs` | Verify supplied commit evidence against preconditions. | Pure financial evidence contract; no external service |
| `persistence_contracts/mod.rs` | Export backend-neutral requirements. | Exports only |
| `persistence_contracts/immutable_record.rs` | Reference immutable model and prohibit destructive updates. | Pure financial evidence contract; no external service |
| `persistence_contracts/append_contract.rs` | Require append-only authoritative financial history. | Candidate kernel responsibility; uniqueness review required |
| `persistence_contracts/atomic_commit.rs` | Require all effects, head, uniqueness and idempotency outcome in one atomic boundary. | Candidate kernel responsibility; uniqueness review required |
| `persistence_contracts/durability_requirements.rs` | Specify declared failure model and evidence required before final acknowledgement. | Pure financial evidence contract; no external service |
| `persistence_contracts/uniqueness_requirements.rs` | Require scoped journal, operation and reversal uniqueness. | Candidate kernel responsibility; uniqueness review required |
| `persistence_contracts/sequence_requirements.rs` | Require checked progression under the approved sequence profile. | Candidate kernel responsibility; uniqueness review required |
| `persistence_contracts/predecessor_requirements.rs` | Delegate predecessor verification to integrity history. | Delegation/composition only; verify canonical target |
| `persistence_contracts/commit_receipt.rs` | Reference canonical transaction receipt; no competing receipt type. | Pure financial evidence contract; no external service |
| `persistence_contracts/snapshot_contract.rs` | Bind snapshot scope, revision and completeness evidence. | Pure financial evidence contract; no external service |
| `persistence_contracts/history_completeness.rs` | Delegate completeness proof to integrity verification. | Delegation/composition only; verify canonical target |
| `persistence_contracts/projection_consistency.rs` | Require derived views to identify source head and freshness. | Candidate kernel responsibility; uniqueness review required |
| `persistence_contracts/migration_requirements.rs` | Require historical meaning and commitment preservation. | Candidate kernel responsibility; uniqueness review required |
| `persistence_contracts/corruption_evidence.rs` | Represent malformed or inconsistent persisted financial records. | Candidate kernel responsibility; uniqueness review required |
| `persistence_contracts/verification.rs` | Check supplied persistence evidence, not perform storage operations. | Pure financial evidence contract; no external service |
| `distributed_contracts/mod.rs` | Export distributed financial evidence. | Exports only |
| `distributed_contracts/authority_reference.rs` | Bind approved authority and epoch; no election. | Candidate kernel responsibility; uniqueness review required |
| `distributed_contracts/replica_reference.rs` | Identify supplied replica evidence. | Pure financial evidence contract; no external service |
| `distributed_contracts/ledger_identity.rs` | Bind permanent ledger lineage and Book scope. | Candidate kernel responsibility; uniqueness review required |
| `distributed_contracts/partition_reference.rs` | Identify declared partition context without network discovery. | Candidate kernel responsibility; uniqueness review required |
| `distributed_contracts/sequence_binding.rs` | Reuse authoritative sequence and predecessor checks. | Delegation/composition only; verify canonical target |
| `distributed_contracts/causal_evidence.rs` | Bind supplied causal dependencies, not infer from wall clocks. | Pure financial evidence contract; no external service |
| `distributed_contracts/ordering_requirements.rs` | Require approved lineage ordering and reject ambiguous finality. | Candidate kernel responsibility; uniqueness review required |
| `distributed_contracts/fencing_requirements.rs` | Delegate fence binding to concurrency contracts. | Delegation/composition only; verify canonical target |
| `distributed_contracts/checkpoint_agreement.rs` | Compare verified checkpoints under the same scope/profile. | Candidate kernel responsibility; uniqueness review required |
| `distributed_contracts/conflicting_history.rs` | Identify incompatible authoritative branches without selecting a winner. | Candidate kernel responsibility; uniqueness review required |
| `distributed_contracts/finality_evidence.rs` | Require approved authority evidence and durable participant receipts. | Pure financial evidence contract; no external service |
| `distributed_contracts/replication/mod.rs` | Export financial segment contracts. | Exports only |
| `distributed_contracts/replication/segment_contract.rs` | Bind segment scope, start/end and format. | Candidate kernel responsibility; uniqueness review required |
| `distributed_contracts/replication/completeness.rs` | Reuse integrity completeness checks. | Delegation/composition only; verify canonical target |
| `distributed_contracts/replication/predecessor_binding.rs` | Verify segment joins against trusted head. | Candidate kernel responsibility; uniqueness review required |
| `distributed_contracts/replication/verification.rs` | Compose segment checks; no transfer. | Candidate kernel responsibility; uniqueness review required |
| `distributed_contracts/cross_ledger/mod.rs` | Export participant effect contracts. | Exports only |
| `distributed_contracts/cross_ledger/transaction_binding.rs` | Bind workflow identity and declared participant set. | Candidate kernel responsibility; uniqueness review required |
| `distributed_contracts/cross_ledger/participant_reference.rs` | Identify independently authoritative ledgers. | Candidate kernel responsibility; uniqueness review required |
| `distributed_contracts/cross_ledger/effect_commitment.rs` | Bind each participant's exact financial effects. | Candidate kernel responsibility; uniqueness review required |
| `distributed_contracts/cross_ledger/outcome_evidence.rs` | Verify declared outcome against required receipts. | Candidate kernel responsibility; uniqueness review required |
| `distributed_contracts/cross_ledger/partial_commit.rs` | Identify committed subset without false atomicity. | Candidate kernel responsibility; uniqueness review required |
| `distributed_contracts/cross_ledger/verification.rs` | Compose participant verification results. | Candidate kernel responsibility; uniqueness review required |
| `offline_contracts/mod.rs` | Export offline financial contracts. | Exports only |
| `offline_contracts/authority_model.rs` | Distinguish independent authority, delegated authority and provisional replica. | Delegation/composition only; verify canonical target |
| `offline_contracts/local_ledger_identity.rs` | Reuse permanent ledger lineage identity. | Delegation/composition only; verify canonical target |
| `offline_contracts/replica_identity.rs` | Bind replica reference from distributed contracts. | Pure financial evidence contract; no external service |
| `offline_contracts/device_reference.rs` | Bind authoritative device identity evidence. | Pure financial evidence contract; no external service |
| `offline_contracts/delegated_authority_evidence.rs` | Verify supplied scope, epoch and applicable validity constraints. | Pure financial evidence contract; no external service |
| `offline_contracts/local_sequence.rs` | Bind local sequence to approved lineage; no invented global order. | Candidate kernel responsibility; uniqueness review required |
| `offline_contracts/provisional_effect.rs` | Represent uncommitted intent distinctly from final journal. | Candidate kernel responsibility; uniqueness review required |
| `offline_contracts/authoritative_effect.rs` | Require normal commitment plan and durable receipt for local finality. | Candidate kernel responsibility; uniqueness review required |
| `offline_contracts/origin_binding.rs` | Preserve origin and operation identity across synchronization. | Candidate kernel responsibility; uniqueness review required |
| `offline_contracts/duplicate_equivalence.rs` | Reuse transaction idempotency equivalence. | Delegation/composition only; verify canonical target |
| `offline_contracts/conflict_classification.rs` | Reuse concurrency and distributed conflict categories. | Delegation/composition only; verify canonical target |
| `offline_contracts/history_segment.rs` | Reuse distributed segment contract. | Delegation/composition only; verify canonical target |
| `offline_contracts/reconciliation_evidence.rs` | Bind verified imported history and externally resolved conflict outcome. | Pure financial evidence contract; no external service |
| `offline_contracts/rejection_evidence.rs` | Preserve refusal reason without inventing financial effects. | Candidate kernel responsibility; uniqueness review required |
| `offline_contracts/recovery_evidence.rs` | Reference recovery verification evidence. | Pure financial evidence contract; no external service |
| `offline_contracts/verification.rs` | Compose offline authority and financial integrity checks. | Candidate kernel responsibility; uniqueness review required |
| `security_contracts/mod.rs` | Export financial evidence bindings. | Exports only |
| `security_contracts/actor_reference.rs` | Bind authenticated principal reference supplied by authority. | Pure financial evidence contract; no external service |
| `security_contracts/authorisation_binding.rs` | Bind authoritative permission result to operation and scope. | Candidate kernel responsibility; uniqueness review required |
| `security_contracts/policy_binding.rs` | Bind applicable security policy revision and decision evidence. | Pure financial evidence contract; no external service |
| `security_contracts/approval_binding.rs` | Bind maker-checker or multi-person approval to exact canonical intent. | Candidate kernel responsibility; uniqueness review required |
| `security_contracts/transaction_binding.rs` | Reuse operation fingerprint and financial effect binding. | Delegation/composition only; verify canonical target |
| `security_contracts/source_binding.rs` | Bind originating document/event evidence without storing documents. | Pure financial evidence contract; no external service |
| `security_contracts/signature_evidence.rs` | Consume approved signature verification evidence; no signature engine. | Pure financial evidence contract; no external service |
| `security_contracts/key_reference.rs` | Preserve historical key identity and verification profile. | Candidate kernel responsibility; uniqueness review required |
| `security_contracts/evidence_freshness.rs` | Validate supplied authority revision and applicable time constraints. | Pure financial evidence contract; no external service |
| `security_contracts/scope_constraints.rs` | Reuse financial scope predicates; no tenancy membership engine. | Delegation/composition only; verify canonical target |
| `security_contracts/replay_constraints.rs` | Reuse operation identity and idempotency checks. | Delegation/composition only; verify canonical target |
| `security_contracts/disclosure_constraints.rs` | Minimise financial diagnostic disclosure; no encryption implementation. | Candidate kernel responsibility; uniqueness review required |
| `security_contracts/integrity_requirements.rs` | Require exact binding of evidence to canonical payload. | Pure financial evidence contract; no external service |
| `security_contracts/commit_requirements.rs` | Include authority and approval preconditions in commitment plan. | Candidate kernel responsibility; uniqueness review required |
| `security_contracts/verification.rs` | Compose evidence binding checks; missing or indeterminate evidence is not permission. | Pure financial evidence contract; no external service |
| `reconciliation_contracts/mod.rs` | Export pure reconciliation evidence contracts. | Exports only |
| `reconciliation_contracts/balance_evidence.rs` | Bind supplied balance to scope, cutoff and source head. | Pure financial evidence contract; no external service |
| `reconciliation_contracts/movement_evidence.rs` | Bind exact committed movement set. | Candidate kernel responsibility; uniqueness review required |
| `reconciliation_contracts/control_total.rs` | Delegate exact total comparison to balance integrity. | Delegation/composition only; verify canonical target |
| `reconciliation_contracts/subsidiary_reference.rs` | Identify subsidiary journal evidence. | Pure financial evidence contract; no external service |
| `reconciliation_contracts/control_account_reference.rs` | Bind externally resolved account-purpose identity under ADR-018. | Pure financial evidence contract; no external service |
| `reconciliation_contracts/discrepancy.rs` | Represent exact difference and evidence gaps without automatic adjustment. | Pure financial evidence contract; no external service |
| `reconciliation_contracts/matching_evidence.rs` | Verify supplied match identities and amount conservation; no matching workflow. | Pure financial evidence contract; no external service |
| `reconciliation_contracts/completeness.rs` | Require declared coverage and reuse history completeness predicates. | Delegation/composition only; verify canonical target |
| `reconciliation_contracts/intercompany_evidence.rs` | Bind independently verified participant evidence without cross-currency summation. | Pure financial evidence contract; no external service |
| `reconciliation_contracts/projection_evidence.rs` | Bind derived projection to authoritative source head. | Candidate kernel responsibility; uniqueness review required |
| `reconciliation_contracts/history_comparison.rs` | Compare canonical history commitments under compatible profiles. | Candidate kernel responsibility; uniqueness review required |
| `reconciliation_contracts/verification.rs` | Compose checks and distinguish mismatch from incomplete evidence. | Pure financial evidence contract; no external service |
| `recovery_contracts/mod.rs` | Export financial recovery requirements. | Exports only |
| `recovery_contracts/failure_classification.rs` | Distinguish missing, corrupt, divergent and uncertain financial evidence. | Pure financial evidence contract; no external service |
| `recovery_contracts/recovery_boundary.rs` | Bind declared recovery scope and target commitment. | Candidate kernel responsibility; uniqueness review required |
| `recovery_contracts/last_verified_state.rs` | Reference trusted checkpoint and verified head. | Pure financial evidence contract; no external service |
| `recovery_contracts/history_reconstruction.rs` | Validate supplied reconstructed sequence using integrity predicates. | Pure financial evidence contract; no external service |
| `recovery_contracts/replay_requirements.rs` | Require original identities, formats and order; no new financial effects. | Candidate kernel responsibility; uniqueness review required |
| `recovery_contracts/replay_equivalence.rs` | Compare reconstructed financial effects and original commitments. | Candidate kernel responsibility; uniqueness review required |
| `recovery_contracts/snapshot_verification.rs` | Reuse snapshot and history evidence contracts. | Delegation/composition only; verify canonical target |
| `recovery_contracts/backup_manifest_binding.rs` | Bind supplied backup manifest to ledger scope and expected head; no backup I/O. | Pure financial evidence contract; no external service |
| `recovery_contracts/checkpoint_verification.rs` | Delegate to integrity checkpoint verifier. | Delegation/composition only; verify canonical target |
| `recovery_contracts/missing_history.rs` | Identify missing ranges against declared trusted coverage. | Candidate kernel responsibility; uniqueness review required |
| `recovery_contracts/corrupted_history.rs` | Report invalid canonical records or commitment mismatches. | Candidate kernel responsibility; uniqueness review required |
| `recovery_contracts/divergent_history.rs` | Reuse conflicting-history predicates. | Delegation/composition only; verify canonical target |
| `recovery_contracts/restoration_requirements.rs` | Require verified history, receipts, uniqueness and authoritative scope. | Candidate kernel responsibility; uniqueness review required |
| `recovery_contracts/migration_verification.rs` | Delegate historical compatibility and migration checks. | Delegation/composition only; verify canonical target |
| `recovery_contracts/activation_verification.rs` | Produce financial verification evidence for external activation decision. | Pure financial evidence contract; no external service |
| `interoperability/mod.rs` | Export portable financial contracts. | Exports only |
| `interoperability/contract_version.rs` | Identify supported portable contract versions. | Pure financial evidence contract; no external service |
| `interoperability/journal_representation.rs` | Bind portable journal to canonical financial model without introducing another journal type. | Candidate kernel responsibility; uniqueness review required |
| `interoperability/transaction_representation.rs` | Bind portable transaction and complete effect set to transaction contracts. | Pure financial evidence contract; no external service |
| `interoperability/portable_identity.rs` | Preserve namespace, Book, organisation and stable record identity. | Candidate kernel responsibility; uniqueness review required |
| `interoperability/financial_manifest.rs` | Describe declared record coverage, scope and financial format. | Candidate kernel responsibility; uniqueness review required |
| `interoperability/integrity_manifest.rs` | Bind coverage to commitment versions, heads and trusted checkpoints. | Candidate kernel responsibility; uniqueness review required |
| `interoperability/evidence_bundle.rs` | Compose references to financial, authority and integrity evidence. | Pure financial evidence contract; no external service |
| `interoperability/history_segment.rs` | Reuse distributed segment and continuity contracts. | Delegation/composition only; verify canonical target |
| `interoperability/import_validation.rs` | Verify supplied imported records; distinguish historical verification from new posting. | Pure financial evidence contract; no external service |
| `interoperability/export_validation.rs` | Check declared export coverage and exact representation. | Candidate kernel responsibility; uniqueness review required |
| `interoperability/version_negotiation.rs` | Determine compatible formats without silent downgrade; transport negotiation external. | Pure financial evidence contract; no external service |
| `interoperability/migration_equivalence.rs` | Delegate to compatibility verification of financial meaning and historical commitments. | Delegation/composition only; verify canonical target |
| `interoperability/verification.rs` | Compose portable evidence checks and report missing evidence. | Pure financial evidence contract; no external service |
| `resource_management/mod.rs` | Export resource contracts. | Exports only |
| `resource_management/budget.rs` | Represent explicit caller-authorised execution budget, not business maximum. | Candidate kernel responsibility; uniqueness review required |
| `resource_management/budget_context.rs` | Bind budget to validation invocation and supported cost model. | Candidate kernel responsibility; uniqueness review required |
| `resource_management/consumption.rs` | Checked accounting of work consumed, without wrapping counters. | Candidate kernel responsibility; uniqueness review required |
| `resource_management/input_cost.rs` | Estimate and charge input traversal before expensive processing. | Candidate kernel responsibility; uniqueness review required |
| `resource_management/decimal_cost.rs` | Use Common cost evidence for digits, exponent expansion and arithmetic. | Pure financial evidence contract; no external service |
| `resource_management/collection_cost.rs` | Charge line, dimension and evidence collection traversal and allocation. | Pure financial evidence contract; no external service |
| `resource_management/validation_cost.rs` | Account for predicate evaluation without duplicating predicates. | Candidate kernel responsibility; uniqueness review required |
| `resource_management/proof_cost.rs` | Bound proof traversal and cryptographic work. | Candidate kernel responsibility; uniqueness review required |
| `resource_management/canonicalisation_cost.rs` | Account for canonical encoding and ordering work. | Candidate kernel responsibility; uniqueness review required |
| `resource_management/streaming_budget.rs` | Track cumulative work across chunks; chunking cannot reset total budget. | Candidate kernel responsibility; uniqueness review required |
| `resource_management/cancellation_contract.rs` | Define cooperative interruption and incomplete result semantics. | Candidate kernel responsibility; uniqueness review required |
| `resource_management/exhaustion.rs` | Return typed exhaustion with no validated or committed status. | Candidate kernel responsibility; uniqueness review required |
| `resource_management/verification.rs` | Verify budget evidence and completeness of resource-limited work. | Pure financial evidence contract; no external service |
| `performance/mod.rs` | Export pure optimisation interfaces. | Exports only |
| `performance/incremental_validation.rs` | Compose canonical predicates over resumable state; final completeness required. | Candidate kernel responsibility; uniqueness review required |
| `performance/streaming_validation.rs` | Validate supplied chunks without performing I/O. | Pure financial evidence contract; no external service |
| `performance/incremental_totals.rs` | Reuse exact monetary accumulation; never approximate. | Delegation/composition only; verify canonical target |
| `performance/streaming_commitments.rs` | Feed canonical bytes to the approved digest implementation. | Candidate kernel responsibility; uniqueness review required |
| `performance/incremental_verification.rs` | Resume verification from explicitly bound trusted state. | Candidate kernel responsibility; uniqueness review required |
| `performance/reusable_context.rs` | Reuse immutable version-bound evidence, not stale authorisation. | Delegation/composition only; verify canonical target |
| `performance/batch_validation.rs` | Compose existing validation across effect sets. | Candidate kernel responsibility; uniqueness review required |
| `performance/allocation_strategy.rs` | Choose resource-efficient memory layout without changing financial semantics. | Candidate kernel responsibility; uniqueness review required |
| `performance/deterministic_reduction.rs` | Ensure reduction order cannot alter exact totals or canonical output. | Candidate kernel responsibility; uniqueness review required |
| `performance/cost_estimation.rs` | Delegate to resource cost contracts. | Delegation/composition only; verify canonical target |
| `verification/mod.rs` | Export verification interfaces. | Exports only |
| `verification/request.rs` | Specify scope, coverage, requested guarantees and evidence. | Pure financial evidence contract; no external service |
| `verification/report.rs` | Report verified, failed, incomplete or unsupported guarantees individually. | Candidate kernel responsibility; uniqueness review required |
| `verification/completeness.rs` | Compare supplied coverage with declared trusted coverage. | Pure financial evidence contract; no external service |
| `verification/assurance.rs` | Distinguish structural, financial, cryptographic and externally evidenced assurance. | Pure financial evidence contract; no external service |
| `verification/invariant_verifier.rs` | Invoke canonical invariant catalogue. | Delegation/composition only; verify canonical target |
| `verification/journal_verifier.rs` | Invoke journal validation under historical context. | Delegation/composition only; verify canonical target |
| `verification/transaction_verifier.rs` | Invoke transaction and receipt contracts. | Delegation/composition only; verify canonical target |
| `verification/reversal_verifier.rs` | Invoke exact correction predicates. | Delegation/composition only; verify canonical target |
| `verification/balance_verifier.rs` | Invoke balance integrity predicates. | Delegation/composition only; verify canonical target |
| `verification/temporal_verifier.rs` | Invoke temporal contracts. | Delegation/composition only; verify canonical target |
| `verification/chain_verifier.rs` | Invoke versioned integrity chain checks. | Delegation/composition only; verify canonical target |
| `verification/checkpoint_verifier.rs` | Invoke trusted checkpoint checks. | Delegation/composition only; verify canonical target |
| `verification/proof_verifier.rs` | Invoke approved proof verification contracts. | Delegation/composition only; verify canonical target |
| `verification/snapshot_verifier.rs` | Invoke persistence snapshot checks. | Delegation/composition only; verify canonical target |
| `verification/recovery_verifier.rs` | Invoke recovery contracts. | Delegation/composition only; verify canonical target |
| `verification/migration_verifier.rs` | Invoke compatibility verification. | Delegation/composition only; verify canonical target |
| `verification/scope_verifier.rs` | Invoke canonical scope predicates. | Delegation/composition only; verify canonical target |
| `verification/evidence_bundle_verifier.rs` | Compose requested checks without creating a competing verification engine. | Candidate kernel responsibility; uniqueness review required |
| `compatibility/mod.rs` | Export explicitly supported compatibility boundaries. | Exports only |
| `compatibility/legacy_double_entry.rs` | Delegate exact validation after approved lossless input migration; otherwise refuse authoritative use. | Delegation/composition only; verify canonical target |
| `compatibility/legacy_journal_line.rs` | Identify legacy representation and migration requirements. | Candidate kernel responsibility; uniqueness review required |
| `compatibility/legacy_validation_report.rs` | Adapt report shape without fabricating precision or successful validation. | Candidate kernel responsibility; uniqueness review required |
| `compatibility/legacy_hash_chain.rs` | Delegate historical verification to original format implementation. | Delegation/composition only; verify canonical target |
| `compatibility/legacy_reversal.rs` | Delegate exact reversal checks; tolerance cannot establish authoritative correctness. | Delegation/composition only; verify canonical target |
| `compatibility/legacy_analytics.rs` | Temporary compatibility routing to appropriate owners; no competing financial truth. | Candidate kernel responsibility; uniqueness review required |
| `compatibility/amount_conversion.rs` | Use Common exact parsing; reject ambiguous or lossy conversion, never default to zero. | Candidate kernel responsibility; uniqueness review required |
| `compatibility/response_compatibility.rs` | Preserve approved versioned response semantics through adapter contracts. | Pure financial evidence contract; no external service |
| `compatibility/historical_formats.rs` | Reference supported immutable canonical format definitions. | Pure financial evidence contract; no external service |
| `compatibility/version_negotiation.rs` | Reuse interoperability compatibility rules. | Delegation/composition only; verify canonical target |
| `compatibility/deprecation.rs` | Document supported migration stages and consumer obligations. | Candidate kernel responsibility; uniqueness review required |
| `compatibility/migration_requirements.rs` | Define financial equivalence, coverage and evidence required before cutover. | Pure financial evidence contract; no external service |
| `compatibility/verification.rs` | Verify pre/post migration meaning, identity, receipt linkage and original commitments. | Candidate kernel responsibility; uniqueness review required |
| `diagnostics/mod.rs` | Export diagnostic interfaces. | Exports only |
| `diagnostics/error_codes.rs` | Stable machine-readable codes aligned with repository error conventions. | Candidate kernel responsibility; uniqueness review required |
| `diagnostics/severity.rs` | Classify integrity failure, refusal and incomplete evidence without business scoring. | Pure financial evidence contract; no external service |
| `diagnostics/invariant_reference.rs` | Reference canonical invariant identifier. | Pure financial evidence contract; no external service |
| `diagnostics/validation_context.rs` | Supply safe version and scope references where disclosure authorised. | Pure financial evidence contract; no external service |
| `diagnostics/redaction.rs` | Apply safe diagnostic field selection; external security policy remains authoritative. | Pure financial evidence contract; no external service |
| `diagnostics/machine_readable.rs` | Provide structured diagnostic values; Wire owns transport encoding. | Candidate kernel responsibility; uniqueness review required |
| `diagnostics/remediation.rs` | Describe safe next action such as refresh context or resolve uncertain outcome. | Candidate kernel responsibility; uniqueness review required |
| `diagnostics/verification_summary.rs` | Summarise guarantee-specific verification without overstating assurance. | Candidate kernel responsibility; uniqueness review required |
| `diagnostics/resource_diagnostics.rs` | Report budget exhaustion and safe cost metadata. | Candidate kernel responsibility; uniqueness review required |
| `diagnostics/performance_evidence.rs` | Expose measured work counters; external runtime measures wall time. | Pure financial evidence contract; no external service |


### 88.1 Consolidated file inventory and preservation register

This register is the controlling design inventory, not an instruction to create every candidate immediately. All 567 original source rows remain intact above. Each path below has an explicit disposition; pending uniqueness is a blocker, not permission to omit a responsibility. No repository rescan was performed. Source evidence is limited to the frozen master register and prior design.

| Exact path relative to ledger-core | Disposition | Canonical destination or requirement source |
|---|---|---|
| `src/foundation/mod.rs` | Module exports only | Section 88 corresponding row |
| `src/foundation/types.rs` | Candidate: retain requirement; uniqueness gate pending | Section 88 corresponding row |
| `src/foundation/identifiers.rs` | Candidate: retain requirement; uniqueness gate pending | Section 88 corresponding row |
| `src/foundation/scope.rs` | Candidate: retain requirement; uniqueness gate pending | Section 88 corresponding row |
| `src/foundation/versions.rs` | Candidate: retain requirement; uniqueness gate pending | Section 88 corresponding row |
| `src/foundation/capabilities.rs` | Candidate: retain requirement; uniqueness gate pending | Section 88 corresponding row |
| `src/foundation/errors.rs` | Candidate: retain requirement; uniqueness gate pending | Section 88 corresponding row |
| `src/foundation/results.rs` | Candidate: retain requirement; uniqueness gate pending | Section 88 corresponding row |
| `src/foundation/evidence.rs` | Candidate: retain requirement; uniqueness gate pending | Section 88 corresponding row |
| `src/foundation/limits.rs` | Candidate: retain requirement; uniqueness gate pending | Section 88 corresponding row |
| `src/foundation/contracts.rs` | Candidate: retain requirement; uniqueness gate pending | Section 88 corresponding row |
| `src/model/mod.rs` | Module exports only | Section 88 corresponding row |
| `src/model/account_reference.rs` | Candidate: retain requirement; uniqueness gate pending | Section 88 corresponding row |
| `src/model/book_reference.rs` | Candidate: retain requirement; uniqueness gate pending | Section 88 corresponding row |
| `src/model/organisation_reference.rs` | Candidate: retain requirement; uniqueness gate pending | Section 88 corresponding row |
| `src/model/journal_reference.rs` | Candidate: retain requirement; uniqueness gate pending | Section 88 corresponding row |
| `src/model/transaction_reference.rs` | Candidate: retain requirement; uniqueness gate pending | Section 88 corresponding row |
| `src/model/source_reference.rs` | Candidate: retain requirement; uniqueness gate pending | Section 88 corresponding row |
| `src/model/entry.rs` | Candidate: retain requirement; uniqueness gate pending | Section 88 corresponding row |
| `src/model/line.rs` | Candidate: retain requirement; uniqueness gate pending | Section 88 corresponding row |
| `src/model/movement.rs` | Candidate: retain requirement; uniqueness gate pending | Section 88 corresponding row |
| `src/model/direction.rs` | Candidate: retain requirement; uniqueness gate pending | Section 88 corresponding row |
| `src/model/amount.rs` | Candidate: retain requirement; uniqueness gate pending | Section 88 corresponding row |
| `src/model/quantity.rs` | Candidate: retain requirement; uniqueness gate pending | Section 88 corresponding row |
| `src/model/provenance.rs` | Candidate: retain requirement; uniqueness gate pending | Section 88 corresponding row |
| `src/model/metadata.rs` | Candidate: retain requirement; uniqueness gate pending | Section 88 corresponding row |
| `src/model/revision.rs` | Candidate: retain requirement; uniqueness gate pending | Section 88 corresponding row |
| `src/model/immutable_record.rs` | Candidate: retain requirement; uniqueness gate pending | Section 88 corresponding row |
| `src/invariants/mod.rs` | Module exports only | Section 88 corresponding row |
| `src/invariants/catalogue.rs` | Candidate: retain requirement; uniqueness gate pending | Section 88 corresponding row |
| `src/invariants/invariant_id.rs` | Candidate: retain requirement; uniqueness gate pending | Section 88 corresponding row |
| `src/invariants/evaluation.rs` | Candidate: retain requirement; uniqueness gate pending | Section 88 corresponding row |
| `src/invariants/violations.rs` | Candidate: retain requirement; uniqueness gate pending | Section 88 corresponding row |
| `src/invariants/composition.rs` | Candidate: retain requirement; uniqueness gate pending | `src/invariants/composition.rs` |
| `src/invariants/double_entry/mod.rs` | Module exports only | Section 88 corresponding row |
| `src/invariants/double_entry/balance.rs` | Candidate: retain requirement; uniqueness gate pending | Section 88 corresponding row |
| `src/invariants/double_entry/line_structure.rs` | Candidate: retain requirement; uniqueness gate pending | Section 88 corresponding row |
| `src/invariants/double_entry/minimum_structure.rs` | Candidate: retain requirement; uniqueness gate pending | Section 88 corresponding row |
| `src/invariants/double_entry/non_negative.rs` | Candidate: retain requirement; uniqueness gate pending | Section 88 corresponding row |
| `src/invariants/double_entry/exact_totals.rs` | Candidate: retain requirement; uniqueness gate pending | Section 88 corresponding row |
| `src/invariants/double_entry/compound_entries.rs` | Candidate: retain requirement; uniqueness gate pending | Section 88 corresponding row |
| `src/invariants/identity/mod.rs` | Module exports only | Section 88 corresponding row |
| `src/invariants/identity/journal_identity.rs` | Candidate: retain requirement; uniqueness gate pending | Section 88 corresponding row |
| `src/invariants/identity/transaction_identity.rs` | Candidate: retain requirement; uniqueness gate pending | Section 88 corresponding row |
| `src/invariants/identity/line_identity.rs` | Candidate: retain requirement; uniqueness gate pending | Section 88 corresponding row |
| `src/invariants/identity/source_identity.rs` | Candidate: retain requirement; uniqueness gate pending | Section 88 corresponding row |
| `src/invariants/scope/mod.rs` | Module exports only | Section 88 corresponding row |
| `src/invariants/scope/book.rs` | Candidate: retain requirement; uniqueness gate pending | Section 88 corresponding row |
| `src/invariants/scope/organisation.rs` | Candidate: retain requirement; uniqueness gate pending | Section 88 corresponding row |
| `src/invariants/scope/account.rs` | Candidate: retain requirement; uniqueness gate pending | Section 88 corresponding row |
| `src/invariants/scope/cross_scope.rs` | Candidate: retain requirement; uniqueness gate pending | Section 88 corresponding row |
| `src/invariants/history/mod.rs` | Module exports only | Section 88 corresponding row |
| `src/invariants/history/immutability.rs` | Candidate: retain requirement; uniqueness gate pending | Section 88 corresponding row |
| `src/invariants/history/continuity.rs` | Candidate: retain requirement; uniqueness gate pending | Section 88 corresponding row |
| `src/invariants/history/uniqueness.rs` | Candidate: retain requirement; uniqueness gate pending | Section 88 corresponding row |
| `src/invariants/history/correction_linkage.rs` | Candidate: retain requirement; uniqueness gate pending | Section 88 corresponding row |
| `src/invariants/history/historical_consistency.rs` | Candidate: retain requirement; uniqueness gate pending | Section 88 corresponding row |
| `src/invariants/conservation/mod.rs` | Module exports only | Section 88 corresponding row |
| `src/invariants/conservation/monetary.rs` | Candidate: retain requirement; uniqueness gate pending | Section 88 corresponding row |
| `src/invariants/conservation/currency.rs` | Candidate: retain requirement; uniqueness gate pending | Section 88 corresponding row |
| `src/invariants/conservation/quantity.rs` | Candidate: retain requirement; uniqueness gate pending | Section 88 corresponding row |
| `src/invariants/conservation/batch.rs` | Candidate: retain requirement; uniqueness gate pending | Section 88 corresponding row |
| `src/validation/mod.rs` | Module exports only | Section 88 corresponding row |
| `src/validation/request.rs` | Candidate: retain requirement; uniqueness gate pending | Section 88 corresponding row |
| `src/validation/report.rs` | Candidate: retain requirement; uniqueness gate pending | Section 88 corresponding row |
| `src/validation/context.rs` | Candidate: retain requirement; uniqueness gate pending | Section 88 corresponding row |
| `src/validation/engine.rs` | Candidate: retain requirement; uniqueness gate pending | Section 88 corresponding row |
| `src/validation/composition.rs` | Candidate: retain requirement; uniqueness gate pending | Section 88 corresponding row |
| `src/validation/completeness.rs` | Candidate: retain requirement; uniqueness gate pending | Section 88 corresponding row |
| `src/validation/determinism.rs` | Candidate: retain requirement; uniqueness gate pending | Section 88 corresponding row |
| `src/validation/structural/mod.rs` | Module exports only | Section 88 corresponding row |
| `src/validation/structural/journal.rs` | Candidate: retain requirement; uniqueness gate pending | Section 88 corresponding row |
| `src/validation/structural/lines.rs` | Candidate: retain requirement; uniqueness gate pending | Section 88 corresponding row |
| `src/validation/structural/identifiers.rs` | Candidate: retain requirement; uniqueness gate pending | Section 88 corresponding row |
| `src/validation/structural/references.rs` | Candidate: retain requirement; uniqueness gate pending | Section 88 corresponding row |
| `src/validation/structural/metadata.rs` | Candidate: retain requirement; uniqueness gate pending | Section 88 corresponding row |
| `src/validation/financial/mod.rs` | Module exports only | Section 88 corresponding row |
| `src/validation/financial/double_entry.rs` | Candidate: retain requirement; uniqueness gate pending | Section 88 corresponding row |
| `src/validation/financial/amounts.rs` | Candidate: retain requirement; uniqueness gate pending | Section 88 corresponding row |
| `src/validation/financial/currencies.rs` | Candidate: retain requirement; uniqueness gate pending | Section 88 corresponding row |
| `src/validation/financial/dimensions.rs` | Candidate: retain requirement; uniqueness gate pending | Section 88 corresponding row |
| `src/validation/financial/periods.rs` | Candidate: retain requirement; uniqueness gate pending | Section 88 corresponding row |
| `src/validation/financial/conservation.rs` | Candidate: retain requirement; uniqueness gate pending | Section 88 corresponding row |
| `src/validation/contextual/mod.rs` | Module exports only | Section 88 corresponding row |
| `src/validation/contextual/account_snapshot.rs` | Candidate: retain requirement; uniqueness gate pending | Section 88 corresponding row |
| `src/validation/contextual/policy_snapshot.rs` | Candidate: retain requirement; uniqueness gate pending | Section 88 corresponding row |
| `src/validation/contextual/period_snapshot.rs` | Candidate: retain requirement; uniqueness gate pending | Section 88 corresponding row |
| `src/validation/contextual/book_snapshot.rs` | Candidate: retain requirement; uniqueness gate pending | Section 88 corresponding row |
| `src/validation/contextual/history_snapshot.rs` | Candidate: retain requirement; uniqueness gate pending | Section 88 corresponding row |
| `src/validation/batch/mod.rs` | Module exports only | Section 88 corresponding row |
| `src/validation/batch/entries.rs` | Candidate: retain requirement; uniqueness gate pending | Section 88 corresponding row |
| `src/validation/batch/dependencies.rs` | Candidate: retain requirement; uniqueness gate pending | Section 88 corresponding row |
| `src/validation/batch/completeness.rs` | Candidate: retain requirement; uniqueness gate pending | Section 88 corresponding row |
| `src/validation/batch/atomic_effects.rs` | Candidate: retain requirement; uniqueness gate pending | Section 88 corresponding row |
| `src/journal/mod.rs` | Module exports only | Section 88 corresponding row |
| `src/journal/header.rs` | Candidate: retain requirement; uniqueness gate pending | Section 88 corresponding row |
| `src/journal/entry.rs` | Candidate: retain requirement; uniqueness gate pending | Section 88 corresponding row |
| `src/journal/line.rs` | Candidate: retain requirement; uniqueness gate pending | Section 88 corresponding row |
| `src/journal/compound.rs` | Candidate: retain requirement; uniqueness gate pending | Section 88 corresponding row |
| `src/journal/identity.rs` | Candidate: retain requirement; uniqueness gate pending | Section 88 corresponding row |
| `src/journal/source.rs` | Candidate: retain requirement; uniqueness gate pending | Section 88 corresponding row |
| `src/journal/classification.rs` | Candidate: retain requirement; uniqueness gate pending | Section 88 corresponding row |
| `src/journal/metadata.rs` | Candidate: retain requirement; uniqueness gate pending | Section 88 corresponding row |
| `src/journal/sequence.rs` | Candidate: retain requirement; uniqueness gate pending | Section 88 corresponding row |
| `src/journal/linkage.rs` | Candidate: retain requirement; uniqueness gate pending | Section 88 corresponding row |
| `src/journal/lifecycle_contract.rs` | Candidate: retain requirement; uniqueness gate pending | Section 88 corresponding row |
| `src/journal/immutable_payload.rs` | Candidate: retain requirement; uniqueness gate pending | Section 88 corresponding row |
| `src/journal/draft_constraints.rs` | Candidate: retain requirement; uniqueness gate pending | Section 88 corresponding row |
| `src/journal/posted_constraints.rs` | Candidate: retain requirement; uniqueness gate pending | Section 88 corresponding row |
| `src/journal/batch.rs` | Candidate: retain requirement; uniqueness gate pending | Section 88 corresponding row |
| `src/journal/verification.rs` | Candidate: retain requirement; uniqueness gate pending | Section 88 corresponding row |
| `src/posting/mod.rs` | Module exports only | Section 88 corresponding row |
| `src/posting/request.rs` | Candidate: retain requirement; uniqueness gate pending | Section 88 corresponding row |
| `src/posting/context.rs` | Candidate: retain requirement; uniqueness gate pending | Section 88 corresponding row |
| `src/posting/intent.rs` | Candidate: retain requirement; uniqueness gate pending | Section 88 corresponding row |
| `src/posting/validated_intent.rs` | Candidate: retain requirement; uniqueness gate pending | Section 88 corresponding row |
| `src/posting/effect.rs` | Candidate: retain requirement; uniqueness gate pending | Section 88 corresponding row |
| `src/posting/effect_set.rs` | Candidate: retain requirement; uniqueness gate pending | Section 88 corresponding row |
| `src/posting/preconditions.rs` | Candidate: retain requirement; uniqueness gate pending | Section 88 corresponding row |
| `src/posting/postconditions.rs` | Candidate: retain requirement; uniqueness gate pending | Section 88 corresponding row |
| `src/posting/constraints.rs` | Candidate: retain requirement; uniqueness gate pending | Section 88 corresponding row |
| `src/posting/receipt_contract.rs` | Candidate: retain requirement; uniqueness gate pending | Section 88 corresponding row |
| `src/posting/rejection.rs` | Candidate: retain requirement; uniqueness gate pending | Section 88 corresponding row |
| `src/posting/provenance.rs` | Candidate: retain requirement; uniqueness gate pending | Section 88 corresponding row |
| `src/posting/batch/mod.rs` | Module exports only | Section 88 corresponding row |
| `src/posting/batch/model.rs` | Candidate: retain requirement; uniqueness gate pending | Section 88 corresponding row |
| `src/posting/batch/validation.rs` | Candidate: retain requirement; uniqueness gate pending | Section 88 corresponding row |
| `src/posting/batch/dependencies.rs` | Candidate: retain requirement; uniqueness gate pending | Section 88 corresponding row |
| `src/posting/batch/effect_set.rs` | Candidate: retain requirement; uniqueness gate pending | Section 88 corresponding row |
| `src/posting/batch/verification.rs` | Candidate: retain requirement; uniqueness gate pending | Section 88 corresponding row |
| `src/posting/verification/mod.rs` | Module exports only | Section 88 corresponding row |
| `src/posting/verification/intent_binding.rs` | Candidate: retain requirement; uniqueness gate pending | Section 88 corresponding row |
| `src/posting/verification/effect_binding.rs` | Candidate: retain requirement; uniqueness gate pending | Section 88 corresponding row |
| `src/posting/verification/receipt_binding.rs` | Candidate: retain requirement; uniqueness gate pending | Section 88 corresponding row |
| `src/posting/verification/committed_record.rs` | Candidate: retain requirement; uniqueness gate pending | Section 88 corresponding row |
| `src/transaction/mod.rs` | Module exports only | Section 88 corresponding row |
| `src/transaction/identity.rs` | Candidate: retain requirement; uniqueness gate pending | Section 88 corresponding row |
| `src/transaction/envelope.rs` | Candidate: retain requirement; uniqueness gate pending | Section 88 corresponding row |
| `src/transaction/intent.rs` | Candidate: retain requirement; uniqueness gate pending | Section 88 corresponding row |
| `src/transaction/effect.rs` | Candidate: retain requirement; uniqueness gate pending | Section 88 corresponding row |
| `src/transaction/atomic_group.rs` | Candidate: retain requirement; uniqueness gate pending | Section 88 corresponding row |
| `src/transaction/dependencies.rs` | Candidate: retain requirement; uniqueness gate pending | Section 88 corresponding row |
| `src/transaction/ordering.rs` | Candidate: retain requirement; uniqueness gate pending | Section 88 corresponding row |
| `src/transaction/lifecycle.rs` | Candidate: retain requirement; uniqueness gate pending | Section 88 corresponding row |
| `src/transaction/transition_constraints.rs` | Candidate: retain requirement; uniqueness gate pending | Section 88 corresponding row |
| `src/transaction/outcome.rs` | Candidate: retain requirement; uniqueness gate pending | Section 88 corresponding row |
| `src/transaction/receipt.rs` | Candidate: retain requirement; uniqueness gate pending | Section 88 corresponding row |
| `src/transaction/provenance.rs` | Candidate: retain requirement; uniqueness gate pending | Section 88 corresponding row |
| `src/transaction/idempotency/mod.rs` | Module exports only | Section 88 corresponding row |
| `src/transaction/idempotency/operation_identity.rs` | Candidate: retain requirement; uniqueness gate pending | Section 88 corresponding row |
| `src/transaction/idempotency/payload_binding.rs` | Candidate: retain requirement; uniqueness gate pending | Section 88 corresponding row |
| `src/transaction/idempotency/duplicate_equivalence.rs` | Candidate: retain requirement; uniqueness gate pending | Section 88 corresponding row |
| `src/transaction/idempotency/conflicting_reuse.rs` | Candidate: retain requirement; uniqueness gate pending | Section 88 corresponding row |
| `src/transaction/idempotency/receipt_binding.rs` | Candidate: retain requirement; uniqueness gate pending | Section 88 corresponding row |
| `src/transaction/verification/mod.rs` | Module exports only | Section 88 corresponding row |
| `src/transaction/verification/transaction.rs` | Candidate: retain requirement; uniqueness gate pending | Section 88 corresponding row |
| `src/transaction/verification/atomic_group.rs` | Candidate: retain requirement; uniqueness gate pending | Section 88 corresponding row |
| `src/transaction/verification/dependencies.rs` | Candidate: retain requirement; uniqueness gate pending | Section 88 corresponding row |
| `src/transaction/verification/outcome.rs` | Candidate: retain requirement; uniqueness gate pending | Section 88 corresponding row |
| `src/monetary/mod.rs` | Module exports only | Section 88 corresponding row |
| `src/monetary/contract.rs` | Candidate: retain requirement; uniqueness gate pending | Section 88 corresponding row |
| `src/monetary/amount_validation.rs` | Candidate: retain requirement; uniqueness gate pending | Section 88 corresponding row |
| `src/monetary/exact_totals.rs` | Candidate: retain requirement; uniqueness gate pending | Section 88 corresponding row |
| `src/monetary/comparison.rs` | Candidate: retain requirement; uniqueness gate pending | Section 88 corresponding row |
| `src/monetary/sign.rs` | Candidate: retain requirement; uniqueness gate pending | Section 88 corresponding row |
| `src/monetary/conservation.rs` | Candidate: retain requirement; uniqueness gate pending | Section 88 corresponding row |
| `src/monetary/precision/mod.rs` | Module exports only | Section 88 corresponding row |
| `src/monetary/precision/representation.rs` | Candidate: retain requirement; uniqueness gate pending | Section 88 corresponding row |
| `src/monetary/precision/scale_constraints.rs` | Candidate: retain requirement; uniqueness gate pending | Section 88 corresponding row |
| `src/monetary/precision/precision_loss.rs` | Candidate: retain requirement; uniqueness gate pending | Section 88 corresponding row |
| `src/monetary/precision/canonical_amount.rs` | Candidate: retain requirement; uniqueness gate pending | Section 88 corresponding row |
| `src/monetary/precision/validation.rs` | Candidate: retain requirement; uniqueness gate pending | Section 88 corresponding row |
| `src/monetary/rounding/mod.rs` | Module exports only | Section 88 corresponding row |
| `src/monetary/rounding/policy_reference.rs` | Candidate: retain requirement; uniqueness gate pending | Section 88 corresponding row |
| `src/monetary/rounding/rounding_evidence.rs` | Candidate: retain requirement; uniqueness gate pending | Section 88 corresponding row |
| `src/monetary/rounding/residual_validation.rs` | Candidate: retain requirement; uniqueness gate pending | Section 88 corresponding row |
| `src/monetary/rounding/conservation.rs` | Candidate: retain requirement; uniqueness gate pending | Section 88 corresponding row |
| `src/monetary/allocation/mod.rs` | Module exports only | Section 88 corresponding row |
| `src/monetary/allocation/allocation_evidence.rs` | Candidate: retain requirement; uniqueness gate pending | Section 88 corresponding row |
| `src/monetary/allocation/residuals.rs` | Candidate: retain requirement; uniqueness gate pending | Section 88 corresponding row |
| `src/monetary/allocation/verification.rs` | Candidate: retain requirement; uniqueness gate pending | Section 88 corresponding row |
| `src/currency/mod.rs` | Module exports only | Section 88 corresponding row |
| `src/currency/reference.rs` | Candidate: retain requirement; uniqueness gate pending | Section 88 corresponding row |
| `src/currency/denomination.rs` | Candidate: retain requirement; uniqueness gate pending | Section 88 corresponding row |
| `src/currency/functional_currency.rs` | Candidate: retain requirement; uniqueness gate pending | Section 88 corresponding row |
| `src/currency/transaction_currency.rs` | Candidate: retain requirement; uniqueness gate pending | Section 88 corresponding row |
| `src/currency/reporting_currency.rs` | Candidate: retain requirement; uniqueness gate pending | Section 88 corresponding row |
| `src/currency/amount_binding.rs` | Candidate: retain requirement; uniqueness gate pending | Section 88 corresponding row |
| `src/currency/conversion_evidence.rs` | Candidate: retain requirement; uniqueness gate pending | Section 88 corresponding row |
| `src/currency/rate_reference.rs` | Candidate: retain requirement; uniqueness gate pending | Section 88 corresponding row |
| `src/currency/rate_version.rs` | Candidate: retain requirement; uniqueness gate pending | Section 88 corresponding row |
| `src/currency/balance_constraints.rs` | Candidate: retain requirement; uniqueness gate pending | Section 88 corresponding row |
| `src/currency/settlement_constraints.rs` | Candidate: retain requirement; uniqueness gate pending | Section 88 corresponding row |
| `src/currency/revaluation_constraints.rs` | Candidate: retain requirement; uniqueness gate pending | Section 88 corresponding row |
| `src/currency/rounding_constraints.rs` | Candidate: retain requirement; uniqueness gate pending | Section 88 corresponding row |
| `src/currency/verification.rs` | Candidate: retain requirement; uniqueness gate pending | Section 88 corresponding row |
| `src/dimensions/mod.rs` | Module exports only | Section 88 corresponding row |
| `src/dimensions/reference.rs` | Candidate: retain requirement; uniqueness gate pending | Section 88 corresponding row |
| `src/dimensions/assignment.rs` | Candidate: retain requirement; uniqueness gate pending | Section 88 corresponding row |
| `src/dimensions/dimension_set.rs` | Candidate: retain requirement; uniqueness gate pending | Section 88 corresponding row |
| `src/dimensions/schema_reference.rs` | Candidate: retain requirement; uniqueness gate pending | Section 88 corresponding row |
| `src/dimensions/version.rs` | Candidate: retain requirement; uniqueness gate pending | Section 88 corresponding row |
| `src/dimensions/scope.rs` | Candidate: retain requirement; uniqueness gate pending | Section 88 corresponding row |
| `src/dimensions/cardinality.rs` | Candidate: retain requirement; uniqueness gate pending | Section 88 corresponding row |
| `src/dimensions/required_dimensions.rs` | Candidate: retain requirement; uniqueness gate pending | Section 88 corresponding row |
| `src/dimensions/combination_constraints.rs` | Candidate: retain requirement; uniqueness gate pending | Section 88 corresponding row |
| `src/dimensions/canonical_order.rs` | Candidate: retain requirement; uniqueness gate pending | Section 88 corresponding row |
| `src/dimensions/verification.rs` | Candidate: retain requirement; uniqueness gate pending | Section 88 corresponding row |
| `src/accounting_constraints/mod.rs` | Module exports only | Section 88 corresponding row |
| `src/accounting_constraints/policy_reference.rs` | Candidate: retain requirement; uniqueness gate pending | Section 88 corresponding row |
| `src/accounting_constraints/policy_version.rs` | Candidate: retain requirement; uniqueness gate pending | Section 88 corresponding row |
| `src/accounting_constraints/policy_snapshot.rs` | Candidate: retain requirement; uniqueness gate pending | Section 88 corresponding row |
| `src/accounting_constraints/effective_period.rs` | Candidate: retain requirement; uniqueness gate pending | Section 88 corresponding row |
| `src/accounting_constraints/constraint_set.rs` | Candidate: retain requirement; uniqueness gate pending | Section 88 corresponding row |
| `src/accounting_constraints/evaluation.rs` | Candidate: retain requirement; uniqueness gate pending | Section 88 corresponding row |
| `src/accounting_constraints/evidence.rs` | Candidate: retain requirement; uniqueness gate pending | Section 88 corresponding row |
| `src/accounting_constraints/account_constraints.rs` | Candidate: retain requirement; uniqueness gate pending | Section 88 corresponding row |
| `src/accounting_constraints/recognition_constraints.rs` | Candidate: retain requirement; uniqueness gate pending | Section 88 corresponding row |
| `src/accounting_constraints/classification_constraints.rs` | Candidate: retain requirement; uniqueness gate pending | Section 88 corresponding row |
| `src/accounting_constraints/measurement_constraints.rs` | Candidate: retain requirement; uniqueness gate pending | Section 88 corresponding row |
| `src/accounting_constraints/basis_constraints.rs` | Candidate: retain requirement; uniqueness gate pending | Section 88 corresponding row |
| `src/accounting_constraints/fund_constraints.rs` | Candidate: retain requirement; uniqueness gate pending | Section 88 corresponding row |
| `src/accounting_constraints/commitment_constraints.rs` | Candidate: retain requirement; uniqueness gate pending | Section 88 corresponding row |
| `src/accounting_constraints/consolidation_constraints.rs` | Candidate: retain requirement; uniqueness gate pending | Section 88 corresponding row |
| `src/accounting_constraints/statistical_constraints.rs` | Candidate: retain requirement; uniqueness gate pending | Section 88 corresponding row |
| `src/accounting_constraints/verification.rs` | Candidate: retain requirement; uniqueness gate pending | Section 88 corresponding row |
| `src/period_constraints/mod.rs` | Module exports only | Section 88 corresponding row |
| `src/period_constraints/period_reference.rs` | Candidate: retain requirement; uniqueness gate pending | Section 88 corresponding row |
| `src/period_constraints/period_snapshot.rs` | Candidate: retain requirement; uniqueness gate pending | Section 88 corresponding row |
| `src/period_constraints/calendar_reference.rs` | Candidate: retain requirement; uniqueness gate pending | Section 88 corresponding row |
| `src/period_constraints/effective_date.rs` | Candidate: retain requirement; uniqueness gate pending | Section 88 corresponding row |
| `src/period_constraints/open_period.rs` | Candidate: retain requirement; uniqueness gate pending | Section 88 corresponding row |
| `src/period_constraints/closed_period.rs` | Candidate: retain requirement; uniqueness gate pending | Section 88 corresponding row |
| `src/period_constraints/adjustment_period.rs` | Candidate: retain requirement; uniqueness gate pending | Section 88 corresponding row |
| `src/period_constraints/backdating.rs` | Candidate: retain requirement; uniqueness gate pending | Section 88 corresponding row |
| `src/period_constraints/reopening_evidence.rs` | Candidate: retain requirement; uniqueness gate pending | Section 88 corresponding row |
| `src/period_constraints/closing_preconditions.rs` | Candidate: retain requirement; uniqueness gate pending | Section 88 corresponding row |
| `src/period_constraints/concurrent_closure.rs` | Candidate: retain requirement; uniqueness gate pending | Section 88 corresponding row |
| `src/period_constraints/verification.rs` | Candidate: retain requirement; uniqueness gate pending | Section 88 corresponding row |
| `src/balance_integrity/mod.rs` | Module exports only | Section 88 corresponding row |
| `src/balance_integrity/balance_reference.rs` | Candidate: retain requirement; uniqueness gate pending | Section 88 corresponding row |
| `src/balance_integrity/movement.rs` | Candidate: retain requirement; uniqueness gate pending | Section 88 corresponding row |
| `src/balance_integrity/exact_delta.rs` | Candidate: retain requirement; uniqueness gate pending | Section 88 corresponding row |
| `src/balance_integrity/opening_balance.rs` | Candidate: retain requirement; uniqueness gate pending | Section 88 corresponding row |
| `src/balance_integrity/closing_balance.rs` | Candidate: retain requirement; uniqueness gate pending | Section 88 corresponding row |
| `src/balance_integrity/running_balance.rs` | Candidate: retain requirement; uniqueness gate pending | Section 88 corresponding row |
| `src/balance_integrity/conservation.rs` | Candidate: retain requirement; uniqueness gate pending | Section 88 corresponding row |
| `src/balance_integrity/control_totals.rs` | Candidate: retain requirement; uniqueness gate pending | Section 88 corresponding row |
| `src/balance_integrity/trial_balance_constraints.rs` | Candidate: retain requirement; uniqueness gate pending | Section 88 corresponding row |
| `src/balance_integrity/projection_contract.rs` | Candidate: retain requirement; uniqueness gate pending | Section 88 corresponding row |
| `src/balance_integrity/snapshot_contract.rs` | Candidate: retain requirement; uniqueness gate pending | Section 88 corresponding row |
| `src/balance_integrity/discrepancy.rs` | Candidate: retain requirement; uniqueness gate pending | Section 88 corresponding row |
| `src/balance_integrity/verification.rs` | Candidate: retain requirement; uniqueness gate pending | Section 88 corresponding row |
| `src/corrections/mod.rs` | Module exports only | Section 88 corresponding row |
| `src/corrections/correction_reference.rs` | Candidate: retain requirement; uniqueness gate pending | Section 88 corresponding row |
| `src/corrections/reason.rs` | Candidate: retain requirement; uniqueness gate pending | Section 88 corresponding row |
| `src/corrections/original_binding.rs` | Candidate: retain requirement; uniqueness gate pending | Section 88 corresponding row |
| `src/corrections/reversal/mod.rs` | Module exports only | Section 88 corresponding row |
| `src/corrections/reversal/exact_match.rs` | Candidate: retain requirement; uniqueness gate pending | Section 88 corresponding row |
| `src/corrections/reversal/line_multiplicity.rs` | Candidate: retain requirement; uniqueness gate pending | Section 88 corresponding row |
| `src/corrections/reversal/account_binding.rs` | Candidate: retain requirement; uniqueness gate pending | Section 88 corresponding row |
| `src/corrections/reversal/currency_binding.rs` | Candidate: retain requirement; uniqueness gate pending | Section 88 corresponding row |
| `src/corrections/reversal/dimension_binding.rs` | Candidate: retain requirement; uniqueness gate pending | Section 88 corresponding row |
| `src/corrections/reversal/full_reversal.rs` | Candidate: retain requirement; uniqueness gate pending | Section 88 corresponding row |
| `src/corrections/reversal/partial_reversal.rs` | Candidate: retain requirement; uniqueness gate pending | Section 88 corresponding row |
| `src/corrections/reversal/verification.rs` | Candidate: retain requirement; uniqueness gate pending | Section 88 corresponding row |
| `src/corrections/adjustment/mod.rs` | Module exports only | Section 88 corresponding row |
| `src/corrections/adjustment/effect.rs` | Candidate: retain requirement; uniqueness gate pending | Section 88 corresponding row |
| `src/corrections/adjustment/linkage.rs` | Candidate: retain requirement; uniqueness gate pending | Section 88 corresponding row |
| `src/corrections/adjustment/constraints.rs` | Candidate: retain requirement; uniqueness gate pending | Section 88 corresponding row |
| `src/corrections/adjustment/verification.rs` | Candidate: retain requirement; uniqueness gate pending | Section 88 corresponding row |
| `src/corrections/reclassification/mod.rs` | Module exports only | Section 88 corresponding row |
| `src/corrections/reclassification/source.rs` | Candidate: retain requirement; uniqueness gate pending | Section 88 corresponding row |
| `src/corrections/reclassification/destination.rs` | Candidate: retain requirement; uniqueness gate pending | Section 88 corresponding row |
| `src/corrections/reclassification/conservation.rs` | Candidate: retain requirement; uniqueness gate pending | Section 88 corresponding row |
| `src/corrections/reclassification/verification.rs` | Candidate: retain requirement; uniqueness gate pending | Section 88 corresponding row |
| `src/corrections/restatement/mod.rs` | Module exports only | Section 88 corresponding row |
| `src/corrections/restatement/historical_binding.rs` | Candidate: retain requirement; uniqueness gate pending | Section 88 corresponding row |
| `src/corrections/restatement/policy_revision.rs` | Candidate: retain requirement; uniqueness gate pending | Section 88 corresponding row |
| `src/corrections/restatement/correction_chain.rs` | Candidate: retain requirement; uniqueness gate pending | Section 88 corresponding row |
| `src/corrections/restatement/verification.rs` | Candidate: retain requirement; uniqueness gate pending | Section 88 corresponding row |
| `src/canonicalisation/mod.rs` | Module exports only | Section 88 corresponding row |
| `src/canonicalisation/contract.rs` | Candidate: retain requirement; uniqueness gate pending | Section 88 corresponding row |
| `src/canonicalisation/version.rs` | Candidate: retain requirement; uniqueness gate pending | Section 88 corresponding row |
| `src/canonicalisation/encoding.rs` | Candidate: retain requirement; uniqueness gate pending | Section 88 corresponding row |
| `src/canonicalisation/ordering.rs` | Candidate: retain requirement; uniqueness gate pending | Section 88 corresponding row |
| `src/canonicalisation/field_rules.rs` | Candidate: retain requirement; uniqueness gate pending | Section 88 corresponding row |
| `src/canonicalisation/amount_encoding.rs` | Candidate: retain requirement; uniqueness gate pending | Section 88 corresponding row |
| `src/canonicalisation/identifier_encoding.rs` | Candidate: retain requirement; uniqueness gate pending | Section 88 corresponding row |
| `src/canonicalisation/date_encoding.rs` | Candidate: retain requirement; uniqueness gate pending | Section 88 corresponding row |
| `src/canonicalisation/dimension_encoding.rs` | Candidate: retain requirement; uniqueness gate pending | Section 88 corresponding row |
| `src/canonicalisation/metadata_encoding.rs` | Candidate: retain requirement; uniqueness gate pending | Section 88 corresponding row |
| `src/canonicalisation/journal_encoding.rs` | Candidate: retain requirement; uniqueness gate pending | Section 88 corresponding row |
| `src/canonicalisation/transaction_encoding.rs` | Candidate: retain requirement; uniqueness gate pending | Section 88 corresponding row |
| `src/canonicalisation/domain_separation.rs` | Candidate: retain requirement; uniqueness gate pending | Section 88 corresponding row |
| `src/canonicalisation/historical_formats.rs` | Candidate: retain requirement; uniqueness gate pending | Section 88 corresponding row |
| `src/canonicalisation/verification.rs` | Candidate: retain requirement; uniqueness gate pending | Section 88 corresponding row |
| `src/integrity/mod.rs` | Module exports only | Section 88 corresponding row |
| `src/integrity/contract.rs` | Candidate: retain requirement; uniqueness gate pending | Section 88 corresponding row |
| `src/integrity/digest.rs` | Candidate: retain requirement; uniqueness gate pending | Section 88 corresponding row |
| `src/integrity/commitment.rs` | Candidate: retain requirement; uniqueness gate pending | Section 88 corresponding row |
| `src/integrity/algorithm_reference.rs` | Candidate: retain requirement; uniqueness gate pending | Section 88 corresponding row |
| `src/integrity/algorithm_version.rs` | Candidate: retain requirement; uniqueness gate pending | Section 88 corresponding row |
| `src/integrity/genesis.rs` | Candidate: retain requirement; uniqueness gate pending | Section 88 corresponding row |
| `src/integrity/history/mod.rs` | Module exports only | Section 88 corresponding row |
| `src/integrity/history/predecessor.rs` | Candidate: retain requirement; uniqueness gate pending | Section 88 corresponding row |
| `src/integrity/history/continuity.rs` | Candidate: retain requirement; uniqueness gate pending | Section 88 corresponding row |
| `src/integrity/history/ordering.rs` | Candidate: retain requirement; uniqueness gate pending | Section 88 corresponding row |
| `src/integrity/history/missing_entries.rs` | Candidate: retain requirement; uniqueness gate pending | Section 88 corresponding row |
| `src/integrity/history/duplicate_entries.rs` | Candidate: retain requirement; uniqueness gate pending | Section 88 corresponding row |
| `src/integrity/history/fork_detection.rs` | Candidate: retain requirement; uniqueness gate pending | Section 88 corresponding row |
| `src/integrity/history/verification.rs` | Candidate: retain requirement; uniqueness gate pending | Section 88 corresponding row |
| `src/integrity/hash_chains/mod.rs` | Module exports only | Section 88 corresponding row |
| `src/integrity/hash_chains/legacy.rs` | Candidate: retain requirement; uniqueness gate pending | Section 88 corresponding row |
| `src/integrity/hash_chains/versioned_chain.rs` | Candidate: retain requirement; uniqueness gate pending | Section 88 corresponding row |
| `src/integrity/hash_chains/entry_commitment.rs` | Candidate: retain requirement; uniqueness gate pending | Section 88 corresponding row |
| `src/integrity/hash_chains/chain_head.rs` | Candidate: retain requirement; uniqueness gate pending | Section 88 corresponding row |
| `src/integrity/hash_chains/chain_segment.rs` | Candidate: retain requirement; uniqueness gate pending | Section 88 corresponding row |
| `src/integrity/hash_chains/verification.rs` | Candidate: retain requirement; uniqueness gate pending | Section 88 corresponding row |
| `src/integrity/merkle/mod.rs` | Module exports only | Section 88 corresponding row |
| `src/integrity/merkle/leaf.rs` | Candidate: retain requirement; uniqueness gate pending | Section 88 corresponding row |
| `src/integrity/merkle/node.rs` | Candidate: retain requirement; uniqueness gate pending | Section 88 corresponding row |
| `src/integrity/merkle/root.rs` | Candidate: retain requirement; uniqueness gate pending | Section 88 corresponding row |
| `src/integrity/merkle/construction.rs` | Candidate: retain requirement; uniqueness gate pending | Section 88 corresponding row |
| `src/integrity/merkle/incremental.rs` | Candidate: retain requirement; uniqueness gate pending | Section 88 corresponding row |
| `src/integrity/merkle/verification.rs` | Candidate: retain requirement; uniqueness gate pending | Section 88 corresponding row |
| `src/integrity/checkpoints/mod.rs` | Module exports only | Section 88 corresponding row |
| `src/integrity/checkpoints/model.rs` | Candidate: retain requirement; uniqueness gate pending | Section 88 corresponding row |
| `src/integrity/checkpoints/history_binding.rs` | Candidate: retain requirement; uniqueness gate pending | Section 88 corresponding row |
| `src/integrity/checkpoints/sequence_binding.rs` | Candidate: retain requirement; uniqueness gate pending | Section 88 corresponding row |
| `src/integrity/checkpoints/trusted_reference.rs` | Candidate: retain requirement; uniqueness gate pending | Section 88 corresponding row |
| `src/integrity/checkpoints/signed_evidence.rs` | Candidate: retain requirement; uniqueness gate pending | Section 88 corresponding row |
| `src/integrity/checkpoints/verification.rs` | Candidate: retain requirement; uniqueness gate pending | Section 88 corresponding row |
| `src/integrity/proofs/mod.rs` | Module exports only | Section 88 corresponding row |
| `src/integrity/proofs/inclusion.rs` | Candidate: retain requirement; uniqueness gate pending | Section 88 corresponding row |
| `src/integrity/proofs/consistency.rs` | Candidate: retain requirement; uniqueness gate pending | Section 88 corresponding row |
| `src/integrity/proofs/completeness.rs` | Candidate: retain requirement; uniqueness gate pending | Section 88 corresponding row |
| `src/integrity/proofs/history_segment.rs` | Candidate: retain requirement; uniqueness gate pending | Section 88 corresponding row |
| `src/integrity/proofs/proof_version.rs` | Candidate: retain requirement; uniqueness gate pending | Section 88 corresponding row |
| `src/integrity/proofs/verification.rs` | Candidate: retain requirement; uniqueness gate pending | Section 88 corresponding row |
| `src/integrity/privacy_proofs/mod.rs` | Module exports only | Section 88 corresponding row |
| `src/integrity/privacy_proofs/statement.rs` | Candidate: retain requirement; uniqueness gate pending | Section 88 corresponding row |
| `src/integrity/privacy_proofs/public_inputs.rs` | Candidate: retain requirement; uniqueness gate pending | Section 88 corresponding row |
| `src/integrity/privacy_proofs/commitment_binding.rs` | Candidate: retain requirement; uniqueness gate pending | Section 88 corresponding row |
| `src/integrity/privacy_proofs/provider_contract.rs` | Candidate: retain requirement; uniqueness gate pending | Section 88 corresponding row |
| `src/integrity/privacy_proofs/verification.rs` | Candidate: retain requirement; uniqueness gate pending | Section 88 corresponding row |
| `src/temporal/mod.rs` | Module exports only | Section 88 corresponding row |
| `src/temporal/effective_date.rs` | Candidate: retain requirement; uniqueness gate pending | Section 88 corresponding row |
| `src/temporal/recording_time.rs` | Candidate: retain requirement; uniqueness gate pending | Section 88 corresponding row |
| `src/temporal/transaction_time.rs` | Candidate: retain requirement; uniqueness gate pending | Section 88 corresponding row |
| `src/temporal/approval_reference.rs` | Candidate: retain requirement; uniqueness gate pending | Section 88 corresponding row |
| `src/temporal/synchronisation_reference.rs` | Candidate: retain requirement; uniqueness gate pending | Section 88 corresponding row |
| `src/temporal/valid_interval.rs` | Candidate: retain requirement; uniqueness gate pending | Section 88 corresponding row |
| `src/temporal/revision_interval.rs` | Candidate: retain requirement; uniqueness gate pending | Section 88 corresponding row |
| `src/temporal/historical_policy.rs` | Candidate: retain requirement; uniqueness gate pending | Section 88 corresponding row |
| `src/temporal/historical_classification.rs` | Candidate: retain requirement; uniqueness gate pending | Section 88 corresponding row |
| `src/temporal/historical_rate.rs` | Candidate: retain requirement; uniqueness gate pending | Section 88 corresponding row |
| `src/temporal/bitemporal/mod.rs` | Module exports only | Section 88 corresponding row |
| `src/temporal/bitemporal/model.rs` | Candidate: retain requirement; uniqueness gate pending | Section 88 corresponding row |
| `src/temporal/bitemporal/effective_history.rs` | Candidate: retain requirement; uniqueness gate pending | Section 88 corresponding row |
| `src/temporal/bitemporal/recorded_history.rs` | Candidate: retain requirement; uniqueness gate pending | Section 88 corresponding row |
| `src/temporal/bitemporal/correction_history.rs` | Candidate: retain requirement; uniqueness gate pending | Section 88 corresponding row |
| `src/temporal/bitemporal/verification.rs` | Candidate: retain requirement; uniqueness gate pending | Section 88 corresponding row |
| `src/temporal/verification.rs` | Candidate: retain requirement; uniqueness gate pending | Section 88 corresponding row |
| `src/concurrency_contracts/mod.rs` | Module exports only | Section 88 corresponding row |
| `src/concurrency_contracts/state_version.rs` | Candidate: retain requirement; uniqueness gate pending | Section 88 corresponding row |
| `src/concurrency_contracts/expected_state.rs` | Candidate: retain requirement; uniqueness gate pending | Section 88 corresponding row |
| `src/concurrency_contracts/preconditions.rs` | Candidate: retain requirement; uniqueness gate pending | Section 88 corresponding row |
| `src/concurrency_contracts/read_dependencies.rs` | Candidate: retain requirement; uniqueness gate pending | Section 88 corresponding row |
| `src/concurrency_contracts/write_effects.rs` | Candidate: retain requirement; uniqueness gate pending | Section 88 corresponding row |
| `src/concurrency_contracts/conflict.rs` | Candidate: retain requirement; uniqueness gate pending | Section 88 corresponding row |
| `src/concurrency_contracts/conflict_classification.rs` | Candidate: retain requirement; uniqueness gate pending | Section 88 corresponding row |
| `src/concurrency_contracts/compare_and_swap.rs` | Candidate: retain requirement; uniqueness gate pending | Section 88 corresponding row |
| `src/concurrency_contracts/fencing.rs` | Candidate: retain requirement; uniqueness gate pending | Section 88 corresponding row |
| `src/concurrency_contracts/isolation_requirements.rs` | Candidate: retain requirement; uniqueness gate pending | Section 88 corresponding row |
| `src/concurrency_contracts/serialisation_requirements.rs` | Candidate: retain requirement; uniqueness gate pending | Section 88 corresponding row |
| `src/concurrency_contracts/snapshot_binding.rs` | Candidate: retain requirement; uniqueness gate pending | Section 88 corresponding row |
| `src/concurrency_contracts/atomic_group.rs` | Candidate: retain requirement; uniqueness gate pending | Section 88 corresponding row |
| `src/concurrency_contracts/stale_validation.rs` | Candidate: retain requirement; uniqueness gate pending | Section 88 corresponding row |
| `src/concurrency_contracts/retry_equivalence.rs` | Candidate: retain requirement; uniqueness gate pending | Section 88 corresponding row |
| `src/concurrency_contracts/concurrent_reversal.rs` | Candidate: retain requirement; uniqueness gate pending | Section 88 corresponding row |
| `src/concurrency_contracts/concurrent_period_closure.rs` | Candidate: retain requirement; uniqueness gate pending | Section 88 corresponding row |
| `src/concurrency_contracts/verification.rs` | Candidate: retain requirement; uniqueness gate pending | Section 88 corresponding row |
| `src/persistence_contracts/mod.rs` | Module exports only | Section 88 corresponding row |
| `src/persistence_contracts/immutable_record.rs` | Candidate: retain requirement; uniqueness gate pending | Section 88 corresponding row |
| `src/persistence_contracts/append_contract.rs` | Candidate: retain requirement; uniqueness gate pending | Section 88 corresponding row |
| `src/persistence_contracts/atomic_commit.rs` | Candidate: retain requirement; uniqueness gate pending | Section 88 corresponding row |
| `src/persistence_contracts/durability_requirements.rs` | Candidate: retain requirement; uniqueness gate pending | Section 88 corresponding row |
| `src/persistence_contracts/uniqueness_requirements.rs` | Candidate: retain requirement; uniqueness gate pending | Section 88 corresponding row |
| `src/persistence_contracts/sequence_requirements.rs` | Candidate: retain requirement; uniqueness gate pending | Section 88 corresponding row |
| `src/persistence_contracts/predecessor_requirements.rs` | Candidate: retain requirement; uniqueness gate pending | Section 88 corresponding row |
| `src/persistence_contracts/commit_receipt.rs` | Candidate: retain requirement; uniqueness gate pending | Section 88 corresponding row |
| `src/persistence_contracts/snapshot_contract.rs` | Candidate: retain requirement; uniqueness gate pending | Section 88 corresponding row |
| `src/persistence_contracts/history_completeness.rs` | Candidate: retain requirement; uniqueness gate pending | Section 88 corresponding row |
| `src/persistence_contracts/projection_consistency.rs` | Candidate: retain requirement; uniqueness gate pending | Section 88 corresponding row |
| `src/persistence_contracts/migration_requirements.rs` | Candidate: retain requirement; uniqueness gate pending | Section 88 corresponding row |
| `src/persistence_contracts/corruption_evidence.rs` | Candidate: retain requirement; uniqueness gate pending | Section 88 corresponding row |
| `src/persistence_contracts/verification.rs` | Candidate: retain requirement; uniqueness gate pending | Section 88 corresponding row |
| `src/distributed_contracts/mod.rs` | Module exports only | Section 88 corresponding row |
| `src/distributed_contracts/authority_reference.rs` | Candidate: retain requirement; uniqueness gate pending | Section 88 corresponding row |
| `src/distributed_contracts/replica_reference.rs` | Candidate: retain requirement; uniqueness gate pending | Section 88 corresponding row |
| `src/distributed_contracts/ledger_identity.rs` | Candidate: retain requirement; uniqueness gate pending | Section 88 corresponding row |
| `src/distributed_contracts/partition_reference.rs` | Candidate: retain requirement; uniqueness gate pending | Section 88 corresponding row |
| `src/distributed_contracts/sequence_binding.rs` | Candidate: retain requirement; uniqueness gate pending | Section 88 corresponding row |
| `src/distributed_contracts/causal_evidence.rs` | Candidate: retain requirement; uniqueness gate pending | Section 88 corresponding row |
| `src/distributed_contracts/ordering_requirements.rs` | Candidate: retain requirement; uniqueness gate pending | Section 88 corresponding row |
| `src/distributed_contracts/fencing_requirements.rs` | Candidate: retain requirement; uniqueness gate pending | Section 88 corresponding row |
| `src/distributed_contracts/checkpoint_agreement.rs` | Candidate: retain requirement; uniqueness gate pending | Section 88 corresponding row |
| `src/distributed_contracts/conflicting_history.rs` | Candidate: retain requirement; uniqueness gate pending | Section 88 corresponding row |
| `src/distributed_contracts/finality_evidence.rs` | Candidate: retain requirement; uniqueness gate pending | Section 88 corresponding row |
| `src/distributed_contracts/replication/mod.rs` | Module exports only | Section 88 corresponding row |
| `src/distributed_contracts/replication/segment_contract.rs` | Candidate: retain requirement; uniqueness gate pending | Section 88 corresponding row |
| `src/distributed_contracts/replication/completeness.rs` | Candidate: retain requirement; uniqueness gate pending | Section 88 corresponding row |
| `src/distributed_contracts/replication/predecessor_binding.rs` | Candidate: retain requirement; uniqueness gate pending | Section 88 corresponding row |
| `src/distributed_contracts/replication/verification.rs` | Candidate: retain requirement; uniqueness gate pending | Section 88 corresponding row |
| `src/distributed_contracts/cross_ledger/mod.rs` | Module exports only | Section 88 corresponding row |
| `src/distributed_contracts/cross_ledger/transaction_binding.rs` | Candidate: retain requirement; uniqueness gate pending | Section 88 corresponding row |
| `src/distributed_contracts/cross_ledger/participant_reference.rs` | Candidate: retain requirement; uniqueness gate pending | Section 88 corresponding row |
| `src/distributed_contracts/cross_ledger/effect_commitment.rs` | Candidate: retain requirement; uniqueness gate pending | Section 88 corresponding row |
| `src/distributed_contracts/cross_ledger/outcome_evidence.rs` | Candidate: retain requirement; uniqueness gate pending | Section 88 corresponding row |
| `src/distributed_contracts/cross_ledger/partial_commit.rs` | Candidate: retain requirement; uniqueness gate pending | Section 88 corresponding row |
| `src/distributed_contracts/cross_ledger/verification.rs` | Candidate: retain requirement; uniqueness gate pending | Section 88 corresponding row |
| `src/offline_contracts/mod.rs` | Module exports only | Section 88 corresponding row |
| `src/offline_contracts/authority_model.rs` | Candidate: retain requirement; uniqueness gate pending | Section 88 corresponding row |
| `src/offline_contracts/local_ledger_identity.rs` | Candidate: retain requirement; uniqueness gate pending | Section 88 corresponding row |
| `src/offline_contracts/replica_identity.rs` | Candidate: retain requirement; uniqueness gate pending | Section 88 corresponding row |
| `src/offline_contracts/device_reference.rs` | Candidate: retain requirement; uniqueness gate pending | Section 88 corresponding row |
| `src/offline_contracts/delegated_authority_evidence.rs` | Candidate: retain requirement; uniqueness gate pending | Section 88 corresponding row |
| `src/offline_contracts/local_sequence.rs` | Candidate: retain requirement; uniqueness gate pending | Section 88 corresponding row |
| `src/offline_contracts/provisional_effect.rs` | Candidate: retain requirement; uniqueness gate pending | Section 88 corresponding row |
| `src/offline_contracts/authoritative_effect.rs` | Candidate: retain requirement; uniqueness gate pending | Section 88 corresponding row |
| `src/offline_contracts/origin_binding.rs` | Candidate: retain requirement; uniqueness gate pending | Section 88 corresponding row |
| `src/offline_contracts/duplicate_equivalence.rs` | Candidate: retain requirement; uniqueness gate pending | Section 88 corresponding row |
| `src/offline_contracts/conflict_classification.rs` | Candidate: retain requirement; uniqueness gate pending | Section 88 corresponding row |
| `src/offline_contracts/history_segment.rs` | Candidate: retain requirement; uniqueness gate pending | Section 88 corresponding row |
| `src/offline_contracts/reconciliation_evidence.rs` | Candidate: retain requirement; uniqueness gate pending | Section 88 corresponding row |
| `src/offline_contracts/rejection_evidence.rs` | Candidate: retain requirement; uniqueness gate pending | Section 88 corresponding row |
| `src/offline_contracts/recovery_evidence.rs` | Candidate: retain requirement; uniqueness gate pending | Section 88 corresponding row |
| `src/offline_contracts/verification.rs` | Candidate: retain requirement; uniqueness gate pending | Section 88 corresponding row |
| `src/security_contracts/mod.rs` | Module exports only | Section 88 corresponding row |
| `src/security_contracts/actor_reference.rs` | Candidate: retain requirement; uniqueness gate pending | Section 88 corresponding row |
| `src/security_contracts/authorisation_binding.rs` | Candidate: retain requirement; uniqueness gate pending | Section 88 corresponding row |
| `src/security_contracts/policy_binding.rs` | Candidate: retain requirement; uniqueness gate pending | Section 88 corresponding row |
| `src/security_contracts/approval_binding.rs` | Candidate: retain requirement; uniqueness gate pending | Section 88 corresponding row |
| `src/security_contracts/transaction_binding.rs` | Candidate: retain requirement; uniqueness gate pending | Section 88 corresponding row |
| `src/security_contracts/source_binding.rs` | Candidate: retain requirement; uniqueness gate pending | Section 88 corresponding row |
| `src/security_contracts/signature_evidence.rs` | Candidate: retain requirement; uniqueness gate pending | Section 88 corresponding row |
| `src/security_contracts/key_reference.rs` | Candidate: retain requirement; uniqueness gate pending | Section 88 corresponding row |
| `src/security_contracts/evidence_freshness.rs` | Candidate: retain requirement; uniqueness gate pending | Section 88 corresponding row |
| `src/security_contracts/scope_constraints.rs` | Candidate: retain requirement; uniqueness gate pending | Section 88 corresponding row |
| `src/security_contracts/replay_constraints.rs` | Candidate: retain requirement; uniqueness gate pending | Section 88 corresponding row |
| `src/security_contracts/disclosure_constraints.rs` | Candidate: retain requirement; uniqueness gate pending | Section 88 corresponding row |
| `src/security_contracts/integrity_requirements.rs` | Candidate: retain requirement; uniqueness gate pending | Section 88 corresponding row |
| `src/security_contracts/commit_requirements.rs` | Candidate: retain requirement; uniqueness gate pending | Section 88 corresponding row |
| `src/security_contracts/verification.rs` | Candidate: retain requirement; uniqueness gate pending | Section 88 corresponding row |
| `src/reconciliation_contracts/mod.rs` | Module exports only | Section 88 corresponding row |
| `src/reconciliation_contracts/balance_evidence.rs` | Candidate: retain requirement; uniqueness gate pending | Section 88 corresponding row |
| `src/reconciliation_contracts/movement_evidence.rs` | Candidate: retain requirement; uniqueness gate pending | Section 88 corresponding row |
| `src/reconciliation_contracts/control_total.rs` | Candidate: retain requirement; uniqueness gate pending | Section 88 corresponding row |
| `src/reconciliation_contracts/subsidiary_reference.rs` | Candidate: retain requirement; uniqueness gate pending | Section 88 corresponding row |
| `src/reconciliation_contracts/control_account_reference.rs` | Candidate: retain requirement; uniqueness gate pending | Section 88 corresponding row |
| `src/reconciliation_contracts/discrepancy.rs` | Candidate: retain requirement; uniqueness gate pending | Section 88 corresponding row |
| `src/reconciliation_contracts/matching_evidence.rs` | Candidate: retain requirement; uniqueness gate pending | Section 88 corresponding row |
| `src/reconciliation_contracts/completeness.rs` | Candidate: retain requirement; uniqueness gate pending | Section 88 corresponding row |
| `src/reconciliation_contracts/intercompany_evidence.rs` | Candidate: retain requirement; uniqueness gate pending | Section 88 corresponding row |
| `src/reconciliation_contracts/projection_evidence.rs` | Candidate: retain requirement; uniqueness gate pending | Section 88 corresponding row |
| `src/reconciliation_contracts/history_comparison.rs` | Candidate: retain requirement; uniqueness gate pending | Section 88 corresponding row |
| `src/reconciliation_contracts/verification.rs` | Candidate: retain requirement; uniqueness gate pending | Section 88 corresponding row |
| `src/recovery_contracts/mod.rs` | Module exports only | Section 88 corresponding row |
| `src/recovery_contracts/failure_classification.rs` | Candidate: retain requirement; uniqueness gate pending | Section 88 corresponding row |
| `src/recovery_contracts/recovery_boundary.rs` | Candidate: retain requirement; uniqueness gate pending | Section 88 corresponding row |
| `src/recovery_contracts/last_verified_state.rs` | Candidate: retain requirement; uniqueness gate pending | Section 88 corresponding row |
| `src/recovery_contracts/history_reconstruction.rs` | Candidate: retain requirement; uniqueness gate pending | Section 88 corresponding row |
| `src/recovery_contracts/replay_requirements.rs` | Candidate: retain requirement; uniqueness gate pending | Section 88 corresponding row |
| `src/recovery_contracts/replay_equivalence.rs` | Candidate: retain requirement; uniqueness gate pending | Section 88 corresponding row |
| `src/recovery_contracts/snapshot_verification.rs` | Candidate: retain requirement; uniqueness gate pending | Section 88 corresponding row |
| `src/recovery_contracts/backup_manifest_binding.rs` | Candidate: retain requirement; uniqueness gate pending | Section 88 corresponding row |
| `src/recovery_contracts/checkpoint_verification.rs` | Candidate: retain requirement; uniqueness gate pending | Section 88 corresponding row |
| `src/recovery_contracts/missing_history.rs` | Candidate: retain requirement; uniqueness gate pending | Section 88 corresponding row |
| `src/recovery_contracts/corrupted_history.rs` | Candidate: retain requirement; uniqueness gate pending | Section 88 corresponding row |
| `src/recovery_contracts/divergent_history.rs` | Candidate: retain requirement; uniqueness gate pending | Section 88 corresponding row |
| `src/recovery_contracts/restoration_requirements.rs` | Candidate: retain requirement; uniqueness gate pending | Section 88 corresponding row |
| `src/recovery_contracts/migration_verification.rs` | Candidate: retain requirement; uniqueness gate pending | Section 88 corresponding row |
| `src/recovery_contracts/activation_verification.rs` | Candidate: retain requirement; uniqueness gate pending | Section 88 corresponding row |
| `src/interoperability/mod.rs` | Module exports only | Section 88 corresponding row |
| `src/interoperability/contract_version.rs` | Candidate: retain requirement; uniqueness gate pending | Section 88 corresponding row |
| `src/interoperability/journal_representation.rs` | Candidate: retain requirement; uniqueness gate pending | Section 88 corresponding row |
| `src/interoperability/transaction_representation.rs` | Candidate: retain requirement; uniqueness gate pending | Section 88 corresponding row |
| `src/interoperability/portable_identity.rs` | Candidate: retain requirement; uniqueness gate pending | Section 88 corresponding row |
| `src/interoperability/financial_manifest.rs` | Candidate: retain requirement; uniqueness gate pending | Section 88 corresponding row |
| `src/interoperability/integrity_manifest.rs` | Candidate: retain requirement; uniqueness gate pending | Section 88 corresponding row |
| `src/interoperability/evidence_bundle.rs` | Candidate: retain requirement; uniqueness gate pending | Section 88 corresponding row |
| `src/interoperability/history_segment.rs` | Candidate: retain requirement; uniqueness gate pending | Section 88 corresponding row |
| `src/interoperability/import_validation.rs` | Candidate: retain requirement; uniqueness gate pending | Section 88 corresponding row |
| `src/interoperability/export_validation.rs` | Candidate: retain requirement; uniqueness gate pending | Section 88 corresponding row |
| `src/interoperability/version_negotiation.rs` | Candidate: retain requirement; uniqueness gate pending | Section 88 corresponding row |
| `src/interoperability/migration_equivalence.rs` | Candidate: retain requirement; uniqueness gate pending | Section 88 corresponding row |
| `src/interoperability/verification.rs` | Candidate: retain requirement; uniqueness gate pending | Section 88 corresponding row |
| `src/resource_management/mod.rs` | Module exports only | Section 88 corresponding row |
| `src/resource_management/budget.rs` | Candidate: retain requirement; uniqueness gate pending | Section 88 corresponding row |
| `src/resource_management/budget_context.rs` | Candidate: retain requirement; uniqueness gate pending | Section 88 corresponding row |
| `src/resource_management/consumption.rs` | Candidate: retain requirement; uniqueness gate pending | Section 88 corresponding row |
| `src/resource_management/input_cost.rs` | Candidate: retain requirement; uniqueness gate pending | Section 88 corresponding row |
| `src/resource_management/decimal_cost.rs` | Candidate: retain requirement; uniqueness gate pending | Section 88 corresponding row |
| `src/resource_management/collection_cost.rs` | Candidate: retain requirement; uniqueness gate pending | Section 88 corresponding row |
| `src/resource_management/validation_cost.rs` | Candidate: retain requirement; uniqueness gate pending | Section 88 corresponding row |
| `src/resource_management/proof_cost.rs` | Candidate: retain requirement; uniqueness gate pending | Section 88 corresponding row |
| `src/resource_management/canonicalisation_cost.rs` | Candidate: retain requirement; uniqueness gate pending | Section 88 corresponding row |
| `src/resource_management/streaming_budget.rs` | Candidate: retain requirement; uniqueness gate pending | Section 88 corresponding row |
| `src/resource_management/cancellation_contract.rs` | Candidate: retain requirement; uniqueness gate pending | Section 88 corresponding row |
| `src/resource_management/exhaustion.rs` | Candidate: retain requirement; uniqueness gate pending | Section 88 corresponding row |
| `src/resource_management/verification.rs` | Candidate: retain requirement; uniqueness gate pending | Section 88 corresponding row |
| `src/performance/mod.rs` | Module exports only | Section 88 corresponding row |
| `src/performance/incremental_validation.rs` | Candidate: retain requirement; uniqueness gate pending | Section 88 corresponding row |
| `src/performance/streaming_validation.rs` | Candidate: retain requirement; uniqueness gate pending | Section 88 corresponding row |
| `src/performance/incremental_totals.rs` | Candidate: retain requirement; uniqueness gate pending | Section 88 corresponding row |
| `src/performance/streaming_commitments.rs` | Candidate: retain requirement; uniqueness gate pending | Section 88 corresponding row |
| `src/performance/incremental_verification.rs` | Candidate: retain requirement; uniqueness gate pending | Section 88 corresponding row |
| `src/performance/reusable_context.rs` | Candidate: retain requirement; uniqueness gate pending | Section 88 corresponding row |
| `src/performance/batch_validation.rs` | Candidate: retain requirement; uniqueness gate pending | Section 88 corresponding row |
| `src/performance/allocation_strategy.rs` | Candidate: retain requirement; uniqueness gate pending | Section 88 corresponding row |
| `src/performance/deterministic_reduction.rs` | Candidate: retain requirement; uniqueness gate pending | Section 88 corresponding row |
| `src/performance/cost_estimation.rs` | Candidate: retain requirement; uniqueness gate pending | Section 88 corresponding row |
| `src/verification/mod.rs` | Module exports only | Section 88 corresponding row |
| `src/verification/request.rs` | Candidate: retain requirement; uniqueness gate pending | Section 88 corresponding row |
| `src/verification/report.rs` | Candidate: retain requirement; uniqueness gate pending | Section 88 corresponding row |
| `src/verification/completeness.rs` | Candidate: retain requirement; uniqueness gate pending | Section 88 corresponding row |
| `src/verification/assurance.rs` | Candidate: retain requirement; uniqueness gate pending | Section 88 corresponding row |
| `src/verification/invariant_verifier.rs` | Candidate: retain requirement; uniqueness gate pending | Section 88 corresponding row |
| `src/verification/journal_verifier.rs` | Candidate: retain requirement; uniqueness gate pending | Section 88 corresponding row |
| `src/verification/transaction_verifier.rs` | Candidate: retain requirement; uniqueness gate pending | Section 88 corresponding row |
| `src/verification/reversal_verifier.rs` | Candidate: retain requirement; uniqueness gate pending | Section 88 corresponding row |
| `src/verification/balance_verifier.rs` | Candidate: retain requirement; uniqueness gate pending | Section 88 corresponding row |
| `src/verification/temporal_verifier.rs` | Candidate: retain requirement; uniqueness gate pending | Section 88 corresponding row |
| `src/verification/chain_verifier.rs` | Candidate: retain requirement; uniqueness gate pending | Section 88 corresponding row |
| `src/verification/checkpoint_verifier.rs` | Candidate: retain requirement; uniqueness gate pending | Section 88 corresponding row |
| `src/verification/proof_verifier.rs` | Candidate: retain requirement; uniqueness gate pending | Section 88 corresponding row |
| `src/verification/snapshot_verifier.rs` | Candidate: retain requirement; uniqueness gate pending | Section 88 corresponding row |
| `src/verification/recovery_verifier.rs` | Candidate: retain requirement; uniqueness gate pending | Section 88 corresponding row |
| `src/verification/migration_verifier.rs` | Candidate: retain requirement; uniqueness gate pending | Section 88 corresponding row |
| `src/verification/scope_verifier.rs` | Candidate: retain requirement; uniqueness gate pending | Section 88 corresponding row |
| `src/verification/evidence_bundle_verifier.rs` | Candidate: retain requirement; uniqueness gate pending | Section 88 corresponding row |
| `src/compatibility/mod.rs` | Module exports only | Section 88 corresponding row |
| `src/compatibility/legacy_double_entry.rs` | Candidate: retain requirement; uniqueness gate pending | Section 88 corresponding row |
| `src/compatibility/legacy_journal_line.rs` | Candidate: retain requirement; uniqueness gate pending | Section 88 corresponding row |
| `src/compatibility/legacy_validation_report.rs` | Candidate: retain requirement; uniqueness gate pending | Section 88 corresponding row |
| `src/compatibility/legacy_hash_chain.rs` | Candidate: retain requirement; uniqueness gate pending | Section 88 corresponding row |
| `src/compatibility/legacy_reversal.rs` | Candidate: retain requirement; uniqueness gate pending | Section 88 corresponding row |
| `src/compatibility/legacy_analytics.rs` | Candidate: retain requirement; uniqueness gate pending | Section 88 corresponding row |
| `src/compatibility/amount_conversion.rs` | Candidate: retain requirement; uniqueness gate pending | Section 88 corresponding row |
| `src/compatibility/response_compatibility.rs` | Candidate: retain requirement; uniqueness gate pending | Section 88 corresponding row |
| `src/compatibility/historical_formats.rs` | Candidate: retain requirement; uniqueness gate pending | Section 88 corresponding row |
| `src/compatibility/version_negotiation.rs` | Candidate: retain requirement; uniqueness gate pending | Section 88 corresponding row |
| `src/compatibility/deprecation.rs` | Candidate: retain requirement; uniqueness gate pending | Section 88 corresponding row |
| `src/compatibility/migration_requirements.rs` | Candidate: retain requirement; uniqueness gate pending | Section 88 corresponding row |
| `src/compatibility/verification.rs` | Candidate: retain requirement; uniqueness gate pending | Section 88 corresponding row |
| `src/diagnostics/mod.rs` | Module exports only | Section 88 corresponding row |
| `src/diagnostics/error_codes.rs` | Candidate: retain requirement; uniqueness gate pending | Section 88 corresponding row |
| `src/diagnostics/severity.rs` | Candidate: retain requirement; uniqueness gate pending | Section 88 corresponding row |
| `src/diagnostics/invariant_reference.rs` | Candidate: retain requirement; uniqueness gate pending | Section 88 corresponding row |
| `src/diagnostics/validation_context.rs` | Candidate: retain requirement; uniqueness gate pending | Section 88 corresponding row |
| `src/diagnostics/redaction.rs` | Candidate: retain requirement; uniqueness gate pending | Section 88 corresponding row |
| `src/diagnostics/machine_readable.rs` | Candidate: retain requirement; uniqueness gate pending | Section 88 corresponding row |
| `src/diagnostics/remediation.rs` | Candidate: retain requirement; uniqueness gate pending | Section 88 corresponding row |
| `src/diagnostics/verification_summary.rs` | Candidate: retain requirement; uniqueness gate pending | Section 88 corresponding row |
| `src/diagnostics/resource_diagnostics.rs` | Candidate: retain requirement; uniqueness gate pending | Section 88 corresponding row |
| `src/diagnostics/performance_evidence.rs` | Candidate: retain requirement; uniqueness gate pending | Section 88 corresponding row |
| `.gitignore` | Existing baseline; preserve or migrate only under approved policy | Sections 2, 5, 6, 35 |
| `Cargo.toml` | Existing baseline; preserve or migrate only under approved policy | Sections 2, 5, 6, 35 |
| `Cargo.lock` | Existing baseline; preserve or migrate only under approved policy | Sections 2, 5, 6, 35 |
| `LEDGER-DESIGN.md` | Existing baseline; preserve or migrate only under approved policy | Sections 2, 5, 6, 35 |
| `src/lib.rs` | Existing baseline; preserve or migrate only under approved policy | Sections 2, 5, 6, 35 |
| `src/analytics.rs` | Existing baseline; preserve or migrate only under approved policy | Sections 2, 5, 6, 35 |
| `src/double_entry.rs` | Existing baseline; preserve or migrate only under approved policy | Sections 2, 5, 6, 35 |
| `src/hash_chain.rs` | Existing baseline; preserve or migrate only under approved policy | Sections 2, 5, 6, 35 |
| `src/reversal.rs` | Existing baseline; preserve or migrate only under approved policy | Sections 2, 5, 6, 35 |
| `tests/foundation.rs` | Required verification target | Section 38 |
| `tests/exact_money.rs` | Required verification target | Section 38 |
| `tests/double_entry.rs` | Required verification target | Section 38 |
| `tests/compound_journals.rs` | Required verification target | Section 38 |
| `tests/journal_integrity.rs` | Required verification target | Section 38 |
| `tests/posting_contracts.rs` | Required verification target | Section 38 |
| `tests/transaction_identity.rs` | Required verification target | Section 38 |
| `tests/idempotency.rs` | Required verification target | Section 38 |
| `tests/currency_integrity.rs` | Required verification target | Section 38 |
| `tests/allocation_conservation.rs` | Required verification target | Section 38 |
| `tests/dimensions.rs` | Required verification target | Section 38 |
| `tests/accounting_constraints.rs` | Required verification target | Section 38 |
| `tests/period_constraints.rs` | Required verification target | Section 38 |
| `tests/balance_integrity.rs` | Required verification target | Section 38 |
| `tests/exact_reversals.rs` | Required verification target | Section 38 |
| `tests/adjustments.rs` | Required verification target | Section 38 |
| `tests/canonicalisation.rs` | Required verification target | Section 38 |
| `tests/hash_chains.rs` | Required verification target | Section 38 |
| `tests/merkle_proofs.rs` | Required verification target | Section 38 |
| `tests/checkpoints.rs` | Required verification target | Section 38 |
| `tests/temporal_integrity.rs` | Required verification target | Section 38 |
| `tests/concurrency_contracts.rs` | Required verification target | Section 38 |
| `tests/persistence_contracts.rs` | Required verification target | Section 38 |
| `tests/distributed_contracts.rs` | Required verification target | Section 38 |
| `tests/offline_contracts.rs` | Required verification target | Section 38 |
| `tests/security_contracts.rs` | Required verification target | Section 38 |
| `tests/reconciliation_contracts.rs` | Required verification target | Section 38 |
| `tests/recovery_contracts.rs` | Required verification target | Section 38 |
| `tests/interoperability.rs` | Required verification target | Section 38 |
| `tests/resource_exhaustion.rs` | Required verification target | Section 38 |
| `tests/deterministic_execution.rs` | Required verification target | Section 38 |
| `tests/compatibility.rs` | Required verification target | Section 38 |
| `tests/property_tests.rs` | Required verification target | Section 38 |
| `tests/regression_tests.rs` | Required verification target | Section 38 |
| `benches/exact_validation.rs` | Required verification target | Section 39 |
| `benches/compound_journals.rs` | Required verification target | Section 39 |
| `benches/large_amounts.rs` | Required verification target | Section 39 |
| `benches/reversal_matching.rs` | Required verification target | Section 39 |
| `benches/canonicalisation.rs` | Required verification target | Section 39 |
| `benches/hash_chain.rs` | Required verification target | Section 39 |
| `benches/merkle_construction.rs` | Required verification target | Section 39 |
| `benches/proof_verification.rs` | Required verification target | Section 39 |
| `benches/streaming_history.rs` | Required verification target | Section 39 |
| `benches/batch_validation.rs` | Required verification target | Section 39 |
| `benches/resource_consumption.rs` | Required verification target | Section 39 |
| `examples/validate_journal.rs` | Required verification target | Section 40 |
| `examples/validate_compound_journal.rs` | Required verification target | Section 40 |
| `examples/verify_exact_reversal.rs` | Required verification target | Section 40 |
| `examples/verify_journal_history.rs` | Required verification target | Section 40 |
| `examples/verify_checkpoint.rs` | Required verification target | Section 40 |
| `examples/verify_financial_snapshot.rs` | Required verification target | Section 40 |
| `examples/verify_portable_evidence.rs` | Required verification target | Section 40 |
| `tests/support/mod.rs` | Shared test support only | Section 38.1 |
| `tests/support/fixtures.rs` | Shared test support only | Section 38.1 |
| `tests/support/journals.rs` | Shared test support only | Section 38.1 |
| `tests/support/amounts.rs` | Shared test support only | Section 38.1 |
| `tests/support/policies.rs` | Shared test support only | Section 38.1 |
| `tests/support/snapshots.rs` | Shared test support only | Section 38.1 |
| `tests/support/histories.rs` | Shared test support only | Section 38.1 |
| `tests/support/checkpoints.rs` | Shared test support only | Section 38.1 |
| `tests/support/generators.rs` | Shared test support only | Section 38.1 |
| `tests/support/assertions.rs` | Shared test support only | Section 38.1 |

### 88.2 Individually named supporting documentation

The following sixteen proposed Markdown files instantiate every supporting documentation directory in section 68.1. They are required design deliverables, not empty placeholders. Each shall contain purpose, scope, normative references, definitions, assumptions, detailed requirements, exclusions, examples or counterexamples, traceability, acceptance evidence and revision history. The sections cited below are content sources; the master register supplies applicable OVL references. Do not copy unrelated crate policy or claim evidence that does not exist. LEDGER-DESIGN.md remains the architectural authority.

| Exact path | Design sections | Required content and acceptance focus |
|---|---|---|
| `specifications/formal/FORMAL-MODEL.md` | 51–59, 69 | Define typed states, transition relation, assumptions, safety/liveness separation, refinement and bounded-model limitations. |
| `specifications/formal/FINANCIAL-SEMANTICS.md` | 7–20, 71–78 | Define exact movements, scope, effects, policy evidence, temporal meaning and correction semantics; reference canonical predicates. |
| `specifications/invariants/INVARIANT-CATALOGUE.md` | 9, 37, 52 | Index every LC and F invariant with quantified predicate, domain, refusal outcome and test reference; preserve original identifiers. |
| `specifications/state_transitions/STATE-TRANSITIONS.md` | 11–13, 53, 58 | Define draft, validated, committed, rejected, uncertain and correction transitions, preconditions and forbidden transitions; distinguish durable execution. |
| `specifications/protocols/COMMITMENT-PROTOCOL.md` | 21–28, 59–65, 83 | Specify versioned financial bytes, operation fingerprint, predecessor, receipts, finality and authority evidence; no transport or consensus implementation. |
| `specifications/mathematical_models/MATHEMATICAL-FOUNDATIONS.md` | 14–20, 51, 59 | Specify exact decimal conservation, signed movements, multiplicity, allocation residuals and currency constraints using Common Money. |
| `specifications/proof_obligations/PROOF-OBLIGATIONS.md` | 54, 66–70 | List theorem assumptions, refinement obligations, proof status, counterexamples and evidence; no claim of executed proof. |
| `assurance/threat_models/THREAT-MODEL.md` | 28, 55, 60, 77 | Model financial evidence substitution, replay, compromised anchors, cross-scope effects and malicious history; refer security policy to its owner. |
| `assurance/failure_models/FAILURE-MODEL.md` | 24–30, 55–58, 67 | Specify crash, partition, corruption, exhaustion, uncertain commit and recovery outcomes; distinguish pure verification from physical guarantees. |
| `assurance/safety_cases/FINANCIAL-SAFETY-CASE.md` | 69–70 | Record claims, arguments, evidence, assumptions, residual risks and reviewer; unproven claims remain open. |
| `assurance/traceability/REQUIREMENT-TRACEABILITY.md` | 43, 68, 87–89 | Map every original requirement, LC/F and all 300 OVL dispositions to canonical file, owner, test and evidence; external ownership preserved. |
| `assurance/qualification/QUALIFICATION-CRITERIA.md` | 38, 47, 70 | Define all qualification gates, evidence schema, refusal criteria, optional scope and approval; never infer D4 from document completion. |
| `conformance/contracts/CONFORMANCE-CONTRACT.md` | 34, 38, 66 | Define shared exact vectors, expected outcomes, independent oracle rules and deterministic equivalence; no competing production validator. |
| `conformance/backend_requirements/BACKEND-REQUIREMENTS.md` | 24–25, 38, 83 | Specify atomic effects, uniqueness, isolation, durability and uncertain outcome contracts; Database owns executable backend tests. |
| `conformance/portable_verification/PORTABLE-VERIFICATION.md` | 31, 34, 64–66 | Define evidence bundle scope, trust anchors, completeness, historical versions and independent offline verification. |
| `conformance/compatibility/COMPATIBILITY-CONTRACT.md` | 35, 41, 65 | Specify legacy facades, historical formats, approved migration, six-decimal interchange and consumer compatibility gates. |

### 88.3 Vector inventory

Proposed versioned JSON manifests and vector files (not generated fixtures yet). Every set must include valid, invalid, incomplete and unsupported cases where applicable, exact decimal strings, version, expected result and digest binding. Preserve historical bytes; do not regenerate expected outcomes from the implementation under test alone.

| Path | Required coverage |
|---|---|
| `test_vectors/manifest.json` | Index all sets, versions, digests and invariant references |
| `test_vectors/monetary/vectors.json` | Exact magnitude, scale, currency and conservation |
| `test_vectors/historical/vectors.json` | Legacy commitments, currency revisions and receipts |
| `test_vectors/canonicalisation/vectors.json` | Canonical bytes, ordering and digest |
| `test_vectors/concurrency/vectors.json` | Stale context, uniqueness and atomic groups |
| `test_vectors/distributed/vectors.json` | Partial finality and authority epochs |
| `test_vectors/adversarial/vectors.json` | Malformed input, replay and resource refusal |
| `test_vectors/recovery/vectors.json` | Missing history, checkpoints and replay equivalence |

### 88.4 Inventory qualification

This pass names documentation and vector files and indexes existing source and verification candidates. The original 41 alias dispositions remain controlling, including section 79 candidates not present in the 567-row register. Directory-only alias destinations for proof obligations and independent conformance resolve to the named Markdown documents above. No responsibility is deleted. The next pass must reconcile each candidate against the frozen OVL evidence and assign exact requirement and acceptance mappings; where evidence is insufficient retain a blocked status. This is not a frozen production file count or completed per-file implementation contract. No supporting file is created in this design-only archive.


### 88.5 Detailed file contracts — foundation, model, invariants and validation

This batch refines the existing rows, not a new file list. Group-level LC and OVL references are candidate trace links, not proof that every identifier applies to every file. Each row inherits the original responsibility and section 87 alias disposition. Dependencies are limited to Common and canonical internal kernel interfaces; no database, domain, network, ambient clock or authority lookup. Consumers are internal validation and approved public facades, not direct external access to private constructors. Existing exact validators must be reused. No candidate is approved for physical creation until its distinct purpose is demonstrated.

#### foundation — design section 7

Candidate trace: LC-008, LC-009, LC-020, LC-044; OVL-082, OVL-086.

| Path under src/ | Required behaviour and acceptance | Exclusion / dependency boundary |
|---|---|---|
| `foundation/mod.rs` | Controlled exports; private construction of validated evidence. Compile approved exports; private constructors remain inaccessible; no predicate body. | Only canonical child modules; no duplicate implementation. |
| `foundation/types.rs` | Ledger-specific vocabulary; reuse Common primitives. Demonstrate identical results to canonical owner for valid, invalid and incomplete inputs; no independent decision. | Canonical destination per section 87; no second algorithm. |
| `foundation/identifiers.rs` | Typed ledger identities wrapping Common identifiers; reject invalid scope bindings. Test valid binding, missing evidence, wrong scope or version and substituted evidence where applicable; never infer trust from presence. | Supplied typed evidence only; external owner establishes authenticity and authority. |
| `foundation/scope.rs` | Book and organisation binding; no membership lookup. Test valid binding, missing evidence, wrong scope or version and substituted evidence where applicable; never infer trust from presence. | Supplied typed evidence only; external owner establishes authenticity and authority. |
| `foundation/versions.rs` | Explicit supported contract and integrity versions; refuse unknown versions. Test valid binding, missing evidence, wrong scope or version and substituted evidence where applicable; never infer trust from presence. | Supplied typed evidence only; external owner establishes authenticity and authority. |
| `foundation/capabilities.rs` | Describe supported verification profiles, not commercial entitlements. Test valid and invalid cases for the stated responsibility, deterministic repeat execution and explicit incomplete/unsupported outcome where applicable. | Reuse canonical types and predicates; distinct responsibility gate remains open. |
| `foundation/errors.rs` | Single typed financial error taxonomy; distinguish invalid, conflict, incomplete, unsupported and exhausted. Test valid and invalid cases for the stated responsibility, deterministic repeat execution and explicit incomplete/unsupported outcome where applicable. | Reuse canonical types and predicates; distinct responsibility gate remains open. |
| `foundation/results.rs` | Exact validation and verification outcomes; no float totals or false success. Test valid and invalid cases for the stated responsibility, deterministic repeat execution and explicit incomplete/unsupported outcome where applicable. | Reuse canonical types and predicates; distinct responsibility gate remains open. |
| `foundation/evidence.rs` | Typed references and bindings; references alone do not establish trust. Test valid binding, missing evidence, wrong scope or version and substituted evidence where applicable; never infer trust from presence. | Supplied typed evidence only; external owner establishes authenticity and authority. |
| `foundation/limits.rs` | Re-export resource_management budget contract; no second budget implementation. Demonstrate identical results to canonical owner for valid, invalid and incomplete inputs; no independent decision. | Canonical destination per section 87; no second algorithm. |
| `foundation/contracts.rs` | Shared kernel contract vocabulary; no database or runtime dependencies. Test valid binding, missing evidence, wrong scope or version and substituted evidence where applicable; never infer trust from presence. | Supplied typed evidence only; external owner establishes authenticity and authority. |

#### model — design section 8

Candidate trace: LC-009, LC-010, LC-011, LC-034; OVL-083, OVL-186.

| Path under src/ | Required behaviour and acceptance | Exclusion / dependency boundary |
|---|---|---|
| `model/mod.rs` | Controlled model exports. Compile approved exports; private constructors remain inaccessible; no predicate body. | Only canonical child modules; no duplicate implementation. |
| `model/account_reference.rs` | Stable account identity; reject absent or wrong-scope reference. Test valid binding, missing evidence, wrong scope or version and substituted evidence where applicable; never infer trust from presence. | Supplied typed evidence only; external owner establishes authenticity and authority. |
| `model/book_reference.rs` | Stable Book identity; no Book lifecycle. Test valid and invalid cases for the stated responsibility, deterministic repeat execution and explicit incomplete/unsupported outcome where applicable. | Reuse canonical types and predicates; distinct responsibility gate remains open. |
| `model/organisation_reference.rs` | Optional organisation binding consistent with authoritative tenancy evidence. Test valid binding, missing evidence, wrong scope or version and substituted evidence where applicable; never infer trust from presence. | Supplied typed evidence only; external owner establishes authenticity and authority. |
| `model/journal_reference.rs` | Stable journal identity. Test valid and invalid cases for the stated responsibility, deterministic repeat execution and explicit incomplete/unsupported outcome where applicable. | Reuse canonical types and predicates; distinct responsibility gate remains open. |
| `model/transaction_reference.rs` | Operation reference using transaction identity contract. Test valid binding, missing evidence, wrong scope or version and substituted evidence where applicable; never infer trust from presence. | Supplied typed evidence only; external owner establishes authenticity and authority. |
| `model/source_reference.rs` | Originating event/document reference; no document storage. Test valid binding, missing evidence, wrong scope or version and substituted evidence where applicable; never infer trust from presence. | Supplied typed evidence only; external owner establishes authenticity and authority. |
| `model/entry.rs` | Single authoritative financial entry representation. Test valid and invalid cases for the stated responsibility, deterministic repeat execution and explicit incomplete/unsupported outcome where applicable. | Reuse canonical types and predicates; distinct responsibility gate remains open. |
| `model/line.rs` | Single authoritative line representation with identity, account, movement and dimensions. Test valid and invalid cases for the stated responsibility, deterministic repeat execution and explicit incomplete/unsupported outcome where applicable. | Reuse canonical types and predicates; distinct responsibility gate remains open. |
| `model/movement.rs` | Exact Money and side binding; use direction.rs. Test valid binding, missing evidence, wrong scope or version and substituted evidence where applicable; never infer trust from presence. | Supplied typed evidence only; external owner establishes authenticity and authority. |
| `model/direction.rs` | Debit/credit vocabulary; no negative conventional movements. Test valid and invalid cases for the stated responsibility, deterministic repeat execution and explicit incomplete/unsupported outcome where applicable. | Reuse canonical types and predicates; distinct responsibility gate remains open. |
| `model/amount.rs` | Common Money re-export or validated binding, never another decimal engine. Demonstrate identical results to canonical owner for valid, invalid and incomplete inputs; no independent decision. | Canonical destination per section 87; no second algorithm. |
| `model/quantity.rs` | Optional exact quantity and versioned unit reference; no unit conversion engine. Test valid binding, missing evidence, wrong scope or version and substituted evidence where applicable; never infer trust from presence. | Supplied typed evidence only; external owner establishes authenticity and authority. |
| `model/provenance.rs` | Source and policy evidence associations. Test valid binding, missing evidence, wrong scope or version and substituted evidence where applicable; never infer trust from presence. | Supplied typed evidence only; external owner establishes authenticity and authority. |
| `model/metadata.rs` | Versioned metadata with explicit committed versus noncommitted fields. Test valid and invalid cases for the stated responsibility, deterministic repeat execution and explicit incomplete/unsupported outcome where applicable. | Reuse canonical types and predicates; distinct responsibility gate remains open. |
| `model/revision.rs` | Contract revision references, never mutable posted revisions. Test valid binding, missing evidence, wrong scope or version and substituted evidence where applicable; never infer trust from presence. | Supplied typed evidence only; external owner establishes authenticity and authority. |
| `model/immutable_record.rs` | Committed record wrapper with private construction and commitment evidence. Test valid binding, missing evidence, wrong scope or version and substituted evidence where applicable; never infer trust from presence. | Supplied typed evidence only; external owner establishes authenticity and authority. |

#### invariants — design section 9

Candidate trace: LC-001, LC-005–008, LC-010, LC-018, LC-044; OVL-082, OVL-124.

| Path under src/ | Required behaviour and acceptance | Exclusion / dependency boundary |
|---|---|---|
| `invariants/mod.rs` | Export predicates. Compile approved exports; private constructors remain inaccessible; no predicate body. | Only canonical child modules; no duplicate implementation. |
| `invariants/catalogue.rs` | Stable LC identifiers (retain LC-001–050). Test valid and invalid cases for the stated responsibility, deterministic repeat execution and explicit incomplete/unsupported outcome where applicable. | Reuse canonical types and predicates; distinct responsibility gate remains open. |
| `invariants/invariant_id.rs` | Typed invariant identifier. Test valid and invalid cases for the stated responsibility, deterministic repeat execution and explicit incomplete/unsupported outcome where applicable. | Reuse canonical types and predicates; distinct responsibility gate remains open. |
| `invariants/evaluation.rs` | Predicate result vocabulary. Test valid and invalid cases for the stated responsibility, deterministic repeat execution and explicit incomplete/unsupported outcome where applicable. | Reuse canonical types and predicates; distinct responsibility gate remains open. |
| `invariants/violations.rs` | Structured violation evidence. Test valid binding, missing evidence, wrong scope or version and substituted evidence where applicable; never infer trust from presence. | Supplied typed evidence only; external owner establishes authenticity and authority. |
| `invariants/composition.rs` | Deterministic composition, not a second validation engine. Test valid and invalid cases for the stated responsibility, deterministic repeat execution and explicit incomplete/unsupported outcome where applicable. | Reuse canonical types and predicates; distinct responsibility gate remains open. |
| `invariants/double_entry/mod.rs` | Expose exact double-entry predicates. Compile approved exports; private constructors remain inaccessible; no predicate body. | Only canonical child modules; no duplicate implementation. |
| `invariants/double_entry/balance.rs` | Compare exact totals for equality, no tolerance. Test valid and invalid cases for the stated responsibility, deterministic repeat execution and explicit incomplete/unsupported outcome where applicable. | Reuse canonical types and predicates; distinct responsibility gate remains open. |
| `invariants/double_entry/line_structure.rs` | Exactly one positive side per conventional monetary line. Test valid and invalid cases for the stated responsibility, deterministic repeat execution and explicit incomplete/unsupported outcome where applicable. | Reuse canonical types and predicates; distinct responsibility gate remains open. |
| `invariants/double_entry/minimum_structure.rs` | At least two monetary lines, an accounting invariant rather than capacity limit. Test valid and invalid cases for the stated responsibility, deterministic repeat execution and explicit incomplete/unsupported outcome where applicable. | Reuse canonical types and predicates; distinct responsibility gate remains open. |
| `invariants/double_entry/non_negative.rs` | Reject negative debit or credit. Test valid and invalid cases for the stated responsibility, deterministic repeat execution and explicit incomplete/unsupported outcome where applicable. | Reuse canonical types and predicates; distinct responsibility gate remains open. |
| `invariants/double_entry/exact_totals.rs` | Delegate to monetary/exact_totals.rs. Demonstrate identical results to canonical owner for valid, invalid and incomplete inputs; no independent decision. | Canonical destination per section 87; no second algorithm. |
| `invariants/double_entry/compound_entries.rs` | Apply the same predicates to arbitrary compound entries. Test valid and invalid cases for the stated responsibility, deterministic repeat execution and explicit incomplete/unsupported outcome where applicable. | Reuse canonical types and predicates; distinct responsibility gate remains open. |
| `invariants/identity/mod.rs` | Export identity predicates. Compile approved exports; private constructors remain inaccessible; no predicate body. | Only canonical child modules; no duplicate implementation. |
| `invariants/identity/journal_identity.rs` | Validate journal identity and supplied uniqueness evidence. Test valid binding, missing evidence, wrong scope or version and substituted evidence where applicable; never infer trust from presence. | Supplied typed evidence only; external owner establishes authenticity and authority. |
| `invariants/identity/transaction_identity.rs` | Delegate operation identity semantics to transaction/. Demonstrate identical results to canonical owner for valid, invalid and incomplete inputs; no independent decision. | Canonical destination per section 87; no second algorithm. |
| `invariants/identity/line_identity.rs` | Detect duplicate line identities. Test valid and invalid cases for the stated responsibility, deterministic repeat execution and explicit incomplete/unsupported outcome where applicable. | Reuse canonical types and predicates; distinct responsibility gate remains open. |
| `invariants/identity/source_identity.rs` | Validate source bindings under the applicable profile; do not assume one source means one journal. Test valid binding, missing evidence, wrong scope or version and substituted evidence where applicable; never infer trust from presence. | Supplied typed evidence only; external owner establishes authenticity and authority. |
| `invariants/scope/mod.rs` | Export scope checks. Compile approved exports; private constructors remain inaccessible; no predicate body. | Only canonical child modules; no duplicate implementation. |
| `invariants/scope/book.rs` | Enforce Book binding. Test valid binding, missing evidence, wrong scope or version and substituted evidence where applicable; never infer trust from presence. | Supplied typed evidence only; external owner establishes authenticity and authority. |
| `invariants/scope/organisation.rs` | Enforce organisation binding. Test valid binding, missing evidence, wrong scope or version and substituted evidence where applicable; never infer trust from presence. | Supplied typed evidence only; external owner establishes authenticity and authority. |
| `invariants/scope/account.rs` | Validate account scope evidence. Test valid binding, missing evidence, wrong scope or version and substituted evidence where applicable; never infer trust from presence. | Supplied typed evidence only; external owner establishes authenticity and authority. |
| `invariants/scope/cross_scope.rs` | Reject cross-scope postings absent approved coordination contract. Test valid binding, missing evidence, wrong scope or version and substituted evidence where applicable; never infer trust from presence. | Supplied typed evidence only; external owner establishes authenticity and authority. |
| `invariants/history/mod.rs` | Export history predicates. Compile approved exports; private constructors remain inaccessible; no predicate body. | Only canonical child modules; no duplicate implementation. |
| `invariants/history/immutability.rs` | Reject destructive committed-record changes. Test valid and invalid cases for the stated responsibility, deterministic repeat execution and explicit incomplete/unsupported outcome where applicable. | Reuse canonical types and predicates; distinct responsibility gate remains open. |
| `invariants/history/continuity.rs` | Delegate chain continuity to integrity/. Demonstrate identical results to canonical owner for valid, invalid and incomplete inputs; no independent decision. | Canonical destination per section 87; no second algorithm. |
| `invariants/history/uniqueness.rs` | Define uniqueness requirements; Database enforces atomically. Test valid and invalid cases for the stated responsibility, deterministic repeat execution and explicit incomplete/unsupported outcome where applicable. | Reuse canonical types and predicates; distinct responsibility gate remains open. |
| `invariants/history/correction_linkage.rs` | Delegate correction matching to corrections/. Demonstrate identical results to canonical owner for valid, invalid and incomplete inputs; no independent decision. | Canonical destination per section 87; no second algorithm. |
| `invariants/history/historical_consistency.rs` | Verify versioned historical meaning. Test valid and invalid cases for the stated responsibility, deterministic repeat execution and explicit incomplete/unsupported outcome where applicable. | Reuse canonical types and predicates; distinct responsibility gate remains open. |
| `invariants/conservation/mod.rs` | Export conservation checks. Compile approved exports; private constructors remain inaccessible; no predicate body. | Only canonical child modules; no duplicate implementation. |
| `invariants/conservation/monetary.rs` | Delegate to monetary/conservation.rs. Demonstrate identical results to canonical owner for valid, invalid and incomplete inputs; no independent decision. | Canonical destination per section 87; no second algorithm. |
| `invariants/conservation/currency.rs` | Delegate denomination checks to currency/. Demonstrate identical results to canonical owner for valid, invalid and incomplete inputs; no independent decision. | Canonical destination per section 87; no second algorithm. |
| `invariants/conservation/quantity.rs` | Check supplied like-unit conservation where applicable; no conversion engine. Test valid binding, missing evidence, wrong scope or version and substituted evidence where applicable; never infer trust from presence. | Supplied typed evidence only; external owner establishes authenticity and authority. |
| `invariants/conservation/batch.rs` | Check declared batch conservation without hiding an invalid individual journal. Test valid and invalid cases for the stated responsibility, deterministic repeat execution and explicit incomplete/unsupported outcome where applicable. | Reuse canonical types and predicates; distinct responsibility gate remains open. |

#### validation — design section 10

Candidate trace: LC-008, LC-019–021, LC-044; OVL-082, OVL-124, OVL-214.

| Path under src/ | Required behaviour and acceptance | Exclusion / dependency boundary |
|---|---|---|
| `validation/mod.rs` | Public validation boundary. Compile approved exports; private constructors remain inaccessible; no predicate body. | Only canonical child modules; no duplicate implementation. |
| `validation/request.rs` | Typed input intent and profile. Test valid and invalid cases for the stated responsibility, deterministic repeat execution and explicit incomplete/unsupported outcome where applicable. | Reuse canonical types and predicates; distinct responsibility gate remains open. |
| `validation/report.rs` | Exact totals and stable violations. Test valid and invalid cases for the stated responsibility, deterministic repeat execution and explicit incomplete/unsupported outcome where applicable. | Reuse canonical types and predicates; distinct responsibility gate remains open. |
| `validation/context.rs` | Explicit authoritative snapshots and resource budget. Test valid and invalid cases for the stated responsibility, deterministic repeat execution and explicit incomplete/unsupported outcome where applicable. | Reuse canonical types and predicates; distinct responsibility gate remains open. |
| `validation/engine.rs` | Single orchestration of invariant predicates. Test valid and invalid cases for the stated responsibility, deterministic repeat execution and explicit incomplete/unsupported outcome where applicable. | Reuse canonical types and predicates; distinct responsibility gate remains open. |
| `validation/composition.rs` | Ordered check plan; reuse invariants/composition.rs. Demonstrate identical results to canonical owner for valid, invalid and incomplete inputs; no independent decision. | Canonical destination per section 87; no second algorithm. |
| `validation/completeness.rs` | Identify missing required evidence. Test valid binding, missing evidence, wrong scope or version and substituted evidence where applicable; never infer trust from presence. | Supplied typed evidence only; external owner establishes authenticity and authority. |
| `validation/determinism.rs` | Establish deterministic check ordering; no ambient time or randomness. Test valid and invalid cases for the stated responsibility, deterministic repeat execution and explicit incomplete/unsupported outcome where applicable. | Reuse canonical types and predicates; distinct responsibility gate remains open. |
| `validation/structural/mod.rs` | Structural checks. Compile approved exports; private constructors remain inaccessible; no predicate body. | Only canonical child modules; no duplicate implementation. |
| `validation/structural/journal.rs` | Validate entry structure using invariant predicates. Test valid and invalid cases for the stated responsibility, deterministic repeat execution and explicit incomplete/unsupported outcome where applicable. | Reuse canonical types and predicates; distinct responsibility gate remains open. |
| `validation/structural/lines.rs` | Delegate line checks. Demonstrate identical results to canonical owner for valid, invalid and incomplete inputs; no independent decision. | Canonical destination per section 87; no second algorithm. |
| `validation/structural/identifiers.rs` | Delegate identity checks. Demonstrate identical results to canonical owner for valid, invalid and incomplete inputs; no independent decision. | Canonical destination per section 87; no second algorithm. |
| `validation/structural/references.rs` | Validate required reference presence and binding. Test valid binding, missing evidence, wrong scope or version and substituted evidence where applicable; never infer trust from presence. | Supplied typed evidence only; external owner establishes authenticity and authority. |
| `validation/structural/metadata.rs` | Validate profile-specific metadata. Test valid and invalid cases for the stated responsibility, deterministic repeat execution and explicit incomplete/unsupported outcome where applicable. | Reuse canonical types and predicates; distinct responsibility gate remains open. |
| `validation/financial/mod.rs` | Financial check composition. Compile approved exports; private constructors remain inaccessible; no predicate body. | Only canonical child modules; no duplicate implementation. |
| `validation/financial/double_entry.rs` | Invoke single exact validator. Demonstrate identical results to canonical owner for valid, invalid and incomplete inputs; no independent decision. | Canonical destination per section 87; no second algorithm. |
| `validation/financial/amounts.rs` | Invoke monetary checks. Demonstrate identical results to canonical owner for valid, invalid and incomplete inputs; no independent decision. | Canonical destination per section 87; no second algorithm. |
| `validation/financial/currencies.rs` | Invoke currency checks. Demonstrate identical results to canonical owner for valid, invalid and incomplete inputs; no independent decision. | Canonical destination per section 87; no second algorithm. |
| `validation/financial/dimensions.rs` | Invoke dimension checks. Demonstrate identical results to canonical owner for valid, invalid and incomplete inputs; no independent decision. | Canonical destination per section 87; no second algorithm. |
| `validation/financial/periods.rs` | Invoke period evidence checks. Demonstrate identical results to canonical owner for valid, invalid and incomplete inputs; no independent decision. | Canonical destination per section 87; no second algorithm. |
| `validation/financial/conservation.rs` | Invoke conservation checks. Demonstrate identical results to canonical owner for valid, invalid and incomplete inputs; no independent decision. | Canonical destination per section 87; no second algorithm. |
| `validation/contextual/mod.rs` | Context evidence checks. Compile approved exports; private constructors remain inaccessible; no predicate body. | Only canonical child modules; no duplicate implementation. |
| `validation/contextual/account_snapshot.rs` | Bind authoritative account state/version. Test valid and invalid cases for the stated responsibility, deterministic repeat execution and explicit incomplete/unsupported outcome where applicable. | Reuse canonical types and predicates; distinct responsibility gate remains open. |
| `validation/contextual/policy_snapshot.rs` | Bind policy revision. Test valid and invalid cases for the stated responsibility, deterministic repeat execution and explicit incomplete/unsupported outcome where applicable. | Reuse canonical types and predicates; distinct responsibility gate remains open. |
| `validation/contextual/period_snapshot.rs` | Bind period state/version. Test valid and invalid cases for the stated responsibility, deterministic repeat execution and explicit incomplete/unsupported outcome where applicable. | Reuse canonical types and predicates; distinct responsibility gate remains open. |
| `validation/contextual/book_snapshot.rs` | Bind Book scope and version. Test valid and invalid cases for the stated responsibility, deterministic repeat execution and explicit incomplete/unsupported outcome where applicable. | Reuse canonical types and predicates; distinct responsibility gate remains open. |
| `validation/contextual/history_snapshot.rs` | Bind ledger head and history version. Test valid and invalid cases for the stated responsibility, deterministic repeat execution and explicit incomplete/unsupported outcome where applicable. | Reuse canonical types and predicates; distinct responsibility gate remains open. |
| `validation/batch/mod.rs` | Batch validation composition. Compile approved exports; private constructors remain inaccessible; no predicate body. | Only canonical child modules; no duplicate implementation. |
| `validation/batch/entries.rs` | Validate every entry individually. Test valid and invalid cases for the stated responsibility, deterministic repeat execution and explicit incomplete/unsupported outcome where applicable. | Reuse canonical types and predicates; distinct responsibility gate remains open. |
| `validation/batch/dependencies.rs` | Check declared dependency consistency. Test valid and invalid cases for the stated responsibility, deterministic repeat execution and explicit incomplete/unsupported outcome where applicable. | Reuse canonical types and predicates; distinct responsibility gate remains open. |
| `validation/batch/completeness.rs` | Refuse incomplete required effect sets. Test valid and invalid cases for the stated responsibility, deterministic repeat execution and explicit incomplete/unsupported outcome where applicable. | Reuse canonical types and predicates; distinct responsibility gate remains open. |
| `validation/batch/atomic_effects.rs` | Bind complete atomic group requirements. Test valid and invalid cases for the stated responsibility, deterministic repeat execution and explicit incomplete/unsupported outcome where applicable. | Reuse canonical types and predicates; distinct responsibility gate remains open. |

These acceptance obligations are proposed tests, not executed evidence. Remaining module families and non-source files require the same detailed review; the frozen master does not establish current consumer reachability.


### 88.6 Detailed file contracts — journal, posting, transaction, monetary, currency and dimensions

These refinements inherit section 88 and all section 87 alias dispositions. They do not authorize physical creation of aliases. Common supplies exact primitives; Accounting supplies recognition and policy facts; Database executes atomic durable writes; Application coordinates authority. No kernel module performs those external operations. Trace links below are group-level candidates, not exhaustive per-file mappings. The master evidence is historical, not a fresh source inspection.

#### journal

Candidate trace: LC-001, LC-010, LC-012, LC-024, LC-025; OVL-083, OVL-084, OVL-086.

Group acceptance: Reject missing or substituted entry/line identity, inconsistent scope and incomplete compound effects; distinguish draft from committed evidence.

| Path under src/ | Required implementation and acceptance | Boundary |
|---|---|---|
| `journal/mod.rs` | Journal contract exports. Expose only reviewed interfaces; compile-check that private constructors and unvalidated states are not exported. | Exports only. No external service execution. |
| `journal/header.rs` | Header profile and required fields. Test valid input, invalid input and incomplete context against this specific contract; preserve typed failure and deterministic results. | Candidate kernel responsibility; uniqueness review required. No external service execution. |
| `journal/entry.rs` | Reuse model/entry.rs; no competing type. Use the canonical target without a second type or predicate; verify equivalent results and propagated errors through the facade. | Delegation/composition only; verify canonical target. No external service execution. |
| `journal/line.rs` | Reuse model/line.rs. Use the canonical target without a second type or predicate; verify equivalent results and propagated errors through the facade. | Delegation/composition only; verify canonical target. No external service execution. |
| `journal/compound.rs` | Compound journal structure using invariant predicates. Test valid input, invalid input and incomplete context against this specific contract; preserve typed failure and deterministic results. | Candidate kernel responsibility; uniqueness review required. No external service execution. |
| `journal/identity.rs` | Reuse model references and identity predicates. Use the canonical target without a second type or predicate; verify equivalent results and propagated errors through the facade. | Delegation/composition only; verify canonical target. No external service execution. |
| `journal/source.rs` | Source binding rules. Verify matching supplied evidence; reject missing, mismatched or unsupported evidence without claiming external authority or durable success. | Pure financial evidence contract; no external service. No external service execution. |
| `journal/classification.rs` | Extensible versioned journal category references. Test valid input, invalid input and incomplete context against this specific contract; preserve typed failure and deterministic results. | Pure financial evidence contract; no external service. No external service execution. |
| `journal/metadata.rs` | Reuse model metadata; define journal-specific requirements. Use the canonical target without a second type or predicate; verify equivalent results and propagated errors through the facade. | Delegation/composition only; verify canonical target. No external service execution. |
| `journal/sequence.rs` | Checked sequence contract; no wall-clock ordering assumption. Test valid input, invalid input and incomplete context against this specific contract; preserve typed failure and deterministic results. | Pure financial evidence contract; no external service. No external service execution. |
| `journal/linkage.rs` | Predecessor and correction references. Test valid input, invalid input and incomplete context against this specific contract; preserve typed failure and deterministic results. | Pure financial evidence contract; no external service. No external service execution. |
| `journal/lifecycle_contract.rs` | Financial intent/validated/prepared/committed distinctions. Test valid input, invalid input and incomplete context against this specific contract; preserve typed failure and deterministic results. | Candidate kernel responsibility; uniqueness review required. No external service execution. |
| `journal/immutable_payload.rs` | Bind exact canonical payload; delegate encoding. Use the canonical target without a second type or predicate; verify equivalent results and propagated errors through the facade. | Delegation/composition only; verify canonical target. No external service execution. |
| `journal/draft_constraints.rs` | Draft eligibility only, not durable posting. Test valid input, invalid input and incomplete context against this specific contract; preserve typed failure and deterministic results. | Candidate kernel responsibility; uniqueness review required. No external service execution. |
| `journal/posted_constraints.rs` | Require commitment evidence and immutable record. Verify matching supplied evidence; reject missing, mismatched or unsupported evidence without claiming external authority or durable success. | Pure financial evidence contract; no external service. No external service execution. |
| `journal/batch.rs` | Journal grouping contract; reuse transaction atomic group. Use the canonical target without a second type or predicate; verify equivalent results and propagated errors through the facade. | Delegation/composition only; verify canonical target. No external service execution. |
| `journal/verification.rs` | Compose authoritative journal predicates. Test valid input, invalid input and incomplete context against this specific contract; preserve typed failure and deterministic results. | Candidate kernel responsibility; uniqueness review required. No external service execution. |

#### posting

Candidate trace: LC-001, LC-019, LC-020, LC-021, LC-023, LC-024; OVL-083, OVL-086.

Group acceptance: Change one intent field, omit one required effect or change the expected revision; validation or commitment verification must refuse the altered evidence.

| Path under src/ | Required implementation and acceptance | Boundary |
|---|---|---|
| `posting/mod.rs` | Controlled posting API. Expose only reviewed interfaces; compile-check that private constructors and unvalidated states are not exported. | Exports only. No external service execution. |
| `posting/request.rs` | Posting request contract. Test valid input, invalid input and incomplete context against this specific contract; preserve typed failure and deterministic results. | Pure financial evidence contract; no external service. No external service execution. |
| `posting/context.rs` | Reuse validation context with execution evidence. Use the canonical target without a second type or predicate; verify equivalent results and propagated errors through the facade. | Delegation/composition only; verify canonical target. No external service execution. |
| `posting/intent.rs` | Exact financial intent; reuse model entry. Use the canonical target without a second type or predicate; verify equivalent results and propagated errors through the facade. | Delegation/composition only; verify canonical target. No external service execution. |
| `posting/validated_intent.rs` | Private validated wrapper bound to request and state. Test valid input, invalid input and incomplete context against this specific contract; preserve typed failure and deterministic results. | Candidate kernel responsibility; uniqueness review required. No external service execution. |
| `posting/effect.rs` | Exact financial movement effect. Test valid input, invalid input and incomplete context against this specific contract; preserve typed failure and deterministic results. | Candidate kernel responsibility; uniqueness review required. No external service execution. |
| `posting/effect_set.rs` | Complete indivisible financial effects. Test valid input, invalid input and incomplete context against this specific contract; preserve typed failure and deterministic results. | Candidate kernel responsibility; uniqueness review required. No external service execution. |
| `posting/preconditions.rs` | Compose expected head, versions, uniqueness and authority bindings. Verify matching supplied evidence; reject missing, mismatched or unsupported evidence without claiming external authority or durable success. | Pure financial evidence contract; no external service. No external service execution. |
| `posting/postconditions.rs` | Required durable record, sequence and receipt relationships. Test valid input, invalid input and incomplete context against this specific contract; preserve typed failure and deterministic results. | Candidate kernel responsibility; uniqueness review required. No external service execution. |
| `posting/constraints.rs` | Compose existing invariant checks. Test valid input, invalid input and incomplete context against this specific contract; preserve typed failure and deterministic results. | Candidate kernel responsibility; uniqueness review required. No external service execution. |
| `posting/receipt_contract.rs` | Reuse transaction/receipt.rs; no competing receipt. Use the canonical target without a second type or predicate; verify equivalent results and propagated errors through the facade. | Delegation/composition only; verify canonical target. No external service execution. |
| `posting/rejection.rs` | Typed rejection using foundation errors. Test valid input, invalid input and incomplete context against this specific contract; preserve typed failure and deterministic results. | Candidate kernel responsibility; uniqueness review required. No external service execution. |
| `posting/provenance.rs` | Bind source and authority evidence. Verify matching supplied evidence; reject missing, mismatched or unsupported evidence without claiming external authority or durable success. | Pure financial evidence contract; no external service. No external service execution. |
| `posting/batch/mod.rs` | Batch posting interface. Expose only reviewed interfaces; compile-check that private constructors and unvalidated states are not exported. | Exports only. No external service execution. |
| `posting/batch/model.rs` | Reuse transaction atomic group. Use the canonical target without a second type or predicate; verify equivalent results and propagated errors through the facade. | Delegation/composition only; verify canonical target. No external service execution. |
| `posting/batch/validation.rs` | Delegate to validation/batch. Use the canonical target without a second type or predicate; verify equivalent results and propagated errors through the facade. | Delegation/composition only; verify canonical target. No external service execution. |
| `posting/batch/dependencies.rs` | Reuse transaction dependencies. Use the canonical target without a second type or predicate; verify equivalent results and propagated errors through the facade. | Delegation/composition only; verify canonical target. No external service execution. |
| `posting/batch/effect_set.rs` | Compose complete effects. Test valid input, invalid input and incomplete context against this specific contract; preserve typed failure and deterministic results. | Candidate kernel responsibility; uniqueness review required. No external service execution. |
| `posting/batch/verification.rs` | Verify complete committed group. Test valid input, invalid input and incomplete context against this specific contract; preserve typed failure and deterministic results. | Candidate kernel responsibility; uniqueness review required. No external service execution. |
| `posting/verification/mod.rs` | Posting evidence checks. Expose only reviewed interfaces; compile-check that private constructors and unvalidated states are not exported. | Exports only. No external service execution. |
| `posting/verification/intent_binding.rs` | Compare exact intent commitment. Test valid input, invalid input and incomplete context against this specific contract; preserve typed failure and deterministic results. | Candidate kernel responsibility; uniqueness review required. No external service execution. |
| `posting/verification/effect_binding.rs` | Verify effects correspond to intent. Test valid input, invalid input and incomplete context against this specific contract; preserve typed failure and deterministic results. | Candidate kernel responsibility; uniqueness review required. No external service execution. |
| `posting/verification/receipt_binding.rs` | Delegate receipt verification. Use the canonical target without a second type or predicate; verify equivalent results and propagated errors through the facade. | Delegation/composition only; verify canonical target. No external service execution. |
| `posting/verification/committed_record.rs` | Verify durable record evidence and postconditions. Verify matching supplied evidence; reject missing, mismatched or unsupported evidence without claiming external authority or durable success. | Pure financial evidence contract; no external service. No external service execution. |

#### transaction

Candidate trace: LC-021, LC-022, LC-023, LC-024, LC-032; OVL-083, OVL-086.

Group acceptance: Exercise equivalent retry, conflicting reuse, missing participant evidence and unknown commit outcome; never mint a receipt from preparation.

| Path under src/ | Required implementation and acceptance | Boundary |
|---|---|---|
| `transaction/mod.rs` | Transaction contract exports. Expose only reviewed interfaces; compile-check that private constructors and unvalidated states are not exported. | Exports only. No external service execution. |
| `transaction/identity.rs` | Scoped operation identity using Common identifiers. Test valid input, invalid input and incomplete context against this specific contract; preserve typed failure and deterministic results. | Candidate kernel responsibility; uniqueness review required. No external service execution. |
| `transaction/envelope.rs` | Versioned operation envelope. Test valid input, invalid input and incomplete context against this specific contract; preserve typed failure and deterministic results. | Candidate kernel responsibility; uniqueness review required. No external service execution. |
| `transaction/intent.rs` | Bind posting intent without duplicate model. Verify matching supplied evidence; reject missing, mismatched or unsupported evidence without claiming external authority or durable success. | Candidate kernel responsibility; uniqueness review required. No external service execution. |
| `transaction/effect.rs` | Reuse posting effects. Use the canonical target without a second type or predicate; verify equivalent results and propagated errors through the facade. | Delegation/composition only; verify canonical target. No external service execution. |
| `transaction/atomic_group.rs` | Complete indivisible financial group. Test valid input, invalid input and incomplete context against this specific contract; preserve typed failure and deterministic results. | Candidate kernel responsibility; uniqueness review required. No external service execution. |
| `transaction/dependencies.rs` | Validate declared dependency graph; reject cycles where ordering is required. Test valid input, invalid input and incomplete context against this specific contract; preserve typed failure and deterministic results. | Candidate kernel responsibility; uniqueness review required. No external service execution. |
| `transaction/ordering.rs` | Deterministic group ordering. Test valid input, invalid input and incomplete context against this specific contract; preserve typed failure and deterministic results. | Candidate kernel responsibility; uniqueness review required. No external service execution. |
| `transaction/lifecycle.rs` | Prepared, committed, rejected, conflict and uncertain states. Test valid input, invalid input and incomplete context against this specific contract; preserve typed failure and deterministic results. | Candidate kernel responsibility; uniqueness review required. No external service execution. |
| `transaction/transition_constraints.rs` | Permitted transitions and evidence requirements. Verify matching supplied evidence; reject missing, mismatched or unsupported evidence without claiming external authority or durable success. | Pure financial evidence contract; no external service. No external service execution. |
| `transaction/outcome.rs` | Distinguish committed, rejected, conflict and unknown outcomes. Test valid input, invalid input and incomplete context against this specific contract; preserve typed failure and deterministic results. | Candidate kernel responsibility; uniqueness review required. No external service execution. |
| `transaction/receipt.rs` | Single durable receipt contract binding scope, identity, fingerprint, records and commitment. Verify matching supplied evidence; reject missing, mismatched or unsupported evidence without claiming external authority or durable success. | Pure financial evidence contract; no external service. No external service execution. |
| `transaction/provenance.rs` | Source and authority bindings. Verify matching supplied evidence; reject missing, mismatched or unsupported evidence without claiming external authority or durable success. | Pure financial evidence contract; no external service. No external service execution. |
| `transaction/idempotency/mod.rs` | Idempotency semantics. Expose only reviewed interfaces; compile-check that private constructors and unvalidated states are not exported. | Exports only. No external service execution. |
| `transaction/idempotency/operation_identity.rs` | Reuse scoped transaction identity. Use the canonical target without a second type or predicate; verify equivalent results and propagated errors through the facade. | Delegation/composition only; verify canonical target. No external service execution. |
| `transaction/idempotency/payload_binding.rs` | Versioned canonical fingerprint of operation and payload. Test valid input, invalid input and incomplete context against this specific contract; preserve typed failure and deterministic results. | Candidate kernel responsibility; uniqueness review required. No external service execution. |
| `transaction/idempotency/duplicate_equivalence.rs` | Exact same identity and payload equivalence. Test valid input, invalid input and incomplete context against this specific contract; preserve typed failure and deterministic results. | Candidate kernel responsibility; uniqueness review required. No external service execution. |
| `transaction/idempotency/conflicting_reuse.rs` | Reject same identity with different payload. Test valid input, invalid input and incomplete context against this specific contract; preserve typed failure and deterministic results. | Candidate kernel responsibility; uniqueness review required. No external service execution. |
| `transaction/idempotency/receipt_binding.rs` | Verify returned prior outcome corresponds to original request. Test valid input, invalid input and incomplete context against this specific contract; preserve typed failure and deterministic results. | Candidate kernel responsibility; uniqueness review required. No external service execution. |
| `transaction/verification/mod.rs` | Transaction evidence verification. Expose only reviewed interfaces; compile-check that private constructors and unvalidated states are not exported. | Exports only. No external service execution. |
| `transaction/verification/transaction.rs` | Verify transaction bindings. Verify matching supplied evidence; reject missing, mismatched or unsupported evidence without claiming external authority or durable success. | Pure financial evidence contract; no external service. No external service execution. |
| `transaction/verification/atomic_group.rs` | Verify complete group evidence. Verify matching supplied evidence; reject missing, mismatched or unsupported evidence without claiming external authority or durable success. | Pure financial evidence contract; no external service. No external service execution. |
| `transaction/verification/dependencies.rs` | Verify required dependency outcomes. Test valid input, invalid input and incomplete context against this specific contract; preserve typed failure and deterministic results. | Candidate kernel responsibility; uniqueness review required. No external service execution. |
| `transaction/verification/outcome.rs` | Verify durable outcome evidence; never infer commit from timeout. Verify matching supplied evidence; reject missing, mismatched or unsupported evidence without claiming external authority or durable success. | Pure financial evidence contract; no external service. No external service execution. |

#### monetary

Candidate trace: LC-002, LC-003, LC-004, LC-009, LC-018; OVL-082, OVL-086.

Group acceptance: Exercise exact large and tiny decimal values, explicit residuals and nonzero excess interchange precision; reject silent rounding or default zero.

| Path under src/ | Required implementation and acceptance | Boundary |
|---|---|---|
| `monetary/mod.rs` | Exact monetary contract exports. Expose only reviewed interfaces; compile-check that private constructors and unvalidated states are not exported. | Exports only. No independent arithmetic; Common owns numeric operations. |
| `monetary/contract.rs` | Common Money as sole authoritative representation. Test valid input, invalid input and incomplete context against this specific contract; preserve typed failure and deterministic results. | Candidate kernel responsibility; uniqueness review required. No independent arithmetic; Common owns numeric operations. |
| `monetary/amount_validation.rs` | Reject malformed or unsupported monetary values; no default zero. Test valid input, invalid input and incomplete context against this specific contract; preserve typed failure and deterministic results. | Candidate kernel responsibility; uniqueness review required. No independent arithmetic; Common owns numeric operations. |
| `monetary/exact_totals.rs` | Single authoritative exact accumulation using Common arithmetic. Test valid input, invalid input and incomplete context against this specific contract; preserve typed failure and deterministic results. | Candidate kernel responsibility; uniqueness review required. No independent arithmetic; Common owns numeric operations. |
| `monetary/comparison.rs` | Exact equality and ordering using Common. Test valid input, invalid input and incomplete context against this specific contract; preserve typed failure and deterministic results. | Candidate kernel responsibility; uniqueness review required. No independent arithmetic; Common owns numeric operations. |
| `monetary/sign.rs` | Conventional movement sign checks; reuse invariant rules. Use the canonical target without a second type or predicate; verify equivalent results and propagated errors through the facade. | Delegation/composition only; verify canonical target. No independent arithmetic; Common owns numeric operations. |
| `monetary/conservation.rs` | Verify exact equality of supplied totals. Test valid input, invalid input and incomplete context against this specific contract; preserve typed failure and deterministic results. | Pure financial evidence contract; no external service. No independent arithmetic; Common owns numeric operations. |
| `monetary/precision/mod.rs` | Precision evidence checks. Expose only reviewed interfaces; compile-check that private constructors and unvalidated states are not exported. | Exports only. No independent arithmetic; Common owns numeric operations. |
| `monetary/precision/representation.rs` | Validate exact decimal representation via Common. Test valid input, invalid input and incomplete context against this specific contract; preserve typed failure and deterministic results. | Candidate kernel responsibility; uniqueness review required. No independent arithmetic; Common owns numeric operations. |
| `monetary/precision/scale_constraints.rs` | Validate explicit versioned boundary constraints, not universal internal scale. Test valid input, invalid input and incomplete context against this specific contract; preserve typed failure and deterministic results. | Candidate kernel responsibility; uniqueness review required. No independent arithmetic; Common owns numeric operations. |
| `monetary/precision/precision_loss.rs` | Detect loss at conversion or interchange boundary. Test valid input, invalid input and incomplete context against this specific contract; preserve typed failure and deterministic results. | Candidate kernel responsibility; uniqueness review required. No independent arithmetic; Common owns numeric operations. |
| `monetary/precision/canonical_amount.rs` | Delegate generic decimal encoding to Common and ledger field rules to canonicalisation. Use the canonical target without a second type or predicate; verify equivalent results and propagated errors through the facade. | Delegation/composition only; verify canonical target. No independent arithmetic; Common owns numeric operations. |
| `monetary/precision/validation.rs` | Compose precision checks. Test valid input, invalid input and incomplete context against this specific contract; preserve typed failure and deterministic results. | Candidate kernel responsibility; uniqueness review required. No independent arithmetic; Common owns numeric operations. |
| `monetary/rounding/mod.rs` | Rounding evidence contracts. Expose only reviewed interfaces; compile-check that private constructors and unvalidated states are not exported. | Exports only. No independent arithmetic; Common owns numeric operations. |
| `monetary/rounding/policy_reference.rs` | Bind applicable external rounding policy. Verify matching supplied evidence; reject missing, mismatched or unsupported evidence without claiming external authority or durable success. | Pure financial evidence contract; no external service. No independent arithmetic; Common owns numeric operations. |
| `monetary/rounding/rounding_evidence.rs` | Verify supplied rounding evidence; Common owns arithmetic. Verify matching supplied evidence; reject missing, mismatched or unsupported evidence without claiming external authority or durable success. | Pure financial evidence contract; no external service. No independent arithmetic; Common owns numeric operations. |
| `monetary/rounding/residual_validation.rs` | Require explicit residual assignment. Test valid input, invalid input and incomplete context against this specific contract; preserve typed failure and deterministic results. | Candidate kernel responsibility; uniqueness review required. No independent arithmetic; Common owns numeric operations. |
| `monetary/rounding/conservation.rs` | Delegate to monetary/conservation.rs. Use the canonical target without a second type or predicate; verify equivalent results and propagated errors through the facade. | Delegation/composition only; verify canonical target. No independent arithmetic; Common owns numeric operations. |
| `monetary/allocation/mod.rs` | Allocation evidence contracts. Expose only reviewed interfaces; compile-check that private constructors and unvalidated states are not exported. | Exports only. No independent arithmetic; Common owns numeric operations. |
| `monetary/allocation/allocation_evidence.rs` | Bind source amount and supplied allocations. Verify matching supplied evidence; reject missing, mismatched or unsupported evidence without claiming external authority or durable success. | Pure financial evidence contract; no external service. No independent arithmetic; Common owns numeric operations. |
| `monetary/allocation/residuals.rs` | Verify explicit residual treatment. Test valid input, invalid input and incomplete context against this specific contract; preserve typed failure and deterministic results. | Candidate kernel responsibility; uniqueness review required. No independent arithmetic; Common owns numeric operations. |
| `monetary/allocation/verification.rs` | Verify sum of allocations equals source exactly. Test valid input, invalid input and incomplete context against this specific contract; preserve typed failure and deterministic results. | Candidate kernel responsibility; uniqueness review required. No independent arithmetic; Common owns numeric operations. |

#### currency

Candidate trace: LC-009, LC-016, LC-017, LC-019, LC-034; OVL-082, OVL-083.

Group acceptance: Change currency definition revision or rate evidence while retaining numeric amount; reject substitution and unrelated-currency summation.

| Path under src/ | Required implementation and acceptance | Boundary |
|---|---|---|
| `currency/mod.rs` | Export currency integrity contracts. Expose only reviewed interfaces; compile-check that private constructors and unvalidated states are not exported. | Exports only. No independent arithmetic; Common owns numeric operations. |
| `currency/reference.rs` | Consume versioned Common currency identity; reject unresolved references. Test valid input, invalid input and incomplete context against this specific contract; preserve typed failure and deterministic results. | Pure financial evidence contract; no external service. No independent arithmetic; Common owns numeric operations. |
| `currency/denomination.rs` | Bind amount to denomination and definition revision. Verify matching supplied evidence; reject missing, mismatched or unsupported evidence without claiming external authority or durable success. | Candidate kernel responsibility; uniqueness review required. No independent arithmetic; Common owns numeric operations. |
| `currency/functional_currency.rs` | Verify ledger functional currency against authoritative context. Test valid input, invalid input and incomplete context against this specific contract; preserve typed failure and deterministic results. | Candidate kernel responsibility; uniqueness review required. No independent arithmetic; Common owns numeric operations. |
| `currency/transaction_currency.rs` | Preserve original transaction denomination and amount. Test valid input, invalid input and incomplete context against this specific contract; preserve typed failure and deterministic results. | Candidate kernel responsibility; uniqueness review required. No independent arithmetic; Common owns numeric operations. |
| `currency/reporting_currency.rs` | Bind reporting denomination without treating presentation as posting. Verify matching supplied evidence; reject missing, mismatched or unsupported evidence without claiming external authority or durable success. | Candidate kernel responsibility; uniqueness review required. No independent arithmetic; Common owns numeric operations. |
| `currency/amount_binding.rs` | Verify exact amount and currency association. Test valid input, invalid input and incomplete context against this specific contract; preserve typed failure and deterministic results. | Candidate kernel responsibility; uniqueness review required. No independent arithmetic; Common owns numeric operations. |
| `currency/conversion_evidence.rs` | Bind supplied conversion result to source, rate and policy; delegate arithmetic to Common. Use the canonical target without a second type or predicate; verify equivalent results and propagated errors through the facade. | Delegation/composition only; verify canonical target. No independent arithmetic; Common owns numeric operations. |
| `currency/rate_reference.rs` | Identify authoritative rate evidence, not fetch rates. Verify matching supplied evidence; reject missing, mismatched or unsupported evidence without claiming external authority or durable success. | Pure financial evidence contract; no external service. No independent arithmetic; Common owns numeric operations. |
| `currency/rate_version.rs` | Reject missing or mismatched rate revision. Test valid input, invalid input and incomplete context against this specific contract; preserve typed failure and deterministic results. | Candidate kernel responsibility; uniqueness review required. No independent arithmetic; Common owns numeric operations. |
| `currency/balance_constraints.rs` | Invoke sole double-entry predicate on applicable functional amounts. Use the canonical target without a second type or predicate; verify equivalent results and propagated errors through the facade. | Delegation/composition only; verify canonical target. No independent arithmetic; Common owns numeric operations. |
| `currency/settlement_constraints.rs` | Verify supplied settlement evidence against applicable denomination contract. Verify matching supplied evidence; reject missing, mismatched or unsupported evidence without claiming external authority or durable success. | Pure financial evidence contract; no external service. No independent arithmetic; Common owns numeric operations. |
| `currency/revaluation_constraints.rs` | Verify references and conservation of externally prepared revaluation effects. Test valid input, invalid input and incomplete context against this specific contract; preserve typed failure and deterministic results. | Pure financial evidence contract; no external service. No independent arithmetic; Common owns numeric operations. |
| `currency/rounding_constraints.rs` | Delegate to monetary rounding evidence checks. Use the canonical target without a second type or predicate; verify equivalent results and propagated errors through the facade. | Delegation/composition only; verify canonical target. No independent arithmetic; Common owns numeric operations. |
| `currency/verification.rs` | Compose currency checks and report incomplete evidence explicitly. Verify matching supplied evidence; reject missing, mismatched or unsupported evidence without claiming external authority or durable success. | Pure financial evidence contract; no external service. No independent arithmetic; Common owns numeric operations. |

#### dimensions

Candidate trace: LC-010, LC-019, LC-021, LC-034, LC-044; OVL-083.

Group acceptance: Exercise missing required assignment, duplicate assignment, wrong scope and historical schema revision; no invented default or silent deduplication.

| Path under src/ | Required implementation and acceptance | Boundary |
|---|---|---|
| `dimensions/mod.rs` | Export dimension contracts. Expose only reviewed interfaces; compile-check that private constructors and unvalidated states are not exported. | Exports only. No external service execution. |
| `dimensions/reference.rs` | Typed reference to authoritative dimension definition. Test valid input, invalid input and incomplete context against this specific contract; preserve typed failure and deterministic results. | Pure financial evidence contract; no external service. No external service execution. |
| `dimensions/assignment.rs` | Bind dimension value to movement identity. Verify matching supplied evidence; reject missing, mismatched or unsupported evidence without claiming external authority or durable success. | Candidate kernel responsibility; uniqueness review required. No external service execution. |
| `dimensions/dimension_set.rs` | Represent supplied assignments without silent deduplication. Test valid input, invalid input and incomplete context against this specific contract; preserve typed failure and deterministic results. | Pure financial evidence contract; no external service. No external service execution. |
| `dimensions/schema_reference.rs` | Identify applicable external schema. Test valid input, invalid input and incomplete context against this specific contract; preserve typed failure and deterministic results. | Pure financial evidence contract; no external service. No external service execution. |
| `dimensions/version.rs` | Bind schema revision to validation context. Verify matching supplied evidence; reject missing, mismatched or unsupported evidence without claiming external authority or durable success. | Candidate kernel responsibility; uniqueness review required. No external service execution. |
| `dimensions/scope.rs` | Verify Book and organisation scope using foundation checks. Test valid input, invalid input and incomplete context against this specific contract; preserve typed failure and deterministic results. | Candidate kernel responsibility; uniqueness review required. No external service execution. |
| `dimensions/cardinality.rs` | Verify supplied schema cardinality, not hardcoded limits. Test valid input, invalid input and incomplete context against this specific contract; preserve typed failure and deterministic results. | Pure financial evidence contract; no external service. No external service execution. |
| `dimensions/required_dimensions.rs` | Verify required assignments against authoritative evidence. Verify matching supplied evidence; reject missing, mismatched or unsupported evidence without claiming external authority or durable success. | Pure financial evidence contract; no external service. No external service execution. |
| `dimensions/combination_constraints.rs` | Verify supplied allowed combinations without owning classification policy. Test valid input, invalid input and incomplete context against this specific contract; preserve typed failure and deterministic results. | Pure financial evidence contract; no external service. No external service execution. |
| `dimensions/canonical_order.rs` | Delegate deterministic ordering to canonicalisation. Use the canonical target without a second type or predicate; verify equivalent results and propagated errors through the facade. | Delegation/composition only; verify canonical target. No external service execution. |
| `dimensions/verification.rs` | Compose checks and return typed violations. Test valid input, invalid input and incomplete context against this specific contract; preserve typed failure and deterministic results. | Candidate kernel responsibility; uniqueness review required. No external service execution. |

Batch coverage: 114 existing source responsibility entries. Group acceptance applies to the relevant interfaces, not to unrelated module exports. Physical uniqueness and exact per-file traceability remain pending.

### 88.7 Detailed file contracts — accounting, periods, balances, corrections, canonicalisation and integrity

All existing section 88 contracts and alias dispositions remain binding. The following acceptance refinements are design-only; group trace links are candidate mappings to frozen master evidence, not proof of implementation.

#### accounting_constraints

Candidate trace: LC-019, LC-021, LC-034; OVL-191, OVL-214, OVL-226.

Reject evidence for a different Book, intent or policy revision; distinguish unsupported constraint from failed constraint. Accounting owns policy selection and recognition.

| Path under src/ | Required implementation and acceptance | Boundary |
|---|---|---|
| `accounting_constraints/mod.rs` | Export policy evidence contracts. Compile-check reviewed exports; no independent financial predicate. | Exports only; group acceptance above applies. |
| `accounting_constraints/policy_reference.rs` | Identify applicable policy authority and record. Exercise this contract with valid evidence, a substituted or invalid input, and missing or unsupported context; verify deterministic typed outcomes and no false success. | Candidate kernel responsibility; uniqueness review required; group acceptance above applies. |
| `accounting_constraints/policy_version.rs` | Bind immutable revision. Exercise this contract with valid evidence, a substituted or invalid input, and missing or unsupported context; verify deterministic typed outcomes and no false success. | Candidate kernel responsibility; uniqueness review required; group acceptance above applies. |
| `accounting_constraints/policy_snapshot.rs` | Carry trusted policy facts and validity context. Exercise this contract with valid evidence, a substituted or invalid input, and missing or unsupported context; verify deterministic typed outcomes and no false success. | Candidate kernel responsibility; uniqueness review required; group acceptance above applies. |
| `accounting_constraints/effective_period.rs` | Verify applicability to financial effective date. Exercise this contract with valid evidence, a substituted or invalid input, and missing or unsupported context; verify deterministic typed outcomes and no false success. | Candidate kernel responsibility; uniqueness review required; group acceptance above applies. |
| `accounting_constraints/constraint_set.rs` | Represent approved typed constraints, not arbitrary executable policy. Exercise this contract with valid evidence, a substituted or invalid input, and missing or unsupported context; verify deterministic typed outcomes and no false success. | Candidate kernel responsibility; uniqueness review required; group acceptance above applies. |
| `accounting_constraints/evaluation.rs` | Compose kernel predicates against supplied constraints; unknown kinds are unsupported. Exercise this contract with valid evidence, a substituted or invalid input, and missing or unsupported context; verify deterministic typed outcomes and no false success. | Pure financial evidence contract; no external service; group acceptance above applies. |
| `accounting_constraints/evidence.rs` | Bind policy decision to exact intent and context. Exercise this contract with valid evidence, a substituted or invalid input, and missing or unsupported context; verify deterministic typed outcomes and no false success. | Candidate kernel responsibility; uniqueness review required; group acceptance above applies. |
| `accounting_constraints/account_constraints.rs` | Verify supplied account eligibility and scope evidence. Exercise this contract with valid evidence, a substituted or invalid input, and missing or unsupported context; verify deterministic typed outcomes and no false success. | Pure financial evidence contract; no external service; group acceptance above applies. |
| `accounting_constraints/recognition_constraints.rs` | Verify binding to external recognition decision. Exercise this contract with valid evidence, a substituted or invalid input, and missing or unsupported context; verify deterministic typed outcomes and no false success. | Pure financial evidence contract; no external service; group acceptance above applies. |
| `accounting_constraints/classification_constraints.rs` | Verify supplied classification evidence. Exercise this contract with valid evidence, a substituted or invalid input, and missing or unsupported context; verify deterministic typed outcomes and no false success. | Pure financial evidence contract; no external service; group acceptance above applies. |
| `accounting_constraints/measurement_constraints.rs` | Verify exact supplied amounts and measurement evidence. Exercise this contract with valid evidence, a substituted or invalid input, and missing or unsupported context; verify deterministic typed outcomes and no false success. | Pure financial evidence contract; no external service; group acceptance above applies. |
| `accounting_constraints/basis_constraints.rs` | Bind cash/accrual or other approved basis evidence. Exercise this contract with valid evidence, a substituted or invalid input, and missing or unsupported context; verify deterministic typed outcomes and no false success. | Pure financial evidence contract; no external service; group acceptance above applies. |
| `accounting_constraints/fund_constraints.rs` | Apply explicitly supplied fund conservation constraints. Exercise this contract with valid evidence, a substituted or invalid input, and missing or unsupported context; verify deterministic typed outcomes and no false success. | Pure financial evidence contract; no external service; group acceptance above applies. |
| `accounting_constraints/commitment_constraints.rs` | Verify encumbrance-effect evidence without managing commitments. Exercise this contract with valid evidence, a substituted or invalid input, and missing or unsupported context; verify deterministic typed outcomes and no false success. | Pure financial evidence contract; no external service; group acceptance above applies. |
| `accounting_constraints/consolidation_constraints.rs` | Verify supplied elimination and adjustment effects. Exercise this contract with valid evidence, a substituted or invalid input, and missing or unsupported context; verify deterministic typed outcomes and no false success. | Pure financial evidence contract; no external service; group acceptance above applies. |
| `accounting_constraints/statistical_constraints.rs` | Distinguish nonmonetary records from authoritative monetary postings. Exercise this contract with valid evidence, a substituted or invalid input, and missing or unsupported context; verify deterministic typed outcomes and no false success. | Candidate kernel responsibility; uniqueness review required; group acceptance above applies. |
| `accounting_constraints/verification.rs` | Report applicable, missing, invalid or unsupported evidence. Exercise this contract with valid evidence, a substituted or invalid input, and missing or unsupported context; verify deterministic typed outcomes and no false success. | Pure financial evidence contract; no external service; group acceptance above applies. |

#### period_constraints

Candidate trace: LC-010, LC-021, LC-034; OVL-166, OVL-214, OVL-221, OVL-233, OVL-234.

Exercise concurrent period revision and posting, effective-date boundaries and missing historical state; do not require closing for reporting. Database enforces commit preconditions.

| Path under src/ | Required implementation and acceptance | Boundary |
|---|---|---|
| `period_constraints/mod.rs` | Export period evidence contracts. Compile-check reviewed exports; no independent financial predicate. | Exports only; group acceptance above applies. |
| `period_constraints/period_reference.rs` | Identify applicable period. Exercise this contract with valid evidence, a substituted or invalid input, and missing or unsupported context; verify deterministic typed outcomes and no false success. | Candidate kernel responsibility; uniqueness review required; group acceptance above applies. |
| `period_constraints/period_snapshot.rs` | Carry authoritative state and revision. Exercise this contract with valid evidence, a substituted or invalid input, and missing or unsupported context; verify deterministic typed outcomes and no false success. | Candidate kernel responsibility; uniqueness review required; group acceptance above applies. |
| `period_constraints/calendar_reference.rs` | Bind external calendar definition. Exercise this contract with valid evidence, a substituted or invalid input, and missing or unsupported context; verify deterministic typed outcomes and no false success. | Pure financial evidence contract; no external service; group acceptance above applies. |
| `period_constraints/effective_date.rs` | Verify date applicability using Common temporal primitives. Exercise this contract with valid evidence, a substituted or invalid input, and missing or unsupported context; verify deterministic typed outcomes and no false success. | Candidate kernel responsibility; uniqueness review required; group acceptance above applies. |
| `period_constraints/open_period.rs` | Verify evidence permitting ordinary posting. Exercise this contract with valid evidence, a substituted or invalid input, and missing or unsupported context; verify deterministic typed outcomes and no false success. | Pure financial evidence contract; no external service; group acceptance above applies. |
| `period_constraints/closed_period.rs` | Reject ordinary posting where policy forbids it. Exercise this contract with valid evidence, a substituted or invalid input, and missing or unsupported context; verify deterministic typed outcomes and no false success. | Candidate kernel responsibility; uniqueness review required; group acceptance above applies. |
| `period_constraints/adjustment_period.rs` | Verify explicit adjustment permission. Exercise this contract with valid evidence, a substituted or invalid input, and missing or unsupported context; verify deterministic typed outcomes and no false success. | Candidate kernel responsibility; uniqueness review required; group acceptance above applies. |
| `period_constraints/backdating.rs` | Bind approved effective date without changing commit sequence. Exercise this contract with valid evidence, a substituted or invalid input, and missing or unsupported context; verify deterministic typed outcomes and no false success. | Candidate kernel responsibility; uniqueness review required; group acceptance above applies. |
| `period_constraints/reopening_evidence.rs` | Verify authorised reopening evidence and revision. Exercise this contract with valid evidence, a substituted or invalid input, and missing or unsupported context; verify deterministic typed outcomes and no false success. | Pure financial evidence contract; no external service; group acceptance above applies. |
| `period_constraints/closing_preconditions.rs` | Emit required state preconditions, not execute closure. Exercise this contract with valid evidence, a substituted or invalid input, and missing or unsupported context; verify deterministic typed outcomes and no false success. | Candidate kernel responsibility; uniqueness review required; group acceptance above applies. |
| `period_constraints/concurrent_closure.rs` | Delegate revision conflict checks to concurrency contracts. Verify canonical delegation and identical typed outcomes; no competing implementation. | Delegation/composition only; verify canonical target; group acceptance above applies. |
| `period_constraints/verification.rs` | Compose period checks. Exercise this contract with valid evidence, a substituted or invalid input, and missing or unsupported context; verify deterministic typed outcomes and no false success. | Candidate kernel responsibility; uniqueness review required; group acceptance above applies. |

#### balance_integrity

Candidate trace: LC-001, LC-018, LC-029; OVL-093, OVL-237.

Compare exact scoped movements with complete history; reject missing segments and unrelated currencies. Ledger-services owns queries and projections; Common owns arithmetic.

| Path under src/ | Required implementation and acceptance | Boundary |
|---|---|---|
| `balance_integrity/mod.rs` | Export pure balance verification contracts. Compile-check reviewed exports; no independent financial predicate. | Exports only; group acceptance above applies. |
| `balance_integrity/balance_reference.rs` | Bind account, denomination, scope and history boundary. Exercise this contract with valid evidence, a substituted or invalid input, and missing or unsupported context; verify deterministic typed outcomes and no false success. | Candidate kernel responsibility; uniqueness review required; group acceptance above applies. |
| `balance_integrity/movement.rs` | Interpret signed effect from authoritative movement model. Exercise this contract with valid evidence, a substituted or invalid input, and missing or unsupported context; verify deterministic typed outcomes and no false success. | Candidate kernel responsibility; uniqueness review required; group acceptance above applies. |
| `balance_integrity/exact_delta.rs` | Use sole exact monetary accumulation for movement delta. Exercise this contract with valid evidence, a substituted or invalid input, and missing or unsupported context; verify deterministic typed outcomes and no false success. | Candidate kernel responsibility; uniqueness review required; group acceptance above applies. |
| `balance_integrity/opening_balance.rs` | Verify supplied opening evidence against history boundary. Exercise this contract with valid evidence, a substituted or invalid input, and missing or unsupported context; verify deterministic typed outcomes and no false success. | Pure financial evidence contract; no external service; group acceptance above applies. |
| `balance_integrity/closing_balance.rs` | Verify supplied closing value equals opening plus delta. Exercise this contract with valid evidence, a substituted or invalid input, and missing or unsupported context; verify deterministic typed outcomes and no false success. | Pure financial evidence contract; no external service; group acceptance above applies. |
| `balance_integrity/running_balance.rs` | Verify supplied sequence of balances incrementally; no projection store. Exercise this contract with valid evidence, a substituted or invalid input, and missing or unsupported context; verify deterministic typed outcomes and no false success. | Pure financial evidence contract; no external service; group acceptance above applies. |
| `balance_integrity/conservation.rs` | Delegate to monetary conservation predicate. Verify canonical delegation and identical typed outcomes; no competing implementation. | Delegation/composition only; verify canonical target; group acceptance above applies. |
| `balance_integrity/control_totals.rs` | Verify supplied control totals, not compute business reconciliation reports. Exercise this contract with valid evidence, a substituted or invalid input, and missing or unsupported context; verify deterministic typed outcomes and no false success. | Pure financial evidence contract; no external service; group acceptance above applies. |
| `balance_integrity/trial_balance_constraints.rs` | Verify exact applicable debit/credit totals. Exercise this contract with valid evidence, a substituted or invalid input, and missing or unsupported context; verify deterministic typed outcomes and no false success. | Candidate kernel responsibility; uniqueness review required; group acceptance above applies. |
| `balance_integrity/projection_contract.rs` | Specify evidence needed to verify derived views. Exercise this contract with valid evidence, a substituted or invalid input, and missing or unsupported context; verify deterministic typed outcomes and no false success. | Pure financial evidence contract; no external service; group acceptance above applies. |
| `balance_integrity/snapshot_contract.rs` | Bind snapshot to ledger head and version. Exercise this contract with valid evidence, a substituted or invalid input, and missing or unsupported context; verify deterministic typed outcomes and no false success. | Candidate kernel responsibility; uniqueness review required; group acceptance above applies. |
| `balance_integrity/discrepancy.rs` | Describe exact mismatch and affected evidence. Exercise this contract with valid evidence, a substituted or invalid input, and missing or unsupported context; verify deterministic typed outcomes and no false success. | Pure financial evidence contract; no external service; group acceptance above applies. |
| `balance_integrity/verification.rs` | Compose pure balance checks. Exercise this contract with valid evidence, a substituted or invalid input, and missing or unsupported context; verify deterministic typed outcomes and no false success. | Candidate kernel responsibility; uniqueness review required; group acceptance above applies. |

#### corrections

Candidate trace: LC-012, LC-013, LC-014, LC-015, LC-024; OVL-090, OVL-219, OVL-222, OVL-227, OVL-239.

Test duplicate-line multiplicity, competing reversals, altered amounts and scope, and immutable original records. No partial reversal authority without approved amendment.

| Path under src/ | Required implementation and acceptance | Boundary |
|---|---|---|
| `corrections/mod.rs` | Export correction contracts. Compile-check reviewed exports; no independent financial predicate. | Exports only; group acceptance above applies. |
| `corrections/correction_reference.rs` | Identify correction and original commitment. Exercise this contract with valid evidence, a substituted or invalid input, and missing or unsupported context; verify deterministic typed outcomes and no false success. | Candidate kernel responsibility; uniqueness review required; group acceptance above applies. |
| `corrections/reason.rs` | Bind supplied reason reference without interpreting business policy. Exercise this contract with valid evidence, a substituted or invalid input, and missing or unsupported context; verify deterministic typed outcomes and no false success. | Pure financial evidence contract; no external service; group acceptance above applies. |
| `corrections/original_binding.rs` | Verify immutable original identity and digest. Exercise this contract with valid evidence, a substituted or invalid input, and missing or unsupported context; verify deterministic typed outcomes and no false success. | Candidate kernel responsibility; uniqueness review required; group acceptance above applies. |
| `corrections/reversal/mod.rs` | Export exact reversal predicates. Compile-check reviewed exports; no independent financial predicate. | Exports only; group acceptance above applies. |
| `corrections/reversal/exact_match.rs` | Single authoritative multiset comparison using exact Money. Exercise this contract with valid evidence, a substituted or invalid input, and missing or unsupported context; verify deterministic typed outcomes and no false success. | Candidate kernel responsibility; uniqueness review required; group acceptance above applies. |
| `corrections/reversal/line_multiplicity.rs` | Preserve duplicate counts in matching; no aggregate-only equivalence. Exercise this contract with valid evidence, a substituted or invalid input, and missing or unsupported context; verify deterministic typed outcomes and no false success. | Candidate kernel responsibility; uniqueness review required; group acceptance above applies. |
| `corrections/reversal/account_binding.rs` | Verify matching account references. Exercise this contract with valid evidence, a substituted or invalid input, and missing or unsupported context; verify deterministic typed outcomes and no false success. | Pure financial evidence contract; no external service; group acceptance above applies. |
| `corrections/reversal/currency_binding.rs` | Verify original denomination and exact amount bindings. Exercise this contract with valid evidence, a substituted or invalid input, and missing or unsupported context; verify deterministic typed outcomes and no false success. | Pure financial evidence contract; no external service; group acceptance above applies. |
| `corrections/reversal/dimension_binding.rs` | Verify applicable dimension identity and revision. Exercise this contract with valid evidence, a substituted or invalid input, and missing or unsupported context; verify deterministic typed outcomes and no false success. | Candidate kernel responsibility; uniqueness review required; group acceptance above applies. |
| `corrections/reversal/full_reversal.rs` | Compose complete mirrored movement checks and uniqueness precondition. Exercise this contract with valid evidence, a substituted or invalid input, and missing or unsupported context; verify deterministic typed outcomes and no false success. | Candidate kernel responsibility; uniqueness review required; group acceptance above applies. |
| `corrections/reversal/partial_reversal.rs` | Conditional approved extension; verify eligible residual and cumulative limits, otherwise unsupported. Exercise this contract with valid evidence, a substituted or invalid input, and missing or unsupported context; verify deterministic typed outcomes and no false success. | Candidate kernel responsibility; uniqueness review required; group acceptance above applies. |
| `corrections/reversal/verification.rs` | Compose exact reversal evidence checks. Exercise this contract with valid evidence, a substituted or invalid input, and missing or unsupported context; verify deterministic typed outcomes and no false success. | Pure financial evidence contract; no external service; group acceptance above applies. |
| `corrections/adjustment/mod.rs` | Export adjustment contracts. Compile-check reviewed exports; no independent financial predicate. | Exports only; group acceptance above applies. |
| `corrections/adjustment/effect.rs` | Validate supplied new effects via normal posting rules. Exercise this contract with valid evidence, a substituted or invalid input, and missing or unsupported context; verify deterministic typed outcomes and no false success. | Pure financial evidence contract; no external service; group acceptance above applies. |
| `corrections/adjustment/linkage.rs` | Bind original and adjustment identities. Exercise this contract with valid evidence, a substituted or invalid input, and missing or unsupported context; verify deterministic typed outcomes and no false success. | Candidate kernel responsibility; uniqueness review required; group acceptance above applies. |
| `corrections/adjustment/constraints.rs` | Verify external adjustment policy evidence. Exercise this contract with valid evidence, a substituted or invalid input, and missing or unsupported context; verify deterministic typed outcomes and no false success. | Pure financial evidence contract; no external service; group acceptance above applies. |
| `corrections/adjustment/verification.rs` | Compose adjustment checks. Exercise this contract with valid evidence, a substituted or invalid input, and missing or unsupported context; verify deterministic typed outcomes and no false success. | Candidate kernel responsibility; uniqueness review required; group acceptance above applies. |
| `corrections/reclassification/mod.rs` | Export reclassification contracts. Compile-check reviewed exports; no independent financial predicate. | Exports only; group acceptance above applies. |
| `corrections/reclassification/source.rs` | Bind supplied source movement evidence. Exercise this contract with valid evidence, a substituted or invalid input, and missing or unsupported context; verify deterministic typed outcomes and no false success. | Pure financial evidence contract; no external service; group acceptance above applies. |
| `corrections/reclassification/destination.rs` | Bind destination account and scope evidence. Exercise this contract with valid evidence, a substituted or invalid input, and missing or unsupported context; verify deterministic typed outcomes and no false success. | Pure financial evidence contract; no external service; group acceptance above applies. |
| `corrections/reclassification/conservation.rs` | Delegate exact conservation checks. Verify canonical delegation and identical typed outcomes; no competing implementation. | Delegation/composition only; verify canonical target; group acceptance above applies. |
| `corrections/reclassification/verification.rs` | Compose reclassification checks. Exercise this contract with valid evidence, a substituted or invalid input, and missing or unsupported context; verify deterministic typed outcomes and no false success. | Candidate kernel responsibility; uniqueness review required; group acceptance above applies. |
| `corrections/restatement/mod.rs` | Export restatement evidence contracts. Compile-check reviewed exports; no independent financial predicate. | Exports only; group acceptance above applies. |
| `corrections/restatement/historical_binding.rs` | Bind historical records without mutation. Exercise this contract with valid evidence, a substituted or invalid input, and missing or unsupported context; verify deterministic typed outcomes and no false success. | Candidate kernel responsibility; uniqueness review required; group acceptance above applies. |
| `corrections/restatement/policy_revision.rs` | Bind externally authorised revised policy. Exercise this contract with valid evidence, a substituted or invalid input, and missing or unsupported context; verify deterministic typed outcomes and no false success. | Pure financial evidence contract; no external service; group acceptance above applies. |
| `corrections/restatement/correction_chain.rs` | Verify linked correction continuity. Exercise this contract with valid evidence, a substituted or invalid input, and missing or unsupported context; verify deterministic typed outcomes and no false success. | Candidate kernel responsibility; uniqueness review required; group acceptance above applies. |
| `corrections/restatement/verification.rs` | Compose restatement evidence checks. Exercise this contract with valid evidence, a substituted or invalid input, and missing or unsupported context; verify deterministic typed outcomes and no false success. | Pure financial evidence contract; no external service; group acceptance above applies. |

#### canonicalisation

Candidate trace: LC-003, LC-026, LC-027, LC-033; OVL-145, OVL-212, OVL-213.

Use historical golden bytes; test field omission versus null, ordering, exact decimals and unsupported versions. Common owns primitive encoders; Wire owns transport.

| Path under src/ | Required implementation and acceptance | Boundary |
|---|---|---|
| `canonicalisation/mod.rs` | Export canonical record encoding. Compile-check reviewed exports; no independent financial predicate. | Exports only; group acceptance above applies. |
| `canonicalisation/contract.rs` | Define canonical bytes and supported schema contracts. Exercise this contract with valid evidence, a substituted or invalid input, and missing or unsupported context; verify deterministic typed outcomes and no false success. | Pure financial evidence contract; no external service; group acceptance above applies. |
| `canonicalisation/version.rs` | Select explicit format version; reject unsupported versions. Exercise this contract with valid evidence, a substituted or invalid input, and missing or unsupported context; verify deterministic typed outcomes and no false success. | Candidate kernel responsibility; uniqueness review required; group acceptance above applies. |
| `canonicalisation/encoding.rs` | Compose deterministic encoding using approved primitives. Exercise this contract with valid evidence, a substituted or invalid input, and missing or unsupported context; verify deterministic typed outcomes and no false success. | Candidate kernel responsibility; uniqueness review required; group acceptance above applies. |
| `canonicalisation/ordering.rs` | Define ledger field and collection order; preserve meaningful sequence. Exercise this contract with valid evidence, a substituted or invalid input, and missing or unsupported context; verify deterministic typed outcomes and no false success. | Candidate kernel responsibility; uniqueness review required; group acceptance above applies. |
| `canonicalisation/field_rules.rs` | Specify required, optional, absent and null distinctions. Exercise this contract with valid evidence, a substituted or invalid input, and missing or unsupported context; verify deterministic typed outcomes and no false success. | Candidate kernel responsibility; uniqueness review required; group acceptance above applies. |
| `canonicalisation/amount_encoding.rs` | Encode exact Money without float, rounding or scale loss; delegate generic decimal rules. Verify canonical delegation and identical typed outcomes; no competing implementation. | Delegation/composition only; verify canonical target; group acceptance above applies. |
| `canonicalisation/identifier_encoding.rs` | Encode typed identifiers unambiguously. Exercise this contract with valid evidence, a substituted or invalid input, and missing or unsupported context; verify deterministic typed outcomes and no false success. | Candidate kernel responsibility; uniqueness review required; group acceptance above applies. |
| `canonicalisation/date_encoding.rs` | Encode effective and recorded times with defined precision. Exercise this contract with valid evidence, a substituted or invalid input, and missing or unsupported context; verify deterministic typed outcomes and no false success. | Candidate kernel responsibility; uniqueness review required; group acceptance above applies. |
| `canonicalisation/dimension_encoding.rs` | Encode dimension bindings under schema order. Exercise this contract with valid evidence, a substituted or invalid input, and missing or unsupported context; verify deterministic typed outcomes and no false success. | Pure financial evidence contract; no external service; group acceptance above applies. |
| `canonicalisation/metadata_encoding.rs` | Encode only version-defined committed metadata. Exercise this contract with valid evidence, a substituted or invalid input, and missing or unsupported context; verify deterministic typed outcomes and no false success. | Candidate kernel responsibility; uniqueness review required; group acceptance above applies. |
| `canonicalisation/journal_encoding.rs` | Encode journal fields and movement multiplicity. Exercise this contract with valid evidence, a substituted or invalid input, and missing or unsupported context; verify deterministic typed outcomes and no false success. | Candidate kernel responsibility; uniqueness review required; group acceptance above applies. |
| `canonicalisation/transaction_encoding.rs` | Encode operation identity, effect set and relevant preconditions. Exercise this contract with valid evidence, a substituted or invalid input, and missing or unsupported context; verify deterministic typed outcomes and no false success. | Candidate kernel responsibility; uniqueness review required; group acceptance above applies. |
| `canonicalisation/domain_separation.rs` | Distinguish journal, receipt, checkpoint and proof commitment purposes. Exercise this contract with valid evidence, a substituted or invalid input, and missing or unsupported context; verify deterministic typed outcomes and no false success. | Candidate kernel responsibility; uniqueness review required; group acceptance above applies. |
| `canonicalisation/historical_formats.rs` | Dispatch immutable historical encoding implementations. Exercise this contract with valid evidence, a substituted or invalid input, and missing or unsupported context; verify deterministic typed outcomes and no false success. | Candidate kernel responsibility; uniqueness review required; group acceptance above applies. |
| `canonicalisation/verification.rs` | Verify supplied bytes against applicable schema and test vectors. Exercise this contract with valid evidence, a substituted or invalid input, and missing or unsupported context; verify deterministic typed outcomes and no false success. | Pure financial evidence contract; no external service; group acceptance above applies. |

#### integrity

Candidate trace: LC-025, LC-026, LC-027, LC-028, LC-029; OVL-089, OVL-145, OVL-165, OVL-212, OVL-213.

Test truncation, forks, substituted scope, invalid proofs and untrusted checkpoints; distinguish inclusion from completeness and authenticity. No key custody or consensus.

| Path under src/ | Required implementation and acceptance | Boundary |
|---|---|---|
| `integrity/mod.rs` | Export integrity contracts. Compile-check reviewed exports; no independent financial predicate. | Exports only; group acceptance above applies. |
| `integrity/contract.rs` | Define financial commitment and evidence semantics. Exercise this contract with valid evidence, a substituted or invalid input, and missing or unsupported context; verify deterministic typed outcomes and no false success. | Pure financial evidence contract; no external service; group acceptance above applies. |
| `integrity/digest.rs` | Typed digest binding using approved Common primitive. Exercise this contract with valid evidence, a substituted or invalid input, and missing or unsupported context; verify deterministic typed outcomes and no false success. | Pure financial evidence contract; no external service; group acceptance above applies. |
| `integrity/commitment.rs` | Compose versioned financial commitment bytes and digest. Exercise this contract with valid evidence, a substituted or invalid input, and missing or unsupported context; verify deterministic typed outcomes and no false success. | Candidate kernel responsibility; uniqueness review required; group acceptance above applies. |
| `integrity/algorithm_reference.rs` | Identify approved algorithm. Exercise this contract with valid evidence, a substituted or invalid input, and missing or unsupported context; verify deterministic typed outcomes and no false success. | Candidate kernel responsibility; uniqueness review required; group acceptance above applies. |
| `integrity/algorithm_version.rs` | Bind algorithm revision and reject downgrade. Exercise this contract with valid evidence, a substituted or invalid input, and missing or unsupported context; verify deterministic typed outcomes and no false success. | Candidate kernel responsibility; uniqueness review required; group acceptance above applies. |
| `integrity/genesis.rs` | Define lineage genesis, preserving legacy genesis. Exercise this contract with valid evidence, a substituted or invalid input, and missing or unsupported context; verify deterministic typed outcomes and no false success. | Candidate kernel responsibility; uniqueness review required; group acceptance above applies. |
| `integrity/history/mod.rs` | Export history predicates. Compile-check reviewed exports; no independent financial predicate. | Exports only; group acceptance above applies. |
| `integrity/history/predecessor.rs` | Verify predecessor binding. Exercise this contract with valid evidence, a substituted or invalid input, and missing or unsupported context; verify deterministic typed outcomes and no false success. | Pure financial evidence contract; no external service; group acceptance above applies. |
| `integrity/history/continuity.rs` | Verify sequence continuity. Exercise this contract with valid evidence, a substituted or invalid input, and missing or unsupported context; verify deterministic typed outcomes and no false success. | Candidate kernel responsibility; uniqueness review required; group acceptance above applies. |
| `integrity/history/ordering.rs` | Verify authoritative ordering, not wall-clock sorting. Exercise this contract with valid evidence, a substituted or invalid input, and missing or unsupported context; verify deterministic typed outcomes and no false success. | Candidate kernel responsibility; uniqueness review required; group acceptance above applies. |
| `integrity/history/missing_entries.rs` | Detect gaps relative to supplied boundaries. Exercise this contract with valid evidence, a substituted or invalid input, and missing or unsupported context; verify deterministic typed outcomes and no false success. | Pure financial evidence contract; no external service; group acceptance above applies. |
| `integrity/history/duplicate_entries.rs` | Detect duplicate identities or sequence positions. Exercise this contract with valid evidence, a substituted or invalid input, and missing or unsupported context; verify deterministic typed outcomes and no false success. | Candidate kernel responsibility; uniqueness review required; group acceptance above applies. |
| `integrity/history/fork_detection.rs` | Identify incompatible commitments at same lineage position. Exercise this contract with valid evidence, a substituted or invalid input, and missing or unsupported context; verify deterministic typed outcomes and no false success. | Candidate kernel responsibility; uniqueness review required; group acceptance above applies. |
| `integrity/history/verification.rs` | Compose history predicates. Exercise this contract with valid evidence, a substituted or invalid input, and missing or unsupported context; verify deterministic typed outcomes and no false success. | Candidate kernel responsibility; uniqueness review required; group acceptance above applies. |
| `integrity/hash_chains/mod.rs` | Export chain contracts. Compile-check reviewed exports; no independent financial predicate. | Exports only; group acceptance above applies. |
| `integrity/hash_chains/legacy.rs` | Preserve historical chain algorithm and canonical bytes. Exercise this contract with valid evidence, a substituted or invalid input, and missing or unsupported context; verify deterministic typed outcomes and no false success. | Candidate kernel responsibility; uniqueness review required; group acceptance above applies. |
| `integrity/hash_chains/versioned_chain.rs` | Compose approved versioned chain links. Exercise this contract with valid evidence, a substituted or invalid input, and missing or unsupported context; verify deterministic typed outcomes and no false success. | Candidate kernel responsibility; uniqueness review required; group acceptance above applies. |
| `integrity/hash_chains/entry_commitment.rs` | Delegate to integrity/commitment.rs. Verify canonical delegation and identical typed outcomes; no competing implementation. | Delegation/composition only; verify canonical target; group acceptance above applies. |
| `integrity/hash_chains/chain_head.rs` | Bind current head and sequence evidence. Exercise this contract with valid evidence, a substituted or invalid input, and missing or unsupported context; verify deterministic typed outcomes and no false success. | Pure financial evidence contract; no external service; group acceptance above applies. |
| `integrity/hash_chains/chain_segment.rs` | Represent bounded history segment and endpoints. Exercise this contract with valid evidence, a substituted or invalid input, and missing or unsupported context; verify deterministic typed outcomes and no false success. | Candidate kernel responsibility; uniqueness review required; group acceptance above applies. |
| `integrity/hash_chains/verification.rs` | Verify chain links using history predicates. Exercise this contract with valid evidence, a substituted or invalid input, and missing or unsupported context; verify deterministic typed outcomes and no false success. | Candidate kernel responsibility; uniqueness review required; group acceptance above applies. |
| `integrity/merkle/mod.rs` | Conditional approved Merkle profile exports. Compile-check reviewed exports; no independent financial predicate. | Exports only; group acceptance above applies. |
| `integrity/merkle/leaf.rs` | Bind financial commitment to domain-separated leaf. Exercise this contract with valid evidence, a substituted or invalid input, and missing or unsupported context; verify deterministic typed outcomes and no false success. | Candidate kernel responsibility; uniqueness review required; group acceptance above applies. |
| `integrity/merkle/node.rs` | Compose domain-separated node digest. Exercise this contract with valid evidence, a substituted or invalid input, and missing or unsupported context; verify deterministic typed outcomes and no false success. | Candidate kernel responsibility; uniqueness review required; group acceptance above applies. |
| `integrity/merkle/root.rs` | Bind root to ordered history and tree size. Exercise this contract with valid evidence, a substituted or invalid input, and missing or unsupported context; verify deterministic typed outcomes and no false success. | Candidate kernel responsibility; uniqueness review required; group acceptance above applies. |
| `integrity/merkle/construction.rs` | Construct approved tree profile deterministically. Exercise this contract with valid evidence, a substituted or invalid input, and missing or unsupported context; verify deterministic typed outcomes and no false success. | Candidate kernel responsibility; uniqueness review required; group acceptance above applies. |
| `integrity/merkle/incremental.rs` | Extend approved tree state without rewriting history. Exercise this contract with valid evidence, a substituted or invalid input, and missing or unsupported context; verify deterministic typed outcomes and no false success. | Candidate kernel responsibility; uniqueness review required; group acceptance above applies. |
| `integrity/merkle/verification.rs` | Verify root and path using approved profile. Exercise this contract with valid evidence, a substituted or invalid input, and missing or unsupported context; verify deterministic typed outcomes and no false success. | Candidate kernel responsibility; uniqueness review required; group acceptance above applies. |
| `integrity/checkpoints/mod.rs` | Export checkpoint evidence contracts. Compile-check reviewed exports; no independent financial predicate. | Exports only; group acceptance above applies. |
| `integrity/checkpoints/model.rs` | Represent scope, lineage, head, sequence and format. Exercise this contract with valid evidence, a substituted or invalid input, and missing or unsupported context; verify deterministic typed outcomes and no false success. | Candidate kernel responsibility; uniqueness review required; group acceptance above applies. |
| `integrity/checkpoints/history_binding.rs` | Bind checkpoint to committed history. Exercise this contract with valid evidence, a substituted or invalid input, and missing or unsupported context; verify deterministic typed outcomes and no false success. | Candidate kernel responsibility; uniqueness review required; group acceptance above applies. |
| `integrity/checkpoints/sequence_binding.rs` | Verify covered sequence boundary. Exercise this contract with valid evidence, a substituted or invalid input, and missing or unsupported context; verify deterministic typed outcomes and no false success. | Candidate kernel responsibility; uniqueness review required; group acceptance above applies. |
| `integrity/checkpoints/trusted_reference.rs` | Consume independently established trust evidence. Exercise this contract with valid evidence, a substituted or invalid input, and missing or unsupported context; verify deterministic typed outcomes and no false success. | Pure financial evidence contract; no external service; group acceptance above applies. |
| `integrity/checkpoints/signed_evidence.rs` | Bind externally verified signature evidence; no key management. Exercise this contract with valid evidence, a substituted or invalid input, and missing or unsupported context; verify deterministic typed outcomes and no false success. | Pure financial evidence contract; no external service; group acceptance above applies. |
| `integrity/checkpoints/verification.rs` | Verify checkpoint correspondence and distinguish untrusted anchors. Exercise this contract with valid evidence, a substituted or invalid input, and missing or unsupported context; verify deterministic typed outcomes and no false success. | Candidate kernel responsibility; uniqueness review required; group acceptance above applies. |
| `integrity/proofs/mod.rs` | Export financial proof contracts. Compile-check reviewed exports; no independent financial predicate. | Exports only; group acceptance above applies. |
| `integrity/proofs/inclusion.rs` | Verify entry inclusion using approved commitment profile. Exercise this contract with valid evidence, a substituted or invalid input, and missing or unsupported context; verify deterministic typed outcomes and no false success. | Candidate kernel responsibility; uniqueness review required; group acceptance above applies. |
| `integrity/proofs/consistency.rs` | Verify append-only extension evidence. Exercise this contract with valid evidence, a substituted or invalid input, and missing or unsupported context; verify deterministic typed outcomes and no false success. | Pure financial evidence contract; no external service; group acceptance above applies. |
| `integrity/proofs/completeness.rs` | Verify claimed coverage against trusted boundaries; inclusion alone is insufficient. Exercise this contract with valid evidence, a substituted or invalid input, and missing or unsupported context; verify deterministic typed outcomes and no false success. | Candidate kernel responsibility; uniqueness review required; group acceptance above applies. |
| `integrity/proofs/history_segment.rs` | Verify segment endpoints and continuity. Exercise this contract with valid evidence, a substituted or invalid input, and missing or unsupported context; verify deterministic typed outcomes and no false success. | Candidate kernel responsibility; uniqueness review required; group acceptance above applies. |
| `integrity/proofs/proof_version.rs` | Dispatch supported proof formats. Exercise this contract with valid evidence, a substituted or invalid input, and missing or unsupported context; verify deterministic typed outcomes and no false success. | Candidate kernel responsibility; uniqueness review required; group acceptance above applies. |
| `integrity/proofs/verification.rs` | Compose proof predicates and report evidence limitations. Exercise this contract with valid evidence, a substituted or invalid input, and missing or unsupported context; verify deterministic typed outcomes and no false success. | Pure financial evidence contract; no external service; group acceptance above applies. |
| `integrity/privacy_proofs/mod.rs` | Conditional privacy proof contracts, not a new cryptographic engine. Compile-check reviewed exports; no independent financial predicate. | Exports only; group acceptance above applies. |
| `integrity/privacy_proofs/statement.rs` | Define financial statement being proven. Exercise this contract with valid evidence, a substituted or invalid input, and missing or unsupported context; verify deterministic typed outcomes and no false success. | Candidate kernel responsibility; uniqueness review required; group acceptance above applies. |
| `integrity/privacy_proofs/public_inputs.rs` | Bind explicit public inputs with minimal disclosure. Exercise this contract with valid evidence, a substituted or invalid input, and missing or unsupported context; verify deterministic typed outcomes and no false success. | Candidate kernel responsibility; uniqueness review required; group acceptance above applies. |
| `integrity/privacy_proofs/commitment_binding.rs` | Bind statement to authoritative financial commitment. Exercise this contract with valid evidence, a substituted or invalid input, and missing or unsupported context; verify deterministic typed outcomes and no false success. | Candidate kernel responsibility; uniqueness review required; group acceptance above applies. |
| `integrity/privacy_proofs/provider_contract.rs` | Specify approved external proof verification evidence. Exercise this contract with valid evidence, a substituted or invalid input, and missing or unsupported context; verify deterministic typed outcomes and no false success. | Pure financial evidence contract; no external service; group acceptance above applies. |
| `integrity/privacy_proofs/verification.rs` | Verify evidence binding; unsupported provider or profile refuses explicitly. Exercise this contract with valid evidence, a substituted or invalid input, and missing or unsupported context; verify deterministic typed outcomes and no false success. | Pure financial evidence contract; no external service; group acceptance above applies. |



### 88.8 Detailed file contracts — temporal, concurrency, persistence, distributed, offline, security, reconciliation and recovery

Preserve all section 88 responsibilities and alias dispositions. These are proposed acceptance refinements, not executed tests. Group trace links are candidate mappings to the frozen master register; external findings retain their owners.

#### temporal

Candidate trace: LC-019, LC-021, LC-033, LC-034; OVL-214, OVL-228, OVL-234.

Test a backdated event recorded after the reporting cutoff, a changed policy revision and a correction. Effective time must not imply commit order; historical queries remain Ledger-services and storage remains Database.

| Path under src/ | Required implementation and acceptance | Boundary |
|---|---|---|
| `temporal/mod.rs` | Export temporal contracts. Compile-check exports; no independent predicate. | Exports only; group acceptance above applies. |
| `temporal/effective_date.rs` | Bind supplied recognition date to the journal; validate using Common. Test valid evidence, changed or mismatched evidence and missing evidence; require deterministic typed outcome without false success. | Pure financial evidence contract; no external service; group acceptance above applies. |
| `temporal/recording_time.rs` | Bind authoritative recording timestamp, not caller clock. Test valid evidence, changed or mismatched evidence and missing evidence; require deterministic typed outcome without false success. | Candidate kernel responsibility; uniqueness review required; group acceptance above applies. |
| `temporal/transaction_time.rs` | Bind source occurrence time independently of commit order. Test valid evidence, changed or mismatched evidence and missing evidence; require deterministic typed outcome without false success. | Candidate kernel responsibility; uniqueness review required; group acceptance above applies. |
| `temporal/approval_reference.rs` | Reference approval time evidence from security contracts. Test valid evidence, changed or mismatched evidence and missing evidence; require deterministic typed outcome without false success. | Pure financial evidence contract; no external service; group acceptance above applies. |
| `temporal/synchronisation_reference.rs` | Preserve external replication occurrence evidence without changing financial dates. Test valid evidence, changed or mismatched evidence and missing evidence; require deterministic typed outcome without false success. | Pure financial evidence contract; no external service; group acceptance above applies. |
| `temporal/valid_interval.rs` | Validate effective applicability interval using Common interval semantics. Test valid evidence, changed or mismatched evidence and missing evidence; require deterministic typed outcome without false success. | Candidate kernel responsibility; uniqueness review required; group acceptance above applies. |
| `temporal/revision_interval.rs` | Bind historical revision applicability; do not mutate committed records. Test valid evidence, changed or mismatched evidence and missing evidence; require deterministic typed outcome without false success. | Candidate kernel responsibility; uniqueness review required; group acceptance above applies. |
| `temporal/historical_policy.rs` | Reference policy revision effective for the financial event. Test valid evidence, changed or mismatched evidence and missing evidence; require deterministic typed outcome without false success. | Pure financial evidence contract; no external service; group acceptance above applies. |
| `temporal/historical_classification.rs` | Bind historical dimension/classification revision. Test valid evidence, changed or mismatched evidence and missing evidence; require deterministic typed outcome without false success. | Candidate kernel responsibility; uniqueness review required; group acceptance above applies. |
| `temporal/historical_rate.rs` | Delegate rate identity validation to currency contracts. Test valid evidence, changed or mismatched evidence and missing evidence; require deterministic typed outcome without false success. | Delegation/composition only; verify canonical target; group acceptance above applies. |
| `temporal/bitemporal/mod.rs` | Export effective/recorded history contracts. Compile-check exports; no independent predicate. | Exports only; group acceptance above applies. |
| `temporal/bitemporal/model.rs` | Represent the two temporal axes and sequence evidence. Test valid evidence, changed or mismatched evidence and missing evidence; require deterministic typed outcome without false success. | Pure financial evidence contract; no external service; group acceptance above applies. |
| `temporal/bitemporal/effective_history.rs` | Validate supplied effective-history membership. Test valid evidence, changed or mismatched evidence and missing evidence; require deterministic typed outcome without false success. | Pure financial evidence contract; no external service; group acceptance above applies. |
| `temporal/bitemporal/recorded_history.rs` | Validate supplied recording cutoff and commitment order. Test valid evidence, changed or mismatched evidence and missing evidence; require deterministic typed outcome without false success. | Pure financial evidence contract; no external service; group acceptance above applies. |
| `temporal/bitemporal/correction_history.rs` | Bind subsequent corrections to original history without replacement. Test valid evidence, changed or mismatched evidence and missing evidence; require deterministic typed outcome without false success. | Candidate kernel responsibility; uniqueness review required; group acceptance above applies. |
| `temporal/bitemporal/verification.rs` | Compose temporal evidence checks. Test valid evidence, changed or mismatched evidence and missing evidence; require deterministic typed outcome without false success. | Pure financial evidence contract; no external service; group acceptance above applies. |
| `temporal/verification.rs` | Report temporal integrity or missing evidence. Test valid evidence, changed or mismatched evidence and missing evidence; require deterministic typed outcome without false success. | Pure financial evidence contract; no external service; group acceptance above applies. |

#### concurrency_contracts

Candidate trace: LC-021, LC-022, LC-024, LC-044; OVL-214, OVL-217, OVL-221, OVL-222, OVL-231, OVL-274, OVL-279.

Exercise competing commits from the same head, period closure and concurrent reversal. At most one incompatible commit succeeds; stale plans require fresh validation. Database executes isolation; Runtime schedules retries.

| Path under src/ | Required implementation and acceptance | Boundary |
|---|---|---|
| `concurrency_contracts/mod.rs` | Export concurrency evidence contracts. Compile-check exports; no independent predicate. | Exports only; group acceptance above applies. |
| `concurrency_contracts/state_version.rs` | Typed authoritative state revision using Common primitives. Test valid evidence, changed or mismatched evidence and missing evidence; require deterministic typed outcome without false success. | Candidate kernel responsibility; uniqueness review required; group acceptance above applies. |
| `concurrency_contracts/expected_state.rs` | Bind expected head, sequence and relevant state revisions. Test valid evidence, changed or mismatched evidence and missing evidence; require deterministic typed outcome without false success. | Candidate kernel responsibility; uniqueness review required; group acceptance above applies. |
| `concurrency_contracts/preconditions.rs` | Compose required commit predicates; reuse posting preconditions. Test valid evidence, changed or mismatched evidence and missing evidence; require deterministic typed outcome without false success. | Delegation/composition only; verify canonical target; group acceptance above applies. |
| `concurrency_contracts/read_dependencies.rs` | Identify account, period, policy, authority and history facts relied upon. Test valid evidence, changed or mismatched evidence and missing evidence; require deterministic typed outcome without false success. | Candidate kernel responsibility; uniqueness review required; group acceptance above applies. |
| `concurrency_contracts/write_effects.rs` | Reference transaction effect set, not a second write plan. Test valid evidence, changed or mismatched evidence and missing evidence; require deterministic typed outcome without false success. | Pure financial evidence contract; no external service; group acceptance above applies. |
| `concurrency_contracts/conflict.rs` | Represent observed mismatch without financial success. Test valid evidence, changed or mismatched evidence and missing evidence; require deterministic typed outcome without false success. | Candidate kernel responsibility; uniqueness review required; group acceptance above applies. |
| `concurrency_contracts/conflict_classification.rs` | Distinguish stale state, duplicate, authority change and divergent history. Test valid evidence, changed or mismatched evidence and missing evidence; require deterministic typed outcome without false success. | Candidate kernel responsibility; uniqueness review required; group acceptance above applies. |
| `concurrency_contracts/compare_and_swap.rs` | Define expected-state equality and required atomic outcome. Test valid evidence, changed or mismatched evidence and missing evidence; require deterministic typed outcome without false success. | Candidate kernel responsibility; uniqueness review required; group acceptance above applies. |
| `concurrency_contracts/fencing.rs` | Bind externally issued authority epoch/fence to the plan. Test valid evidence, changed or mismatched evidence and missing evidence; require deterministic typed outcome without false success. | Pure financial evidence contract; no external service; group acceptance above applies. |
| `concurrency_contracts/isolation_requirements.rs` | Specify protected financial dependencies and prohibited anomalies. Test valid evidence, changed or mismatched evidence and missing evidence; require deterministic typed outcome without false success. | Candidate kernel responsibility; uniqueness review required; group acceptance above applies. |
| `concurrency_contracts/serialisation_requirements.rs` | Require equivalent invariant-preserving serial execution where needed. Test valid evidence, changed or mismatched evidence and missing evidence; require deterministic typed outcome without false success. | Candidate kernel responsibility; uniqueness review required; group acceptance above applies. |
| `concurrency_contracts/snapshot_binding.rs` | Bind all context facts to compatible authoritative snapshots. Test valid evidence, changed or mismatched evidence and missing evidence; require deterministic typed outcome without false success. | Candidate kernel responsibility; uniqueness review required; group acceptance above applies. |
| `concurrency_contracts/atomic_group.rs` | Reference transaction/atomic_group.rs; no duplicate group implementation. Test valid evidence, changed or mismatched evidence and missing evidence; require deterministic typed outcome without false success. | Pure financial evidence contract; no external service; group acceptance above applies. |
| `concurrency_contracts/stale_validation.rs` | Reject plans whose required state has changed. Test valid evidence, changed or mismatched evidence and missing evidence; require deterministic typed outcome without false success. | Candidate kernel responsibility; uniqueness review required; group acceptance above applies. |
| `concurrency_contracts/retry_equivalence.rs` | Delegate payload identity to transaction/idempotency; require fresh validation when state changes. Test valid evidence, changed or mismatched evidence and missing evidence; require deterministic typed outcome without false success. | Delegation/composition only; verify canonical target; group acceptance above applies. |
| `concurrency_contracts/concurrent_reversal.rs` | Require atomic uniqueness of full reversal and applicable remaining-effect checks. Test valid evidence, changed or mismatched evidence and missing evidence; require deterministic typed outcome without false success. | Candidate kernel responsibility; uniqueness review required; group acceptance above applies. |
| `concurrency_contracts/concurrent_period_closure.rs` | Require period revision and eligibility at commit. Test valid evidence, changed or mismatched evidence and missing evidence; require deterministic typed outcome without false success. | Candidate kernel responsibility; uniqueness review required; group acceptance above applies. |
| `concurrency_contracts/verification.rs` | Verify supplied commit evidence against preconditions. Test valid evidence, changed or mismatched evidence and missing evidence; require deterministic typed outcome without false success. | Pure financial evidence contract; no external service; group acceptance above applies. |

#### persistence_contracts

Candidate trace: LC-012, LC-023, LC-024, LC-025, LC-029, LC-049; OVL-215, OVL-220, OVL-221, OVL-224, OVL-226, OVL-230, OVL-246, OVL-247, OVL-279.

Inject failure before and after durable commit, including lost acknowledgement. No partial effect set or invented receipt; resolve unknown outcome by durable operation identity. Database owns execution and backend capability evidence.

| Path under src/ | Required implementation and acceptance | Boundary |
|---|---|---|
| `persistence_contracts/mod.rs` | Export backend-neutral requirements. Compile-check exports; no independent predicate. | Exports only; group acceptance above applies. |
| `persistence_contracts/immutable_record.rs` | Reference immutable model and prohibit destructive updates. Test valid evidence, changed or mismatched evidence and missing evidence; require deterministic typed outcome without false success. | Pure financial evidence contract; no external service; group acceptance above applies. |
| `persistence_contracts/append_contract.rs` | Require append-only authoritative financial history. Test valid evidence, changed or mismatched evidence and missing evidence; require deterministic typed outcome without false success. | Candidate kernel responsibility; uniqueness review required; group acceptance above applies. |
| `persistence_contracts/atomic_commit.rs` | Require all effects, head, uniqueness and idempotency outcome in one atomic boundary. Test valid evidence, changed or mismatched evidence and missing evidence; require deterministic typed outcome without false success. | Candidate kernel responsibility; uniqueness review required; group acceptance above applies. |
| `persistence_contracts/durability_requirements.rs` | Specify declared failure model and evidence required before final acknowledgement. Test valid evidence, changed or mismatched evidence and missing evidence; require deterministic typed outcome without false success. | Pure financial evidence contract; no external service; group acceptance above applies. |
| `persistence_contracts/uniqueness_requirements.rs` | Require scoped journal, operation and reversal uniqueness. Test valid evidence, changed or mismatched evidence and missing evidence; require deterministic typed outcome without false success. | Candidate kernel responsibility; uniqueness review required; group acceptance above applies. |
| `persistence_contracts/sequence_requirements.rs` | Require checked progression under the approved sequence profile. Test valid evidence, changed or mismatched evidence and missing evidence; require deterministic typed outcome without false success. | Candidate kernel responsibility; uniqueness review required; group acceptance above applies. |
| `persistence_contracts/predecessor_requirements.rs` | Delegate predecessor verification to integrity history. Test valid evidence, changed or mismatched evidence and missing evidence; require deterministic typed outcome without false success. | Delegation/composition only; verify canonical target; group acceptance above applies. |
| `persistence_contracts/commit_receipt.rs` | Reference canonical transaction receipt; no competing receipt type. Test valid evidence, changed or mismatched evidence and missing evidence; require deterministic typed outcome without false success. | Pure financial evidence contract; no external service; group acceptance above applies. |
| `persistence_contracts/snapshot_contract.rs` | Bind snapshot scope, revision and completeness evidence. Test valid evidence, changed or mismatched evidence and missing evidence; require deterministic typed outcome without false success. | Pure financial evidence contract; no external service; group acceptance above applies. |
| `persistence_contracts/history_completeness.rs` | Delegate completeness proof to integrity verification. Test valid evidence, changed or mismatched evidence and missing evidence; require deterministic typed outcome without false success. | Delegation/composition only; verify canonical target; group acceptance above applies. |
| `persistence_contracts/projection_consistency.rs` | Require derived views to identify source head and freshness. Test valid evidence, changed or mismatched evidence and missing evidence; require deterministic typed outcome without false success. | Candidate kernel responsibility; uniqueness review required; group acceptance above applies. |
| `persistence_contracts/migration_requirements.rs` | Require historical meaning and commitment preservation. Test valid evidence, changed or mismatched evidence and missing evidence; require deterministic typed outcome without false success. | Candidate kernel responsibility; uniqueness review required; group acceptance above applies. |
| `persistence_contracts/corruption_evidence.rs` | Represent malformed or inconsistent persisted financial records. Test valid evidence, changed or mismatched evidence and missing evidence; require deterministic typed outcome without false success. | Candidate kernel responsibility; uniqueness review required; group acceptance above applies. |
| `persistence_contracts/verification.rs` | Check supplied persistence evidence, not perform storage operations. Test valid evidence, changed or mismatched evidence and missing evidence; require deterministic typed outcome without false success. | Pure financial evidence contract; no external service; group acceptance above applies. |

#### distributed_contracts

Candidate trace: LC-024, LC-025, LC-028, LC-029, LC-032; OVL-221, OVL-247, OVL-249.

Test conflicting heads, stale authority epoch, missing participant and duplicate receipt. Finality requires all required distinct participant commitments; no consensus, transport or coordination engine in Core.

| Path under src/ | Required implementation and acceptance | Boundary |
|---|---|---|
| `distributed_contracts/mod.rs` | Export distributed financial evidence. Compile-check exports; no independent predicate. | Exports only; group acceptance above applies. |
| `distributed_contracts/authority_reference.rs` | Bind approved authority and epoch; no election. Test valid evidence, changed or mismatched evidence and missing evidence; require deterministic typed outcome without false success. | Candidate kernel responsibility; uniqueness review required; group acceptance above applies. |
| `distributed_contracts/replica_reference.rs` | Identify supplied replica evidence. Test valid evidence, changed or mismatched evidence and missing evidence; require deterministic typed outcome without false success. | Pure financial evidence contract; no external service; group acceptance above applies. |
| `distributed_contracts/ledger_identity.rs` | Bind permanent ledger lineage and Book scope. Test valid evidence, changed or mismatched evidence and missing evidence; require deterministic typed outcome without false success. | Candidate kernel responsibility; uniqueness review required; group acceptance above applies. |
| `distributed_contracts/partition_reference.rs` | Identify declared partition context without network discovery. Test valid evidence, changed or mismatched evidence and missing evidence; require deterministic typed outcome without false success. | Candidate kernel responsibility; uniqueness review required; group acceptance above applies. |
| `distributed_contracts/sequence_binding.rs` | Reuse authoritative sequence and predecessor checks. Test valid evidence, changed or mismatched evidence and missing evidence; require deterministic typed outcome without false success. | Delegation/composition only; verify canonical target; group acceptance above applies. |
| `distributed_contracts/causal_evidence.rs` | Bind supplied causal dependencies, not infer from wall clocks. Test valid evidence, changed or mismatched evidence and missing evidence; require deterministic typed outcome without false success. | Pure financial evidence contract; no external service; group acceptance above applies. |
| `distributed_contracts/ordering_requirements.rs` | Require approved lineage ordering and reject ambiguous finality. Test valid evidence, changed or mismatched evidence and missing evidence; require deterministic typed outcome without false success. | Candidate kernel responsibility; uniqueness review required; group acceptance above applies. |
| `distributed_contracts/fencing_requirements.rs` | Delegate fence binding to concurrency contracts. Test valid evidence, changed or mismatched evidence and missing evidence; require deterministic typed outcome without false success. | Delegation/composition only; verify canonical target; group acceptance above applies. |
| `distributed_contracts/checkpoint_agreement.rs` | Compare verified checkpoints under the same scope/profile. Test valid evidence, changed or mismatched evidence and missing evidence; require deterministic typed outcome without false success. | Candidate kernel responsibility; uniqueness review required; group acceptance above applies. |
| `distributed_contracts/conflicting_history.rs` | Identify incompatible authoritative branches without selecting a winner. Test valid evidence, changed or mismatched evidence and missing evidence; require deterministic typed outcome without false success. | Candidate kernel responsibility; uniqueness review required; group acceptance above applies. |
| `distributed_contracts/finality_evidence.rs` | Require approved authority evidence and durable participant receipts. Test valid evidence, changed or mismatched evidence and missing evidence; require deterministic typed outcome without false success. | Pure financial evidence contract; no external service; group acceptance above applies. |
| `distributed_contracts/replication/mod.rs` | Export financial segment contracts. Compile-check exports; no independent predicate. | Exports only; group acceptance above applies. |
| `distributed_contracts/replication/segment_contract.rs` | Bind segment scope, start/end and format. Test valid evidence, changed or mismatched evidence and missing evidence; require deterministic typed outcome without false success. | Candidate kernel responsibility; uniqueness review required; group acceptance above applies. |
| `distributed_contracts/replication/completeness.rs` | Reuse integrity completeness checks. Test valid evidence, changed or mismatched evidence and missing evidence; require deterministic typed outcome without false success. | Delegation/composition only; verify canonical target; group acceptance above applies. |
| `distributed_contracts/replication/predecessor_binding.rs` | Verify segment joins against trusted head. Test valid evidence, changed or mismatched evidence and missing evidence; require deterministic typed outcome without false success. | Candidate kernel responsibility; uniqueness review required; group acceptance above applies. |
| `distributed_contracts/replication/verification.rs` | Compose segment checks; no transfer. Test valid evidence, changed or mismatched evidence and missing evidence; require deterministic typed outcome without false success. | Candidate kernel responsibility; uniqueness review required; group acceptance above applies. |
| `distributed_contracts/cross_ledger/mod.rs` | Export participant effect contracts. Compile-check exports; no independent predicate. | Exports only; group acceptance above applies. |
| `distributed_contracts/cross_ledger/transaction_binding.rs` | Bind workflow identity and declared participant set. Test valid evidence, changed or mismatched evidence and missing evidence; require deterministic typed outcome without false success. | Candidate kernel responsibility; uniqueness review required; group acceptance above applies. |
| `distributed_contracts/cross_ledger/participant_reference.rs` | Identify independently authoritative ledgers. Test valid evidence, changed or mismatched evidence and missing evidence; require deterministic typed outcome without false success. | Candidate kernel responsibility; uniqueness review required; group acceptance above applies. |
| `distributed_contracts/cross_ledger/effect_commitment.rs` | Bind each participant's exact financial effects. Test valid evidence, changed or mismatched evidence and missing evidence; require deterministic typed outcome without false success. | Candidate kernel responsibility; uniqueness review required; group acceptance above applies. |
| `distributed_contracts/cross_ledger/outcome_evidence.rs` | Verify declared outcome against required receipts. Test valid evidence, changed or mismatched evidence and missing evidence; require deterministic typed outcome without false success. | Candidate kernel responsibility; uniqueness review required; group acceptance above applies. |
| `distributed_contracts/cross_ledger/partial_commit.rs` | Identify committed subset without false atomicity. Test valid evidence, changed or mismatched evidence and missing evidence; require deterministic typed outcome without false success. | Candidate kernel responsibility; uniqueness review required; group acceptance above applies. |
| `distributed_contracts/cross_ledger/verification.rs` | Compose participant verification results. Test valid evidence, changed or mismatched evidence and missing evidence; require deterministic typed outcome without false success. | Candidate kernel responsibility; uniqueness review required; group acceptance above applies. |

#### offline_contracts

Candidate trace: LC-022, LC-025, LC-031, LC-045, LC-046; OVL-249, OVL-256, OVL-259.

Test standalone authoritative posting without internet, disconnected shared replica with expired delegation, and replay of changed payload. Preserve origin and provisional status; encrypted replication is not commitment. Offline-sync owns conflict resolution.

| Path under src/ | Required implementation and acceptance | Boundary |
|---|---|---|
| `offline_contracts/mod.rs` | Export offline financial contracts. Compile-check exports; no independent predicate. | Exports only; group acceptance above applies. |
| `offline_contracts/authority_model.rs` | Distinguish independent authority, delegated authority and provisional replica. Test valid evidence, changed or mismatched evidence and missing evidence; require deterministic typed outcome without false success. | Delegation/composition only; verify canonical target; group acceptance above applies. |
| `offline_contracts/local_ledger_identity.rs` | Reuse permanent ledger lineage identity. Test valid evidence, changed or mismatched evidence and missing evidence; require deterministic typed outcome without false success. | Delegation/composition only; verify canonical target; group acceptance above applies. |
| `offline_contracts/replica_identity.rs` | Bind replica reference from distributed contracts. Test valid evidence, changed or mismatched evidence and missing evidence; require deterministic typed outcome without false success. | Pure financial evidence contract; no external service; group acceptance above applies. |
| `offline_contracts/device_reference.rs` | Bind authoritative device identity evidence. Test valid evidence, changed or mismatched evidence and missing evidence; require deterministic typed outcome without false success. | Pure financial evidence contract; no external service; group acceptance above applies. |
| `offline_contracts/delegated_authority_evidence.rs` | Verify supplied scope, epoch and applicable validity constraints. Test valid evidence, changed or mismatched evidence and missing evidence; require deterministic typed outcome without false success. | Pure financial evidence contract; no external service; group acceptance above applies. |
| `offline_contracts/local_sequence.rs` | Bind local sequence to approved lineage; no invented global order. Test valid evidence, changed or mismatched evidence and missing evidence; require deterministic typed outcome without false success. | Candidate kernel responsibility; uniqueness review required; group acceptance above applies. |
| `offline_contracts/provisional_effect.rs` | Represent uncommitted intent distinctly from final journal. Test valid evidence, changed or mismatched evidence and missing evidence; require deterministic typed outcome without false success. | Candidate kernel responsibility; uniqueness review required; group acceptance above applies. |
| `offline_contracts/authoritative_effect.rs` | Require normal commitment plan and durable receipt for local finality. Test valid evidence, changed or mismatched evidence and missing evidence; require deterministic typed outcome without false success. | Candidate kernel responsibility; uniqueness review required; group acceptance above applies. |
| `offline_contracts/origin_binding.rs` | Preserve origin and operation identity across synchronization. Test valid evidence, changed or mismatched evidence and missing evidence; require deterministic typed outcome without false success. | Candidate kernel responsibility; uniqueness review required; group acceptance above applies. |
| `offline_contracts/duplicate_equivalence.rs` | Reuse transaction idempotency equivalence. Test valid evidence, changed or mismatched evidence and missing evidence; require deterministic typed outcome without false success. | Delegation/composition only; verify canonical target; group acceptance above applies. |
| `offline_contracts/conflict_classification.rs` | Reuse concurrency and distributed conflict categories. Test valid evidence, changed or mismatched evidence and missing evidence; require deterministic typed outcome without false success. | Delegation/composition only; verify canonical target; group acceptance above applies. |
| `offline_contracts/history_segment.rs` | Reuse distributed segment contract. Test valid evidence, changed or mismatched evidence and missing evidence; require deterministic typed outcome without false success. | Delegation/composition only; verify canonical target; group acceptance above applies. |
| `offline_contracts/reconciliation_evidence.rs` | Bind verified imported history and externally resolved conflict outcome. Test valid evidence, changed or mismatched evidence and missing evidence; require deterministic typed outcome without false success. | Pure financial evidence contract; no external service; group acceptance above applies. |
| `offline_contracts/rejection_evidence.rs` | Preserve refusal reason without inventing financial effects. Test valid evidence, changed or mismatched evidence and missing evidence; require deterministic typed outcome without false success. | Candidate kernel responsibility; uniqueness review required; group acceptance above applies. |
| `offline_contracts/recovery_evidence.rs` | Reference recovery verification evidence. Test valid evidence, changed or mismatched evidence and missing evidence; require deterministic typed outcome without false success. | Pure financial evidence contract; no external service; group acceptance above applies. |
| `offline_contracts/verification.rs` | Compose offline authority and financial integrity checks. Test valid evidence, changed or mismatched evidence and missing evidence; require deterministic typed outcome without false success. | Candidate kernel responsibility; uniqueness review required; group acceptance above applies. |

#### security_contracts

Candidate trace: LC-010, LC-021, LC-022, LC-037, LC-041; OVL-214, OVL-226, OVL-229, OVL-271.

Test changed intent after approval, wrong Book, revoked authority and missing evidence. Refuse final commitment on invalid or indeterminate evidence; Identity, access control and Security supply authoritative decisions.

| Path under src/ | Required implementation and acceptance | Boundary |
|---|---|---|
| `security_contracts/mod.rs` | Export financial evidence bindings. Compile-check exports; no independent predicate. | Exports only; group acceptance above applies. |
| `security_contracts/actor_reference.rs` | Bind authenticated principal reference supplied by authority. Test valid evidence, changed or mismatched evidence and missing evidence; require deterministic typed outcome without false success. | Pure financial evidence contract; no external service; group acceptance above applies. |
| `security_contracts/authorisation_binding.rs` | Bind authoritative permission result to operation and scope. Test valid evidence, changed or mismatched evidence and missing evidence; require deterministic typed outcome without false success. | Candidate kernel responsibility; uniqueness review required; group acceptance above applies. |
| `security_contracts/policy_binding.rs` | Bind applicable security policy revision and decision evidence. Test valid evidence, changed or mismatched evidence and missing evidence; require deterministic typed outcome without false success. | Pure financial evidence contract; no external service; group acceptance above applies. |
| `security_contracts/approval_binding.rs` | Bind maker-checker or multi-person approval to exact canonical intent. Test valid evidence, changed or mismatched evidence and missing evidence; require deterministic typed outcome without false success. | Candidate kernel responsibility; uniqueness review required; group acceptance above applies. |
| `security_contracts/transaction_binding.rs` | Reuse operation fingerprint and financial effect binding. Test valid evidence, changed or mismatched evidence and missing evidence; require deterministic typed outcome without false success. | Delegation/composition only; verify canonical target; group acceptance above applies. |
| `security_contracts/source_binding.rs` | Bind originating document/event evidence without storing documents. Test valid evidence, changed or mismatched evidence and missing evidence; require deterministic typed outcome without false success. | Pure financial evidence contract; no external service; group acceptance above applies. |
| `security_contracts/signature_evidence.rs` | Consume approved signature verification evidence; no signature engine. Test valid evidence, changed or mismatched evidence and missing evidence; require deterministic typed outcome without false success. | Pure financial evidence contract; no external service; group acceptance above applies. |
| `security_contracts/key_reference.rs` | Preserve historical key identity and verification profile. Test valid evidence, changed or mismatched evidence and missing evidence; require deterministic typed outcome without false success. | Candidate kernel responsibility; uniqueness review required; group acceptance above applies. |
| `security_contracts/evidence_freshness.rs` | Validate supplied authority revision and applicable time constraints. Test valid evidence, changed or mismatched evidence and missing evidence; require deterministic typed outcome without false success. | Pure financial evidence contract; no external service; group acceptance above applies. |
| `security_contracts/scope_constraints.rs` | Reuse financial scope predicates; no tenancy membership engine. Test valid evidence, changed or mismatched evidence and missing evidence; require deterministic typed outcome without false success. | Delegation/composition only; verify canonical target; group acceptance above applies. |
| `security_contracts/replay_constraints.rs` | Reuse operation identity and idempotency checks. Test valid evidence, changed or mismatched evidence and missing evidence; require deterministic typed outcome without false success. | Delegation/composition only; verify canonical target; group acceptance above applies. |
| `security_contracts/disclosure_constraints.rs` | Minimise financial diagnostic disclosure; no encryption implementation. Test valid evidence, changed or mismatched evidence and missing evidence; require deterministic typed outcome without false success. | Candidate kernel responsibility; uniqueness review required; group acceptance above applies. |
| `security_contracts/integrity_requirements.rs` | Require exact binding of evidence to canonical payload. Test valid evidence, changed or mismatched evidence and missing evidence; require deterministic typed outcome without false success. | Pure financial evidence contract; no external service; group acceptance above applies. |
| `security_contracts/commit_requirements.rs` | Include authority and approval preconditions in commitment plan. Test valid evidence, changed or mismatched evidence and missing evidence; require deterministic typed outcome without false success. | Candidate kernel responsibility; uniqueness review required; group acceptance above applies. |
| `security_contracts/verification.rs` | Compose evidence binding checks; missing or indeterminate evidence is not permission. Test valid evidence, changed or mismatched evidence and missing evidence; require deterministic typed outcome without false success. | Pure financial evidence contract; no external service; group acceptance above applies. |

#### reconciliation_contracts

Candidate trace: LC-017, LC-018, LC-029, LC-043; OVL-235, OVL-245, OVL-247.

Test incomplete history, mismatched source heads, repeated match identity and unrelated currencies. Return exact discrepancy or incomplete evidence, not automatic adjustment; Ledger-services owns reconciliation workflows.

| Path under src/ | Required implementation and acceptance | Boundary |
|---|---|---|
| `reconciliation_contracts/mod.rs` | Export pure reconciliation evidence contracts. Compile-check exports; no independent predicate. | Exports only; group acceptance above applies. |
| `reconciliation_contracts/balance_evidence.rs` | Bind supplied balance to scope, cutoff and source head. Test valid evidence, changed or mismatched evidence and missing evidence; require deterministic typed outcome without false success. | Pure financial evidence contract; no external service; group acceptance above applies. |
| `reconciliation_contracts/movement_evidence.rs` | Bind exact committed movement set. Test valid evidence, changed or mismatched evidence and missing evidence; require deterministic typed outcome without false success. | Candidate kernel responsibility; uniqueness review required; group acceptance above applies. |
| `reconciliation_contracts/control_total.rs` | Delegate exact total comparison to balance integrity. Test valid evidence, changed or mismatched evidence and missing evidence; require deterministic typed outcome without false success. | Delegation/composition only; verify canonical target; group acceptance above applies. |
| `reconciliation_contracts/subsidiary_reference.rs` | Identify subsidiary journal evidence. Test valid evidence, changed or mismatched evidence and missing evidence; require deterministic typed outcome without false success. | Pure financial evidence contract; no external service; group acceptance above applies. |
| `reconciliation_contracts/control_account_reference.rs` | Bind externally resolved account-purpose identity under ADR-018. Test valid evidence, changed or mismatched evidence and missing evidence; require deterministic typed outcome without false success. | Pure financial evidence contract; no external service; group acceptance above applies. |
| `reconciliation_contracts/discrepancy.rs` | Represent exact difference and evidence gaps without automatic adjustment. Test valid evidence, changed or mismatched evidence and missing evidence; require deterministic typed outcome without false success. | Pure financial evidence contract; no external service; group acceptance above applies. |
| `reconciliation_contracts/matching_evidence.rs` | Verify supplied match identities and amount conservation; no matching workflow. Test valid evidence, changed or mismatched evidence and missing evidence; require deterministic typed outcome without false success. | Pure financial evidence contract; no external service; group acceptance above applies. |
| `reconciliation_contracts/completeness.rs` | Require declared coverage and reuse history completeness predicates. Test valid evidence, changed or mismatched evidence and missing evidence; require deterministic typed outcome without false success. | Delegation/composition only; verify canonical target; group acceptance above applies. |
| `reconciliation_contracts/intercompany_evidence.rs` | Bind independently verified participant evidence without cross-currency summation. Test valid evidence, changed or mismatched evidence and missing evidence; require deterministic typed outcome without false success. | Pure financial evidence contract; no external service; group acceptance above applies. |
| `reconciliation_contracts/projection_evidence.rs` | Bind derived projection to authoritative source head. Test valid evidence, changed or mismatched evidence and missing evidence; require deterministic typed outcome without false success. | Candidate kernel responsibility; uniqueness review required; group acceptance above applies. |
| `reconciliation_contracts/history_comparison.rs` | Compare canonical history commitments under compatible profiles. Test valid evidence, changed or mismatched evidence and missing evidence; require deterministic typed outcome without false success. | Candidate kernel responsibility; uniqueness review required; group acceptance above applies. |
| `reconciliation_contracts/verification.rs` | Compose checks and distinguish mismatch from incomplete evidence. Test valid evidence, changed or mismatched evidence and missing evidence; require deterministic typed outcome without false success. | Pure financial evidence contract; no external service; group acceptance above applies. |

#### recovery_contracts

Candidate trace: LC-023, LC-025, LC-028, LC-029, LC-030, LC-049; OVL-213, OVL-241, OVL-244, OVL-247, OVL-259.

Test interrupted restore, missing tail, divergent lineage and replay after lost acknowledgement. Require trusted expected head and original identities; no new postings during reconstruction. Database and infrastructure execute restoration.

| Path under src/ | Required implementation and acceptance | Boundary |
|---|---|---|
| `recovery_contracts/mod.rs` | Export financial recovery requirements. Compile-check exports; no independent predicate. | Exports only; group acceptance above applies. |
| `recovery_contracts/failure_classification.rs` | Distinguish missing, corrupt, divergent and uncertain financial evidence. Test valid evidence, changed or mismatched evidence and missing evidence; require deterministic typed outcome without false success. | Pure financial evidence contract; no external service; group acceptance above applies. |
| `recovery_contracts/recovery_boundary.rs` | Bind declared recovery scope and target commitment. Test valid evidence, changed or mismatched evidence and missing evidence; require deterministic typed outcome without false success. | Candidate kernel responsibility; uniqueness review required; group acceptance above applies. |
| `recovery_contracts/last_verified_state.rs` | Reference trusted checkpoint and verified head. Test valid evidence, changed or mismatched evidence and missing evidence; require deterministic typed outcome without false success. | Pure financial evidence contract; no external service; group acceptance above applies. |
| `recovery_contracts/history_reconstruction.rs` | Validate supplied reconstructed sequence using integrity predicates. Test valid evidence, changed or mismatched evidence and missing evidence; require deterministic typed outcome without false success. | Pure financial evidence contract; no external service; group acceptance above applies. |
| `recovery_contracts/replay_requirements.rs` | Require original identities, formats and order; no new financial effects. Test valid evidence, changed or mismatched evidence and missing evidence; require deterministic typed outcome without false success. | Candidate kernel responsibility; uniqueness review required; group acceptance above applies. |
| `recovery_contracts/replay_equivalence.rs` | Compare reconstructed financial effects and original commitments. Test valid evidence, changed or mismatched evidence and missing evidence; require deterministic typed outcome without false success. | Candidate kernel responsibility; uniqueness review required; group acceptance above applies. |
| `recovery_contracts/snapshot_verification.rs` | Reuse snapshot and history evidence contracts. Test valid evidence, changed or mismatched evidence and missing evidence; require deterministic typed outcome without false success. | Delegation/composition only; verify canonical target; group acceptance above applies. |
| `recovery_contracts/backup_manifest_binding.rs` | Bind supplied backup manifest to ledger scope and expected head; no backup I/O. Test valid evidence, changed or mismatched evidence and missing evidence; require deterministic typed outcome without false success. | Pure financial evidence contract; no external service; group acceptance above applies. |
| `recovery_contracts/checkpoint_verification.rs` | Delegate to integrity checkpoint verifier. Test valid evidence, changed or mismatched evidence and missing evidence; require deterministic typed outcome without false success. | Delegation/composition only; verify canonical target; group acceptance above applies. |
| `recovery_contracts/missing_history.rs` | Identify missing ranges against declared trusted coverage. Test valid evidence, changed or mismatched evidence and missing evidence; require deterministic typed outcome without false success. | Candidate kernel responsibility; uniqueness review required; group acceptance above applies. |
| `recovery_contracts/corrupted_history.rs` | Report invalid canonical records or commitment mismatches. Test valid evidence, changed or mismatched evidence and missing evidence; require deterministic typed outcome without false success. | Candidate kernel responsibility; uniqueness review required; group acceptance above applies. |
| `recovery_contracts/divergent_history.rs` | Reuse conflicting-history predicates. Test valid evidence, changed or mismatched evidence and missing evidence; require deterministic typed outcome without false success. | Delegation/composition only; verify canonical target; group acceptance above applies. |
| `recovery_contracts/restoration_requirements.rs` | Require verified history, receipts, uniqueness and authoritative scope. Test valid evidence, changed or mismatched evidence and missing evidence; require deterministic typed outcome without false success. | Candidate kernel responsibility; uniqueness review required; group acceptance above applies. |
| `recovery_contracts/migration_verification.rs` | Delegate historical compatibility and migration checks. Test valid evidence, changed or mismatched evidence and missing evidence; require deterministic typed outcome without false success. | Delegation/composition only; verify canonical target; group acceptance above applies. |
| `recovery_contracts/activation_verification.rs` | Produce financial verification evidence for external activation decision. Test valid evidence, changed or mismatched evidence and missing evidence; require deterministic typed outcome without false success. | Pure financial evidence contract; no external service; group acceptance above applies. |

### 88.9 Detailed file contracts — interoperability, resources, performance, verification, compatibility and diagnostics
Preserve every section 88 row and existing alias disposition. Candidate group trace links include external findings only as integration constraints; they do not transfer ownership. The frozen master register is the sole reconciliation evidence for this pass. These are proposed acceptance requirements, not executed tests.

#### interoperability
Candidate trace: LC-003, LC-025, LC-029, LC-033, LC-049; OVL-168, OVL-207, OVL-299, OVL-300.
Compare portable records across supported formats, preserving exact amounts, identities, coverage and original commitments. Reject missing segments, unsupported versions and altered identity. Database owns export/import execution; Wire owns encoding.

| Path under src/ | Required implementation and acceptance | Boundary |
|---|---|---|
| `interoperability/mod.rs` | Export portable financial contracts. Compile-check exports; no independent predicate. | Exports only; group acceptance above applies. |
| `interoperability/contract_version.rs` | Identify supported portable contract versions. Test round-trip financial equivalence, changed scope or version and incomplete evidence; refuse unsupported claims. | Pure financial evidence contract; no external service; group acceptance above applies. |
| `interoperability/journal_representation.rs` | Bind portable journal to canonical financial model without introducing another journal type. Test round-trip financial equivalence, changed scope or version and incomplete evidence; refuse unsupported claims. | Candidate kernel responsibility; uniqueness review required; group acceptance above applies. |
| `interoperability/transaction_representation.rs` | Bind portable transaction and complete effect set to transaction contracts. Test round-trip financial equivalence, changed scope or version and incomplete evidence; refuse unsupported claims. | Pure financial evidence contract; no external service; group acceptance above applies. |
| `interoperability/portable_identity.rs` | Preserve namespace, Book, organisation and stable record identity. Test round-trip financial equivalence, changed scope or version and incomplete evidence; refuse unsupported claims. | Candidate kernel responsibility; uniqueness review required; group acceptance above applies. |
| `interoperability/financial_manifest.rs` | Describe declared record coverage, scope and financial format. Test round-trip financial equivalence, changed scope or version and incomplete evidence; refuse unsupported claims. | Candidate kernel responsibility; uniqueness review required; group acceptance above applies. |
| `interoperability/integrity_manifest.rs` | Bind coverage to commitment versions, heads and trusted checkpoints. Test round-trip financial equivalence, changed scope or version and incomplete evidence; refuse unsupported claims. | Candidate kernel responsibility; uniqueness review required; group acceptance above applies. |
| `interoperability/evidence_bundle.rs` | Compose references to financial, authority and integrity evidence. Test round-trip financial equivalence, changed scope or version and incomplete evidence; refuse unsupported claims. | Pure financial evidence contract; no external service; group acceptance above applies. |
| `interoperability/history_segment.rs` | Reuse distributed segment and continuity contracts. Test round-trip financial equivalence, changed scope or version and incomplete evidence; refuse unsupported claims. | Delegation/composition only; verify canonical target; group acceptance above applies. |
| `interoperability/import_validation.rs` | Verify supplied imported records; distinguish historical verification from new posting. Test round-trip financial equivalence, changed scope or version and incomplete evidence; refuse unsupported claims. | Pure financial evidence contract; no external service; group acceptance above applies. |
| `interoperability/export_validation.rs` | Check declared export coverage and exact representation. Test round-trip financial equivalence, changed scope or version and incomplete evidence; refuse unsupported claims. Exercise coverage beyond 100000 records using supplied evidence; never assume the legacy dump is complete (OVL-299). | Candidate kernel responsibility; uniqueness review required; group acceptance above applies. |
| `interoperability/version_negotiation.rs` | Determine compatible formats without silent downgrade; transport negotiation external. Test round-trip financial equivalence, changed scope or version and incomplete evidence; refuse unsupported claims. | Pure financial evidence contract; no external service; group acceptance above applies. |
| `interoperability/migration_equivalence.rs` | Delegate to compatibility verification of financial meaning and historical commitments. Test round-trip financial equivalence, changed scope or version and incomplete evidence; refuse unsupported claims. | Delegation/composition only; verify canonical target; group acceptance above applies. |
| `interoperability/verification.rs` | Compose portable evidence checks and report missing evidence. Test round-trip financial equivalence, changed scope or version and incomplete evidence; refuse unsupported claims. | Pure financial evidence contract; no external service; group acceptance above applies. |

#### resource_management
Candidate trace: LC-020, LC-035, LC-036, LC-044; OVL-113, OVL-299.
Test exact budget boundary, one unit beyond, checked counter overflow, cancellation and chunked input. Never convert resource refusal into financial invalidity or success. Runtime owns admission and scheduling; Common owns numeric primitives.

| Path under src/ | Required implementation and acceptance | Boundary |
|---|---|---|
| `resource_management/mod.rs` | Export resource contracts. Compile-check exports; no independent predicate. | Exports only; group acceptance above applies. |
| `resource_management/budget.rs` | Represent explicit caller-authorised execution budget, not business maximum. Test exact boundary and exceeded budget, including overflow or interruption where applicable; no successful partial result. | Candidate kernel responsibility; uniqueness review required; group acceptance above applies. |
| `resource_management/budget_context.rs` | Bind budget to validation invocation and supported cost model. Test exact boundary and exceeded budget, including overflow or interruption where applicable; no successful partial result. | Candidate kernel responsibility; uniqueness review required; group acceptance above applies. |
| `resource_management/consumption.rs` | Checked accounting of work consumed, without wrapping counters. Test exact boundary and exceeded budget, including overflow or interruption where applicable; no successful partial result. | Candidate kernel responsibility; uniqueness review required; group acceptance above applies. |
| `resource_management/input_cost.rs` | Estimate and charge input traversal before expensive processing. Test exact boundary and exceeded budget, including overflow or interruption where applicable; no successful partial result. | Candidate kernel responsibility; uniqueness review required; group acceptance above applies. |
| `resource_management/decimal_cost.rs` | Use Common cost evidence for digits, exponent expansion and arithmetic. Test exact boundary and exceeded budget, including overflow or interruption where applicable; no successful partial result. | Pure financial evidence contract; no external service; group acceptance above applies. |
| `resource_management/collection_cost.rs` | Charge line, dimension and evidence collection traversal and allocation. Test exact boundary and exceeded budget, including overflow or interruption where applicable; no successful partial result. | Pure financial evidence contract; no external service; group acceptance above applies. |
| `resource_management/validation_cost.rs` | Account for predicate evaluation without duplicating predicates. Test exact boundary and exceeded budget, including overflow or interruption where applicable; no successful partial result. | Candidate kernel responsibility; uniqueness review required; group acceptance above applies. |
| `resource_management/proof_cost.rs` | Bound proof traversal and cryptographic work. Test exact boundary and exceeded budget, including overflow or interruption where applicable; no successful partial result. | Candidate kernel responsibility; uniqueness review required; group acceptance above applies. |
| `resource_management/canonicalisation_cost.rs` | Account for canonical encoding and ordering work. Test exact boundary and exceeded budget, including overflow or interruption where applicable; no successful partial result. | Candidate kernel responsibility; uniqueness review required; group acceptance above applies. |
| `resource_management/streaming_budget.rs` | Track cumulative work across chunks; chunking cannot reset total budget. Test exact boundary and exceeded budget, including overflow or interruption where applicable; no successful partial result. Compare one chunk with many chunks; total budget cannot reset. | Candidate kernel responsibility; uniqueness review required; group acceptance above applies. |
| `resource_management/cancellation_contract.rs` | Define cooperative interruption and incomplete result semantics. Test exact boundary and exceeded budget, including overflow or interruption where applicable; no successful partial result. | Candidate kernel responsibility; uniqueness review required; group acceptance above applies. |
| `resource_management/exhaustion.rs` | Return typed exhaustion with no validated or committed status. Test exact boundary and exceeded budget, including overflow or interruption where applicable; no successful partial result. | Candidate kernel responsibility; uniqueness review required; group acceptance above applies. |
| `resource_management/verification.rs` | Verify budget evidence and completeness of resource-limited work. Test exact boundary and exceeded budget, including overflow or interruption where applicable; no successful partial result. | Pure financial evidence contract; no external service; group acceptance above applies. |

#### performance
Candidate trace: LC-002, LC-020, LC-035, LC-044; OVL-168, OVL-247.
Compare optimized and canonical results across chunk sizes, orderings and resumptions, including malformed final chunks. No performance claim without measurement. No cache service or scheduler.

| Path under src/ | Required implementation and acceptance | Boundary |
|---|---|---|
| `performance/mod.rs` | Export pure optimisation interfaces. Compile-check exports; no independent predicate. | Exports only; group acceptance above applies. |
| `performance/incremental_validation.rs` | Compose canonical predicates over resumable state; final completeness required. Compare against canonical execution for valid and invalid inputs, varying chunk sizes and budget; require identical financial outcomes. | Candidate kernel responsibility; uniqueness review required; group acceptance above applies. |
| `performance/streaming_validation.rs` | Validate supplied chunks without performing I/O. Compare against canonical execution for valid and invalid inputs, varying chunk sizes and budget; require identical financial outcomes. | Pure financial evidence contract; no external service; group acceptance above applies. |
| `performance/incremental_totals.rs` | Reuse exact monetary accumulation; never approximate. Compare against canonical execution for valid and invalid inputs, varying chunk sizes and budget; require identical financial outcomes. | Delegation/composition only; verify canonical target; group acceptance above applies. |
| `performance/streaming_commitments.rs` | Feed canonical bytes to the approved digest implementation. Compare against canonical execution for valid and invalid inputs, varying chunk sizes and budget; require identical financial outcomes. | Candidate kernel responsibility; uniqueness review required; group acceptance above applies. |
| `performance/incremental_verification.rs` | Resume verification from explicitly bound trusted state. Compare against canonical execution for valid and invalid inputs, varying chunk sizes and budget; require identical financial outcomes. | Candidate kernel responsibility; uniqueness review required; group acceptance above applies. |
| `performance/reusable_context.rs` | Reuse immutable version-bound evidence, not stale authorisation. Compare against canonical execution for valid and invalid inputs, varying chunk sizes and budget; require identical financial outcomes. | Delegation/composition only; verify canonical target; group acceptance above applies. |
| `performance/batch_validation.rs` | Compose existing validation across effect sets. Compare against canonical execution for valid and invalid inputs, varying chunk sizes and budget; require identical financial outcomes. | Candidate kernel responsibility; uniqueness review required; group acceptance above applies. |
| `performance/allocation_strategy.rs` | Choose resource-efficient memory layout without changing financial semantics. Compare against canonical execution for valid and invalid inputs, varying chunk sizes and budget; require identical financial outcomes. | Candidate kernel responsibility; uniqueness review required; group acceptance above applies. |
| `performance/deterministic_reduction.rs` | Ensure reduction order cannot alter exact totals or canonical output. Compare against canonical execution for valid and invalid inputs, varying chunk sizes and budget; require identical financial outcomes. Compare exact totals and canonical output across partition orders. | Candidate kernel responsibility; uniqueness review required; group acceptance above applies. |
| `performance/cost_estimation.rs` | Delegate to resource cost contracts. Compare against canonical execution for valid and invalid inputs, varying chunk sizes and budget; require identical financial outcomes. | Delegation/composition only; verify canonical target; group acceptance above applies. |

#### verification
Candidate trace: LC-020, LC-025, LC-026, LC-028, LC-029, LC-030; OVL-168, OVL-247.
Check valid complete history, disconnected history with a single tip, tampered record, absent trusted anchor and unsupported format. Report each guarantee separately; no independent posting authority.

| Path under src/ | Required implementation and acceptance | Boundary |
|---|---|---|
| `verification/mod.rs` | Export verification interfaces. Compile-check exports; no independent predicate. | Exports only; group acceptance above applies. |
| `verification/request.rs` | Specify scope, coverage, requested guarantees and evidence. Test valid evidence, tampered or missing evidence and unsupported version; distinguish verified, failed, incomplete and unsupported. | Pure financial evidence contract; no external service; group acceptance above applies. |
| `verification/report.rs` | Report verified, failed, incomplete or unsupported guarantees individually. Test valid evidence, tampered or missing evidence and unsupported version; distinguish verified, failed, incomplete and unsupported. | Candidate kernel responsibility; uniqueness review required; group acceptance above applies. |
| `verification/completeness.rs` | Compare supplied coverage with declared trusted coverage. Test valid evidence, tampered or missing evidence and unsupported version; distinguish verified, failed, incomplete and unsupported. | Pure financial evidence contract; no external service; group acceptance above applies. |
| `verification/assurance.rs` | Distinguish structural, financial, cryptographic and externally evidenced assurance. Test valid evidence, tampered or missing evidence and unsupported version; distinguish verified, failed, incomplete and unsupported. | Pure financial evidence contract; no external service; group acceptance above applies. |
| `verification/invariant_verifier.rs` | Invoke canonical invariant catalogue. Test valid evidence, tampered or missing evidence and unsupported version; distinguish verified, failed, incomplete and unsupported. | Delegation/composition only; verify canonical target; group acceptance above applies. |
| `verification/journal_verifier.rs` | Invoke journal validation under historical context. Test valid evidence, tampered or missing evidence and unsupported version; distinguish verified, failed, incomplete and unsupported. | Delegation/composition only; verify canonical target; group acceptance above applies. |
| `verification/transaction_verifier.rs` | Invoke transaction and receipt contracts. Test valid evidence, tampered or missing evidence and unsupported version; distinguish verified, failed, incomplete and unsupported. | Delegation/composition only; verify canonical target; group acceptance above applies. |
| `verification/reversal_verifier.rs` | Invoke exact correction predicates. Test valid evidence, tampered or missing evidence and unsupported version; distinguish verified, failed, incomplete and unsupported. | Delegation/composition only; verify canonical target; group acceptance above applies. |
| `verification/balance_verifier.rs` | Invoke balance integrity predicates. Test valid evidence, tampered or missing evidence and unsupported version; distinguish verified, failed, incomplete and unsupported. | Delegation/composition only; verify canonical target; group acceptance above applies. |
| `verification/temporal_verifier.rs` | Invoke temporal contracts. Test valid evidence, tampered or missing evidence and unsupported version; distinguish verified, failed, incomplete and unsupported. | Delegation/composition only; verify canonical target; group acceptance above applies. |
| `verification/chain_verifier.rs` | Invoke versioned integrity chain checks. Test valid evidence, tampered or missing evidence and unsupported version; distinguish verified, failed, incomplete and unsupported. Include a single-tip disconnected history regression (OVL-247). | Delegation/composition only; verify canonical target; group acceptance above applies. |
| `verification/checkpoint_verifier.rs` | Invoke trusted checkpoint checks. Test valid evidence, tampered or missing evidence and unsupported version; distinguish verified, failed, incomplete and unsupported. Missing independently trusted anchor must not establish authenticity. | Delegation/composition only; verify canonical target; group acceptance above applies. |
| `verification/proof_verifier.rs` | Invoke approved proof verification contracts. Test valid evidence, tampered or missing evidence and unsupported version; distinguish verified, failed, incomplete and unsupported. | Delegation/composition only; verify canonical target; group acceptance above applies. |
| `verification/snapshot_verifier.rs` | Invoke persistence snapshot checks. Test valid evidence, tampered or missing evidence and unsupported version; distinguish verified, failed, incomplete and unsupported. | Delegation/composition only; verify canonical target; group acceptance above applies. |
| `verification/recovery_verifier.rs` | Invoke recovery contracts. Test valid evidence, tampered or missing evidence and unsupported version; distinguish verified, failed, incomplete and unsupported. | Delegation/composition only; verify canonical target; group acceptance above applies. |
| `verification/migration_verifier.rs` | Invoke compatibility verification. Test valid evidence, tampered or missing evidence and unsupported version; distinguish verified, failed, incomplete and unsupported. | Delegation/composition only; verify canonical target; group acceptance above applies. |
| `verification/scope_verifier.rs` | Invoke canonical scope predicates. Test valid evidence, tampered or missing evidence and unsupported version; distinguish verified, failed, incomplete and unsupported. | Delegation/composition only; verify canonical target; group acceptance above applies. |
| `verification/evidence_bundle_verifier.rs` | Compose requested checks without creating a competing verification engine. Test valid evidence, tampered or missing evidence and unsupported version; distinguish verified, failed, incomplete and unsupported. | Candidate kernel responsibility; uniqueness review required; group acceptance above applies. |

#### compatibility
Candidate trace: LC-002, LC-003, LC-004, LC-033, LC-049; OVL-069, OVL-168, OVL-207, OVL-299, OVL-300.
Preserve historical bytes and approved public contracts. Test exact decimal strings, excess nonzero fractional digits at existing journal boundary, legacy ambiguous float, unknown format and interrupted migration. No silent conversion or historical rewrite; external owners execute migration.

| Path under src/ | Required implementation and acceptance | Boundary |
|---|---|---|
| `compatibility/mod.rs` | Export explicitly supported compatibility boundaries. Compile-check exports; no independent predicate. | Exports only; group acceptance above applies. |
| `compatibility/legacy_double_entry.rs` | Delegate exact validation after approved lossless input migration; otherwise refuse authoritative use. Test approved historical fixture and incompatible or lossy input; preserve original commitments and refuse unsupported authoritative use. | Delegation/composition only; verify canonical target; group acceptance above applies. |
| `compatibility/legacy_journal_line.rs` | Identify legacy representation and migration requirements. Test approved historical fixture and incompatible or lossy input; preserve original commitments and refuse unsupported authoritative use. | Candidate kernel responsibility; uniqueness review required; group acceptance above applies. |
| `compatibility/legacy_validation_report.rs` | Adapt report shape without fabricating precision or successful validation. Test approved historical fixture and incompatible or lossy input; preserve original commitments and refuse unsupported authoritative use. | Candidate kernel responsibility; uniqueness review required; group acceptance above applies. |
| `compatibility/legacy_hash_chain.rs` | Delegate historical verification to original format implementation. Test approved historical fixture and incompatible or lossy input; preserve original commitments and refuse unsupported authoritative use. | Delegation/composition only; verify canonical target; group acceptance above applies. |
| `compatibility/legacy_reversal.rs` | Delegate exact reversal checks; tolerance cannot establish authoritative correctness. Test approved historical fixture and incompatible or lossy input; preserve original commitments and refuse unsupported authoritative use. | Delegation/composition only; verify canonical target; group acceptance above applies. |
| `compatibility/legacy_analytics.rs` | Temporary compatibility routing to appropriate owners; no competing financial truth. Test approved historical fixture and incompatible or lossy input; preserve original commitments and refuse unsupported authoritative use. No upward dependency to domain or services; external composition routes consumers to the owner. | Candidate kernel responsibility; uniqueness review required; group acceptance above applies. |
| `compatibility/amount_conversion.rs` | Use Common exact parsing; reject ambiguous or lossy conversion, never default to zero. Test approved historical fixture and incompatible or lossy input; preserve original commitments and refuse unsupported authoritative use. Reject invalid input rather than defaulting to zero; preserve the current six-decimal journal interchange contract until approved amendment (OVL-168). | Candidate kernel responsibility; uniqueness review required; group acceptance above applies. |
| `compatibility/response_compatibility.rs` | Preserve approved versioned response semantics through adapter contracts. Test approved historical fixture and incompatible or lossy input; preserve original commitments and refuse unsupported authoritative use. | Pure financial evidence contract; no external service; group acceptance above applies. |
| `compatibility/historical_formats.rs` | Reference supported immutable canonical format definitions. Test approved historical fixture and incompatible or lossy input; preserve original commitments and refuse unsupported authoritative use. | Pure financial evidence contract; no external service; group acceptance above applies. |
| `compatibility/version_negotiation.rs` | Reuse interoperability compatibility rules. Test approved historical fixture and incompatible or lossy input; preserve original commitments and refuse unsupported authoritative use. | Delegation/composition only; verify canonical target; group acceptance above applies. |
| `compatibility/deprecation.rs` | Document supported migration stages and consumer obligations. Test approved historical fixture and incompatible or lossy input; preserve original commitments and refuse unsupported authoritative use. | Candidate kernel responsibility; uniqueness review required; group acceptance above applies. |
| `compatibility/migration_requirements.rs` | Define financial equivalence, coverage and evidence required before cutover. Test approved historical fixture and incompatible or lossy input; preserve original commitments and refuse unsupported authoritative use. | Pure financial evidence contract; no external service; group acceptance above applies. |
| `compatibility/verification.rs` | Verify pre/post migration meaning, identity, receipt linkage and original commitments. Test approved historical fixture and incompatible or lossy input; preserve original commitments and refuse unsupported authoritative use. | Candidate kernel responsibility; uniqueness review required; group acceptance above applies. |

#### diagnostics
Candidate trace: LC-020, LC-037, LC-044, LC-050; OVL-129, OVL-297.
Inject invalid evidence and exhaustion containing confidential identifiers or amounts. Require stable typed outcome and safe public fields; no raw backend error, secret or journal payload. Wire/API own public envelope; Runtime/Security own protected telemetry.

| Path under src/ | Required implementation and acceptance | Boundary |
|---|---|---|
| `diagnostics/mod.rs` | Export diagnostic interfaces. Compile-check exports; no independent predicate. | Exports only; group acceptance above applies. |
| `diagnostics/error_codes.rs` | Stable machine-readable codes aligned with repository error conventions. Test stable structured output for the applicable failure and confidential input; no sensitive payload or false success. | Candidate kernel responsibility; uniqueness review required; group acceptance above applies. |
| `diagnostics/severity.rs` | Classify integrity failure, refusal and incomplete evidence without business scoring. Test stable structured output for the applicable failure and confidential input; no sensitive payload or false success. | Pure financial evidence contract; no external service; group acceptance above applies. |
| `diagnostics/invariant_reference.rs` | Reference canonical invariant identifier. Test stable structured output for the applicable failure and confidential input; no sensitive payload or false success. | Pure financial evidence contract; no external service; group acceptance above applies. |
| `diagnostics/validation_context.rs` | Supply safe version and scope references where disclosure authorised. Test stable structured output for the applicable failure and confidential input; no sensitive payload or false success. | Pure financial evidence contract; no external service; group acceptance above applies. |
| `diagnostics/redaction.rs` | Apply safe diagnostic field selection; external security policy remains authoritative. Test stable structured output for the applicable failure and confidential input; no sensitive payload or false success. Test secret-bearing backend error text is not exposed (OVL-297). | Pure financial evidence contract; no external service; group acceptance above applies. |
| `diagnostics/machine_readable.rs` | Provide structured diagnostic values; Wire owns transport encoding. Test stable structured output for the applicable failure and confidential input; no sensitive payload or false success. | Candidate kernel responsibility; uniqueness review required; group acceptance above applies. |
| `diagnostics/remediation.rs` | Describe safe next action such as refresh context or resolve uncertain outcome. Test stable structured output for the applicable failure and confidential input; no sensitive payload or false success. | Candidate kernel responsibility; uniqueness review required; group acceptance above applies. |
| `diagnostics/verification_summary.rs` | Summarise guarantee-specific verification without overstating assurance. Test stable structured output for the applicable failure and confidential input; no sensitive payload or false success. | Candidate kernel responsibility; uniqueness review required; group acceptance above applies. |
| `diagnostics/resource_diagnostics.rs` | Report budget exhaustion and safe cost metadata. Test stable structured output for the applicable failure and confidential input; no sensitive payload or false success. | Candidate kernel responsibility; uniqueness review required; group acceptance above applies. |
| `diagnostics/performance_evidence.rs` | Expose measured work counters; external runtime measures wall time. Test stable structured output for the applicable failure and confidential input; no sensitive payload or false success. | Pure financial evidence contract; no external service; group acceptance above applies. |

All 567 source-register entries now have a detailed-contract row across sections 88.5–88.9. This does not qualify physical uniqueness, exact individual traceability or implementation. Root files, supporting documentation, vectors, tests, benchmarks and examples retain their separate inventory obligations. No file or requirement may be silently omitted.


### 88.10 Detailed contracts — remaining inventory entries

This pass uses only the frozen design and 300-finding master register. Each row inherits its earlier specification; no row authorises a second implementation. Tests use independently established expected outcomes, not the production predicate as their own oracle. Physical backend, runtime and security enforcement tests remain with their owners. All acceptance evidence is pending execution.

| Path | Required deliverable and acceptance |
|---|---|
| `.gitignore` | Ignore generated build output and local secrets; verify tracked design, vectors and fixtures are not excluded. |
| `Cargo.toml` | Preserve package identity and approved dependency direction; verify workspace membership, feature combinations and locked builds. |
| `Cargo.lock` | Reconcile workspace lock policy before changing; verify reproducible resolution and approved dependency versions. |
| `LEDGER-DESIGN.md` | Maintain canonical architecture, all requirements, dispositions and revision evidence; verify every inventory reference resolves. |
| `src/lib.rs` | Expose reviewed exact APIs and forbid unsafe code; compile public API consumers and reject private constructor bypass. |
| `src/analytics.rs` | Classify each legacy function by owner; preserve callers through approved migration; test corrected formulas and absence of competing posting predicates. |
| `src/double_entry.rs` | Delegate to canonical exact Money predicate; test imbalance, precision and legacy refusal. |
| `src/hash_chain.rs` | Delegate versioned commitment verification; test historical golden bytes and untrusted anchors. |
| `src/reversal.rs` | Delegate exact multiplicity-preserving reversal; test duplicate lines and mismatched amounts. |
| `tests/foundation.rs` | Exercise invalid scope/version and checked identifiers; assert exact typed outcomes and no false success; retain failing regression case and relevant LC/OVL references. |
| `tests/exact_money.rs` | Exercise large exact decimals and excess interchange precision; assert exact typed outcomes and no false success; retain failing regression case and relevant LC/OVL references. |
| `tests/double_entry.rs` | Exercise one-sided, negative and unequal movements; assert exact typed outcomes and no false success; retain failing regression case and relevant LC/OVL references. |
| `tests/compound_journals.rs` | Exercise multi-line balanced and missing effect; assert exact typed outcomes and no false success; retain failing regression case and relevant LC/OVL references. |
| `tests/journal_integrity.rs` | Exercise mutation and invalid lifecycle transition; assert exact typed outcomes and no false success; retain failing regression case and relevant LC/OVL references. |
| `tests/posting_contracts.rs` | Exercise stale context and incomplete effects; assert exact typed outcomes and no false success; retain failing regression case and relevant LC/OVL references. |
| `tests/transaction_identity.rs` | Exercise same ID across scopes and changed payload; assert exact typed outcomes and no false success; retain failing regression case and relevant LC/OVL references. |
| `tests/idempotency.rs` | Exercise equivalent retry versus conflicting retry; assert exact typed outcomes and no false success; retain failing regression case and relevant LC/OVL references. |
| `tests/currency_integrity.rs` | Exercise historical currency revision and unrelated currencies; assert exact typed outcomes and no false success; retain failing regression case and relevant LC/OVL references. |
| `tests/allocation_conservation.rs` | Exercise residual conservation and invalid allocation; assert exact typed outcomes and no false success; retain failing regression case and relevant LC/OVL references. |
| `tests/dimensions.rs` | Exercise unknown schema and cross-scope dimension; assert exact typed outcomes and no false success; retain failing regression case and relevant LC/OVL references. |
| `tests/accounting_constraints.rs` | Exercise missing policy evidence and changed revision; assert exact typed outcomes and no false success; retain failing regression case and relevant LC/OVL references. |
| `tests/period_constraints.rs` | Exercise open-to-closed race and historical effective date; assert exact typed outcomes and no false success; retain failing regression case and relevant LC/OVL references. |
| `tests/balance_integrity.rs` | Exercise missing history and exact scoped totals; assert exact typed outcomes and no false success; retain failing regression case and relevant LC/OVL references. |
| `tests/exact_reversals.rs` | Exercise duplicate line multiplicity and wrong amount; assert exact typed outcomes and no false success; retain failing regression case and relevant LC/OVL references. |
| `tests/adjustments.rs` | Exercise append-only correction and invalid original binding; assert exact typed outcomes and no false success; retain failing regression case and relevant LC/OVL references. |
| `tests/canonicalisation.rs` | Exercise key ordering, absent/null and version mismatch; assert exact typed outcomes and no false success; retain failing regression case and relevant LC/OVL references. |
| `tests/hash_chains.rs` | Exercise golden digest and broken predecessor; assert exact typed outcomes and no false success; retain failing regression case and relevant LC/OVL references. |
| `tests/merkle_proofs.rs` | Exercise wrong sibling, index and root; assert exact typed outcomes and no false success; retain failing regression case and relevant LC/OVL references. |
| `tests/checkpoints.rs` | Exercise untrusted anchor and truncated history; assert exact typed outcomes and no false success; retain failing regression case and relevant LC/OVL references. |
| `tests/temporal_integrity.rs` | Exercise effective versus recorded time and revision overlap; assert exact typed outcomes and no false success; retain failing regression case and relevant LC/OVL references. |
| `tests/concurrency_contracts.rs` | Exercise stale snapshot and concurrent reversal; assert exact typed outcomes and no false success; retain failing regression case and relevant LC/OVL references. |
| `tests/persistence_contracts.rs` | Exercise partial effect and uncertain receipt; assert exact typed outcomes and no false success; retain failing regression case and relevant LC/OVL references. |
| `tests/distributed_contracts.rs` | Exercise partial participant commitment and stale epoch; assert exact typed outcomes and no false success; retain failing regression case and relevant LC/OVL references. |
| `tests/offline_contracts.rs` | Exercise standalone authority and conflicting shared history; assert exact typed outcomes and no false success; retain failing regression case and relevant LC/OVL references. |
| `tests/security_contracts.rs` | Exercise modified intent and expired evidence; assert exact typed outcomes and no false success; retain failing regression case and relevant LC/OVL references. |
| `tests/reconciliation_contracts.rs` | Exercise incomplete projection and exact discrepancy; assert exact typed outcomes and no false success; retain failing regression case and relevant LC/OVL references. |
| `tests/recovery_contracts.rs` | Exercise missing segment and divergent restored history; assert exact typed outcomes and no false success; retain failing regression case and relevant LC/OVL references. |
| `tests/interoperability.rs` | Exercise unsupported version and lossless round trip; assert exact typed outcomes and no false success; retain failing regression case and relevant LC/OVL references. |
| `tests/resource_exhaustion.rs` | Exercise budget exhaustion and cancellation without success; assert exact typed outcomes and no false success; retain failing regression case and relevant LC/OVL references. |
| `tests/deterministic_execution.rs` | Exercise permuted input and equivalent deterministic results; assert exact typed outcomes and no false success; retain failing regression case and relevant LC/OVL references. |
| `tests/compatibility.rs` | Exercise historical bytes and legacy float refusal; assert exact typed outcomes and no false success; retain failing regression case and relevant LC/OVL references. |
| `tests/property_tests.rs` | Exercise generated conservation and mutation counterexamples; assert exact typed outcomes and no false success; retain failing regression case and relevant LC/OVL references. |
| `tests/regression_tests.rs` | Exercise recorded master defects with fixed expected outcomes; assert exact typed outcomes and no false success; retain failing regression case and relevant LC/OVL references. |
| `benches/exact_validation.rs` | Measure exact validation over parameterised workloads and resource budgets; report input sizes, build/platform, throughput and memory where available; compare exact outcomes to baseline before timing. No unsupported performance claim. |
| `benches/compound_journals.rs` | Measure compound journals over parameterised workloads and resource budgets; report input sizes, build/platform, throughput and memory where available; compare exact outcomes to baseline before timing. No unsupported performance claim. |
| `benches/large_amounts.rs` | Measure large amounts over parameterised workloads and resource budgets; report input sizes, build/platform, throughput and memory where available; compare exact outcomes to baseline before timing. No unsupported performance claim. |
| `benches/reversal_matching.rs` | Measure reversal matching over parameterised workloads and resource budgets; report input sizes, build/platform, throughput and memory where available; compare exact outcomes to baseline before timing. No unsupported performance claim. |
| `benches/canonicalisation.rs` | Measure canonicalisation over parameterised workloads and resource budgets; report input sizes, build/platform, throughput and memory where available; compare exact outcomes to baseline before timing. No unsupported performance claim. |
| `benches/hash_chain.rs` | Measure hash chain over parameterised workloads and resource budgets; report input sizes, build/platform, throughput and memory where available; compare exact outcomes to baseline before timing. No unsupported performance claim. |
| `benches/merkle_construction.rs` | Measure merkle construction over parameterised workloads and resource budgets; report input sizes, build/platform, throughput and memory where available; compare exact outcomes to baseline before timing. No unsupported performance claim. |
| `benches/proof_verification.rs` | Measure proof verification over parameterised workloads and resource budgets; report input sizes, build/platform, throughput and memory where available; compare exact outcomes to baseline before timing. No unsupported performance claim. |
| `benches/streaming_history.rs` | Measure streaming history over parameterised workloads and resource budgets; report input sizes, build/platform, throughput and memory where available; compare exact outcomes to baseline before timing. No unsupported performance claim. |
| `benches/batch_validation.rs` | Measure batch validation over parameterised workloads and resource budgets; report input sizes, build/platform, throughput and memory where available; compare exact outcomes to baseline before timing. No unsupported performance claim. |
| `benches/resource_consumption.rs` | Measure resource consumption over parameterised workloads and resource budgets; report input sizes, build/platform, throughput and memory where available; compare exact outcomes to baseline before timing. No unsupported performance claim. |
| `examples/validate_journal.rs` | Demonstrate validate journal using public exact APIs and synthetic scoped evidence; include refusal or incomplete outcome; compile and run offline without external services. |
| `examples/validate_compound_journal.rs` | Demonstrate validate compound journal using public exact APIs and synthetic scoped evidence; include refusal or incomplete outcome; compile and run offline without external services. |
| `examples/verify_exact_reversal.rs` | Demonstrate verify exact reversal using public exact APIs and synthetic scoped evidence; include refusal or incomplete outcome; compile and run offline without external services. |
| `examples/verify_journal_history.rs` | Demonstrate verify journal history using public exact APIs and synthetic scoped evidence; include refusal or incomplete outcome; compile and run offline without external services. |
| `examples/verify_checkpoint.rs` | Demonstrate verify checkpoint using public exact APIs and synthetic scoped evidence; include refusal or incomplete outcome; compile and run offline without external services. |
| `examples/verify_financial_snapshot.rs` | Demonstrate verify financial snapshot using public exact APIs and synthetic scoped evidence; include refusal or incomplete outcome; compile and run offline without external services. |
| `examples/verify_portable_evidence.rs` | Demonstrate verify portable evidence using public exact APIs and synthetic scoped evidence; include refusal or incomplete outcome; compile and run offline without external services. |
| `tests/support/mod.rs` | Provide reusable mod fixtures/helpers only, with explicit scope, versions and deterministic seeds where applicable; validate fixture integrity and never embed a competing production predicate. |
| `tests/support/fixtures.rs` | Provide reusable fixtures fixtures/helpers only, with explicit scope, versions and deterministic seeds where applicable; validate fixture integrity and never embed a competing production predicate. |
| `tests/support/journals.rs` | Provide reusable journals fixtures/helpers only, with explicit scope, versions and deterministic seeds where applicable; validate fixture integrity and never embed a competing production predicate. |
| `tests/support/amounts.rs` | Provide reusable amounts fixtures/helpers only, with explicit scope, versions and deterministic seeds where applicable; validate fixture integrity and never embed a competing production predicate. |
| `tests/support/policies.rs` | Provide reusable policies fixtures/helpers only, with explicit scope, versions and deterministic seeds where applicable; validate fixture integrity and never embed a competing production predicate. |
| `tests/support/snapshots.rs` | Provide reusable snapshots fixtures/helpers only, with explicit scope, versions and deterministic seeds where applicable; validate fixture integrity and never embed a competing production predicate. |
| `tests/support/histories.rs` | Provide reusable histories fixtures/helpers only, with explicit scope, versions and deterministic seeds where applicable; validate fixture integrity and never embed a competing production predicate. |
| `tests/support/checkpoints.rs` | Provide reusable checkpoints fixtures/helpers only, with explicit scope, versions and deterministic seeds where applicable; validate fixture integrity and never embed a competing production predicate. |
| `tests/support/generators.rs` | Provide reusable generators fixtures/helpers only, with explicit scope, versions and deterministic seeds where applicable; validate fixture integrity and never embed a competing production predicate. |
| `tests/support/assertions.rs` | Provide reusable assertions fixtures/helpers only, with explicit scope, versions and deterministic seeds where applicable; validate fixture integrity and never embed a competing production predicate. |
| `specifications/formal/FORMAL-MODEL.md` | Expand sections 51–59, 69: Define typed states, transition relation, assumptions, safety/liveness separation, refinement and bounded-model limitations. Include normative assumptions, counterexample, explicit owner boundaries, requirement links, review evidence and unresolved obligations; no duplicate normative authority. |
| `specifications/formal/FINANCIAL-SEMANTICS.md` | Expand sections 7–20, 71–78: Define exact movements, scope, effects, policy evidence, temporal meaning and correction semantics; reference canonical predicates. Include normative assumptions, counterexample, explicit owner boundaries, requirement links, review evidence and unresolved obligations; no duplicate normative authority. |
| `specifications/invariants/INVARIANT-CATALOGUE.md` | Expand sections 9, 37, 52: Index every LC and F invariant with quantified predicate, domain, refusal outcome and test reference; preserve original identifiers. Include normative assumptions, counterexample, explicit owner boundaries, requirement links, review evidence and unresolved obligations; no duplicate normative authority. |
| `specifications/state_transitions/STATE-TRANSITIONS.md` | Expand sections 11–13, 53, 58: Define draft, validated, committed, rejected, uncertain and correction transitions, preconditions and forbidden transitions; distinguish durable execution. Include normative assumptions, counterexample, explicit owner boundaries, requirement links, review evidence and unresolved obligations; no duplicate normative authority. |
| `specifications/protocols/COMMITMENT-PROTOCOL.md` | Expand sections 21–28, 59–65, 83: Specify versioned financial bytes, operation fingerprint, predecessor, receipts, finality and authority evidence; no transport or consensus implementation. Include normative assumptions, counterexample, explicit owner boundaries, requirement links, review evidence and unresolved obligations; no duplicate normative authority. |
| `specifications/mathematical_models/MATHEMATICAL-FOUNDATIONS.md` | Expand sections 14–20, 51, 59: Specify exact decimal conservation, signed movements, multiplicity, allocation residuals and currency constraints using Common Money. Include normative assumptions, counterexample, explicit owner boundaries, requirement links, review evidence and unresolved obligations; no duplicate normative authority. |
| `specifications/proof_obligations/PROOF-OBLIGATIONS.md` | Expand sections 54, 66–70: List theorem assumptions, refinement obligations, proof status, counterexamples and evidence; no claim of executed proof. Include normative assumptions, counterexample, explicit owner boundaries, requirement links, review evidence and unresolved obligations; no duplicate normative authority. |
| `assurance/threat_models/THREAT-MODEL.md` | Expand sections 28, 55, 60, 77: Model financial evidence substitution, replay, compromised anchors, cross-scope effects and malicious history; refer security policy to its owner. Include normative assumptions, counterexample, explicit owner boundaries, requirement links, review evidence and unresolved obligations; no duplicate normative authority. |
| `assurance/failure_models/FAILURE-MODEL.md` | Expand sections 24–30, 55–58, 67: Specify crash, partition, corruption, exhaustion, uncertain commit and recovery outcomes; distinguish pure verification from physical guarantees. Include normative assumptions, counterexample, explicit owner boundaries, requirement links, review evidence and unresolved obligations; no duplicate normative authority. |
| `assurance/safety_cases/FINANCIAL-SAFETY-CASE.md` | Expand sections 69–70: Record claims, arguments, evidence, assumptions, residual risks and reviewer; unproven claims remain open. Include normative assumptions, counterexample, explicit owner boundaries, requirement links, review evidence and unresolved obligations; no duplicate normative authority. |
| `assurance/traceability/REQUIREMENT-TRACEABILITY.md` | Expand sections 43, 68, 87–89: Map every original requirement, LC/F and all 300 OVL dispositions to canonical file, owner, test and evidence; external ownership preserved. Include normative assumptions, counterexample, explicit owner boundaries, requirement links, review evidence and unresolved obligations; no duplicate normative authority. |
| `assurance/qualification/QUALIFICATION-CRITERIA.md` | Expand sections 38, 47, 70: Define all qualification gates, evidence schema, refusal criteria, optional scope and approval; never infer D4 from document completion. Include normative assumptions, counterexample, explicit owner boundaries, requirement links, review evidence and unresolved obligations; no duplicate normative authority. |
| `conformance/contracts/CONFORMANCE-CONTRACT.md` | Expand sections 34, 38, 66: Define shared exact vectors, expected outcomes, independent oracle rules and deterministic equivalence; no competing production validator. Include normative assumptions, counterexample, explicit owner boundaries, requirement links, review evidence and unresolved obligations; no duplicate normative authority. |
| `conformance/backend_requirements/BACKEND-REQUIREMENTS.md` | Expand sections 24–25, 38, 83: Specify atomic effects, uniqueness, isolation, durability and uncertain outcome contracts; Database owns executable backend tests. Include normative assumptions, counterexample, explicit owner boundaries, requirement links, review evidence and unresolved obligations; no duplicate normative authority. |
| `conformance/portable_verification/PORTABLE-VERIFICATION.md` | Expand sections 31, 34, 64–66: Define evidence bundle scope, trust anchors, completeness, historical versions and independent offline verification. Include normative assumptions, counterexample, explicit owner boundaries, requirement links, review evidence and unresolved obligations; no duplicate normative authority. |
| `conformance/compatibility/COMPATIBILITY-CONTRACT.md` | Expand sections 35, 41, 65: Specify legacy facades, historical formats, approved migration, six-decimal interchange and consumer compatibility gates. Include normative assumptions, counterexample, explicit owner boundaries, requirement links, review evidence and unresolved obligations; no duplicate normative authority. |
| `test_vectors/manifest.json` | Index all sets, versions, digests and invariant references. Validate versioned schema, unique vector IDs, exact decimal strings, independent expected results, digest and coverage references; reject malformed or unsupported versions. Manifest must resolve all referenced sets. |
| `test_vectors/monetary/vectors.json` | Exact magnitude, scale, currency and conservation. Validate versioned schema, unique vector IDs, exact decimal strings, independent expected results, digest and coverage references; reject malformed or unsupported versions. Manifest must resolve all referenced sets. |
| `test_vectors/historical/vectors.json` | Legacy commitments, currency revisions and receipts. Validate versioned schema, unique vector IDs, exact decimal strings, independent expected results, digest and coverage references; reject malformed or unsupported versions. Manifest must resolve all referenced sets. |
| `test_vectors/canonicalisation/vectors.json` | Canonical bytes, ordering and digest. Validate versioned schema, unique vector IDs, exact decimal strings, independent expected results, digest and coverage references; reject malformed or unsupported versions. Manifest must resolve all referenced sets. |
| `test_vectors/concurrency/vectors.json` | Stale context, uniqueness and atomic groups. Validate versioned schema, unique vector IDs, exact decimal strings, independent expected results, digest and coverage references; reject malformed or unsupported versions. Manifest must resolve all referenced sets. |
| `test_vectors/distributed/vectors.json` | Partial finality and authority epochs. Validate versioned schema, unique vector IDs, exact decimal strings, independent expected results, digest and coverage references; reject malformed or unsupported versions. Manifest must resolve all referenced sets. |
| `test_vectors/adversarial/vectors.json` | Malformed input, replay and resource refusal. Validate versioned schema, unique vector IDs, exact decimal strings, independent expected results, digest and coverage references; reject malformed or unsupported versions. Manifest must resolve all referenced sets. |
| `test_vectors/recovery/vectors.json` | Missing history, checkpoints and replay equivalence. Validate versioned schema, unique vector IDs, exact decimal strings, independent expected results, digest and coverage references; reject malformed or unsupported versions. Manifest must resolve all referenced sets. |

All 95 non-register entries now have acceptance specifications. This is design coverage, not executed verification or final physical uniqueness. Exact per-file LC/OVL links remain a separate gate.

### 88.11 Individual invariant traceability — first qualification pass

The following proposed primary destinations and verification targets refine section 37.2. They are exact inventory paths, not claims of existing implementations. Each row retains the original invariant wording in section 37. The acceptance scenario is a minimum obligation, not a complete test suite. Existing section 87 alias dispositions control physical creation. Cross-crate enforcement remains external: Common supplies Money; Database proves atomicity, durability and uniqueness; Application supplies authoritative context; Security and Offline Sync supply authority evidence. Architecture checks in the table require separate source/graph review and cannot be satisfied by a passing Rust unit test alone. All evidence is pending. The frozen master register is the sole reconciliation reference; no new source inspection is asserted.

| Invariant | Primary design destination | Verification target | Minimum acceptance evidence |
|---|---|---|---|
| LC-001 | `src/invariants/double_entry/balance.rs` | `tests/double_entry.rs` | Unequal exact totals refuse even if rounded totals agree. |
| LC-002 | `src/monetary/contract.rs` | `tests/exact_money.rs` | Reject float input on authoritative paths; inspect types and callers. |
| LC-003 | `src/monetary/precision/precision_loss.rs` | `tests/exact_money.rs` | Reject nonzero digits lost at interchange. |
| LC-004 | `src/monetary/rounding/rounding_evidence.rs` | `tests/exact_money.rs` | Missing rounding policy or residual evidence refuses. |
| LC-005 | `src/invariants/double_entry/non_negative.rs` | `tests/double_entry.rs` | Negative debit or credit refuses. |
| LC-006 | `src/invariants/double_entry/line_structure.rs` | `tests/double_entry.rs` | Both positive sides refuse. |
| LC-007 | `src/invariants/double_entry/line_structure.rs` | `tests/compound_journals.rs` | Zero-only monetary movement refuses. |
| LC-008 | `src/invariants/composition.rs` | `tests/regression_tests.rs` | Legacy facade and canonical predicate agree; source uniqueness review required. |
| LC-009 | `src/monetary/contract.rs` | `tests/exact_money.rs` | Common Money is sole representation; inspect dependency and types. |
| LC-010 | `src/invariants/scope/book.rs` | `tests/foundation.rs` | Wrong Book or organisation binding refuses. |
| LC-011 | `src/invariants/scope/account.rs` | `tests/posting_contracts.rs` | Missing or foreign account evidence cannot verify. |
| LC-012 | `src/invariants/history/immutability.rs` | `tests/journal_integrity.rs` | Changed committed payload refuses; database append-only evidence required. |
| LC-013 | `src/corrections/original_binding.rs` | `tests/adjustments.rs` | Correction preserves original bytes and records new effect. |
| LC-014 | `src/corrections/reversal/line_multiplicity.rs` | `tests/exact_reversals.rs` | Equal aggregate with different duplicate count refuses. |
| LC-015 | `src/corrections/reversal/exact_match.rs` | `tests/exact_reversals.rs` | One exact unit difference refuses. |
| LC-016 | `src/currency/amount_binding.rs` | `tests/currency_integrity.rs` | Different denomination with same numeric value refuses. |
| LC-017 | `src/currency/balance_constraints.rs` | `tests/currency_integrity.rs` | Unrelated currencies cannot be summed as one balance. |
| LC-018 | `src/monetary/allocation/verification.rs` | `tests/allocation_conservation.rs` | Allocation sum differing from source refuses. |
| LC-019 | `src/accounting_constraints/verification.rs` | `tests/accounting_constraints.rs` | Unsupported policy revision cannot verify. |
| LC-020 | `src/foundation/results.rs` | `tests/resource_exhaustion.rs` | Incomplete evidence or exhausted budget never returns success. |
| LC-021 | `src/posting/preconditions.rs` | `tests/concurrency_contracts.rs` | Changed relevant state requires revalidation or refusal at commit. |
| LC-022 | `src/transaction/idempotency/conflicting_reuse.rs` | `tests/idempotency.rs` | Same operation identity with different payload refuses. |
| LC-023 | `src/transaction/receipt.rs` | `tests/persistence_contracts.rs` | Missing durable outcome cannot produce final receipt. |
| LC-024 | `src/posting/effect_set.rs` | `tests/posting_contracts.rs` | Missing declared effect prevents atomic success. |
| LC-025 | `src/integrity/history/continuity.rs` | `tests/hash_chains.rs` | Missing predecessor or gap refuses complete history. |
| LC-026 | `src/integrity/commitment.rs` | `tests/hash_chains.rs` | Altered committed bytes fail digest verification. |
| LC-027 | `src/integrity/algorithm_version.rs` | `tests/compatibility.rs` | Unsupported or downgraded profile refuses. |
| LC-028 | `src/integrity/checkpoints/trusted_reference.rs` | `tests/checkpoints.rs` | Self-supplied anchor cannot establish independent trust. |
| LC-029 | `src/integrity/proofs/completeness.rs` | `tests/merkle_proofs.rs` | Inclusion alone cannot prove complete history. |
| LC-030 | `src/recovery_contracts/activation_verification.rs` | `tests/recovery_contracts.rs` | Unverified restored history cannot qualify for activation. |
| LC-031 | `src/offline_contracts/conflict_classification.rs` | `tests/offline_contracts.rs` | Divergent final histories cannot silently merge. |
| LC-032 | `src/distributed_contracts/finality_evidence.rs` | `tests/distributed_contracts.rs` | Missing participant commitment prevents final success. |
| LC-033 | `src/canonicalisation/version.rs` | `tests/canonicalisation.rs` | Historical bytes remain verified under original profile. |
| LC-034 | `src/model/metadata.rs` | `tests/temporal_integrity.rs` | Changed committed metadata cannot alter original meaning. |
| LC-035 | `src/resource_management/budget.rs` | `tests/resource_exhaustion.rs` | No fixed business cap; explicit budget refusal distinguished. |
| LC-036 | `src/resource_management/budget.rs` | `tests/resource_exhaustion.rs` | Exhaustion yields incomplete/refused result without false success. |
| LC-037 | `src/diagnostics/redaction.rs` | `tests/security_contracts.rs` | Secrets and private financial values excluded from diagnostic output. |
| LC-038 | `src/lib.rs` | `tests/regression_tests.rs` | Compile and source gate forbid first-party unsafe Rust. |
| LC-039 | `Cargo.toml` | `tests/regression_tests.rs` | Resolved dependency graph excludes database dependency. |
| LC-040 | `Cargo.toml` | `tests/regression_tests.rs` | Resolved dependency graph excludes accounting domain dependency. |
| LC-041 | `src/security_contracts/authorisation_binding.rs` | `tests/security_contracts.rs` | Consume authoritative evidence; no independent authorization engine. |
| LC-042 | `src/offline_contracts/authority_model.rs` | `tests/offline_contracts.rs` | No transport or synchronization engine in kernel. |
| LC-043 | `src/invariants/composition.rs` | `tests/regression_tests.rs` | All authoritative writers delegate to canonical predicates; consumer audit required. |
| LC-044 | `src/performance/deterministic_reduction.rs` | `tests/deterministic_execution.rs` | Same canonical input yields same exact outcome across execution orders. |
| LC-045 | `src/lib.rs` | `tests/deterministic_execution.rs` | Pure validation succeeds without network access. |
| LC-046 | `src/lib.rs` | `tests/offline_contracts.rs` | Independent local Book validates without central server. |
| LC-047 | `LEDGER-DESIGN.md` | `tests/regression_tests.rs` | Every required deliverable has substantive implementation and acceptance evidence. |
| LC-048 | `Cargo.toml` | `tests/regression_tests.rs` | Every exception has approved ADR and resolved graph evidence. |
| LC-049 | `src/compatibility/migration_requirements.rs` | `tests/compatibility.rs` | Migration preserves exact historical meaning and commitments. |
| LC-050 | `assurance/qualification/QUALIFICATION-CRITERIA.md` | `tests/regression_tests.rs` | No readiness claim without applicable executable and review evidence. |

**Reverse traceability:** each destination and verification target in this table shall reference its corresponding LC identifiers in its file documentation or test case metadata. Multiple invariants may share a canonical predicate; the table does not authorize separate implementations. The remaining inventory entries inherit section 88 contracts but do not yet have exhaustive individual requirement links. The next pass shall map the 62 direct OVL findings to precise destinations and external enforcement evidence, then review the 238 external dispositions for interface obligations. No requirement is closed merely because it has a path.

### 88.12 Direct master finding traceability

Each row binds a frozen master finding to a primary existing design-inventory destination and verification target via section 88.11. The master acceptance text is retained verbatim below; it is not narrowed to the kernel test. External owners must demonstrate their part separately. In particular, projection, ageing, graph, edge and governance findings do not authorize implementing those services inside Core. For such findings the mapped Core path is only the relevant boundary or non-duplication guard. These are proposed links, not verified source implementations. The controlling alias register applies. All acceptance evidence remains pending.

| Finding | LC anchor | Core destination | Core verification target | External enforcement | Original master acceptance obligation |
|---|---|---|---|---|---|
| OVL-021 | LC-041 | `src/security_contracts/authorisation_binding.rs` | `tests/security_contracts.rs` | Security/Audit: evidence provenance and persistence overlap | Typed evidence provenance and independent verification; verify persistence overlap. |
| OVL-040 | LC-022 | `src/transaction/idempotency/conflicting_reuse.rs` | `tests/idempotency.rs` | Accounting/Database: writeoff and recovery identity | Operation identity not debtor/day; verified writeoff and recovery commitment. |
| OVL-056 | LC-023 | `src/transaction/receipt.rs` | `tests/persistence_contracts.rs` | Application/Events: distinguish occurrence, delivery and commitment | Separate event occurrence, delivery and financial commitment. |
| OVL-082 | LC-002 | `src/monetary/contract.rs` | `tests/exact_money.rs` | Common/Wire: exact Money and approved interchange | No float or arbitrary precision cap in authoritative validation. |
| OVL-083 | LC-001 | `src/invariants/double_entry/balance.rs` | `tests/double_entry.rs` | Accounting/Database/Reporting: statement profit and every writer | Balanced statements including period profit; all writers enforce invariants and idempotency. |
| OVL-084 | LC-008 | `src/invariants/composition.rs` | `tests/regression_tests.rs` | Calculations/Accounting/Ledger-services: relocate defective analytics | No defective analytical validator used for commitment; correct metrics. |
| OVL-085 | LC-008 | `src/invariants/composition.rs` | `tests/regression_tests.rs` | Receivables/Payables/Calculations: disjoint ageing buckets and totals | No overlapping buckets; reconcile total overdue amounts. |
| OVL-086 | LC-026 | `src/integrity/commitment.rs` | `tests/hash_chains.rs` | Ledger-services/Audit: scoped snapshot and provenance | Exact financial integrity; provenance and snapshot evidence. |
| OVL-088 | LC-027 | `src/integrity/algorithm_version.rs` | `tests/compatibility.rs` | Common/Security: primitive policy and independent oracle | One production primitive policy; independent verification permitted. |
| OVL-089 | LC-028 | `src/integrity/checkpoints/trusted_reference.rs` | `tests/checkpoints.rs` | Security/Database: authenticated anchors and recovery | Authenticated checkpoints, versioned encoding and recovery evidence. |
| OVL-090 | LC-014 | `src/corrections/reversal/line_multiplicity.rs` | `tests/exact_reversals.rs` | Database: atomic reversal uniqueness | Repeated accounts handled; concurrent duplicate reversal rejected. |
| OVL-103 | LC-031 | `src/offline_contracts/conflict_classification.rs` | `tests/offline_contracts.rs` | Offline-sync/Security: encrypted transport and key custody | Sync acceptance not financial commitment; no untrusted server key disclosure. |
| OVL-110 | LC-022 | `src/transaction/idempotency/conflicting_reuse.rs` | `tests/idempotency.rs` | Application/Database/Gateway: durable semantic retry across transports | Retries through different transports do not duplicate financial commitments; crash after commit before response recovers receipt; changed semantic input conflicts; verify all financial writer paths and claim atomicity. |
| OVL-121 | LC-048 | `Cargo.toml` | `tests/regression_tests.rs` | Application/architecture governance: align designs and migration | Both designs agree on package boundaries, commitment evidence and migration sequence; proposed modules distinguished from implemented modules. |
| OVL-124 | LC-001 | `src/invariants/double_entry/balance.rs` | `tests/double_entry.rs` | Database/Application: every reachable writer and atomic append | Prove every reachable financial writer validates exact balanced lines, authorised accounts and canonical hash before commit; concurrent append and failure injection demonstrate no partial writes or forks. |
| OVL-145 | LC-033 | `src/canonicalisation/version.rs` | `tests/canonicalisation.rs` | Common/Security/Wire: primitive parsing, entropy and compatibility | Strict protocol parsing, known-answer vectors, malformed input rejection, secure entropy failures and versioned compatibility tested; no claim that existing JWT signature verification is broken without inspection. |
| OVL-156 | LC-039 | `Cargo.toml` | `tests/regression_tests.rs` | Ledger-services/xtask: exact ADR-009 exception | Exact exception is documented and tested; stale exceptions fail; Core has no storage dependency. |
| OVL-164 | LC-012 | `src/invariants/history/immutability.rs` | `tests/journal_integrity.rs` | Database: enumerate mutation doors and refuse bypass | Enumerate all mutation call sites; negative tests reject unvalidated append, update, delete and import paths across backends. |
| OVL-165 | LC-021 | `src/posting/preconditions.rs` | `tests/concurrency_contracts.rs` | Database: separate connections, restart and independent Books | Run on SQLite and PostgreSQL with separate connections, many writers, process restart and independent Books; prove no forks or lost acknowledged writes. |
| OVL-168 | LC-002 | `src/monetary/contract.rs` | `tests/exact_money.rs` | Common/Wire/Database: parity and recorded execution | Execute exact arithmetic, wire round-trip, tamper, reversal and backend parity tests with recorded evidence; no silent skips. |
| OVL-174 | LC-048 | `Cargo.toml` | `tests/regression_tests.rs` | xtask/CI: resolved graph and cycle checks | Generate machine-readable resolved graph per supported profile; check strongly connected components, forbidden directions, exception scope and missing members. Do not certify cycle freedom from this manual manifest review. |
| OVL-178 | LC-024 | `src/posting/effect_set.rs` | `tests/posting_contracts.rs` | Application/Workflow/Database: lifecycle transitions and durable effects | Each transition has one authority and durable evidence; no generic state transition can bypass posting invariants. |
| OVL-179 | LC-050 | `assurance/qualification/QUALIFICATION-CRITERIA.md` | `tests/regression_tests.rs` | Architecture governance: provenance and readiness | Every rewritten design has canonical path, baseline commit, evidence scope, requirement traceability and explicit unverified dependencies. |
| OVL-184 | LC-003 | `src/monetary/precision/precision_loss.rs` | `tests/exact_money.rs` | Common/Wire: exact scale and ratio contracts | Test huge amounts, excess scale refusal, trailing zeros, allocation, exact round trips and authoritative ratio use; reconcile legacy parity without preserving known monetary loss. |
| OVL-186 | LC-043 | `src/invariants/composition.rs` | `tests/regression_tests.rs` | Database/Application: all writers delegate | Prove all writer paths invoke canonical validation; reject unchained, unbalanced or duplicate reversal commits across supported backends. |
| OVL-188 | LC-011 | `src/invariants/scope/account.rs` | `tests/posting_contracts.rs` | Accounting/Database: chart identity and revision | No competing chart mutation; resolve account identity and classification at the committed revision. |
| OVL-191 | LC-029 | `src/integrity/proofs/completeness.rs` | `tests/merkle_proofs.rs` | Accounting/Reporting/Ledger-services: arbitrary as-of committed snapshots | Report arbitrary as-of dates from one committed revision; pending operations excluded or explicitly labelled; no duplicate normative design. |
| OVL-192 | LC-008 | `src/invariants/composition.rs` | `tests/regression_tests.rs` | Ledger-services/xtask: no competing predicate or posting authority | Gate permits only the documented exception; no posting authority or independent balance comparison in Ledger Services. |
| OVL-193 | LC-019 | `src/accounting_constraints/verification.rs` | `tests/accounting_constraints.rs` | Accounting/Books: configuration without invariant weakening | Rename accounts, change currency and fiscal calendar without changing engine code or weakening invariants. |
| OVL-195 | LC-024 | `src/posting/effect_set.rs` | `tests/posting_contracts.rs` | Accounting/Database: atomic provisional account creation | Concurrent account creation avoids duplicates; failed posting leaves no provisional account; reclassification is a transfer entry. |
| OVL-211 | LC-023 | `src/transaction/receipt.rs` | `tests/persistence_contracts.rs` | Database/Application: derive posted status from commitment | Test arbitrary status, receipt path, draft promotion and reversal; only valid posted commitments enter journal. |
| OVL-212 | LC-026 | `src/integrity/commitment.rs` | `tests/hash_chains.rs` | Database/Wire: canonical payload and annotation policy | Golden vectors across backends; mutation tests for committed fields; explicit annotation integrity policy; old hashes remain verifiable. |
| OVL-213 | LC-033 | `src/canonicalisation/version.rs` | `tests/canonicalisation.rs` | Database/Wire: legacy reconstruction without rewriting history | Verify historical fixtures, malformed amounts and precision loss; report legacy assurance limits without changing stored history. |
| OVL-214 | LC-021 | `src/posting/preconditions.rs` | `tests/concurrency_contracts.rs` | Accounting/Database: account and period race | Race account changes and period close against posting; no stale-policy commitment; retry revalidates. |
| OVL-215 | LC-022 | `src/transaction/idempotency/conflicting_reuse.rs` | `tests/idempotency.rs` | Database/Application: draft/direct/reversal/receipt equivalence | Trace all callers; compare draft, direct, reversal and receipt paths; verify atomic receipt, replay and changed-payload refusal. |
| OVL-219 | LC-014 | `src/corrections/reversal/line_multiplicity.rs` | `tests/exact_reversals.rs` | Database/Accounting: immutable reversal lifecycle | Verify exact mirror, duplicate-line multiplicity, concurrent reversal, invalid status and generic deletion refusal. |
| OVL-220 | LC-023 | `src/transaction/receipt.rs` | `tests/persistence_contracts.rs` | Database: all receipt doors and crash recovery | Compare all receipt doors for chain, period, account, reversal and uniqueness enforcement; inject crash and retry. |
| OVL-221 | LC-021 | `src/posting/preconditions.rs` | `tests/concurrency_contracts.rs` | Database: predecessor and period coordination | Concurrent close versus append, separate connections, independent Books and stale predecessor tests; verify all period mutations share coordination. |
| OVL-222 | LC-015 | `src/corrections/reversal/exact_match.rs` | `tests/exact_reversals.rs` | Database: exact mirror at durable boundary | Inspect shared helper; test mismatched mirrors, duplicate reversals across connections and rollback. |
| OVL-223 | LC-012 | `src/invariants/history/immutability.rs` | `tests/journal_integrity.rs` | Database: semantic writer versus generic mutation | Trace all public and trait doors, verify missing predecessor and generic journal mutation refusal; preserve legitimate draft and migration operations. |
| OVL-225 | LC-010 | `src/invariants/scope/book.rs` | `tests/foundation.rs` | Database/Tenancy: immutable scope and protected updates | Attempt forbidden scope changes and journal mutations through all public doors; verify typed refusal and unchanged records. |
| OVL-226 | LC-025 | `src/integrity/history/continuity.rs` | `tests/hash_chains.rs` | Database: typed predecessor and status guards | Missing or malformed predecessor, generic creation and unsupported status must refuse without mutation; preserve genesis and migration semantics. |
| OVL-227 | LC-014 | `src/corrections/reversal/line_multiplicity.rs` | `tests/exact_reversals.rs` | Database: exact reversal delegation and uniqueness | Concurrent reversals, repeated accounts, large exact amounts, wrong Book and mismatched lines; exactly one committed correction. |
| OVL-229 | LC-012 | `src/invariants/history/immutability.rs` | `tests/journal_integrity.rs` | Database/Tenancy: protected mutations and cross-Book isolation | Direct and wrapped mutation tests reject ownership changes, journal edits/deletes and stale updates; verify cross-Book isolation. |
| OVL-232 | LC-011 | `src/invariants/scope/account.rs` | `tests/posting_contracts.rs` | Database/Accounting: atomic account relationship | Concurrent account deletion or change cannot produce an orphan posting; exact line/account relationship parity. |
| OVL-235 | LC-029 | `src/integrity/proofs/completeness.rs` | `tests/merkle_proofs.rs` | Ledger-services/Accounting/Database: cash projection rebuild | Exact cash-to-journal reconciliation, concurrent updates, rollback and rebuild from authoritative history. |
| OVL-236 | LC-024 | `src/posting/effect_set.rs` | `tests/posting_contracts.rs` | Database: seven receipt doors and rollback | Negative tests for generic journal writes/deletes and direct scope changes; all seven receipts rollback and replay consistently. |
| OVL-237 | LC-022 | `src/transaction/idempotency/conflicting_reuse.rs` | `tests/idempotency.rs` | Accounting/Database: opening balance uniqueness | Concurrent opening attempts yield one effect; retry returns original receipt; corrections use authorised journal entries. |
| OVL-239 | LC-013 | `src/corrections/original_binding.rs` | `tests/adjustments.rs` | Accounting/Database: immutable accrual reversal linkage | Repeated reversal and competing changes cannot replace the original reversal linkage; original entry remains immutable. |
| OVL-242 | LC-019 | `src/accounting_constraints/verification.rs` | `tests/accounting_constraints.rs` | Accounting/Database: specialized receipt business validation | Reject inconsistent accounts, amounts, references and source evidence on both backends; demonstrate no weaker alternative writer. |
| OVL-245 | LC-029 | `src/integrity/proofs/completeness.rs` | `tests/merkle_proofs.rs` | Accounting/Database/Ledger-services: cash projection and mapping parity | Expense and prepayment mapping parity, exact balances and independent journal reconciliation; invalid amount and stale projection refuse. |
| OVL-246 | LC-024 | `src/posting/effect_set.rs` | `tests/posting_contracts.rs` | Database: fail-closed capability and conformance | Unsupported backend refuses before mutation; test doubles cannot masquerade as production; conformance proves atomic draft consumption, uniqueness and receipt parity. |
| OVL-247 | LC-025 | `src/integrity/history/continuity.rs` | `tests/hash_chains.rs` | Database/Ledger-services: full history not tip count | Detect disconnected or damaged history independently of tip count; no silent repair or genesis reset; preserve valid chain extension. |
| OVL-248 | LC-041 | `src/security_contracts/authorisation_binding.rs` | `tests/security_contracts.rs` | Application/Gateway/Runtime: trusted ingress and receipt parity | HTTP and local execution produce equivalent receipts and refuse unauthorised operations; verify middleware and route coverage. |
| OVL-249 | LC-031 | `src/offline_contracts/conflict_classification.rs` | `tests/offline_contracts.rs` | Offline-sync/Security/Database: separate sync and posting receipts | Test replay, changed payload under same identity, revoked device, conflicting financial operations and distinct sync versus posting receipts. |
| OVL-253 | LC-024 | `src/posting/effect_set.rs` | `tests/posting_contracts.rs` | Assets/Accounting/Database: atomic depreciation lifecycle | Inject failure between writes; no double charge or false completion; receipt links journal and register. |
| OVL-259 | LC-010 | `src/invariants/scope/book.rs` | `tests/foundation.rs` | Books/Tenancy/Database/Audit: deletion race and retention | Race deletion against posting and membership changes; interruption cannot leave partially deleted Book; retain required evidence. |
| OVL-264 | LC-031 | `src/offline_contracts/conflict_classification.rs` | `tests/offline_contracts.rs` | Offline-sync/Application: authoritative conflict classification | Mismatched or missing declarations cannot authorise financial mutation; encrypted replication acknowledgement never substitutes for financial commitment. |
| OVL-275 | LC-010 | `src/invariants/scope/book.rs` | `tests/foundation.rs` | Database: scoped edge identity and deletion | Test same-ID records across kinds and Books; deletion and traversal must never affect unrelated edges. Preserve transactional deletion for eligible records only. |
| OVL-278 | LC-011 | `src/invariants/scope/account.rs` | `tests/posting_contracts.rs` | Accounting/Database: unique account resolution | Prove unique account number per Book or explicit versioned mapping; ambiguous or absent account must refuse posting atomically. |
| OVL-279 | LC-022 | `src/transaction/idempotency/conflicting_reuse.rs` | `tests/idempotency.rs` | Database: successor, reversal and operation uniqueness | Concurrent and alternative writer tests prove one successor and one permitted reversal; operation identity uniqueness is scoped and policy-aware. |
| OVL-281 | LC-011 | `src/invariants/scope/account.rs` | `tests/posting_contracts.rs` | Database: referential integrity and migration | Orphan and cross-scope edges refused; deletion cannot remove unrelated edges; migration detects ambiguity. |

Supporting documentation: `assurance/traceability/REQUIREMENT-TRACEABILITY.md` shall retain every row and reverse link; `conformance/backend_requirements/BACKEND-REQUIREMENTS.md` shall record external persistence obligations; `assurance/qualification/QUALIFICATION-CRITERIA.md` shall record unresolved evidence. These shared documents are not additional implementation authorities. The remaining 238 external findings require interface disposition review; no source rescan is implied.

### 88.13 External master finding interface register

The following 238 entries preserve the master rewrite keys, proposed ownership and future acceptance obligations verbatim (except Markdown table escaping). The LC anchors are **candidate conditional interface review links**, selected from explicit master rewrite keys, not verified call paths or exhaustive requirement mappings. Section 88.11 supplies their existing canonical file and verification destinations. A link applies only where the external capability actually supplies financial effects or evidence to Core; otherwise the external owner alone implements and verifies the finding. LC-043 is a non-duplication guard, not a mandate to add a kernel interface. No new source files, dependency exceptions or external service implementations are authorised by this register. All external acceptance evidence remains pending. The master is a separate local reference, not a member of this single-document ZIP.

| Finding | Master rewrite keys | Master ownership and reconciliation | Conditional Core review anchor | Original external acceptance obligation |
|---|---|---|---|---|
| OVL-001 | `identity`, `platform/identity`. | Merge canonical domain identity specification; platform Identity authenticates operators, domain Identity owns economic parties. | LC-041 | One canonical domain design preserves unique requirements; no domain identity authentication engine. |
| OVL-002 | `payroll`, `human_resources`, `accounting`. | HR owns workforce plans and leave quantities; Payroll values remuneration; Accounting recognises. | LC-019 | One enrolment and leave authority; monetary payroll consumes verified facts. |
| OVL-003 | `accounting`, `taxation`. | Taxation determines statutory obligations; Accounting owns recognised balances. | LC-019 | Reconcile statutory and posted balances with effective dates, reversals and provenance. |
| OVL-004 | `procurement`, `purchases`, `logistics`, `contracts`, `payables`, `inventory`. | Procurement owns sourcing; Purchases orders and acquisition; Contracts agreements; Payables obligations; Inventory receipt. | No direct interface established; LC-043 boundary guard only | One order lifecycle and explicit fulfilment contracts. |
| OVL-005 | `transport`, `logistics`, `maintenance`, `assets`. | Transport owns carriage, fleet and trips; Logistics shipments and distribution; Maintenance condition; Assets register. | No direct interface established; LC-043 boundary guard only | No duplicate trip or consignment authority. |
| OVL-006 | `assets`, `inventory`, `costing`. | Inventory owns stock; migrate asset inventory functionality to Inventory and canonical costing. | LC-019 | Asset register no longer maintains competing stock balances. |
| OVL-007 | `assets`, `inventory`, `costing`, `accounting`. | Inventory cost layers; Costing allocation; Accounting measurement policy; canonical calculation. | LC-019 | Exact quantities and amounts; framework-specific methods; reject invalid stock movements. |
| OVL-008 | `equity`, `ownership`, `accounting`. | Ownership legal interests; Equity capital instruments and issuance; Accounting recognition. | LC-019 | One ownership register and linked issuance facts. |
| OVL-009 | `partnerships`, `contracts`, `ownership`, `accounting`. | Partnerships lifecycle and allocations; Contracts agreements; Ownership interests; Accounting capital. | LC-019 | No competing legal ownership or recognised capital balances. |
| OVL-010 | `finance`, `investment`. | Investment owns holdings and portfolio performance; Finance decision support. | No direct interface established; LC-043 boundary guard only | Single holdings authority; Finance consumes it. |
| OVL-011 | `treasury`, `liabilities`. | Liabilities owns debt and schedules; Treasury funding and liquidity. | No direct interface established; LC-043 boundary guard only | Debt balances reconcile to authoritative obligations. |
| OVL-012 | `banking`, `accounting`. | Banking owns reconciliation; Accounting provides posted cash facts and adjustments. | LC-019 | One matching authority, explicit tolerances, complete scoped data and historical migration. |
| OVL-013 | `equity`, `liabilities`, `treasury`, `accounting`. | Liabilities debt; Equity conversion; Treasury funding; Accounting classification. | LC-019 | Verify source before migration; no duplicate debt register. |
| OVL-014 | `equity`, `accounting`, `kernel/ledger-services`. | Equity supplies issuance facts; Accounting prepares recognition; Ledger Services resolves accounts. | LC-019, LC-029 | No hardcoded nominal value or competing posting contract. |
| OVL-015 | `finance`, `treasury`. | Finance planning and feasibility; Treasury liquidity, funding and exposure. | No direct interface established; LC-043 boundary guard only | Distinct planning and operational funding contracts. |
| OVL-016 | `insurance`, `pensions`. | Insurance contracts and coverage; Pensions entitlements and retirement administration. | No direct interface established; LC-043 boundary guard only | Explicit pension insurance integration without duplicate entitlement records. |
| OVL-017 | `finance`, `insurance`. | Insurance owns claims and settlement using authoritative policy terms. | No direct interface established; LC-043 boundary guard only | No competing claim register or unverified settlement terms. |
| OVL-018 | `pensions`, `accounting`, `common/actuarial`, `calculations/equity_payroll`, `calculations/group_accounting`. | Canonical pension accounting measurement; Actuarial models; Pensions facts; Accounting recognition. | LC-019, LC-009 | Distinguish zero from absent; exact amounts; equivalent verified calculations. |
| OVL-019 | `compliance`, `risk`. | Risk owns risk register and methodology; Compliance obligations and assessments. | No direct interface established; LC-043 boundary guard only | One risk register and versioned scoring policy. |
| OVL-020 | `audit`, `compliance`. | Compliance operational assessments; Audit independent assurance. | LC-029 | No fabricated compliance from empty assessments; independent evidence retained. |
| OVL-022 | `treasury`, `public_finance`, `liabilities`, `budgeting`. | Public Finance fiscal position; Treasury liquidity; Liabilities debt; Budgeting appropriations. | No direct interface established; LC-043 boundary guard only | No competing sovereign debt or fiscal register. |
| OVL-023 | `accounting`, `npo`, `public_finance`. | Accounting financial fund authority; NPO donor restrictions; Public Finance statutory restrictions. | LC-019 | One recognised fund balance; migrate restrictions and historical transactions. |
| OVL-024 | `npo`, `budgeting`. | Budgeting owns budget versions; NPO programme context. | No direct interface established; LC-043 boundary guard only | One budget authority. |
| OVL-025 | `npo`, `audit`, `compliance`. | Audit assurance; Compliance control obligations; NPO context. | LC-029 | No competing audit or control lifecycle. |
| OVL-026 | `npo`, `projects`. | Projects owns project execution; NPO programmes and mission outcomes. | No direct interface established; LC-043 boundary guard only | Linked programme/project identities and no duplicate project state. |
| OVL-027 | `npo`, `human_resources`. | HR owns workforce and volunteer administration; NPO programme assignments. | No direct interface established; LC-043 boundary guard only | Single volunteer identity and service history. |
| OVL-028 | `npo`, `assets`, `accounting`, `reporting`. | Accounting financial statements; Assets register; NPO mission metrics; Reporting composition. | LC-019, LC-029 | Statements derive from recognised facts and reconcile; no fabricated balances. |
| OVL-029 | `analytics`, `finance`, `budgeting`, `treasury`, `risk`, `common/statistics`. | Statistics models; Budgeting plans; Analytics interpretation; Finance decisions; Treasury cash forecast; Risk stress. | LC-029, LC-009 | One model implementation per methodology; distinct scenario ownership. |
| OVL-030 | `automation`, `workflow`, `platform/events`, `runtime`. | Automation triggers; Workflow process and compensation; Runtime execution; Application orchestration. | LC-023 | Actual execution evidence; no simulated compensation success. |
| OVL-031 | `budgeting`, `accounting`, `analytics`, `taxation`. | Accounting actuals; Budgeting forecasts; Analytics variance; Taxation tax policy. | LC-019, LC-029 | Actuals and forecasts clearly separated; applicable tax assumptions explicit. |
| OVL-032 | `catalogue`, `sales`, `invoicing`, `costing`. | Catalogue offers and promotions; Sales negotiated price; Invoicing application; Costing feasibility. | LC-019 | One promotion policy with exact invoice application. |
| OVL-033 | `contracts`, `common/contracts`. | Common typed contract primitives; domain Contracts lifecycle. | LC-009 | No lifecycle persistence in Common. |
| OVL-034 | `departmental`, `costing`, `accounting`. | Departmental hierarchy; Costing allocation; Accounting recognition. | LC-019 | One hierarchy and one allocation authority. |
| OVL-035 | `departmental`, `costing`, `accounting`, `budgeting`. | Costing canonical allocation; Departmental supplies drivers; Accounting recognises. | LC-019 | Conserve totals, validate drivers, prevent duplicate allocation and require commitment evidence. |
| OVL-036 | `data`, `adapters`, `infrastructure`, `runtime`. | Data policy and catalogue; adapters actual snapshots; infrastructure archive; Runtime execution. | LC-023 | Restore verified bytes and financial integrity; no metadata-only success. |
| OVL-037 | `data`, `automation`, `workflow`, `runtime`. | Data transformation and lineage; Runtime execution; Workflow approvals; Automation triggers. | LC-023 | Completion requires actual processed records and execution evidence. |
| OVL-038 | `analytics`, `common/statistics`. | Statistics canonical percentile; Analytics interpretation. | LC-029, LC-009 | Bounded valid percentiles and documented ranking semantics. |
| OVL-039 | `environmental`, `assets`, `liabilities`, `accounting`. | Environmental operational facts; Assets recognised assets; Liabilities obligations; Accounting recognition. | LC-019 | No competing recognised balances. |
| OVL-041 | `receivables`, `risk`, `accounting`. | Receivables exposures; Risk assessment; Accounting allowance. | LC-019 | Versioned assumptions, explicit grade transitions and reconciled allowance. |
| OVL-042 | `invoicing`, `catalogue`, `platform/monetization`, `receivables`. | Catalogue customer offerings; Invoicing billing; Monetization platform entitlements. | No direct interface established; LC-043 boundary guard only | Separate customer subscriptions from platform subscriptions; actual plan terms used. |
| OVL-043 | `payments`, `sales`, `inventory`, `receivables`, `taxation`, `accounting`, `application`. | Payments evidence; Application orchestrates Sales, Inventory, Receivables, Taxation, Accounting. | LC-019, LC-023 | No success without verified financial commitment; no custody or direct money transfer. |
| OVL-044 | `multimodal`, `platform/documents`, `data`. | Multimodal recognition candidates; Documents lifecycle; Data migration. | No direct interface established; LC-043 boundary guard only | One document lifecycle with traceable recognition evidence. |
| OVL-045 | `multimodal`, `platform/intelligence`, `runtime`. | Multimodal extraction; Intelligence reasoning; Runtime execution. | LC-023 | Actual recognition and provenance; no fabricated confidence. |
| OVL-046 | `trade`, `sales`, `purchases`, `procurement`, `logistics`, `taxation`. | Trade customs, origin and import/export; existing order authorities retained. | LC-019 | No duplicate order or shipment authority. |
| OVL-047 | `finance`, `trade`, `risk`. | Finance instruments; Trade commercial evidence; Risk assessment. | No direct interface established; LC-043 boundary guard only | Versioned terms and risk methodology; no status-only settlement. |
| OVL-048 | `common/financial_math`, `common/valuation`, `finance`, `calculations/capital_valuation`. | Financial Math canonical time value; Valuation methods; Finance decisions. | LC-019, LC-009 | Exact monetary boundaries, explicit compounding and terminal value assumptions. |
| OVL-049 | `common/financial_math`, `finance`, `calculations/capital_valuation`. | Financial Math canonical solver. | LC-019, LC-009 | Multiple roots, no-solution, irregular dates and negative rates correctly represented. |
| OVL-050 | `common/valuation`, `common/statistics`, `common/market_data`, `treasury`, `risk`, `calculations/treasury_fx`, `calculations/market_risk`. | Valuation pricing; Statistics probability; Market Data observations; Risk exposure. | LC-019, LC-009 | Canonical pricing and Greeks with verified formulas and units. |
| OVL-051 | `common/statistics`, `common/valuation`, `calculations/market_risk`. | Statistics owns reusable probability primitives; Valuation pricing consumes. | LC-019, LC-009 | Preserve intentional reuse; no second production normal CDF. |
| OVL-052 | `common/currency`, `common/market_data`, `accounting`, `treasury`, `risk`. | Currency identity and conversion; Market Data rates; Accounting IAS 21 policy. | LC-019, LC-009 | Historical and fair-value dates distinguished; provenance retained. |
| OVL-053 | `common/calendar`, `accounting`, `runtime`. | Calendar canonical civil and business dates; Runtime clock; Accounting periods. | LC-019, LC-023, LC-009 | Reject invalid dates; version holidays and recurrence. |
| OVL-054 | `common/standards`, `common/jurisdiction`, `common/classification`. | Standards editions; Jurisdiction legal authority; Classification schemes. | LC-009 | Versioned semantic references without duplicate registries. |
| OVL-055 | `common/commodities`, `common/units`, `catalogue`, `inventory`, `costing`. | Commodities reference identity; Units quantities; Catalogue commercial products. | LC-019, LC-009 | Precise quantities and linked product identities. |
| OVL-057 | `common/internationalisation`, `common/currency`, `common/calendar`. | Internationalisation presentation; Currency and Calendar semantic values. | LC-019, LC-009 | Locale changes never alter authoritative values. |
| OVL-058 | `common`, `calculations/*`. | Common reusable primitives; Calculations specialised models; domains operational administration. | LC-009 | Inventory functions and consumers; migrate with equivalence and correctness tests; no invented existing crate. |
| OVL-059 | `accounting`, `ownership`, `reporting`, `calculations/group_accounting`, `calculations/ratios_statements`. | Group Accounting canonical consolidation; Accounting control and recognition; Ownership legal facts. | LC-019, LC-029, LC-009 | No fabricated parent/subsidiary facts; reconcile elimination and consolidation. |
| OVL-060 | `partnerships`, `accounting`, `calculations/equity_payroll`, `calculations/group_accounting`. | Complementary calculations; Partnerships lifecycle; Accounting recognition. | LC-019, LC-009 | Preserve distinct buyout and profit allocation semantics. |
| OVL-061 | `taxation`, `reporting`, `calculations/tax`, `calculations/tax_reporting`. | Taxation determines group tax; Tax Reporting presents. | LC-019, LC-029, LC-009 | One tax determination with jurisdiction and effective dates. |
| OVL-062 | `taxation`, `risk`, `reporting`, `common/statistics`, `calculations/tax`, `calculations/tax_reporting`. | Taxation exposure; Risk assessment; Statistics probability; Reporting presentation. | LC-019, LC-029, LC-009 | One exposure assessment; explicit mitigation and jurisdiction. |
| OVL-063 | `costing`, `human_resources`, `payroll`, `manufacturing`, `calculations/cost_accounting`, `calculations/variance`. | Variance canonical calculation; HR time; Payroll remuneration; Manufacturing output. | LC-019, LC-009 | Explicit sign convention and output-scaled standards; reconcile components. |
| OVL-064 | `costing`, `calculations/cost_accounting`. | Cost Accounting canonical target cost; Costing policy. | LC-019, LC-009 | Exact amounts and evidence-based feasibility. |
| OVL-065 | `accounting`, `treasury`, `calculations/treasury_fx`, `calculations/group_accounting`. | Accounting IAS 21 policy; Group Accounting foreign operation translation; Treasury exposure. | LC-019, LC-009 | Distinguish remeasurement from translation; complete CTA reconciliation. |
| OVL-066 | `common/market_data`, `common/currency`, `calculations/performance_measures`. | Market Data versioned observations; Currency conversion. | LC-019, LC-009 | Unavailable rate explicitly reported; no fabricated historical rate. |
| OVL-067 | `budgeting`, `common/statistics`. | Statistics model and diagnostics; Budgeting scenarios. | LC-009 | Explicit model parameters and uncertainty; reproducible forecast. |
| OVL-068 | `treasury`, `common/calendar`, `common/financial_math`, `common/statistics`. | Treasury forecast; Calendar recurrence; Financial Math/Statistics. | LC-009 | All supported recurrences included; runway reflects net cash flows. |
| OVL-069 | `calculations/*`, `common`, `accounting`. | Preserve valid contracts, not fabricated data or incorrect math; version corrections. | LC-019, LC-009 | Compatibility fixtures and correction evidence; no silent historical rewrite. |
| OVL-070 | `contracts`, `liabilities`, `assets`, `accounting`, `calculations/ifrs`, `common/financial_math`. | Contracts terms; Liabilities schedule; Assets ROU; Accounting IFRS measurement. | LC-019, LC-009 | Actual amortisation and payment reconciliation; no placeholder balances. |
| OVL-071 | `accounting`, `reporting`, `calculations/ifrs`, `calculations/ratios_statements`. | Accounting actual period facts; Reporting composition; IFRS rules. | LC-019, LC-029, LC-009 | Any period from actual records; no fabricated comparatives or fixed tax assumptions. |
| OVL-072 | `accounting`, `departmental`, `reporting`, `costing`, `calculations/ifrs`, `calculations/ratios_statements`. | Accounting segment determination; Departmental hierarchy; Reporting disclosures. | LC-019, LC-029, LC-009 | Versioned IFRS thresholds, zero denominator handling and coverage checks. |
| OVL-073 | `analytics`, `reporting`, `calculations/ratios_statements`. | Canonical ratio math; Analytics interpretation. | LC-029, LC-009 | Missing, undefined and estimated values distinguished; no fabricated EBIT or market cap. |
| OVL-074 | `common/standards`, `reporting`, `accounting`, `taxation`, `calculations/reporting`, `calculations/tax_reporting`. | Standards taxonomy; Reporting composition; Accounting and Taxation facts. | LC-019, LC-029, LC-009 | Preserve reuse; validate taxonomy, context, duplicates, signs and reconciliation. |
| OVL-075 | `audit`, `taxation`, `calculations/advisory`, `calculations/ratios_statements`. | Taxation determination; Audit independent examination; canonical ratios. | LC-019, LC-029, LC-009 | Correct ratio semantics and materiality evidence. |
| OVL-076 | `audit`, `calculations/assurance`. | Audit engagement; Assurance evidence calculations. | LC-029, LC-009 | Reliability, relevance, completeness and independence explicitly evaluated. |
| OVL-077 | `risk`, `receivables`, `accounting`, `calculations/market_risk`, `common/statistics`. | Risk PD/LGD/EAD; Accounting IFRS 9 measurement; Receivables exposures. | LC-019, LC-009 | Versioned scenarios and horizons; distinguish risk from recognised impairment. |
| OVL-078 | `taxation`, `reporting`, `calculations/tax_reporting`. | Taxation statutory eligibility and determination; Tax Reporting presentation. | LC-019, LC-029, LC-009 | Effective jurisdiction and legislation; not confused with credit risk. |
| OVL-079 | `inventory`, `assets`, `accounting`, `costing`, `common/units`, `calculations/performance_measures`. | Inventory cost layers; Units quantities; Accounting framework policy; canonical calculation. | LC-019, LC-009 | Fractional quantities, exact money and framework-permitted methods. |
| OVL-080 | `common/valuation`, `costing`, `accounting`, `inventory`, `calculations/performance_measures`. | Valuation arithmetic; Costing costs; Accounting write-down policy. | LC-019, LC-009 | Reject malformed amounts; exact output and documented measurement. |
| OVL-081 | `kernel/ledger-services`, `accounting`, `common/classification`. | Accounting and Classification define semantics; Ledger Services resolves accounts. | LC-019, LC-029, LC-009 | Unknown classification rejected; journal suggestions not independent recognition. |
| OVL-087 | `kernel/ledger-services`, `workflow`, `security`, `platform/identity`, `accounting`, `application`. | Workflow approvals; Identity principal; Security delegation; writer commitment proof. | LC-019, LC-023, LC-041, LC-029 | Posted status requires actual commitment; authenticated actor and delegation evidence. |
| OVL-091 | `kernel/ledger-services`, `accounting`, `adapters`. | Ledger Services indexed scoped resolution; Accounting chart policy. | LC-019, LC-029 | No arbitrary chart truncation; consistent posting eligibility. |
| OVL-092 | `kernel/ledger-services`, `accounting`, `payables`, `receivables`, `payroll`, `taxation`, `inventory`. | Ledger Services generic reconciliation; domains supply subsidiary facts. | LC-019, LC-029 | Extensible control types and authoritative snapshot comparison. |
| OVL-093 | `common`, `receivables`, `payables`, `kernel/ledger-services`. | Shared typed replay; domain movement semantics. | LC-029, LC-009 | Efficient deterministic accumulation; reject malformed movements. |
| OVL-094 | `platform/access-control`, `platform/identity`, `platform/tenancy`, `security`, `application`. | Application combines Identity, Tenancy, RBAC, ABAC and Zero Trust into one enforcement outcome. | LC-023, LC-041 | Deny and unmet mandatory obligations block protected operations; authoritative attributes only. |
| OVL-095 | `platform/tenancy`, `platform/offline-sync`, `platform/access-control`, `platform/books`. | Tenancy membership; RBAC roles; Books lifecycle; Offline Sync consumes. | LC-031, LC-041 | Access works independently of synchronisation. |
| OVL-096 | `platform/events`, `platform/webhooks`, `platform/integrations`. | Events internal publication; Webhooks external HTTP delivery. | No direct interface established; LC-043 boundary guard only | One external delivery lifecycle; preserve shared signing. |
| OVL-097 | `platform/events`, `adapters`, `runtime`, `application`. | Events durable publication; database transactional outbox; Runtime retries. | LC-023 | Commit and event atomicity; recover delivery after outage; durable acknowledgements. |
| OVL-098 | `platform/events`, `runtime`, `platform/tenancy`. | Events delivery; Runtime resource control; Tenancy trusted scope. | LC-023, LC-041 | Backpressure, reconnect cursors, trusted routing and bounded deduplication semantics. |
| OVL-099 | `platform/alerts`, `automation`, `workflow`, `runtime`. | Automation generic conditions; Alerts lifecycle and escalation. | LC-023 | Explicit authorised overrides; no competing rule evaluator. |
| OVL-100 | `platform/notifications`, `platform/events`, `platform/alerts`, `workflow`, `risk`, `budgeting`. | Notifications communication; Workflow lifecycle; Risk and Budgeting determine conditions. | No direct interface established; LC-043 boundary guard only | Correct event classification; domain thresholds not transport policy. |
| OVL-101 | `platform/cache`, `accounting`, `security`, `runtime`. | Cache disposable optimisation; authoritative snapshot and authorisation context. | LC-019, LC-023, LC-041 | Version-aware invalidation and resource budgets; never authoritative balances. |
| OVL-102 | `platform/books`, `platform/offline-sync`, `platform/tenancy`, `platform/identity`, `platform/access-control`. | Books lifecycle; Tenancy membership; Identity device identity; RBAC roles; Offline Sync replication. | LC-031, LC-041 | Preserve IDs, encrypted history and memberships; reconcile Book taxonomy. |
| OVL-104 | `platform/documents`, `multimodal`, `data`, `security`, `adapters`. | Documents lifecycle; Multimodal recognition; Data validation; storage adapter content. | LC-041 | Actual recognition evidence and content validation; no fabricated text or confidence. |
| OVL-105 | `platform/integrations`, `application`, `accounting`, `common/market_data`. | Integrations interface; Application commands; domains and database authoritative results. | LC-019, LC-023, LC-009 | Real queries and persistence; unknown rates refused; no false success. |
| OVL-106 | `platform/admin`, `platform/capabilities`, `platform/monetization`, `platform/books`, `platform/access-control`. | Capabilities discovery; Admin rollout; Monetization entitlement; Books applicability; Access Control authorisation. | LC-041 | Separate availability, entitlement, permission and actual health. |
| OVL-107 | `platform/reference-data`, `common/currency`, `common/units`, `common/commodities`, `common/jurisdiction`, `common/calendar`, `common/standards`, `common/classification`, `common/market_data`, `common/internationalisation`. | Reference Data dataset acquisition/version/distribution; Common semantic authorities. | LC-019, LC-009 | Preserve appropriate design separation; no competing semantic registry. |
| OVL-108 | `runtime`, `apps/local-runtime`, `apps/api-server`, `apps/sync-server`, `apps/worker`. | Extract reusable execution infrastructure into runtime; keep executable-specific composition and transport in apps. Preserve shared handlers and avoid Runtime depending on API executable. Inject store, security, clock and service interfaces. | LC-023, LC-031 | Workspace registers shared runtime only during implementation; dependency graph acyclic; local, sync and cluster preserve common financial semantics and supported profiles. |
| OVL-109 | `runtime`, `apps/api-server`, `apps/local-runtime`, `apps/sync-server`, `kernel/ledger-services`. | Runtime owns admission and absolute deadline budget; API maps outcomes to HTTP. Use remaining budget after queue wait, distinguish cancellation from commitment outcome, bound queued work and isolate workloads. Do not assume timeout rolls back a financial write. | LC-023, LC-031, LC-029 | Queue plus execution respects one deadline; cancellation before commit is distinguishable from committed or uncertain outcomes; test saturation and cancellation at commit boundaries. |
| OVL-111 | `runtime`, `apps/worker`, `automation`, `workflow`, `application/automation-hands`, `adapters/database`. | Automation owns rule intent and run history; Runtime owns scheduling, execution leases, fencing, retry and recovery; Application automation-hands executes authorised actions. Durable run identity alone is not proof of exclusive resumed execution or exactly-once side effects. | LC-023 | Concurrent workers and crash recovery cannot duplicate effects; stale owners fenced; committed actions recovered by operation identity; fault-injection tests cover claim, execution and completion. |
| OVL-112 | `runtime`, `apps/worker`, `automation`, `common/calendar`. | Common Calendar owns recurrence and exact instant representation; Automation defines business schedule and missed-run policy; Runtime computes due work through Calendar. Preserve historical run IDs through explicit migration. | LC-023, LC-009 | No collisions between distinct supported instants; explicit precision and timezone; month-end, leap-year, DST and missed-run tests; no silent skipped financial obligations. |
| OVL-113 | `runtime`, `apps/api-server`, `apps/local-runtime`, `apps/sync-server`, `apps/worker`, `adapters/database`, `platform/identity`. | Runtime centralises typed execution configuration and resource budgets; database adapter owns backend selection; Identity owns credential lifecycle; executable composition roots inject validated settings. Preserve existing CLI/env compatibility; avoid global mutable configuration as reusable library contract. | LC-023, LC-031, LC-041 | Consistent configuration validation, resource-aware profiles, safe startup/shutdown, no accidental store or credential divergence; invalid configuration diagnosed. |
| OVL-114 | `runtime`, `apps/local-runtime`, `apps/sync-server`, `platform/capabilities`, `platform/books`, `platform/admin`, `adapters/gateway`. | Capabilities and Books own capability definitions and applicability; Admin owns rollout; gateway owns transport routing; Runtime applies deployment resource profile without overriding entitlement or authorisation. Preserve narrow sync surface and existing core/full compatibility. | LC-023, LC-031 | New capability or Book type does not require duplicating routing policy; unavailable operations explicitly refused; no profile bypasses security; compatibility tests across deployments. |
| OVL-115 | `application`, `runtime`. | Application owns use-case orchestration, not domain arithmetic, security policy, persistence or runtime execution. Preserve package identity and existing /calc and /calculators contracts until consumer migration is approved. | LC-023 | Existing calculator routes remain compatible; cross-domain commands use explicit authoritative contracts without domain-to-domain imports. |
| OVL-116 | `application`, `finance`, `calculations/capital_valuation`, `common/financial_math`, `common/valuation`, `assets`, `liabilities`, `treasury`. | Preserve delegation; reconcile OVL-048/049/011 with Financial Math, Valuation, Assets and Liabilities. Application exposes typed units, rate conventions and provenance; pure calculations need no Book data, but access and resource policy still apply at entry. | LC-019, LC-023, LC-009 | All interfaces call canonical calculations; equivalent inputs yield equivalent results; no fabricated or lossy authoritative monetary results. |
| OVL-117 | `application`, `application/automation-hands`, `automation`, `security`, `platform/access-control`, `runtime`, `accounting`, `assets`. | Automation Hands owns action resolution and invocation, Application owns protected business operations, Security and Access Control supply verified decisions, Runtime executes. Replace fixed action catalogue with versioned registration, not arbitrary executable input. | LC-019, LC-023, LC-041 | Every action has typed input, authenticated execution identity, scoped permission, durable operation identity and structured outcome; unsupported actions fail explicitly. Actual enforcement path remains to verify. |
| OVL-118 | `application`, `application/automation-hands`, `accounting`, `assets`, `automation`, `workflow`, `runtime`. | Accounting owns close prerequisites and recognition policy; Automation defines rules, Workflow/Application coordinate dependency, Runtime executes. Required depreciation and other adjustments must complete or be explicitly resolved before closure. Continuous reporting never requires closing. | LC-019, LC-023 | Concurrent and restarted execution cannot close prematurely or duplicate depreciation; late entries follow authorised reopening or adjustment policy; reporting remains continuously available. Actual scheduler ordering unverified. |
| OVL-119 | `application/automation-hands`, `application`, `automation`, `platform/books`, `adapters/database`. | Books owns applicable default profile; Automation owns rule persistence; Automation Hands supplies versioned templates; database enforces atomic scoped installation identity independent of editable display name. | LC-023 | Concurrent initialisation creates one rule per template identity; renaming does not recreate defaults; user changes preserved; template upgrades explicit. Underlying uniqueness not yet verified. |
| OVL-120 | `application/automation-hands`, `accounting`, `common/calendar`, `platform/books`, `runtime`, `automation`. | Calendar owns validated dates, recurrence and time zones; Accounting owns fiscal period and close policy; Books provides configuration; Runtime supplies trusted clock; Automation Hands resolves typed period references. | LC-019, LC-023, LC-009 | Invalid periods rejected; non-calendar fiscal periods and time zones supported; occurrence identity deterministic; no forced monthly closure for every Book type. Preserve existing defaults where applicable and approved. |
| OVL-122 | `adapters/database`, `adapters/wire`, `common/currency`, `accounting`. | Common Money owns exact decimal semantics; Wire validates canonical decimal inputs and explicit legacy conversions; Database preserves exact representations without silently substituting zero. Distinguish optional fields from corrupt required facts. | LC-019, LC-023, LC-009 | Large integers beyond binary64 exact range, fractional decimals, malformed and absent amounts are tested across HTTP, native and storage; no silent precision loss or fabricated zero. |
| OVL-123 | `adapters/database`, `platform/books`, `platform/tenancy`, `platform/access-control`, `security`, `application`, `accounting`. | Books and Tenancy own membership and ownership; Application supplies verified scoped authority; Database enforces typed access scopes and separates author attribution from ownership. Reconcile shared financial record visibility with approved Book ownership ADRs. | LC-019, LC-023, LC-041 | Two authorised members see the same authoritative Book facts where policy permits; revoked and cross-Book callers cannot access them; user-private records remain private. Verify all shared-record callers. |
| OVL-125 | `adapters/database`, `runtime`, `apps/worker`, `apps/local-runtime`, `apps/sync-server`, `apps/api-server`. | Database owns one backend selection contract for each deployment profile; Runtime and executables consume it. SQLite is device authority under ADR-007; explicitly classify legacy file support and migration. Do not assume instance-local locking protects separate processes. | LC-023, LC-031 | All cooperating processes open the same intended backend; test separate processes, crash durability, failed writes, migration and recovery. Confirm actual local engine selection before removing legacy support. |
| OVL-126 | `adapters/database`, `data`, `platform/books`. | Database owns physical schema and migration execution; Data owns migration governance and verification; infrastructure supplies backup facilities. Preserve numbered migration history and require explicit recovery plan for destructive rollback. | LC-023 | Test upgrade, interruption, unsupported schema, backup restoration and data-preserving recovery; rollback must not silently destroy financial history. |
| OVL-127 | `adapters/database`, `data`, `platform/books`. | Database owns faithful streaming export/import; domains own record semantics; Data and Books own portability policy and verification. Establish a versioned record registry with complete coverage and authenticated manifests; do not rederive historical relationships. | LC-023 | Round-trip all supported kinds and edges, including unknown-version handling, exact money, protected journal history and encrypted content; prove completeness and atomic restoration. |
| OVL-128 | `adapters/gateway`, `platform/identity`, `platform/tenancy`, `platform/access-control`, `security`, `apps/api-server`, `apps/local-runtime`, `apps/sync-server`. | Identity owns token verification; Tenancy and Access Control own authorisation; Gateway owns transport enforcement and validated route manifest. Use explicit method/path exemption contracts and fail closed on invalid manifests; verify trusted identity header handling and parity across deployments. | LC-023, LC-031, LC-041 | Test protected routes with lookalike prefixes, malformed manifests, forged headers, revoked membership and equivalent local/cluster decisions. No bypass is asserted without route reachability evidence. |
| OVL-129 | `adapters/wire`, `application`, `accounting`, `taxation`, `pensions`, `risk`, `common/currency`. | Wire owns transport representation only; Application routes to reconciled canonical calculation owners. Common owns exact value types; retain native and HTTP compatibility through explicit versioned adapters. Separate pure calculation errors from storage errors. | LC-019, LC-023, LC-009 | Native and HTTP paths return equivalent typed results and errors for identical inputs; canonical calculator changes propagate to all consumers without duplicate arithmetic or silent defaults. |
| OVL-130 | `adapters/database`, `application`, `adapters/wire`, `kernel/ledger-services`. | Database returns authoritative persisted facts and receipts; Application/Wire may separately label request echoes but never use them as proof of storage or financial commitment. | LC-023, LC-029, LC-009 | Simulate omitted persisted fields and failed/partial writes; response cannot claim a field was stored or a financial operation committed without authoritative evidence. |
| OVL-131 | `infrastructure/compose`, `infrastructure/kubernetes`, `adapters/database`, `apps/worker`, `apps/sync-server`, `apps/api-server`. | Database owns backend selection; Compose must use the approved PostgreSQL deployment contract, with legacy Neo4j only in explicitly isolated migration profiles. Align engine, worker and sync store identity. | LC-023, LC-031 | All supported deployment profiles share the intended store; no silent fallback or split Books; integration startup and posting/recovery tests pass. |
| OVL-132 | `infrastructure/security`, `infrastructure/kubernetes`, `adapters/gateway`, `security`. | Infrastructure Security owns network policy requirements; Kubernetes renders least-privilege bidirectional flow rules for actual gateway, engine, sync, database, broker and telemetry dependencies. Do not substitute network trust for application authorisation. | LC-023, LC-041 | Rendered policies permit required flows and deny unrelated flows in a policy-enforcing cluster; external policies and CNI behaviour must be verified before declaring an outage. |
| OVL-133 | `infrastructure/monitoring`, `infrastructure/compose`, `infrastructure/kubernetes`, `runtime`, `platform/admin`. | Monitoring owns telemetry discovery and operational health; deployment manifests supply actual targets and environment identity. Runtime and applications emit measured health, not fabricated Admin status. | LC-023 | Every required deployed process is observed; absent metrics are distinguishable from healthy zero values; no retired service targets or false environment labels. |
| OVL-134 | `infrastructure/monitoring`, `runtime`, `infrastructure/compose`. | Monitoring owns versioned metric catalogue and dashboard provisioning; retain distinct dashboards only for distinct audiences, with canonical metric units and labels. | LC-023 | Dashboards and alerts query emitted metrics with tested units, labels and missing-data semantics; provisioning verifies unique identities. |
| OVL-135 | `infrastructure/monitoring`, `runtime`. | Monitoring owns operational alert expressions; use measured usage divided by applicable capacity or resource limit; define missing or unlimited capacity explicitly. | LC-023 | Rule tests demonstrate 50% does not trigger a 90% threshold, 95% does after duration, and missing capacity is not reported as healthy. |
| OVL-136 | `infrastructure/docker`, `infrastructure/kubernetes`, `infrastructure/compose`, `infrastructure/security`. | Docker owns reproducible image construction; Kubernetes and Compose consume approved immutable release identities; Infrastructure Security owns provenance and vulnerability policy. Preserve locked Cargo build. | LC-041 | Release manifests identify immutable digests and provenance; rollback restores verified release; no mutable production tags; dependency and image verification evidence retained. |
| OVL-137 | `infrastructure/kubernetes`, `infrastructure/monitoring`, `apps/worker`, `runtime`, `application/automation-hands`. | Runtime owns durable execution leases and fencing; Worker reports real progress and graceful drain; Kubernetes owns placement/restarts. Single replica is not proof of exactly-once effects. | LC-023 | Stalled worker detected; restart and overlapping workers cannot duplicate financial effects; missed occurrences recover under explicit policy. |
| OVL-138 | `infrastructure/docker`, `infrastructure/compose`, `infrastructure/kubernetes`, `infrastructure/monitoring`, `apps/sync-server`, `apps/api-server`. | Applications expose distinct liveness/readiness and dependency state; Docker and deployment profiles bind probes to actual configured ports; Monitoring consumes truthful status. | LC-023, LC-031 | Rendered probes match listening ports; missing required store prevents readiness but not necessarily liveness; worker has appropriate non-HTTP health evidence. |
| OVL-139 | `infrastructure/security`, `infrastructure/compose`, `infrastructure/kubernetes`, `platform/identity`, `adapters/database`. | Infrastructure Security owns secret provisioning, rotation and deployment trust boundaries; Identity owns signing policy; Database owns connection configuration. Explicitly isolate development defaults from production; verify credential names and actual consumers. | LC-023, LC-041 | Production fails closed on missing or development credentials; rotation and least privilege verified; documentation matches actual secret consumers; no claim of encryption merely from named key. |
| OVL-140 | `platform/identity`, `security`, `platform/access-control`, `application`, `adapters/gateway`. | Platform Identity owns enrolment, proof verification and replay protection. Consolidate all MFA paths on genuine factor verification; retire legacy acceptance, invalidate untrusted historical factor evidence and provide secure re-enrolment. Security consumes verified factor evidence, not caller assertions. | LC-023, LC-041 | Every protected operation requiring MFA rejects invalid, expired or replayed proofs; atomic challenge consumption across concurrent requests; recovery and offline enrolment tested. |
| OVL-141 | `platform/identity`, `platform/access-control`, `platform/capabilities`, `security`, `application`. | RBAC owns permission grants; Capabilities owns capability identifiers and availability, Identity authenticates and issues scoped claims. Security and Application enforce current policy with explicit revocation and offline freshness rules. | LC-023, LC-041 | Role removal and account suspension invalidate or constrain previously issued authorisation within documented bounds; no token grants an unassigned capability. |
| OVL-142 | `platform/identity`, `runtime`, `adapters/database`, `adapters/gateway`, `security`. | Identity owns session lifecycle and evidence. Runtime and Database provide concurrency and atomic persistence; Gateway consumes session validity. Define rotation races, revocation, trusted time and response minimisation. | LC-023, LC-041 | Concurrent validation and rotation cannot resurrect revoked sessions or cause uncontrolled lockouts; expiry and response disclosure match documented policy. |
| OVL-143 | `platform/access-control`, `platform/tenancy`, `platform/identity`, `security`, `audit`, `adapters/database`. | RBAC owns immutable assignment identity and grant/revoke lifecycle; Tenancy supplies scope, Identity supplies actor, Security authorises elevation and Audit independently verifies history. Database enforces uniqueness and atomicity. | LC-023, LC-041, LC-029 | Identifier collision cannot overwrite another grant; concurrent grants are deterministic; revocation preserves evidence and expiry is validated. |
| OVL-144 | `platform/access-control`, `security`, `common`, `adapters/wire`. | ABAC owns typed predicates; Common Money and Units supply exact comparisons. Security combines outcomes, treating missing or invalid mandatory evidence as indeterminate rather than permission. | LC-041, LC-009 | Large and fractional monetary thresholds compare exactly with currency and unit checks; missing/type mismatch cannot bypass mandatory restrictions. |
| OVL-146 | `platform/identity`, `security`, `runtime`, `infrastructure/security`. | Identity owns versioned password and recovery policy; Security supplies assurance requirements, Runtime resource budgets, Infrastructure Security secret protection. Review applicable standards and support safe algorithm upgrades without truncation. | LC-023, LC-041 | Legacy hashes migrate safely on verified authentication; Unicode and length behaviour explicit; resource exhaustion controlled; recovery cannot bypass required assurance. |
| OVL-147 | `security`, `platform/access-control`, `platform/identity`, `platform/tenancy`, `application`, `adapters/database`, `audit`. | Security owns final business enforcement outcome, ABAC predicates, RBAC grants, Identity verified authentication and Tenancy scope. Application binds decision and obligations to exact operation and policy version before mutation. | LC-023, LC-041, LC-029 | Conflicting deny wins; unknown clearance and missing mandatory evidence cannot grant access; approval and step-up are bound to operation and checked before commitment; decision evidence independently verifiable. |
| OVL-148 | `accounting`, `assets`, `common/valuation`, `calculations/group_accounting`. | Accounting owns IAS 36 recognition and CGU policy; Assets supplies carrying amounts; Valuation supplies evidenced fair value less disposal costs and value in use; Group Accounting owns consolidation-specific goodwill allocation. | LC-019, LC-009 | Reject missing valuation evidence and invalid carrying amounts; allocate losses subject to asset floors, distinguish permitted reversals from prohibited goodwill reversals, reconcile exact totals. |
| OVL-149 | `accounting`, `contracts`, `investment`, `common/standards`, `calculations/ifrs`. | Accounting owns framework-specific classification; Contracts and Investment supply instrument terms and actual business model evidence; IFRS calculation implements versioned tests. | LC-019, LC-009 | Test debt, equity and derivatives separately; evaluate contractual cash flows and business model independently; reject unsupported classification; preserve evidence and permitted elections. |
| OVL-150 | `risk`, `receivables`, `accounting`, `common/statistics`, `common/financial_math`, `calculations/ifrs`. | Risk owns evidenced credit models; Accounting owns applicable impairment methodology and stage determination; IFRS calculation consumes versioned scenarios, exposure and discount inputs. | LC-019, LC-009 | Validate probability bounds, stage-specific horizons, discounted cash shortfalls and scenario weights; distinguish missing from zero; no arbitrary multipliers or maximum across incompatible stages. |
| OVL-151 | `accounting`, `investment`, `common/valuation`, `common/market_data`, `common/financial_math`, `calculations/ifrs`. | Valuation owns measurement methods, Market Data observations, Financial Math effective-interest schedules, Accounting classification and recognition; Investment supplies holdings. | LC-019, LC-009 | No fabricated price changes; use dated valuation evidence and effective-interest schedule with applicable day count; reconcile amortised cost, OCI and profit or loss movements. |
| OVL-152 | `liabilities`, `contracts`, `risk`, `accounting`, `taxation`, `calculations/ifrs`. | Liabilities owns obligation facts; Contracts supplies contractual evidence; Risk supplies uncertainty; Accounting owns IAS 37 recognition and measurement; Taxation owns uncertain tax facts under applicable tax rules. | LC-019, LC-009 | Require present obligation from past event, probable outflow and reliable estimate; missing evidence is indeterminate; distinguish contingencies, discounting and uncertain income tax treatment; exact amounts. |
| OVL-153 | `accounting`, `contracts`, `sales`, `projects`, `invoicing`, `receivables`, `calculations/ifrs`. | Accounting owns recognition; Contracts owns enforceable agreements; Sales and Projects supply fulfilment evidence; Invoicing bills; Receivables owns collection obligations; IFRS calculation performs framework-specific allocation. | LC-019, LC-009 | Preserve exact allocation; validate progress and denominators; reconcile residual allocation and cumulative versus incremental recognition; verify contract modifications, satisfaction evidence and independent billing dates before posting. |
| OVL-154 | `taxation`, `accounting`, `reporting`, `common/jurisdiction`, `common/standards`, `calculations/tax_reporting`. | Taxation determines statutory tax and tax bases; Accounting owns current/deferred recognition and opening-to-closing reconciliation; Tax Reporting consumes canonical results; Jurisdiction and Standards supply effective rules. | LC-019, LC-029, LC-009 | Require applicable enacted or substantively enacted rates as appropriate; distinguish balances from period movements, validate recoverability and loss utilisation, reconcile opening balances and OCI/equity allocations; exact money. |
| OVL-155 | `runtime`, `common`, `xtask`. | Extend existing classifier and approved dependency rules before introducing Runtime and specialist Common packages. Specify acyclic shared vocabulary dependencies; do not allow arbitrary Common coupling. | LC-023, LC-009 | New families and nested packages are classified; permitted and forbidden edge fixtures pass; existing rules remain enforced. |
| OVL-157 | `xtask`. | Extend existing graph checker with complete resolved Cargo metadata verification, including aliases, workspace inheritance, target conditions, features and build dependencies. Preserve offline bootstrap scanner and compare results when metadata is available. | No direct interface established; LC-043 boundary guard only | Every manifest and resolved edge is accounted for; cycles and forbidden edges rejected; incomplete scans cannot pass. Full graph not yet computed. |
| OVL-158 | `xtask`, `application`, `adapters/database`, `adapters/wire`, `adapters/gateway`. | Retain store purity and distinguish persistence adapters from wire/gateway composition. Specify allowed package-level interfaces and financial mutation ownership; family permissions alone do not confer authority. | LC-023, LC-009 | Negative fixtures reject bypass writers and prohibited package edges; authorised Application paths remain functional. |
| OVL-159 | `xtask`, `application`, `adapters/gateway`. | Keep discovered ownership as evidence, compare against approved capability and operation authority register; mixed prefixes must have operation-level owners, not majority-derived normative ownership. | LC-023 | Every operation has explicit owner; discrepancies and unattributed operations fail the appropriate gate. |
| OVL-160 | `xtask`, `application`, `apps/api-server`, `adapters/wire`. | Expand existing reachability tooling to distinguish public exports, route registration, authenticated invocation and committed effects. Do not infer current reachability from historical comments. | LC-023, LC-009 | Route-to-handler-to-authority evidence and executable positive/negative tests; no success claim from imports alone. |
| OVL-161 | `xtask`, `runtime`. | Preserve membership checks; separately track design-only, implemented, wired and verified maturity. Register new packages only during authorised implementation. | LC-023 | Design-only components cannot be reported implemented; every actual package built or explicitly excluded with independent verification. |
| OVL-162 | `xtask`, `workflows`, `adapters/database`. | Extend existing CI rather than duplicate it; enforce locked dependency resolution, explicit test execution evidence, backend conformance and architecture gates. | LC-023 | Locked builds, no silent mandatory test skips, recorded backend results and negative architectural fixtures; no CI pass claimed without execution. |
| OVL-163 | `accounting`, `application`, `adapters/database`, `apps/api-server`. | Application owns stable operation identity; Accounting defines recognition intent; Database enforces durable uniqueness and returns the original receipt on identical retry. Remove module allowlist as the authority; distinguish conflicting payloads from identical retries. | LC-019, LC-023 | Exercise every financial source, concurrent duplicates, changed payloads and restart after commit; no duplicate economic effect. |
| OVL-166 | `accounting`, `adapters/database`, `application`, `security`. | Accounting owns period policy; Database must atomically check period version with append; Application enforces authorised close/reopen and dependency completion. | LC-019, LC-023, LC-041 | Race closing, reopening and posting, including backdated entries; every outcome corresponds to an authorised serial order. |
| OVL-167 | `application`, `adapters/database`, `platform/events`, `runtime`, `accounting`. | Application defines operation transaction boundary; Database atomically persists journal, required business state, operation receipt and durable event intent, or uses explicit recoverable workflow for external effects. | LC-019, LC-023 | Inject failures before and after each durable boundary; recover without partial recognised transactions or duplicate events; reconcile unknown commit outcomes. |
| OVL-169 | `adapters/database`, `runtime`, `application`, `audit`, `kernel/ledger-services`. | Database owns durable commit and recovery configuration; Runtime owns restart orchestration; Application resolves uncertain outcomes by operation receipt. Audit verifies recovered chain and business state. | LC-023, LC-029 | Crash injection, restart, backup restoration and recovery on supported backends; distinguish acknowledged commits from uncertain outcomes; verify no acknowledged loss. |
| OVL-170 | `runtime`, `application`, `apps/api-server`, `apps/local-runtime`, `apps/sync-server`, `xtask`. | Extend OVL-108: extract reusable governed transport assembly into an appropriate shared library; Runtime owns execution, Application owns use cases, app roots select profiles. Preserve existing route compatibility. | LC-023, LC-031 | Build each profile independently; verify no runtime library depends on an app package and shared routes retain identical enforcement. |
| OVL-171 | `common`, `platform/access-control`, `xtask`. | Common supplies exact typed values and identifiers; ABAC owns comparison semantics, RBAC role grants. Introduce only necessary lower-level dependencies; do not duplicate Money or import Accounting. | LC-041, LC-009 | Test exact threshold comparisons above 2^53, missing attributes, currency mismatches and deny semantics across transports. |
| OVL-172 | `platform/books`, `platform/tenancy`, `platform/offline-sync`, `npo`, `application`. | Move authoritative Book and membership contracts to Books/Tenancy, preserving NPO-specific governance and Offline Sync replication. Use Application for cross-domain operations. | LC-023, LC-031, LC-041 | Inventory imported symbols before migration; preserve offline membership and revocation semantics; reject new membership ownership in sync. |
| OVL-173 | `adapters/wire`, `application`, `apps/api-server`, `xtask`. | Extend OVL-115/129/158: canonical Application use-case dispatch; Wire handles transport encoding. Pure calculations may remain exposed through explicitly governed stateless contracts. Update dependency rules before introducing any new edge. | LC-023, LC-009 | Compare native and HTTP results, errors, policy versions and authorisation; no competing financial recognition path. |
| OVL-175 | `identity`, `platform/identity`, `xtask`. | Consolidate valid requirements into IDENTITY-DESIGN.md after approval; retain historical provenance and mark the other document superseded or archive it under approved governance. Do not delete either now. | LC-041 | Compare both complete documents, preserve requirement traceability, and ensure one normative owner. |
| OVL-176 | `platform/identity`, `xtask`. | Retain verified PLATFORM-IDENTITY-DESIGN.md as canonical unless an approved rename is required; update internal target and references. | LC-041 | Validate canonical paths and references without creating a second specification. |
| OVL-177 | `accounting`, `platform/identity`, `security`, `application`. | Clarify Accounting consumes verified evidence; Platform Identity authenticates, access-control evaluates permissions, domain Security evaluates final policy and obligations, Application enforces; shared cryptographic primitives remain separately governed. | LC-019, LC-023, LC-041 | Cross-document ownership matrix and operation evidence contracts agree; no second authentication engine. |
| OVL-180 | `security`, `platform/access-control`, `platform/identity`, `platform/tenancy`, `application`. | RBAC and ABAC resolve permission evidence; Security composes protective obligations with authoritative identity and tenancy evidence; Application enforces before commitment. Incomplete policy enumeration or unavailable mandatory evidence must not grant access. Refines OVL-094/147. | LC-023, LC-041 | Test deny precedence, missing evidence, policy pagination and revision changes at commitment across all transports. |
| OVL-181 | `security`, `platform/access-control`, `platform/tenancy`, `application`. | Preserve the stated reuse requirement; obtain actual contract and source before defining integration APIs. Do not infer absence locally or invent interfaces. Security owns protective policy; Application composes it. | LC-023, LC-041 | Reconcile contract version, source paths, public interfaces and tests against the approved baseline before design approval. |
| OVL-182 | `platform/books`, `platform/tenancy`, `platform/offline-sync`, `platform/access-control`, `application`. | Tenancy owns association and membership authority; Books owns lifecycle; RBAC owns grants; Offline Sync transports authorised changes and preserves compatibility during migration. Preserve no-detachment rule subject to ADR verification. Refines OVL-095/102/172. | LC-023, LC-031, LC-041 | Verify one authoritative membership revision, revoked access, atomic owner creation, no detachment, migration and offline conflict tests. |
| OVL-183 | `platform/books`, `platform/offline-sync`, `platform/identity`, `security`, `data`, `adapters/database`, `audit`. | Books owns portable container manifest and lifecycle; Data owns retention and backup governance; Database owns physical snapshot and restoration; Security owns protection policy and Identity owns authenticated device evidence; Offline Sync transfers authorised encrypted material. No duplicate snapshot engine. | LC-023, LC-031, LC-041, LC-029 | Verify authenticated manifests, scoped key access, consistent revision, restoration integrity and independent ledger verification. |
| OVL-185 | `platform/books`, `platform/capabilities`, `platform/monetization`, `platform/access-control`, `security`. | Refresh evidence without claiming implementation; Books owns type applicability, Capabilities owns catalogue, Monetization owns entitlement, Access Control owns permission and Security owns protective conditions. Verify ADR-014 before normative rewrite. | LC-041 | Test new Book type registration without global entitlement rewrite; distinguish design-only from implemented and verified capability. |
| OVL-187 | `accounting`, `common/valuation`, `common/financial_math`, `common/standards`. | Accounting owns applicability, recognition, measurement basis and evidence; delegate numerical algorithms to Common valuation/financial math or appropriate calculation library; standards registry supplies versioned references. | LC-019, LC-009 | One canonical algorithm per method; policy selection and exact numerical conformance tested independently. |
| OVL-189 | `platform/tenancy`, `platform/books`, `platform/offline-sync`, `adapters/gateway`, `apps/api-server`, `adapters/database`. | Preserve ADR-010; Books owns lifecycle, Tenancy association and access; Offline Sync replicates authoritative state without granting rights; gateway and direct API reuse same rule. Refines OVL-095/182; actual detachment reachability not verified. | LC-023, LC-031, LC-041 | Test last-owner protection, both-rights association, no detachment, direct/gateway parity and no stale membership widening. |
| OVL-190 | `platform/tenancy`, `adapters/database`, `application`, `adapters/gateway`, `security`. | Tenancy defines logical scope; Database enforces scoped persistence; Application and gateway bind verified scope; infrastructure deployment provides physical separation where required. Do not claim existing storage-layer tenant isolation or invent a competing membership engine. | LC-023, LC-041 | Cross-tenant negative tests for all storage doors, direct and gateway calls; verify separate deployment credentials and restore isolation. |
| OVL-194 | `platform/intelligence`, `analytics`, `platform/alerts`, `reporting`, `automation`, `platform/books`, `platform/events`, `platform/notifications`. | Remove conflicting proposed requirements after document verification; distinguish operational security/health alarms from prohibited financial measure nudges; no exception without approved ADR. | LC-029 | No industry-selected measure dashboard or financial measure threshold notification; operational alerts separately justified. |
| OVL-196 | `accounting`, `platform/books`, `kernel/ledger-services`, `adapters/database`. | Accounting and Books coordinate opening chart; missing control account yields explicit policy refusal; Ledger Services resolves configured account. | LC-019, LC-023, LC-029 | Missing control account never produces an invented account or partial journal; setup and posting remain distinct. |
| OVL-197 | `accounting`, `kernel/ledger-services`, `adapters/database`, `xtask`, `common/classification`. | Accounting owns purpose catalogue and chart; Ledger Services provides shared resolution; Database enforces uniqueness; xtask guards new name-based lookups. Reconcile OVL-081 and OVL-091 without inventing business-specific roles. | LC-019, LC-023, LC-029, LC-009 | Renaming/localising chart preserves posting; duplicate purposes refused; legacy fallback isolated; explicit missing purpose refusal. |
| OVL-198 | `adapters/database`, `runtime`, `infrastructure/compose`, `infrastructure/kubernetes`. | Database owns semantic operations and capability declaration; Runtime selects supported profiles; infrastructure configures deployment. Preserve the migration tool and do not promise multi-store routing as implemented. Extends OVL-125/131. | LC-023 | Unsupported capabilities refuse without silent degradation; backend conformance and migration preserve exact records and edges. |
| OVL-199 | `adapters/database`, `data`, `infrastructure/security`. | Database owns schema steps; Data and infrastructure govern recovery. Distinguish reversible schema tests from permission to erase production financial history. Extends OVL-126. | LC-023, LC-041 | Both backends share step order; interrupted migration preserves version consistency; newer schema refuses; restoration preserves committed history. |
| OVL-200 | `banking`, `accounting`, `common/currency`, `common/market_data`, `treasury`, `reporting`. | Preserve Banking rate authority under current ADR; Common Market Data supplies observations, Currency supplies exact primitives, Accounting selects policy and recognises differences. Any relocation requires an approved ADR amendment. Extends OVL-052/065/066. | LC-019, LC-029, LC-009 | Historical rate revisions remain traceable; no silent fallback; settlement, revaluation and translation reconcile independently. |
| OVL-201 | `accounting`, `reporting`, `application`, `runtime`, `automation`. | Accounting owns recognised financial views and pending status; Application orchestrates fact-to-posting; Reporting renders consistent revisions. Runtime executes due work without requiring a user to start it. Extends OVL-118/191. | LC-019, LC-023, LC-029 | Reports before close are correct at a stated revision; missing policy refuses posting; provisional figures disclose pending effects. |
| OVL-202 | `automation`, `application/automation-hands`, `runtime`, `apps/worker`, `accounting`, `platform/books`. | Automation owns rules; Application automation-hands binds approved actions; Runtime and worker execute durable claims; Accounting owns financial policy; Books coordinates initialisation. Verify exact default activation policy before rewrite. Extends OVL-111/117/118/119. | LC-019, LC-023 | Initialisation is idempotent; due actions are authorised and traceable; no duplicate posting; closing cannot precede required work. |
| OVL-203 | `accounting`, `platform/books`, `reporting`, `analytics`, `platform/intelligence`. | Accounting owns canonical financial measure evaluation; Books owns configuration lifecycle; Reporting and Analytics consume results; Intelligence cannot substitute guessed values or prohibited threshold nudges. Any vocabulary extension requires decision reconciliation. | LC-019, LC-029 | Editable measures use canonical sources, explicit windows and visible errors; no hidden hardcoded industry branch or silent zero. |
| OVL-204 | `common`, `calculations/*`, `adapters/wire`, `xtask`, `workflows`. | Preserve exact monetary contracts; replace obsolete Python-oracle requirements with independently specified Rust verification vectors and supported client contract tests. Record dependency unsafe-code review separately from crate-root prohibition. | LC-009 | No new Python repository artifacts; exact arithmetic verified independently; dependency safety decisions documented. |
| OVL-205 | `common`, `application`, `xtask`, `runtime`. | Retain canonical Common types; add modules or independently justified packages only with an approved dependency direction and migration. Preserve one business domain per crate. | LC-023, LC-009 | No competing Money or identifier types; every proposed split has a documented coupling benefit and approved dependency graph. |
| OVL-206 | `runtime`, `infrastructure/kubernetes`, `infrastructure/compose`, `platform/capabilities`, `platform/admin`, `xtask`. | Runtime and infrastructure define deployment profiles, not one service per domain. Keep generated route catalogue authoritative; capability metadata must reference it without duplicating routes. | LC-023 | Catalogue regeneration matches published routes; deployment manifests contain only justified independently deployed processes. |
| OVL-207 | `application`, `apps/api-server`, `adapters/gateway`, `adapters/wire`, `adapters/database`, `platform/tenancy`, `xtask`. | Root contracts/ owns published schemas; Application owns operation identity, adapters own transport mapping. Replace capped financial reads with complete cursor-backed queries; preserve old clients via versioned migration without weakening mandatory security. | LC-023, LC-041, LC-009 | Bidirectional route/schema tests, exact money round trips, complete pagination and retry tests; approved migration for incompatible changes. |
| OVL-208 | `payments`, `accounting`, `platform/integrations`, `platform/monetization`. | Payments records external financial facts and till operations; Accounting recognises effects; do not expand into custody or execution. Preserve the accepted scope unless formally revised. | LC-019 | No custody or settlement execution introduced; external payment evidence and accounting receipts remain traceable. |
| OVL-209 | `platform/integrations`, `platform/identity`, `platform/capabilities`, `adapters/gateway`, `application`. | Keep internal integration contracts and identity infrastructure distinct from deferred public developer products. Do not interpret a proposed directory as authorisation to implement deferred features. | LC-023, LC-041 | No deferred product scope enters implementation without documented trigger and approval. |
| OVL-210 | `calculations/*`, `xtask`. | Normalise master keys to calculations/ without renaming repository paths; merge duplicate index rows, preserve all finding IDs, verify actual design filenames before rewriting. | LC-009 | One canonical index key per calculation package; existing package names and paths preserved. |
| OVL-216 | `accounting`, `adapters/database`, `application`. | Database provides scoped indexed lookup by immutable draft ID; Accounting uses it for promotion/edit/delete; Application distinguishes absence from failure. | LC-019, LC-023 | Exercise more than 4000 drafts and direct lookup, including tenant isolation. |
| OVL-217 | `accounting`, `adapters/database`, `application`. | Accounting defines draft revision and lifecycle; Database atomically compares revision, consumes draft and commits posting/receipt; Application recovers original outcome. | LC-019, LC-023 | Race edit/delete/promotion and duplicate promotion; only one committed effect and deterministic receipt. |
| OVL-218 | `accounting`, `adapters/database`, `application`. | Database exposes typed absence, unavailable, forbidden and corruption outcomes; Accounting falls back only on confirmed absence; Application maps errors consistently. | LC-019, LC-023 | Inject backend failures and verify no misleading not-found or alternate mutation. |
| OVL-224 | `adapters/database`, `accounting`, `application`. | Database owns snapshot consumption and receipt atomicity; Application owns replay; Accounting owns lifecycle. Refines OVL-217 and OVL-220 rather than claiming absent mechanisms. | LC-019, LC-023 | Verify all seven receipt variants, rollback after draft consumption, simultaneous edits and replay after uncertain commit. |
| OVL-228 | `common/calendar`, `accounting`, `adapters/database`. | Common Calendar owns date parsing; Accounting determines effective period; Database requires validated period identity for every financial commit. Refines OVL-214 and OVL-221. | LC-019, LC-023, LC-009 | Missing, invalid and boundary dates cannot bypass closed-period enforcement; concurrent closure tests. |
| OVL-230 | `adapters/database`, `accounting`, `application`. | Preserve existing transactional receipt architecture; Database owns durable atomic effect and receipt, Accounting recognition, Application replay. Refines OVL-220 and OVL-224. | LC-019, LC-023 | All seven variants tested for rollback, duplicate operations, uncertain outcomes, and receipt equality across backends. |
| OVL-231 | `adapters/database`, `runtime`, `application`. | Database owns typed conflict categories; Runtime retry budgets and Application revalidation/replay. Preserve per-Book coordination; do not assume isolation level alone guarantees correctness. | LC-023 | Stable error categories across wording changes; retry only safe conflicts, reread and revalidate, distinguish uncertain commit from rejection. |
| OVL-233 | `accounting`, `adapters/database`, `application`, `security`, `audit`. | Preserve coordinated close/append; Accounting owns period policy, Database atomic versioned close/reopen transition, Application and Security bind authorised actor and evidence. | LC-019, LC-023, LC-041, LC-029 | Concurrent close/reopen/append tests, stale reopen refusal and durable actor/reason evidence. |
| OVL-234 | `accounting`, `adapters/database`, `common/calendar`. | Use indexed complete period queries and validated Calendar dates; Accounting explicitly defines permitted early closure policy, Database enforces committed period state. Refines OVL-228. | LC-019, LC-023, LC-009 | Invalid dates refused before posting; more than 4000 historical records cannot hide a closure; policy tests for same-month closure. |
| OVL-238 | `assets`, `accounting`, `adapters/database`, `application`. | Assets owns asset facts; Accounting owns recognition; Database owns atomic register transition and durable operation identity. Preserve existing checks; explicitly prevent re-posting an already linked register. | LC-019, LC-023 | Concurrent and repeated depreciation requests produce one effect per authorised recognition identity; changed snapshot refuses. |
| OVL-240 | `accounting`, `adapters/database`, `application`. | Accounting owns schedule and release eligibility; Database applies validated transition atomically with journal and receipt. Preserve shared implementation until ownership migration is verified. | LC-019, LC-023 | Exact scheduled release, duplicate refusal, changed policy and concurrent release parity across both backends. |
| OVL-241 | `accounting`, `adapters/database`, `audit`, `application`. | Accounting owns repair eligibility; Database owns atomic evidence recheck and register-only restoration; Audit independently verifies original journal and repair provenance. Replace reference-prefix inference with explicit links when compatible migration approved. | LC-019, LC-023, LC-029 | Restoration never adds or rewrites journal entries; conflicting evidence refuses; repeated request returns durable outcome; both backends prove equivalent behaviour. |
| OVL-243 | `accounting`, `common/calendar`, `adapters/database`, `application`. | Accounting owns schedule, allocation, release timing and history semantics; Common Calendar owns dates; Database atomically applies validated transition and enforces unique release identity. Do not infer that month-end-only policy supports all reporting requirements. | LC-019, LC-023, LC-009 | Exact allocation conservation, valid periods, partial reporting without forced close, concurrent release uniqueness, replay and historical policy version tests. |
| OVL-244 | `accounting`, `adapters/database`, `audit`, `application`. | Accounting owns repair eligibility and explicit evidence identity; Database owns atomic snapshot checks and register-only persistence; Audit verifies provenance. Legacy description recognition is migration evidence, not a universal business identity. Preserve conservative refusal for ambiguous history. | LC-019, LC-023, LC-029 | Restore without new journal or cash movement; refuse conflicting or changed evidence; durable replay receipt; explicit historical linkage and independent verification. |
| OVL-250 | `application/automation-hands`, `application`, `assets`, `accounting`, `automation`, `adapters/database`. | Assets supplies register facts and calculations; Application orchestrates Accounting posting and requires durable receipt before declaring financial completion. Preserve independent per-asset progress. | LC-019, LC-023 | Trace downstream calls; demonstrate each completed asset-period has exactly one committed journal effect, including interruption and resume. |
| OVL-251 | `application/automation-hands`, `automation`, `application`, `runtime`, `adapters/database`. | Automation owns run and per-item state; Application resolves durable operation identity and typed outcomes; Runtime resumes outstanding work; Database preserves receipts. | LC-023 | Crash after each asset; resume without duplicate effects; distinguish already committed, register-only, refused and uncertain outcomes. |
| OVL-252 | `application/automation-hands`, `assets`, `automation`, `application`. | Assets provides complete paginated eligible snapshot; Application refuses malformed responses and tracks coverage; Automation reports incomplete runs explicitly. | LC-023 | Large registers, malformed responses and concurrent changes cannot silently produce a successful incomplete run. |
| OVL-254 | `assets`, `adapters/database`, `automation`, `application/automation-hands`. | Database indexed asset-period uniqueness and scoped cursor queries; Assets enumerates complete eligible population; automation checkpoints each operation. | LC-023 | Test more than 1000 assets and charges, concurrent duplicate attempts and restart. |
| OVL-255 | `assets`, `accounting`, `common`. | Assets separates physical disposal from depreciation exhaustion; Accounting owns recognition policy; Common exact Money comparisons; no silent invalid rate fallback. | LC-019, LC-009 | Test fully depreciated active asset, explicit disposal, invalid rate and exact boundary amounts. |
| OVL-256 | `platform/offline-sync`, `adapters/database`, `application`, `security`. | Offline Sync binds immutable envelope digest and claim to scoped operation ID; Database enforces durable uniqueness; Application distinguishes transport acceptance from financial commitment. | LC-023, LC-031, LC-041 | Same ID same content returns original receipt; changed content conflicts, including concurrent submissions. |
| OVL-257 | `platform/offline-sync`, `platform/tenancy`, `application`, `security`. | Tenancy owns membership authority; Offline Sync checks it before every Book read including empty requests; Application enforces trusted scope. | LC-023, LC-031, LC-041 | Unauthorised empty and nonempty pushes disclose no Book sequence; verify every transport. |
| OVL-258 | `platform/offline-sync`, `platform/identity`, `security`, `adapters/database`. | Offline Sync defines versioned deterministic metadata merge for nonfinancial data; Identity/Security own protected key evidence; Database conditional update; financial records never LWW. | LC-023, LC-031, LC-041 | Out-of-order and equal-time concurrent writes converge; protected namespaces cannot be changed by generic metadata operations. |
| OVL-260 | `platform/offline-sync`, `adapters/database`, `application`, `audit`. | Offline Sync owns batch semantics; Database provides a single atomic commit or an explicitly journalled recoverable protocol; Application distinguishes replication from financial commitment. | LC-023, LC-031, LC-029 | Inject failure at every write boundary; retry yields original durable outcome and no stranded versions, entries or audit evidence. |
| OVL-261 | `platform/offline-sync`, `adapters/database`, `runtime`. | Database owns atomic per-Book sequence allocation and uniqueness; Offline Sync owns cursor semantics and device acknowledgement; Runtime coordinates bounded retries. | LC-023, LC-031 | Concurrent devices produce unique ordered sequences and monotonic acknowledged cursors; crash and replay cannot lose accepted entries. |
| OVL-262 | `platform/offline-sync`, `adapters/database`. | Offline Sync owns conflict decisions; Database validates expected versions and commits entries and version changes together. | LC-023, LC-031 | Two competing protected claims cannot both commit from the same version; stale plans fail without side effects. |
| OVL-263 | `platform/offline-sync`. | Offline Sync replaces running picture with keyed latest state; preserve deterministic input ordering and explicit conflicts. | LC-031 | Test three or more consecutive changes to one key, interleaved keys, stale claims and replay; versions strictly advance. |
| OVL-265 | `common`, `platform/offline-sync`, `adapters/database`. | Common supplies strict integer/version primitives as appropriate; Offline Sync owns protocol representation and Database exact storage; checked overflow and malformed input refusal. | LC-023, LC-031, LC-009 | Reject fractional, missing, out-of-range and malformed versions; verify boundary and overflow behaviour without silent coercion. |
| OVL-266 | `platform/offline-sync`, `platform/books`, `security`. | Offline Sync owns versioned conflict policy; Books and Security define protected settings; financial drafts require explicit revision semantics; no last-write-wins for financial commitments or security policy. | LC-031, LC-041 | Reject future versions; verify protected settings and financial drafts cannot silently lose updates; record policy version and conflict outcome. |
| OVL-267 | `adapters/database`, `platform/tenancy`, `platform/access-control`, `application`, `security`, `platform/offline-sync`. | Tenancy and Access Control establish authoritative scope; Application supplies operation-bound evidence; Database requires verified scope for protected records, with narrowly defined bootstrap and internal capabilities. Preserve Book ownership separate from authorship. | LC-023, LC-031, LC-041 | Cross-Book denial, revoked membership and direct writer tests; preserve legitimate shared access. |
| OVL-268 | `adapters/database`, `platform/tenancy`, `application`, `security`, `audit`. | Tenancy owns membership discovery; Database exposes purpose-limited cross-Book query capability; Application authorises subject and purpose, Audit records privileged discovery. | LC-023, LC-041, LC-029 | Reject unrelated subject/property access; demonstrate authorised membership discovery without unrestricted cross-Book enumeration. |
| OVL-269 | `adapters/database`, `platform/offline-sync`, `security`. | Database owns immutable record identity and protected-kind field constraints; Offline Sync owns permitted semantic transitions. Reject identity changes at every write door. | LC-023, LC-031, LC-041 | Test id mutation, ownership mutation and protected record transitions across both backends. |
| OVL-270 | `apps/api-server`, `adapters/gateway`, `application`, `platform/tenancy`, `security`. | Application declares operation scope; API and Gateway apply exact method/route policies derived from the same contract; Tenancy retains allows as canonical membership authority. | LC-023, LC-041 | Inventory every mounted route including version aliases; test prefix collisions and protected WebSocket/Book operations. |
| OVL-271 | `apps/api-server`, `adapters/gateway`, `application`, `platform/tenancy`, `security`, `runtime`. | Identity establishes actor evidence; Application requires declared operation scope; API/Gateway/Runtime enforce trusted ingress and local actor binding, not arbitrary client headers. | LC-023, LC-041 | Test missing/blank/forged context in gateway, direct engine and local runtime profiles; explicitly authorise Book-less operations. |
| OVL-272 | `apps/api-server`, `application`, `platform/tenancy`, `platform/books`, `adapters/database`, `security`. | Tenancy owns existence and membership decision; Books lifecycle bootstrap uses explicit operation capability; Application rejects missing Book for ordinary financial mutations, preserving legitimate creation. | LC-023, LC-041 | Missing Book cannot acquire financial rows through ordinary mutation; authorised creation remains functional; distinguish unavailable store from absence. |
| OVL-273 | `adapters/database`, `platform/tenancy`, `application`. | Database must enforce immutable identity and scope at every native mutation door; Tenancy supplies verified scope and Application restricts mutation capability. | LC-023, LC-041 | Reject ownership or identity changes even through direct backend calls; assert JSON and indexed identity parity and Book-scoped affected-row checks. |
| OVL-274 | `adapters/database`, `platform/offline-sync`, `application`. | Database owns atomic compare-and-update; Offline Sync owns expected-version protocol; Application handles typed conflicts. | LC-023, LC-031 | Concurrent writers using independent connections cannot silently overwrite each other; test stale revisions and retries. |
| OVL-276 | `adapters/database`, `platform/offline-sync`, `application`. | Database owns indexed seek and bounded streaming; Offline Sync consumes resumable pages; Application distinguishes complete processing from partial results. | LC-023, LC-031 | Large Book and cross-Book discovery tests demonstrate bounded memory, complete traversal and stable continuation; no silent truncation. |
| OVL-277 | `adapters/database`, `kernel/ledger-services`. | Database owns canonical identity and stable cursor semantics; Ledger Services consumes complete verified read windows. | LC-023, LC-029 | Reject mismatched IDs, test migration detection and cursor completeness with concurrent writes under a documented snapshot contract. |
| OVL-280 | `adapters/database`, `accounting`, `audit`. | Accounting owns chart identity policy; Database enforces unique canonical account identity and rejects ambiguous historical records; Audit verifies migration. | LC-019, LC-023, LC-029 | Duplicate account numbers are refused or quarantined; historical postings remain intact. |
| OVL-282 | `adapters/database`, `security`. | Database enforces kind-specific scope and canonical identity consistency; preserve valid global records; Security supplies verified scope, not a second identity store. | LC-023, LC-041 | Mismatch between stored ID, scope and JSON refused; global and Book-owned kinds retain distinct rules. |
| OVL-283 | `adapters/database`, `runtime`, `audit`. | Database migration machinery must atomically update schema and version in both directions; Runtime coordinates maintenance; Audit preserves recovery evidence. Append migration steps, do not edit shipped history. | LC-023, LC-029 | Crash injection at every rollback boundary leaves old or new schema/version pair, never mixed; refuse unsupported versions. |
| OVL-284 | `adapters/database`, `runtime`. | Database owns bounded active connection acquisition and typed timeout; Runtime owns admission/deadline and blocking execution budgets. No duplicate pools. | LC-023 | Concurrent load respects configured active limit, deadlines and cancellation; no unbounded thread growth. |
| OVL-285 | `adapters/database`, `platform/offline-sync`, `runtime`. | Database owns stable ordering with unique tie-breaker or transactional sequence; Offline Sync owns protocol sequence; Runtime/Common supply clock evidence without treating wall time as causality. | LC-023, LC-031 | Equal timestamps and clock regression do not skip or duplicate cursor results; sync sequence independently verified. |
| OVL-286 | `adapters/database`, `infrastructure/security`, `security`. | Infrastructure Security owns deployment transport requirements; Database implements verified secure connection profiles; explicit approved local exception only, no silent downgrade. | LC-023, LC-041 | Remote deployment rejects unprotected or unverified transport; certificate rotation and failure tested; local exception documented. |
| OVL-287 | `platform/offline-sync`, `adapters/database`, `runtime`. | Offline Sync owns sequence semantics; Database supplies typed durable sequence retrieval; Runtime handles transient failures. | LC-023, LC-031 | Only explicitly initialised Books return zero; inject missing, forbidden, malformed and unavailable states and refuse advancement. |
| OVL-288 | `platform/books`, `platform/tenancy`, `platform/identity`, `security`, `application`, `adapters/database`, `audit`, `platform/offline-sync`. | Books owns lifecycle, Tenancy initial ownership, Identity/Security key policy, Application orchestrates, Database commits bootstrap atomically or uses recoverable intent. | LC-023, LC-031, LC-041, LC-029 | Failure at each step leaves no usable partial Book; retry returns original outcome; encrypted profile requires valid key evidence. |
| OVL-289 | `platform/tenancy`, `security`, `application`, `platform/offline-sync`, `adapters/database`, `audit`. | Tenancy owns owner transitions and ADR-010 last-owner rule; Security and Application enforce authorised transition; Offline Sync replicates it, Database compares membership revision. | LC-023, LC-031, LC-041, LC-029 | Test admin promotion, concurrent revocation, owner transfer and duplicate memberships against approved policy; no implicit privilege escalation. |
| OVL-290 | `platform/tenancy`, `platform/identity`, `security`, `application`, `adapters/database`, `platform/offline-sync`, `audit`. | Tenancy owns invitation state; Identity/Security own recipient-bound key evidence; Application coordinates activation and Database atomic transition; Offline Sync delivers encrypted material. | LC-023, LC-031, LC-041, LC-029 | Missing or invalid key does not activate an encrypted membership; retries recover receipt; concurrent acceptance/revocation has defined outcome. |
| OVL-291 | `platform/identity`, `platform/tenancy`, `security`, `platform/offline-sync`, `application`, `adapters/database`, `audit`. | Identity owns device credential evidence; Tenancy membership; Security enrolment policy; Offline Sync replication cursor; Database and Application coordinate durable registration. | LC-023, LC-031, LC-041, LC-029 | Bind device to authenticated principal and Book, prove credential and revocation checks, atomic enrolment receipt; no duplicate enrolment on retry. |
| OVL-292 | `platform/tenancy`, `security`, `adapters/database`, `platform/offline-sync`, `audit`, `application`. | Tenancy owns revocation and last-owner policy; Security invalidates access evidence; Database commits transition and audit intent; Offline Sync handles revocation propagation. | LC-023, LC-031, LC-041, LC-029 | Crash between transition and evidence cannot lose audit; stale device cannot commit after revocation under defined offline policy. |
| OVL-293 | `platform/offline-sync`, `adapters/database`, `runtime`, `application`. | Offline Sync owns cursor semantics; Database indexed seek; Runtime configurable resource budgets; Application validates request contract. Preserve compatible defaults under ADR-004. | LC-023, LC-031 | Reject malformed/fractional limits under versioned contract; stable cursor and no skipped or repeated entries during concurrent writes; bounded memory. |
| OVL-294 | `apps/api-server`, `platform/identity`, `application`, `security`. | Platform Identity verifies credentials; Application accepts authenticated actor context; API translates trusted ingress evidence, never raw client assertions. Preserve missing-header refusals. | LC-023, LC-041 | Test direct, gateway and local ingress with spoofed, absent, expired and valid identity evidence. |
| OVL-295 | `apps/api-server`, `platform/tenancy`, `application`, `security`. | Tenancy owns target membership policy; Application enforces operation-specific invitation/bootstrap exceptions; API resolves target before enforcement. | LC-023, LC-041 | Test conflicting header/path Books, invited and revoked actors, and legitimate invitation acceptance. |
| OVL-296 | `apps/api-server`, `adapters/database`, `security`. | API pagination owns cursor validation and binding to actor, Book, query and snapshot; Database performs indexed seek. Preserve published pagination contract. | LC-023, LC-041 | Reject forged, cross-Book and incompatible cursors; verify stable complete traversal. |
| OVL-297 | `apps/api-server`, `runtime`, `security`, `adapters/database`. | API maps typed errors to stable public envelope; Runtime and Security govern redacted protected diagnostics and correlation IDs. | LC-023, LC-041 | Inject backend faults; verify no credentials, private records or internal connection details in public responses. |
| OVL-298 | `apps/api-server`, `runtime`, `adapters/database`, `application`. | Runtime owns explicit deployment profile and readiness; Database exposes capabilities; API composition refuses unsupported financial writes. Preserve legacy read/migration access. | LC-023 | Test wrong extension, unavailable backend, legacy file and required atomic-write capability; no silent downgrade. |
| OVL-299 | `apps/api-server`, `adapters/database`, `runtime`, `audit`. | Database owns complete snapshot export/import and manifest verification; Runtime coordinates resumable migration; Audit verifies counts and commitments. | LC-023, LC-029 | Migrate datasets exceeding 100000 records; verify all records, edges and financial commitments or explicitly refuse incomplete export. |
| OVL-300 | `apps/api-server`, `adapters/database`, `runtime`, `audit`, `application`. | Database owns durable migration state and verified restoration; Runtime gates readiness and recovery; API exposes explicit migration status. Never declare an unverified destination authoritative. | LC-023, LC-029 | Inject failures at export, restore, verification and rename; retry safely, preserve source, prevent partial destination writes. |


### 88.14 Physical path reconciliation — controlling candidate inventory

The frozen 300-finding master register and sections 79, 87–88 are the evidence basis. All 662 prior paths are lexically distinct; lexical uniqueness does not establish semantic uniqueness. Fourteen listed paths are aliases under section 87.1. Preserve their complete contracts, tests and traceability at the canonical destination; do not create separate alias files unless a reviewed compatibility consumer requires a thin facade. Section 87 also retains `posting/commitment_plan.rs`, omitted from section 88.1. Restore that candidate as a distinct pure plan assembler. This yields 649 candidate physical paths (662 − 14 + 1), not an approved implementation count. Existing source and all seventeen Markdown paths are preserved.

The commitment plan consumes opaque validated intent, canonical effect set, expected state, operation identity and versioned commitment requirements; returns a deterministic immutable plan or typed refusal. It performs no persistence, authorization, scheduling or receipt fabrication. Reuse `posting/preconditions.rs`, `posting/effect_set.rs`, `posting/validated_intent.rs`, `integrity/commitment.rs` and `transaction/receipt.rs`; receipt remains evidence of external durable execution, never plan output. Verify equivalent inputs yield identical plans, changed context or effects invalidate binding, and incomplete effects refuse. Test in `tests/posting_contracts.rs` and `tests/persistence_contracts.rs`. LC-021–024, LC-044; OVL-165, OVL-214, OVL-236, OVL-248.

| Prior alias path | Canonical path | Preserved disposition | Master trace |
|---|---|---|---|
| `src/journal/entry.rs` | `src/model/entry.rs` | Re-export or lifecycle view; no second entry schema | OVL-083, OVL-186 |
| `src/journal/line.rs` | `src/model/line.rs` | Re-export or view; no second movement schema | OVL-082, OVL-186 |
| `src/posting/context.rs` | `src/validation/context.rs` | Compose execution evidence into canonical context; no independent snapshot authority | OVL-214, OVL-248 |
| `src/transaction/intent.rs` | `src/posting/intent.rs` | Reference canonical intent; transaction envelope adds operation identity only | OVL-110, OVL-215 |
| `src/posting/receipt_contract.rs` | `src/transaction/receipt.rs` | Delegate receipt shape and evidence semantics | OVL-110, OVL-220 |
| `src/posting/batch/effect_set.rs` | `src/posting/effect_set.rs` | Compose canonical effect set; no independent completeness rule | OVL-236, OVL-253 |
| `src/concurrency_contracts/atomic_group.rs` | `src/transaction/atomic_group.rs` | Reference group identity and atomicity requirements | OVL-165, OVL-246 |
| `src/validation/financial/double_entry.rs` | `src/invariants/double_entry/balance.rs` | Delegate exact predicate through canonical validation engine; preserve existing double_entry.rs facade | OVL-082, OVL-124 |
| `src/invariants/double_entry/exact_totals.rs` | `src/monetary/exact_totals.rs` | Reuse exact accumulation with Common Money | OVL-082, OVL-086 |
| `src/performance/incremental_totals.rs` | `src/monetary/exact_totals.rs` | Use same exact accumulation semantics; no approximate fast path | OVL-082, OVL-086 |
| `src/foundation/limits.rs` | `src/resource_management/budget.rs` | Re-export budget; no second resource limit model | OVL-174, OVL-179 |
| `src/verification/invariant_verifier.rs` | `src/invariants/composition.rs` | Compose canonical predicates for production verification; independent test oracle is not production authority | OVL-084, OVL-192 |
| `src/invariants/history/continuity.rs` | `src/integrity/history/continuity.rs` | Delegate history continuity; do not substitute tip-only checks | OVL-089, OVL-247 |
| `src/invariants/history/correction_linkage.rs` | `src/corrections/original_binding.rs` | Reuse original identity binding and canonical reversal predicates | OVL-090, OVL-239 |

The following sorted candidate physical inventory supersedes earlier path counts only. All earlier contracts remain normative subject to canonical ownership and approved ADRs. Every alias reference in earlier traceability tables resolves through the table above. Section 87 dispositions outside the 662-entry register remain binding; specification-only aliases resolve to `specifications/proof_obligations/PROOF-OBLIGATIONS.md` and `conformance/contracts/CONFORMANCE-CONTRACT.md`; scope delegation resolves to the existing proposed `src/invariants/scope/` family. No responsibility is deleted.

```text
.gitignore
Cargo.lock
Cargo.toml
LEDGER-DESIGN.md
assurance/failure_models/FAILURE-MODEL.md
assurance/qualification/QUALIFICATION-CRITERIA.md
assurance/safety_cases/FINANCIAL-SAFETY-CASE.md
assurance/threat_models/THREAT-MODEL.md
assurance/traceability/REQUIREMENT-TRACEABILITY.md
benches/batch_validation.rs
benches/canonicalisation.rs
benches/compound_journals.rs
benches/exact_validation.rs
benches/hash_chain.rs
benches/large_amounts.rs
benches/merkle_construction.rs
benches/proof_verification.rs
benches/resource_consumption.rs
benches/reversal_matching.rs
benches/streaming_history.rs
conformance/backend_requirements/BACKEND-REQUIREMENTS.md
conformance/compatibility/COMPATIBILITY-CONTRACT.md
conformance/contracts/CONFORMANCE-CONTRACT.md
conformance/portable_verification/PORTABLE-VERIFICATION.md
examples/validate_compound_journal.rs
examples/validate_journal.rs
examples/verify_checkpoint.rs
examples/verify_exact_reversal.rs
examples/verify_financial_snapshot.rs
examples/verify_journal_history.rs
examples/verify_portable_evidence.rs
specifications/formal/FINANCIAL-SEMANTICS.md
specifications/formal/FORMAL-MODEL.md
specifications/invariants/INVARIANT-CATALOGUE.md
specifications/mathematical_models/MATHEMATICAL-FOUNDATIONS.md
specifications/proof_obligations/PROOF-OBLIGATIONS.md
specifications/protocols/COMMITMENT-PROTOCOL.md
specifications/state_transitions/STATE-TRANSITIONS.md
src/accounting_constraints/account_constraints.rs
src/accounting_constraints/basis_constraints.rs
src/accounting_constraints/classification_constraints.rs
src/accounting_constraints/commitment_constraints.rs
src/accounting_constraints/consolidation_constraints.rs
src/accounting_constraints/constraint_set.rs
src/accounting_constraints/effective_period.rs
src/accounting_constraints/evaluation.rs
src/accounting_constraints/evidence.rs
src/accounting_constraints/fund_constraints.rs
src/accounting_constraints/measurement_constraints.rs
src/accounting_constraints/mod.rs
src/accounting_constraints/policy_reference.rs
src/accounting_constraints/policy_snapshot.rs
src/accounting_constraints/policy_version.rs
src/accounting_constraints/recognition_constraints.rs
src/accounting_constraints/statistical_constraints.rs
src/accounting_constraints/verification.rs
src/analytics.rs
src/balance_integrity/balance_reference.rs
src/balance_integrity/closing_balance.rs
src/balance_integrity/conservation.rs
src/balance_integrity/control_totals.rs
src/balance_integrity/discrepancy.rs
src/balance_integrity/exact_delta.rs
src/balance_integrity/mod.rs
src/balance_integrity/movement.rs
src/balance_integrity/opening_balance.rs
src/balance_integrity/projection_contract.rs
src/balance_integrity/running_balance.rs
src/balance_integrity/snapshot_contract.rs
src/balance_integrity/trial_balance_constraints.rs
src/balance_integrity/verification.rs
src/canonicalisation/amount_encoding.rs
src/canonicalisation/contract.rs
src/canonicalisation/date_encoding.rs
src/canonicalisation/dimension_encoding.rs
src/canonicalisation/domain_separation.rs
src/canonicalisation/encoding.rs
src/canonicalisation/field_rules.rs
src/canonicalisation/historical_formats.rs
src/canonicalisation/identifier_encoding.rs
src/canonicalisation/journal_encoding.rs
src/canonicalisation/metadata_encoding.rs
src/canonicalisation/mod.rs
src/canonicalisation/ordering.rs
src/canonicalisation/transaction_encoding.rs
src/canonicalisation/verification.rs
src/canonicalisation/version.rs
src/compatibility/amount_conversion.rs
src/compatibility/deprecation.rs
src/compatibility/historical_formats.rs
src/compatibility/legacy_analytics.rs
src/compatibility/legacy_double_entry.rs
src/compatibility/legacy_hash_chain.rs
src/compatibility/legacy_journal_line.rs
src/compatibility/legacy_reversal.rs
src/compatibility/legacy_validation_report.rs
src/compatibility/migration_requirements.rs
src/compatibility/mod.rs
src/compatibility/response_compatibility.rs
src/compatibility/verification.rs
src/compatibility/version_negotiation.rs
src/concurrency_contracts/compare_and_swap.rs
src/concurrency_contracts/concurrent_period_closure.rs
src/concurrency_contracts/concurrent_reversal.rs
src/concurrency_contracts/conflict.rs
src/concurrency_contracts/conflict_classification.rs
src/concurrency_contracts/expected_state.rs
src/concurrency_contracts/fencing.rs
src/concurrency_contracts/isolation_requirements.rs
src/concurrency_contracts/mod.rs
src/concurrency_contracts/preconditions.rs
src/concurrency_contracts/read_dependencies.rs
src/concurrency_contracts/retry_equivalence.rs
src/concurrency_contracts/serialisation_requirements.rs
src/concurrency_contracts/snapshot_binding.rs
src/concurrency_contracts/stale_validation.rs
src/concurrency_contracts/state_version.rs
src/concurrency_contracts/verification.rs
src/concurrency_contracts/write_effects.rs
src/corrections/adjustment/constraints.rs
src/corrections/adjustment/effect.rs
src/corrections/adjustment/linkage.rs
src/corrections/adjustment/mod.rs
src/corrections/adjustment/verification.rs
src/corrections/correction_reference.rs
src/corrections/mod.rs
src/corrections/original_binding.rs
src/corrections/reason.rs
src/corrections/reclassification/conservation.rs
src/corrections/reclassification/destination.rs
src/corrections/reclassification/mod.rs
src/corrections/reclassification/source.rs
src/corrections/reclassification/verification.rs
src/corrections/restatement/correction_chain.rs
src/corrections/restatement/historical_binding.rs
src/corrections/restatement/mod.rs
src/corrections/restatement/policy_revision.rs
src/corrections/restatement/verification.rs
src/corrections/reversal/account_binding.rs
src/corrections/reversal/currency_binding.rs
src/corrections/reversal/dimension_binding.rs
src/corrections/reversal/exact_match.rs
src/corrections/reversal/full_reversal.rs
src/corrections/reversal/line_multiplicity.rs
src/corrections/reversal/mod.rs
src/corrections/reversal/partial_reversal.rs
src/corrections/reversal/verification.rs
src/currency/amount_binding.rs
src/currency/balance_constraints.rs
src/currency/conversion_evidence.rs
src/currency/denomination.rs
src/currency/functional_currency.rs
src/currency/mod.rs
src/currency/rate_reference.rs
src/currency/rate_version.rs
src/currency/reference.rs
src/currency/reporting_currency.rs
src/currency/revaluation_constraints.rs
src/currency/rounding_constraints.rs
src/currency/settlement_constraints.rs
src/currency/transaction_currency.rs
src/currency/verification.rs
src/diagnostics/error_codes.rs
src/diagnostics/invariant_reference.rs
src/diagnostics/machine_readable.rs
src/diagnostics/mod.rs
src/diagnostics/performance_evidence.rs
src/diagnostics/redaction.rs
src/diagnostics/remediation.rs
src/diagnostics/resource_diagnostics.rs
src/diagnostics/severity.rs
src/diagnostics/validation_context.rs
src/diagnostics/verification_summary.rs
src/dimensions/assignment.rs
src/dimensions/canonical_order.rs
src/dimensions/cardinality.rs
src/dimensions/combination_constraints.rs
src/dimensions/dimension_set.rs
src/dimensions/mod.rs
src/dimensions/reference.rs
src/dimensions/required_dimensions.rs
src/dimensions/schema_reference.rs
src/dimensions/scope.rs
src/dimensions/verification.rs
src/dimensions/version.rs
src/distributed_contracts/authority_reference.rs
src/distributed_contracts/causal_evidence.rs
src/distributed_contracts/checkpoint_agreement.rs
src/distributed_contracts/conflicting_history.rs
src/distributed_contracts/cross_ledger/effect_commitment.rs
src/distributed_contracts/cross_ledger/mod.rs
src/distributed_contracts/cross_ledger/outcome_evidence.rs
src/distributed_contracts/cross_ledger/partial_commit.rs
src/distributed_contracts/cross_ledger/participant_reference.rs
src/distributed_contracts/cross_ledger/transaction_binding.rs
src/distributed_contracts/cross_ledger/verification.rs
src/distributed_contracts/fencing_requirements.rs
src/distributed_contracts/finality_evidence.rs
src/distributed_contracts/ledger_identity.rs
src/distributed_contracts/mod.rs
src/distributed_contracts/ordering_requirements.rs
src/distributed_contracts/partition_reference.rs
src/distributed_contracts/replica_reference.rs
src/distributed_contracts/replication/completeness.rs
src/distributed_contracts/replication/mod.rs
src/distributed_contracts/replication/predecessor_binding.rs
src/distributed_contracts/replication/segment_contract.rs
src/distributed_contracts/replication/verification.rs
src/distributed_contracts/sequence_binding.rs
src/double_entry.rs
src/foundation/capabilities.rs
src/foundation/contracts.rs
src/foundation/errors.rs
src/foundation/evidence.rs
src/foundation/identifiers.rs
src/foundation/mod.rs
src/foundation/results.rs
src/foundation/scope.rs
src/foundation/types.rs
src/foundation/versions.rs
src/hash_chain.rs
src/integrity/algorithm_reference.rs
src/integrity/algorithm_version.rs
src/integrity/checkpoints/history_binding.rs
src/integrity/checkpoints/mod.rs
src/integrity/checkpoints/model.rs
src/integrity/checkpoints/sequence_binding.rs
src/integrity/checkpoints/signed_evidence.rs
src/integrity/checkpoints/trusted_reference.rs
src/integrity/checkpoints/verification.rs
src/integrity/commitment.rs
src/integrity/contract.rs
src/integrity/digest.rs
src/integrity/genesis.rs
src/integrity/hash_chains/chain_head.rs
src/integrity/hash_chains/chain_segment.rs
src/integrity/hash_chains/entry_commitment.rs
src/integrity/hash_chains/legacy.rs
src/integrity/hash_chains/mod.rs
src/integrity/hash_chains/verification.rs
src/integrity/hash_chains/versioned_chain.rs
src/integrity/history/continuity.rs
src/integrity/history/duplicate_entries.rs
src/integrity/history/fork_detection.rs
src/integrity/history/missing_entries.rs
src/integrity/history/mod.rs
src/integrity/history/ordering.rs
src/integrity/history/predecessor.rs
src/integrity/history/verification.rs
src/integrity/merkle/construction.rs
src/integrity/merkle/incremental.rs
src/integrity/merkle/leaf.rs
src/integrity/merkle/mod.rs
src/integrity/merkle/node.rs
src/integrity/merkle/root.rs
src/integrity/merkle/verification.rs
src/integrity/mod.rs
src/integrity/privacy_proofs/commitment_binding.rs
src/integrity/privacy_proofs/mod.rs
src/integrity/privacy_proofs/provider_contract.rs
src/integrity/privacy_proofs/public_inputs.rs
src/integrity/privacy_proofs/statement.rs
src/integrity/privacy_proofs/verification.rs
src/integrity/proofs/completeness.rs
src/integrity/proofs/consistency.rs
src/integrity/proofs/history_segment.rs
src/integrity/proofs/inclusion.rs
src/integrity/proofs/mod.rs
src/integrity/proofs/proof_version.rs
src/integrity/proofs/verification.rs
src/interoperability/contract_version.rs
src/interoperability/evidence_bundle.rs
src/interoperability/export_validation.rs
src/interoperability/financial_manifest.rs
src/interoperability/history_segment.rs
src/interoperability/import_validation.rs
src/interoperability/integrity_manifest.rs
src/interoperability/journal_representation.rs
src/interoperability/migration_equivalence.rs
src/interoperability/mod.rs
src/interoperability/portable_identity.rs
src/interoperability/transaction_representation.rs
src/interoperability/verification.rs
src/interoperability/version_negotiation.rs
src/invariants/catalogue.rs
src/invariants/composition.rs
src/invariants/conservation/batch.rs
src/invariants/conservation/currency.rs
src/invariants/conservation/mod.rs
src/invariants/conservation/monetary.rs
src/invariants/conservation/quantity.rs
src/invariants/double_entry/balance.rs
src/invariants/double_entry/compound_entries.rs
src/invariants/double_entry/line_structure.rs
src/invariants/double_entry/minimum_structure.rs
src/invariants/double_entry/mod.rs
src/invariants/double_entry/non_negative.rs
src/invariants/evaluation.rs
src/invariants/history/historical_consistency.rs
src/invariants/history/immutability.rs
src/invariants/history/mod.rs
src/invariants/history/uniqueness.rs
src/invariants/identity/journal_identity.rs
src/invariants/identity/line_identity.rs
src/invariants/identity/mod.rs
src/invariants/identity/source_identity.rs
src/invariants/identity/transaction_identity.rs
src/invariants/invariant_id.rs
src/invariants/mod.rs
src/invariants/scope/account.rs
src/invariants/scope/book.rs
src/invariants/scope/cross_scope.rs
src/invariants/scope/mod.rs
src/invariants/scope/organisation.rs
src/invariants/violations.rs
src/journal/batch.rs
src/journal/classification.rs
src/journal/compound.rs
src/journal/draft_constraints.rs
src/journal/header.rs
src/journal/identity.rs
src/journal/immutable_payload.rs
src/journal/lifecycle_contract.rs
src/journal/linkage.rs
src/journal/metadata.rs
src/journal/mod.rs
src/journal/posted_constraints.rs
src/journal/sequence.rs
src/journal/source.rs
src/journal/verification.rs
src/lib.rs
src/model/account_reference.rs
src/model/amount.rs
src/model/book_reference.rs
src/model/direction.rs
src/model/entry.rs
src/model/immutable_record.rs
src/model/journal_reference.rs
src/model/line.rs
src/model/metadata.rs
src/model/mod.rs
src/model/movement.rs
src/model/organisation_reference.rs
src/model/provenance.rs
src/model/quantity.rs
src/model/revision.rs
src/model/source_reference.rs
src/model/transaction_reference.rs
src/monetary/allocation/allocation_evidence.rs
src/monetary/allocation/mod.rs
src/monetary/allocation/residuals.rs
src/monetary/allocation/verification.rs
src/monetary/amount_validation.rs
src/monetary/comparison.rs
src/monetary/conservation.rs
src/monetary/contract.rs
src/monetary/exact_totals.rs
src/monetary/mod.rs
src/monetary/precision/canonical_amount.rs
src/monetary/precision/mod.rs
src/monetary/precision/precision_loss.rs
src/monetary/precision/representation.rs
src/monetary/precision/scale_constraints.rs
src/monetary/precision/validation.rs
src/monetary/rounding/conservation.rs
src/monetary/rounding/mod.rs
src/monetary/rounding/policy_reference.rs
src/monetary/rounding/residual_validation.rs
src/monetary/rounding/rounding_evidence.rs
src/monetary/sign.rs
src/offline_contracts/authoritative_effect.rs
src/offline_contracts/authority_model.rs
src/offline_contracts/conflict_classification.rs
src/offline_contracts/delegated_authority_evidence.rs
src/offline_contracts/device_reference.rs
src/offline_contracts/duplicate_equivalence.rs
src/offline_contracts/history_segment.rs
src/offline_contracts/local_ledger_identity.rs
src/offline_contracts/local_sequence.rs
src/offline_contracts/mod.rs
src/offline_contracts/origin_binding.rs
src/offline_contracts/provisional_effect.rs
src/offline_contracts/reconciliation_evidence.rs
src/offline_contracts/recovery_evidence.rs
src/offline_contracts/rejection_evidence.rs
src/offline_contracts/replica_identity.rs
src/offline_contracts/verification.rs
src/performance/allocation_strategy.rs
src/performance/batch_validation.rs
src/performance/cost_estimation.rs
src/performance/deterministic_reduction.rs
src/performance/incremental_validation.rs
src/performance/incremental_verification.rs
src/performance/mod.rs
src/performance/reusable_context.rs
src/performance/streaming_commitments.rs
src/performance/streaming_validation.rs
src/period_constraints/adjustment_period.rs
src/period_constraints/backdating.rs
src/period_constraints/calendar_reference.rs
src/period_constraints/closed_period.rs
src/period_constraints/closing_preconditions.rs
src/period_constraints/concurrent_closure.rs
src/period_constraints/effective_date.rs
src/period_constraints/mod.rs
src/period_constraints/open_period.rs
src/period_constraints/period_reference.rs
src/period_constraints/period_snapshot.rs
src/period_constraints/reopening_evidence.rs
src/period_constraints/verification.rs
src/persistence_contracts/append_contract.rs
src/persistence_contracts/atomic_commit.rs
src/persistence_contracts/commit_receipt.rs
src/persistence_contracts/corruption_evidence.rs
src/persistence_contracts/durability_requirements.rs
src/persistence_contracts/history_completeness.rs
src/persistence_contracts/immutable_record.rs
src/persistence_contracts/migration_requirements.rs
src/persistence_contracts/mod.rs
src/persistence_contracts/predecessor_requirements.rs
src/persistence_contracts/projection_consistency.rs
src/persistence_contracts/sequence_requirements.rs
src/persistence_contracts/snapshot_contract.rs
src/persistence_contracts/uniqueness_requirements.rs
src/persistence_contracts/verification.rs
src/posting/batch/dependencies.rs
src/posting/batch/mod.rs
src/posting/batch/model.rs
src/posting/batch/validation.rs
src/posting/batch/verification.rs
src/posting/commitment_plan.rs
src/posting/constraints.rs
src/posting/effect.rs
src/posting/effect_set.rs
src/posting/intent.rs
src/posting/mod.rs
src/posting/postconditions.rs
src/posting/preconditions.rs
src/posting/provenance.rs
src/posting/rejection.rs
src/posting/request.rs
src/posting/validated_intent.rs
src/posting/verification/committed_record.rs
src/posting/verification/effect_binding.rs
src/posting/verification/intent_binding.rs
src/posting/verification/mod.rs
src/posting/verification/receipt_binding.rs
src/reconciliation_contracts/balance_evidence.rs
src/reconciliation_contracts/completeness.rs
src/reconciliation_contracts/control_account_reference.rs
src/reconciliation_contracts/control_total.rs
src/reconciliation_contracts/discrepancy.rs
src/reconciliation_contracts/history_comparison.rs
src/reconciliation_contracts/intercompany_evidence.rs
src/reconciliation_contracts/matching_evidence.rs
src/reconciliation_contracts/mod.rs
src/reconciliation_contracts/movement_evidence.rs
src/reconciliation_contracts/projection_evidence.rs
src/reconciliation_contracts/subsidiary_reference.rs
src/reconciliation_contracts/verification.rs
src/recovery_contracts/activation_verification.rs
src/recovery_contracts/backup_manifest_binding.rs
src/recovery_contracts/checkpoint_verification.rs
src/recovery_contracts/corrupted_history.rs
src/recovery_contracts/divergent_history.rs
src/recovery_contracts/failure_classification.rs
src/recovery_contracts/history_reconstruction.rs
src/recovery_contracts/last_verified_state.rs
src/recovery_contracts/migration_verification.rs
src/recovery_contracts/missing_history.rs
src/recovery_contracts/mod.rs
src/recovery_contracts/recovery_boundary.rs
src/recovery_contracts/replay_equivalence.rs
src/recovery_contracts/replay_requirements.rs
src/recovery_contracts/restoration_requirements.rs
src/recovery_contracts/snapshot_verification.rs
src/resource_management/budget.rs
src/resource_management/budget_context.rs
src/resource_management/cancellation_contract.rs
src/resource_management/canonicalisation_cost.rs
src/resource_management/collection_cost.rs
src/resource_management/consumption.rs
src/resource_management/decimal_cost.rs
src/resource_management/exhaustion.rs
src/resource_management/input_cost.rs
src/resource_management/mod.rs
src/resource_management/proof_cost.rs
src/resource_management/streaming_budget.rs
src/resource_management/validation_cost.rs
src/resource_management/verification.rs
src/reversal.rs
src/security_contracts/actor_reference.rs
src/security_contracts/approval_binding.rs
src/security_contracts/authorisation_binding.rs
src/security_contracts/commit_requirements.rs
src/security_contracts/disclosure_constraints.rs
src/security_contracts/evidence_freshness.rs
src/security_contracts/integrity_requirements.rs
src/security_contracts/key_reference.rs
src/security_contracts/mod.rs
src/security_contracts/policy_binding.rs
src/security_contracts/replay_constraints.rs
src/security_contracts/scope_constraints.rs
src/security_contracts/signature_evidence.rs
src/security_contracts/source_binding.rs
src/security_contracts/transaction_binding.rs
src/security_contracts/verification.rs
src/temporal/approval_reference.rs
src/temporal/bitemporal/correction_history.rs
src/temporal/bitemporal/effective_history.rs
src/temporal/bitemporal/mod.rs
src/temporal/bitemporal/model.rs
src/temporal/bitemporal/recorded_history.rs
src/temporal/bitemporal/verification.rs
src/temporal/effective_date.rs
src/temporal/historical_classification.rs
src/temporal/historical_policy.rs
src/temporal/historical_rate.rs
src/temporal/mod.rs
src/temporal/recording_time.rs
src/temporal/revision_interval.rs
src/temporal/synchronisation_reference.rs
src/temporal/transaction_time.rs
src/temporal/valid_interval.rs
src/temporal/verification.rs
src/transaction/atomic_group.rs
src/transaction/dependencies.rs
src/transaction/effect.rs
src/transaction/envelope.rs
src/transaction/idempotency/conflicting_reuse.rs
src/transaction/idempotency/duplicate_equivalence.rs
src/transaction/idempotency/mod.rs
src/transaction/idempotency/operation_identity.rs
src/transaction/idempotency/payload_binding.rs
src/transaction/idempotency/receipt_binding.rs
src/transaction/identity.rs
src/transaction/lifecycle.rs
src/transaction/mod.rs
src/transaction/ordering.rs
src/transaction/outcome.rs
src/transaction/provenance.rs
src/transaction/receipt.rs
src/transaction/transition_constraints.rs
src/transaction/verification/atomic_group.rs
src/transaction/verification/dependencies.rs
src/transaction/verification/mod.rs
src/transaction/verification/outcome.rs
src/transaction/verification/transaction.rs
src/validation/batch/atomic_effects.rs
src/validation/batch/completeness.rs
src/validation/batch/dependencies.rs
src/validation/batch/entries.rs
src/validation/batch/mod.rs
src/validation/completeness.rs
src/validation/composition.rs
src/validation/context.rs
src/validation/contextual/account_snapshot.rs
src/validation/contextual/book_snapshot.rs
src/validation/contextual/history_snapshot.rs
src/validation/contextual/mod.rs
src/validation/contextual/period_snapshot.rs
src/validation/contextual/policy_snapshot.rs
src/validation/determinism.rs
src/validation/engine.rs
src/validation/financial/amounts.rs
src/validation/financial/conservation.rs
src/validation/financial/currencies.rs
src/validation/financial/dimensions.rs
src/validation/financial/mod.rs
src/validation/financial/periods.rs
src/validation/mod.rs
src/validation/report.rs
src/validation/request.rs
src/validation/structural/identifiers.rs
src/validation/structural/journal.rs
src/validation/structural/lines.rs
src/validation/structural/metadata.rs
src/validation/structural/mod.rs
src/validation/structural/references.rs
src/verification/assurance.rs
src/verification/balance_verifier.rs
src/verification/chain_verifier.rs
src/verification/checkpoint_verifier.rs
src/verification/completeness.rs
src/verification/evidence_bundle_verifier.rs
src/verification/journal_verifier.rs
src/verification/migration_verifier.rs
src/verification/mod.rs
src/verification/proof_verifier.rs
src/verification/recovery_verifier.rs
src/verification/report.rs
src/verification/request.rs
src/verification/reversal_verifier.rs
src/verification/scope_verifier.rs
src/verification/snapshot_verifier.rs
src/verification/temporal_verifier.rs
src/verification/transaction_verifier.rs
test_vectors/adversarial/vectors.json
test_vectors/canonicalisation/vectors.json
test_vectors/concurrency/vectors.json
test_vectors/distributed/vectors.json
test_vectors/historical/vectors.json
test_vectors/manifest.json
test_vectors/monetary/vectors.json
test_vectors/recovery/vectors.json
tests/accounting_constraints.rs
tests/adjustments.rs
tests/allocation_conservation.rs
tests/balance_integrity.rs
tests/canonicalisation.rs
tests/checkpoints.rs
tests/compatibility.rs
tests/compound_journals.rs
tests/concurrency_contracts.rs
tests/currency_integrity.rs
tests/deterministic_execution.rs
tests/dimensions.rs
tests/distributed_contracts.rs
tests/double_entry.rs
tests/exact_money.rs
tests/exact_reversals.rs
tests/foundation.rs
tests/hash_chains.rs
tests/idempotency.rs
tests/interoperability.rs
tests/journal_integrity.rs
tests/merkle_proofs.rs
tests/offline_contracts.rs
tests/period_constraints.rs
tests/persistence_contracts.rs
tests/posting_contracts.rs
tests/property_tests.rs
tests/reconciliation_contracts.rs
tests/recovery_contracts.rs
tests/regression_tests.rs
tests/resource_exhaustion.rs
tests/security_contracts.rs
tests/support/amounts.rs
tests/support/assertions.rs
tests/support/checkpoints.rs
tests/support/fixtures.rs
tests/support/generators.rs
tests/support/histories.rs
tests/support/journals.rs
tests/support/mod.rs
tests/support/policies.rs
tests/support/snapshots.rs
tests/temporal_integrity.rs
tests/transaction_identity.rs
```

**Qualification:** This is path-level reconciliation, not exhaustive semantic non-duplication. No current source symbols, consumers or resolved dependency graph were inspected in this pass. Remaining candidate files must be reviewed for distinct ownership, and the final implementation sequence must resolve every alias and all external interface obligations. No D4 or production readiness claim.


### 88.15 Semantic ownership qualification — first targeted batch

Using only the frozen master register and sections 88 and 88.14, the following three reference-only contracts are consolidated. Their earlier specifications, tests and traceability remain mandatory at the canonical destination. No separate physical file is required unless a concrete compatibility obligation is established and approved. This section supersedes the physical candidate inventory in 88.14 only for these three paths; all other paths remain candidates.

| Alias | Canonical destination | Preserved responsibility | Master finding | Verification target |
|---|---|---|---|---|
| `src/compatibility/historical_formats.rs` | `src/canonicalisation/historical_formats.rs` | Historical format dispatch and compatibility reference use the same immutable format registry. Preserve legacy decoding and unsupported-version refusal; compatibility callers reference the registry directly. | OVL-089 | `tests/compatibility.rs` |
| `src/reconciliation_contracts/control_total.rs` | `src/balance_integrity/control_totals.rs` | Exact comparison of supplied scoped control totals is one predicate. Reconciliation supplies evidence and reports discrepancies; external tolerances never alter this predicate. | OVL-086 | `tests/reconciliation_contracts.rs` |
| `src/persistence_contracts/commit_receipt.rs` | `src/transaction/receipt.rs` | Receipt shape and financial evidence semantics are canonical; persistence verifies durable outcome and binds it to the receipt, without a second receipt model. | OVL-220 | `tests/persistence_contracts.rs` |

Retain `src/concurrency_contracts/preconditions.rs` provisionally: its concurrency-specific composition of read dependencies, fencing and expected state can be distinct from `src/posting/preconditions.rs`, which consumes those conditions in a complete posting plan. It must delegate predicates and cannot issue an independent successful commitment decision. OVL-124 and OVL-165; test changed read dependencies and period revision against the same posting gate. This is a proposed boundary, not source evidence.

OVL-084 and OVL-192 prohibit independent analytical or Ledger Services balance authorities; OVL-082 and OVL-088 require shared monetary and cryptographic primitives. OVL-247 distinguishes local tip checks from full-history verification. These guards apply to the remaining semantic review; they do not justify deleting distinct evidence scopes.

Candidate count: 646 (649 minus three reference-only aliases). All seventeen Markdown files remain. Earlier references to the three aliases resolve transitively to their canonical destinations. No repository scan, source implementation, or executable verification performed. Remaining semantic uniqueness is unverified.

### 88.16 Semantic ownership qualification — monetary conservation and checkpoint verification

This targeted review uses the frozen master register (OVL-082, OVL-086, OVL-124 and OVL-247) and existing section 88 contracts. Four delegation-only paths are consolidated as proposed below. Section 88.16 supersedes sections 88.14–88.15 solely for these paths; prior contracts remain binding at the destination. A public compatibility facade may be retained only if actual consumer evidence requires it; no source-level conclusion is asserted.

| Alias | Canonical destination | Preserved responsibility | Master evidence | Verification target |
|---|---|---|---|---|
| `src/invariants/conservation/monetary.rs` | `src/monetary/conservation.rs` | Exact equality of supplied monetary totals; invariant composition calls the canonical predicate without changing scope or failure classification. | OVL-082, OVL-086 | `tests/exact_money.rs` |
| `src/balance_integrity/conservation.rs` | `src/monetary/conservation.rs` | Scoped balance conservation uses the same equality predicate after balance-specific evidence validation; no independent balance authority. | OVL-086, OVL-124 | `tests/balance_integrity.rs` |
| `src/recovery_contracts/checkpoint_verification.rs` | `src/integrity/checkpoints/verification.rs` | Recovery supplies expected checkpoint, scope and trust evidence; recovery activation separately checks completeness and restoration requirements. | OVL-247 | `tests/recovery_contracts.rs` |
| `src/verification/checkpoint_verifier.rs` | `src/integrity/checkpoints/verification.rs` | Portable verification invokes the same checkpoint predicate; independent assurance remains distinct from production authority and reports missing trust. | OVL-247 | `tests/checkpoints.rs` |

**Distinct evidence scopes retained:** `monetary/rounding/conservation.rs` must verify the disclosed rounding residual and policy evidence, not implement arithmetic; `invariants/conservation/currency.rs` checks compatible currency identity and context before invoking exact conservation. `performance/deterministic_reduction.rs` defines partition/order equivalence of canonical results, not a second accumulator. `recovery_contracts/snapshot_verification.rs` composes restoration-specific provenance and completeness conditions; `verification/snapshot_verifier.rs` composes portable snapshot evidence checks. Neither may implement a second snapshot predicate; their physical separation remains conditional on demonstrating distinct composition contracts. The local transactional tip check is not full history verification (OVL-247). A valid checkpoint cannot alone prove completeness or authenticity of an arbitrary restored history.

**Acceptance:** compare canonical and delegated outcomes for equal and unequal exact amounts, incompatible currencies, missing scope, budget exhaustion, substituted checkpoint, wrong sequence, unsupported version and missing independently trusted reference. Verify that a disconnected history with a single apparent tip is not accepted as complete. Preserve all previous test obligations and independent verification fixtures; no new physical files are introduced. Earlier references resolve transitively to the canonical destinations, including invariant and OVL traceability. No rounding policy, cryptographic primitive, database recovery execution or external reconciliation workflow moves into ledger-core.

Candidate physical paths: 642 (646 minus four delegation-only paths). All 17 Markdown files and all original responsibilities remain specified. This is a targeted design decision, not exhaustive semantic uniqueness, source inspection or executable verification. Remaining overlapping verification, migration, snapshot and performance contracts require review.

### 88.17 Semantic ownership qualification — migration, snapshots and incremental execution

This review uses the frozen master register and the individual contracts in sections 88.8–88.9. The following four proposed consolidations supersede only the affected physical paths in sections 88.14–88.16. All previous acceptance requirements remain binding, including portable verification reporting and independent assurance. No source-level compatibility is assumed.

| Alias | Canonical destination | Preserved responsibility | Master anchor | Verification target |
|---|---|---|---|---|
| `src/recovery_contracts/migration_verification.rs` | `src/compatibility/verification.rs` | Recovery invokes pre/post financial equivalence, identity, receipt linkage and original commitment checks; activation remains a separate recovery gate. | OVL-213, OVL-247 | `tests/recovery_contracts.rs` |
| `src/verification/migration_verifier.rs` | `src/compatibility/verification.rs` | Portable migration verification invokes the same predicate and reports verified, failed, incomplete or unsupported without overstating trust. | OVL-213 | `tests/compatibility.rs` |
| `src/verification/snapshot_verifier.rs` | `src/persistence_contracts/snapshot_contract.rs` | Portable snapshot verification uses canonical scope, revision and completeness checks; evidence-bundle composition supplies independent trust and requested coverage. | OVL-086, OVL-247 | `tests/persistence_contracts.rs` |
| `src/performance/streaming_validation.rs` | `src/performance/incremental_validation.rs` | One resumable validation state accepts supplied chunks, with no I/O; finalisation requires complete evidence and cumulative budget enforcement. | OVL-124 | `tests/resource_exhaustion.rs` |

#### Distinct responsibilities and execution contracts

- `compatibility/migration_requirements.rs` specifies required coverage and equivalence before cutover; `compatibility/verification.rs` evaluates supplied evidence against that contract. Neither executes schema migration. Database and Application own migration execution and activation coordination; Audit independently evaluates evidence.
- `recovery_contracts/snapshot_verification.rs` retains restoration-specific composition: bind backup manifest, trusted reference, expected scope, revision and history completeness before invoking the canonical snapshot predicate. A snapshot valid for portable inspection is not necessarily safe to activate. Missing trust, history or receipt evidence must prevent verified activation.
- `recovery_contracts/replay_equivalence.rs` compares reconstructed effects and original commitments, not merely snapshot metadata. Preserve original encoding versions and immutable historical bytes. No automatic repair, genesis reset or destructive correction.
- `performance/incremental_validation.rs` owns the proposed resumable validation composition, not individual financial predicates. Bind continuation to scope, input identity, policy revision and format; reject incompatible continuation. Use `resource_management/streaming_budget.rs` for cumulative accounting; chunking, interruption and resumption must not reset budget or turn partial evidence into success.
- `performance/incremental_verification.rs` remains distinct: resume historical evidence verification from explicitly bound trusted state, not posting validation state. `performance/streaming_commitments.rs` feeds canonical bytes to approved Common digest primitives; it must not define a second canonical encoding or cryptographic algorithm. Both remain candidates pending exact API and consumer qualification.

#### Required acceptance matrix (not executed)

| Scenario | Required result | Existing test destination |
|---|---|---|
| Lossless historical migration with complete identity and receipt linkage | Equivalent financial meaning, original commitments preserved | `tests/compatibility.rs` |
| Changed historical amount, missing receipt or unsupported encoding | Failed, incomplete or unsupported as applicable; never verified | `tests/compatibility.rs` |
| Snapshot scope or revision substituted | Reject canonical snapshot evidence | `tests/persistence_contracts.rs` |
| Valid snapshot but missing restoration provenance or disconnected history | Refuse verified recovery activation | `tests/recovery_contracts.rs` |
| Same valid or invalid journal partitioned into different chunk sizes | Identical final financial outcome to canonical validation | `tests/deterministic_execution.rs` |
| Interrupted stream, exhausted budget or stale continuation | No successful partial validation or reset of cumulative budget | `tests/resource_exhaustion.rs` |
| Replayed history differs from original commitments | Refuse equivalence and activation; retain original evidence | `tests/recovery_contracts.rs` |

All alias references in earlier LC and OVL tables resolve transitively to the retained paths. Public compatibility facades require actual consumer evidence and approval. No duplicate monetary, hashing, persistence, migration execution or recovery orchestration authority is introduced.

Candidate physical paths: 638 (642 minus four delegation-only paths). All 17 Markdown specifications and all 300 master findings remain preserved. This is targeted semantic qualification, not exhaustive uniqueness or executable conformance. Remaining verification wrappers and cross-module ownership require review.

### 88.18 Semantic ownership qualification — verification wrappers and evidence composition

The frozen master register and sections 88.6–88.9 govern this review. Seven delegation-only physical paths are superseded below; every earlier contract and acceptance requirement remains binding. These are proposed path dispositions, not verified source-level API changes.

| Alias | Canonical destination | Preserved responsibility | Existing test destination |
|---|---|---|---|
| `src/verification/journal_verifier.rs` | `src/journal/verification.rs` | Historical journal validation uses original policy and format context; missing context is incomplete, not current-policy substitution. | `tests/journal_integrity.rs` |
| `src/verification/transaction_verifier.rs` | `src/transaction/verification/transaction.rs` | Bind transaction identity, scope and effect set; compose atomic group, dependency and outcome checks when requested. No receipt fabrication. | `tests/transaction_identity.rs` |
| `src/verification/reversal_verifier.rs` | `src/corrections/reversal/verification.rs` | Preserve exact original binding, line multiplicity and amount matching; no tolerance or destructive correction. | `tests/exact_reversals.rs` |
| `src/verification/balance_verifier.rs` | `src/balance_integrity/verification.rs` | Verify exact scoped totals against declared coverage; incomplete history cannot establish complete balance. | `tests/balance_integrity.rs` |
| `src/verification/temporal_verifier.rs` | `src/temporal/verification.rs` | Verify effective and recording time separately using historical context; do not infer period closure. | `tests/temporal_integrity.rs` |
| `src/verification/chain_verifier.rs` | `src/integrity/hash_chains/verification.rs` | Use versioned chain checks and history continuity; disconnected single-tip history must fail; anchor trust remains separate. | `tests/hash_chains.rs` |
| `src/verification/proof_verifier.rs` | `src/integrity/proofs/verification.rs` | Dispatch approved proof types to canonical predicates; unsupported versions and missing trusted roots cannot establish assurance. | `tests/merkle_proofs.rs` |

#### Composition boundaries retained pending qualification

- `verification/scope_verifier.rs` remains a candidate composition of `invariants/scope/book.rs`, `organisation.rs`, `account.rs` and `cross_scope.rs`. A cross-scope predicate alone cannot establish all scope guarantees. No authentication, membership lookup or permission engine belongs here. Test substituted book, organisation and account evidence independently in `tests/security_contracts.rs` and `tests/dimensions.rs`.
- `verification/recovery_verifier.rs` remains a candidate composition of recovery evidence, not an alias for activation verification alone. Portable recovery assurance may be requested without activation. `recovery_contracts/activation_verification.rs` evaluates financial activation prerequisites; Database and Application retain execution authority. Test complete portable evidence with missing activation prerequisites in `tests/recovery_contracts.rs`.
- `verification/evidence_bundle_verifier.rs` composes requested guarantees through canonical owners, with `verification/request.rs`, `report.rs`, `completeness.rs` and `assurance.rs` defining request and result semantics. It must not independently recompute financial predicates. Preserve separate verified, failed, incomplete and unsupported results; an unrequested guarantee is not verified.
- `integrity/history/verification.rs` retains history coverage and continuity composition; link verification alone cannot prove completeness. `integrity/merkle/verification.rs` and `integrity/privacy_proofs/verification.rs` retain proof-type-specific predicates; `integrity/proofs/verification.rs` dispatches and reports limitations. Common owns cryptographic primitives. No proof of inclusion alone establishes completeness or authorization.
- Historical verification must not silently apply current posting policies. Canonical predicates accept explicit versioned context; current posting eligibility and historical validity are separate claims. Independent conformance oracles remain outside production authority.

#### Acceptance requirements (not executed)

| Scenario | Required result | Existing test destination |
|---|---|---|
| Historical journal lacks original policy evidence | Incomplete, never verified by substitution | `tests/journal_integrity.rs` |
| Transaction identity matches but effect set or receipt differs | Reject claimed equivalence; no durable success inferred | `tests/transaction_identity.rs` |
| Reversal changes one repeated line or amount | Reject exact reversal | `tests/exact_reversals.rs` |
| Exact balance supplied with missing history | No complete balance assurance | `tests/balance_integrity.rs` |
| Effective time differs from recording time | Preserve both meanings; no implicit closure | `tests/temporal_integrity.rs` |
| Disconnected history has a single apparent tip | Reject continuity (OVL-247) | `tests/hash_chains.rs` |
| Valid inclusion proof lacks independently trusted root | Structural proof result only; no authenticity claim | `tests/merkle_proofs.rs` |
| Correct book but substituted organisation or account | Reject scope binding | `tests/security_contracts.rs` |
| Portable recovery evidence valid but activation prerequisite absent | No verified activation | `tests/recovery_contracts.rs` |

Candidate physical paths: 631 (638 minus seven delegation-only paths). All 17 named Markdown specifications, 50 original LC invariants and 300 master findings remain preserved. Earlier traceability references resolve through these aliases; public compatibility facades require consumer evidence and approval. No source-level uniqueness or executable conformance is claimed. Next review: remaining scope and recovery compositions, resource delegation, canonicalisation and journal/posting ownership.

## 89. Mandatory source-level ownership qualification

The register is a closed review queue, not permission to implement every proposed path. For each row, inspect actual symbols and callers at the implementation revision; compare with Common, Calculations, Accounting, Ledger Services, Database and relevant domain/platform owners. Record canonical symbol, owning package, evidence blob, callers, migration, test and review disposition. Reject duplicated arithmetic, policy, cryptography, encoding primitives, scheduling, persistence, matching, authorisation, and replication. Distinguish generic primitive from financial schema, pure financial predicate from business policy, and evidence binding from evidence acquisition. No new dependencies are authorised. Where no canonical owner is established, stop that capability until ownership is approved.

Acceptance requires a reviewed symbol-level map and call graph for every authoritative write path, real backend conformance, legacy compatibility and independent review. This batch establishes manifest inventory and resolves proposed aliases, but does not complete the behavioural source audit, original requirement equivalence, formal proofs or D4. No repository changes. The six-decimal interchange contract remains binding pending approved amendment.

## Acceptance and evidence

Apply the acceptance criteria in the retained sections and the parent sections 88.11–88.18. Record canonical path, test revision, exact input, expected and observed outcome, evidence artifact and reviewer. No test or proof execution is claimed by this document.

## Revision history

- Initial supporting design: derived from Semantic Review 4 and the frozen 300-finding master reconciliation. Open source-level qualification remains binding.

## Formal invariant source

## 52. Machine-verifiable financial invariants

Retain LC-001–050 unchanged. Each invariant shall have a stable predicate identifier, input domain, assumptions, expected result, counterexample fixture, implementation owner and test evidence. The following refinement identifiers supplement rather than renumber the catalogue.

| Refinement | Predicate and acceptance evidence | Parent |
|---|---|---|
| F-01 | Exact balance for every authorized monetary group; generated unbalanced groups fail | LC-001–007 |
| F-02 | No floating-point authoritative input, output or intermediate; dependency and call-path audit | LC-002,009 |
| F-03 | Append-only prefix preservation; mutation and deletion attempts fail | LC-012,013 |
| F-04 | Reversal bijection over line multiset and atomic uniqueness | LC-014,015 |
| F-05 | Same operation and intent yields same durable receipt; conflicting intent fails | LC-022–024 |
| F-06 | Stale context cannot commit; race schedules tested on both backends | LC-021 |
| F-07 | Verified history completeness requires trusted coverage evidence | LC-025–030 |
| F-08 | Equivalent canonical inputs produce identical bytes across supported targets | LC-033,044 |
| F-09 | No provisional or partial effect set masquerades as final | LC-031,032 |
| F-10 | Exhausted budget never produces successful verification | LC-020,035,036 |

Use property tests, bounded model checking and independent reference vectors. Model checking is evidence about the model, not proof of arbitrary Rust executions. Record model bounds, assumptions, tool versions, counterexamples and refinement mapping. No proof or test is claimed executed by this document.


## Complete master dispositions

## Appendix D — Complete master-register coverage and integration obligations

Master source: `MASTER-ARCHITECTURAL-RECONCILIATION.md`, SHA-256 `f5490ca8a24eb14ffa7af5bccd0a9bc9a96daeae4817cd0751ffe7182195a6c7`. Evidence baseline `ed207525a2c1f32eebb9f021ac54d264f00c1562`. The reverse index alone is insufficient: OVL-156 uses the legacy `ledger-core` key. The following additional direct finding is binding as a proposed design requirement, subject to governance.

### OVL-156 — Ledger Services dependency exception

- Priority: P1 (provisional).
- Evidence: rust/xtask/src/boundaries.rs: R2 and explicit vimbai_ledger_services → vimbai_store exception referencing ADR-009.
- Proposed reconciliation and destination: Preserve the documented read-side exception, subject to ADR review; Ledger Core stays store-free. Do not broaden the exception to financial posting or other kernel packages.
- Design rewrite keys: `ledger-services`, `ledger-core`, `adapters/database`, `xtask`.
- Future implementation acceptance: Exact exception is documented and tested; stale exceptions fail; Core has no storage dependency.
- Status: design pending; implementation deferred.

Core shall have no dependency on Store; the ADR-009 exception applies only to Ledger Services. The boundary checker shall reject any extension of that exception to Core.

### Cross-cutting acceptance gates

1. Every capability and authoritative record has one explicit owner and mutation contract; legitimate independent assurance and distinct calculations are retained.
2. Every financial writer uses exact Money and Ledger Core invariants; database execution proves atomicity, consistency, isolation, durability, immutability enforcement, determinism, idempotency, traceability and recoverability.
3. Accounting supports statements at any valid instant or period without requiring period closure. Reporting consumes authoritative financial facts.
4. Identity, tenancy, RBAC, ABAC and Zero Trust supply authoritative evidence; mandatory obligations cannot be bypassed by a permissive component.
5. Offline replication acceptance, event delivery, workflow state and financial commitment are distinct outcomes. No false success or fabricated financial data.
6. Migration preserves identifiers, historical records, audit evidence, encrypted data and valid compatibility contracts. Correct defects explicitly; do not silently rewrite history.
7. Design revisions specify nested structure, contracts, invariants, failure modes, resource budgets, migration, tests and acceptance evidence. No arbitrary hardcoded business limits.
8. Verify all cross-document references and dependency directions before approving D4 design readiness. Implementation readiness requires later executable evidence.

### Complete disposition index (OVL-001–300)

Direct means the full finding is retained in Appendix B or D. External means the master assigns ownership elsewhere; its acceptance criteria remain applicable at integration boundaries where financial effects reach Core. External entries are not new kernel modules or approved dependency exceptions. The full master accompanies this archive as a reference, not a proposed repository modification.

| Finding | Disposition | Master requirement |
|---|---|---|
| OVL-001 | External — preserve owner | Merge canonical domain identity specification; platform Identity authenticates operators, domain Identity owns economic parties. |
| OVL-002 | External — preserve owner | HR owns workforce plans and leave quantities; Payroll values remuneration; Accounting recognises. |
| OVL-003 | External — preserve owner | Taxation determines statutory obligations; Accounting owns recognised balances. |
| OVL-004 | External — preserve owner | Procurement owns sourcing; Purchases orders and acquisition; Contracts agreements; Payables obligations; Inventory receipt. |
| OVL-005 | External — preserve owner | Transport owns carriage, fleet and trips; Logistics shipments and distribution; Maintenance condition; Assets register. |
| OVL-006 | External — preserve owner | Inventory owns stock; migrate asset inventory functionality to Inventory and canonical costing. |
| OVL-007 | External — preserve owner | Inventory cost layers; Costing allocation; Accounting measurement policy; canonical calculation. |
| OVL-008 | External — preserve owner | Ownership legal interests; Equity capital instruments and issuance; Accounting recognition. |
| OVL-009 | External — preserve owner | Partnerships lifecycle and allocations; Contracts agreements; Ownership interests; Accounting capital. |
| OVL-010 | External — preserve owner | Investment owns holdings and portfolio performance; Finance decision support. |
| OVL-011 | External — preserve owner | Liabilities owns debt and schedules; Treasury funding and liquidity. |
| OVL-012 | External — preserve owner | Banking owns reconciliation; Accounting provides posted cash facts and adjustments. |
| OVL-013 | External — preserve owner | Liabilities debt; Equity conversion; Treasury funding; Accounting classification. |
| OVL-014 | External — preserve owner | Equity supplies issuance facts; Accounting prepares recognition; Ledger Services resolves accounts. |
| OVL-015 | External — preserve owner | Finance planning and feasibility; Treasury liquidity, funding and exposure. |
| OVL-016 | External — preserve owner | Insurance contracts and coverage; Pensions entitlements and retirement administration. |
| OVL-017 | External — preserve owner | Insurance owns claims and settlement using authoritative policy terms. |
| OVL-018 | External — preserve owner | Canonical pension accounting measurement; Actuarial models; Pensions facts; Accounting recognition. |
| OVL-019 | External — preserve owner | Risk owns risk register and methodology; Compliance obligations and assessments. |
| OVL-020 | External — preserve owner | Compliance operational assessments; Audit independent assurance. |
| OVL-021 | Direct — retained | Security owns access decisions; Audit assurance; Ledger Core financial integrity; shared crypto primitives. |
| OVL-022 | External — preserve owner | Public Finance fiscal position; Treasury liquidity; Liabilities debt; Budgeting appropriations. |
| OVL-023 | External — preserve owner | Accounting financial fund authority; NPO donor restrictions; Public Finance statutory restrictions. |
| OVL-024 | External — preserve owner | Budgeting owns budget versions; NPO programme context. |
| OVL-025 | External — preserve owner | Audit assurance; Compliance control obligations; NPO context. |
| OVL-026 | External — preserve owner | Projects owns project execution; NPO programmes and mission outcomes. |
| OVL-027 | External — preserve owner | HR owns workforce and volunteer administration; NPO programme assignments. |
| OVL-028 | External — preserve owner | Accounting financial statements; Assets register; NPO mission metrics; Reporting composition. |
| OVL-029 | External — preserve owner | Statistics models; Budgeting plans; Analytics interpretation; Finance decisions; Treasury cash forecast; Risk stress. |
| OVL-030 | External — preserve owner | Automation triggers; Workflow process and compensation; Runtime execution; Application orchestration. |
| OVL-031 | External — preserve owner | Accounting actuals; Budgeting forecasts; Analytics variance; Taxation tax policy. |
| OVL-032 | External — preserve owner | Catalogue offers and promotions; Sales negotiated price; Invoicing application; Costing feasibility. |
| OVL-033 | External — preserve owner | Common typed contract primitives; domain Contracts lifecycle. |
| OVL-034 | External — preserve owner | Departmental hierarchy; Costing allocation; Accounting recognition. |
| OVL-035 | External — preserve owner | Costing canonical allocation; Departmental supplies drivers; Accounting recognises. |
| OVL-036 | External — preserve owner | Data policy and catalogue; adapters actual snapshots; infrastructure archive; Runtime execution. |
| OVL-037 | External — preserve owner | Data transformation and lineage; Runtime execution; Workflow approvals; Automation triggers. |
| OVL-038 | External — preserve owner | Statistics canonical percentile; Analytics interpretation. |
| OVL-039 | External — preserve owner | Environmental operational facts; Assets recognised assets; Liabilities obligations; Accounting recognition. |
| OVL-040 | Direct — retained | Receivables operational writeoff; Accounting recognition; Ledger Core validation. |
| OVL-041 | External — preserve owner | Receivables exposures; Risk assessment; Accounting allowance. |
| OVL-042 | External — preserve owner | Catalogue customer offerings; Invoicing billing; Monetization platform entitlements. |
| OVL-043 | External — preserve owner | Payments evidence; Application orchestrates Sales, Inventory, Receivables, Taxation, Accounting. |
| OVL-044 | External — preserve owner | Multimodal recognition candidates; Documents lifecycle; Data migration. |
| OVL-045 | External — preserve owner | Multimodal extraction; Intelligence reasoning; Runtime execution. |
| OVL-046 | External — preserve owner | Trade customs, origin and import/export; existing order authorities retained. |
| OVL-047 | External — preserve owner | Finance instruments; Trade commercial evidence; Risk assessment. |
| OVL-048 | External — preserve owner | Financial Math canonical time value; Valuation methods; Finance decisions. |
| OVL-049 | External — preserve owner | Financial Math canonical solver. |
| OVL-050 | External — preserve owner | Valuation pricing; Statistics probability; Market Data observations; Risk exposure. |
| OVL-051 | External — preserve owner | Statistics owns reusable probability primitives; Valuation pricing consumes. |
| OVL-052 | External — preserve owner | Currency identity and conversion; Market Data rates; Accounting IAS 21 policy. |
| OVL-053 | External — preserve owner | Calendar canonical civil and business dates; Runtime clock; Accounting periods. |
| OVL-054 | External — preserve owner | Standards editions; Jurisdiction legal authority; Classification schemes. |
| OVL-055 | External — preserve owner | Commodities reference identity; Units quantities; Catalogue commercial products. |
| OVL-056 | Direct — retained | Common occurrence representation; domain lifecycle; Events delivery; Ledger Core financial integrity. |
| OVL-057 | External — preserve owner | Internationalisation presentation; Currency and Calendar semantic values. |
| OVL-058 | External — preserve owner | Common reusable primitives; Calculations specialised models; domains operational administration. |
| OVL-059 | External — preserve owner | Group Accounting canonical consolidation; Accounting control and recognition; Ownership legal facts. |
| OVL-060 | External — preserve owner | Complementary calculations; Partnerships lifecycle; Accounting recognition. |
| OVL-061 | External — preserve owner | Taxation determines group tax; Tax Reporting presents. |
| OVL-062 | External — preserve owner | Taxation exposure; Risk assessment; Statistics probability; Reporting presentation. |
| OVL-063 | External — preserve owner | Variance canonical calculation; HR time; Payroll remuneration; Manufacturing output. |
| OVL-064 | External — preserve owner | Cost Accounting canonical target cost; Costing policy. |
| OVL-065 | External — preserve owner | Accounting IAS 21 policy; Group Accounting foreign operation translation; Treasury exposure. |
| OVL-066 | External — preserve owner | Market Data versioned observations; Currency conversion. |
| OVL-067 | External — preserve owner | Statistics model and diagnostics; Budgeting scenarios. |
| OVL-068 | External — preserve owner | Treasury forecast; Calendar recurrence; Financial Math/Statistics. |
| OVL-069 | External — preserve owner | Preserve valid contracts, not fabricated data or incorrect math; version corrections. |
| OVL-070 | External — preserve owner | Contracts terms; Liabilities schedule; Assets ROU; Accounting IFRS measurement. |
| OVL-071 | External — preserve owner | Accounting actual period facts; Reporting composition; IFRS rules. |
| OVL-072 | External — preserve owner | Accounting segment determination; Departmental hierarchy; Reporting disclosures. |
| OVL-073 | External — preserve owner | Canonical ratio math; Analytics interpretation. |
| OVL-074 | External — preserve owner | Standards taxonomy; Reporting composition; Accounting and Taxation facts. |
| OVL-075 | External — preserve owner | Taxation determination; Audit independent examination; canonical ratios. |
| OVL-076 | External — preserve owner | Audit engagement; Assurance evidence calculations. |
| OVL-077 | External — preserve owner | Risk PD/LGD/EAD; Accounting IFRS 9 measurement; Receivables exposures. |
| OVL-078 | External — preserve owner | Taxation statutory eligibility and determination; Tax Reporting presentation. |
| OVL-079 | External — preserve owner | Inventory cost layers; Units quantities; Accounting framework policy; canonical calculation. |
| OVL-080 | External — preserve owner | Valuation arithmetic; Costing costs; Accounting write-down policy. |
| OVL-081 | External — preserve owner | Accounting and Classification define semantics; Ledger Services resolves accounts. |
| OVL-082 | Direct — retained | Exact Money authoritative; legacy conversion only at explicit compatibility boundary. |
| OVL-083 | Direct — retained | Accounting recognition and journal preparation; one controlled writer; Ledger Core invariants. |
| OVL-084 | Direct — retained | Move analytics to domains; Ledger Services inspection; Ledger Core exact validation. |
| OVL-085 | Direct — retained | Canonical exclusive ageing rules; configurable reporting bands. |
| OVL-086 | Direct — retained | Ledger Services verifies authoritative snapshots using Ledger Core; external tolerance separate. |
| OVL-087 | External — preserve owner | Workflow approvals; Identity principal; Security delegation; writer commitment proof. |
| OVL-088 | Direct — retained | Shared reviewed cryptographic primitive; Ledger Core canonical financial hashing. |
| OVL-089 | Direct — retained | Ledger Core chain rules; database atomic advancement; Security protected checkpoints. |
| OVL-090 | Direct — retained | Exact reversal canonical; database enforces uniqueness. |
| OVL-091 | External — preserve owner | Ledger Services indexed scoped resolution; Accounting chart policy. |
| OVL-092 | External — preserve owner | Ledger Services generic reconciliation; domains supply subsidiary facts. |
| OVL-093 | External — preserve owner | Shared typed replay; domain movement semantics. |
| OVL-094 | External — preserve owner | Application combines Identity, Tenancy, RBAC, ABAC and Zero Trust into one enforcement outcome. |
| OVL-095 | External — preserve owner | Tenancy membership; RBAC roles; Books lifecycle; Offline Sync consumes. |
| OVL-096 | External — preserve owner | Events internal publication; Webhooks external HTTP delivery. |
| OVL-097 | External — preserve owner | Events durable publication; database transactional outbox; Runtime retries. |
| OVL-098 | External — preserve owner | Events delivery; Runtime resource control; Tenancy trusted scope. |
| OVL-099 | External — preserve owner | Automation generic conditions; Alerts lifecycle and escalation. |
| OVL-100 | External — preserve owner | Notifications communication; Workflow lifecycle; Risk and Budgeting determine conditions. |
| OVL-101 | External — preserve owner | Cache disposable optimisation; authoritative snapshot and authorisation context. |
| OVL-102 | External — preserve owner | Books lifecycle; Tenancy membership; Identity device identity; RBAC roles; Offline Sync replication. |
| OVL-103 | Direct — retained | Offline Sync replication; authorised environment validates decrypted operations with Ledger Core. |
| OVL-104 | External — preserve owner | Documents lifecycle; Multimodal recognition; Data validation; storage adapter content. |
| OVL-105 | External — preserve owner | Integrations interface; Application commands; domains and database authoritative results. |
| OVL-106 | External — preserve owner | Capabilities discovery; Admin rollout; Monetization entitlement; Books applicability; Access Control authorisation. |
| OVL-107 | External — preserve owner | Reference Data dataset acquisition/version/distribution; Common semantic authorities. |
| OVL-108 | External — preserve owner | Extract reusable execution infrastructure into runtime; keep executable-specific composition and transport in apps. Preserve shared handlers and avoid Runtime depending on API executable. Inject store, security, clock and service interfaces. |
| OVL-109 | External — preserve owner | Runtime owns admission and absolute deadline budget; API maps outcomes to HTTP. Use remaining budget after queue wait, distinguish cancellation from commitment outcome, bound queued work and isolate workloads. Do not assume timeout rolls back a financial write. |
| OVL-110 | Direct — retained | API owns protocol replay; Application owns operation identity and recovery orchestration; database enforces atomic uniqueness and durable commitment receipt; Ledger Core validates financial invariants. Replace route-specific recovery with typed operation contracts; include all semantically relevant request inputs. Mandatory financial idempotency independent of optional HTTP header. |
| OVL-111 | External — preserve owner | Automation owns rule intent and run history; Runtime owns scheduling, execution leases, fencing, retry and recovery; Application automation-hands executes authorised actions. Durable run identity alone is not proof of exclusive resumed execution or exactly-once side effects. |
| OVL-112 | External — preserve owner | Common Calendar owns recurrence and exact instant representation; Automation defines business schedule and missed-run policy; Runtime computes due work through Calendar. Preserve historical run IDs through explicit migration. |
| OVL-113 | External — preserve owner | Runtime centralises typed execution configuration and resource budgets; database adapter owns backend selection; Identity owns credential lifecycle; executable composition roots inject validated settings. Preserve existing CLI/env compatibility; avoid global mutable configuration as reusable library contract. |
| OVL-114 | External — preserve owner | Capabilities and Books own capability definitions and applicability; Admin owns rollout; gateway owns transport routing; Runtime applies deployment resource profile without overriding entitlement or authorisation. Preserve narrow sync surface and existing core/full compatibility. |
| OVL-115 | External — preserve owner | Application owns use-case orchestration, not domain arithmetic, security policy, persistence or runtime execution. Preserve package identity and existing /calc and /calculators contracts until consumer migration is approved. |
| OVL-116 | External — preserve owner | Preserve delegation; reconcile OVL-048/049/011 with Financial Math, Valuation, Assets and Liabilities. Application exposes typed units, rate conventions and provenance; pure calculations need no Book data, but access and resource policy still apply at entry. |
| OVL-117 | External — preserve owner | Automation Hands owns action resolution and invocation, Application owns protected business operations, Security and Access Control supply verified decisions, Runtime executes. Replace fixed action catalogue with versioned registration, not arbitrary executable input. |
| OVL-118 | External — preserve owner | Accounting owns close prerequisites and recognition policy; Automation defines rules, Workflow/Application coordinate dependency, Runtime executes. Required depreciation and other adjustments must complete or be explicitly resolved before closure. Continuous reporting never requires closing. |
| OVL-119 | External — preserve owner | Books owns applicable default profile; Automation owns rule persistence; Automation Hands supplies versioned templates; database enforces atomic scoped installation identity independent of editable display name. |
| OVL-120 | External — preserve owner | Calendar owns validated dates, recurrence and time zones; Accounting owns fiscal period and close policy; Books provides configuration; Runtime supplies trusted clock; Automation Hands resolves typed period references. |
| OVL-121 | Direct — retained | Retain historical baseline as dated evidence, update current inventory and align both designs with master ownership register. Clarify Ledger Core validates store-free invariants, database commits atomically, Application coordinates; no independent posting engine. |
| OVL-122 | External — preserve owner | Common Money owns exact decimal semantics; Wire validates canonical decimal inputs and explicit legacy conversions; Database preserves exact representations without silently substituting zero. Distinguish optional fields from corrupt required facts. |
| OVL-123 | External — preserve owner | Books and Tenancy own membership and ownership; Application supplies verified scoped authority; Database enforces typed access scopes and separates author attribution from ownership. Reconcile shared financial record visibility with approved Book ownership ADRs. |
| OVL-124 | Direct — retained | Ledger Core owns financial invariants; Accounting prepares recognised entries; Database atomically enforces persistence constraints, predecessor uniqueness and receipt. Restrict raw record mutation of protected financial families to validated posting contracts. Synthetic test fixtures are not proof of a production bypass. |
| OVL-125 | External — preserve owner | Database owns one backend selection contract for each deployment profile; Runtime and executables consume it. SQLite is device authority under ADR-007; explicitly classify legacy file support and migration. Do not assume instance-local locking protects separate processes. |
| OVL-126 | External — preserve owner | Database owns physical schema and migration execution; Data owns migration governance and verification; infrastructure supplies backup facilities. Preserve numbered migration history and require explicit recovery plan for destructive rollback. |
| OVL-127 | External — preserve owner | Database owns faithful streaming export/import; domains own record semantics; Data and Books own portability policy and verification. Establish a versioned record registry with complete coverage and authenticated manifests; do not rederive historical relationships. |
| OVL-128 | External — preserve owner | Identity owns token verification; Tenancy and Access Control own authorisation; Gateway owns transport enforcement and validated route manifest. Use explicit method/path exemption contracts and fail closed on invalid manifests; verify trusted identity header handling and parity across deployments. |
| OVL-129 | External — preserve owner | Wire owns transport representation only; Application routes to reconciled canonical calculation owners. Common owns exact value types; retain native and HTTP compatibility through explicit versioned adapters. Separate pure calculation errors from storage errors. |
| OVL-130 | External — preserve owner | Database returns authoritative persisted facts and receipts; Application/Wire may separately label request echoes but never use them as proof of storage or financial commitment. |
| OVL-131 | External — preserve owner | Database owns backend selection; Compose must use the approved PostgreSQL deployment contract, with legacy Neo4j only in explicitly isolated migration profiles. Align engine, worker and sync store identity. |
| OVL-132 | External — preserve owner | Infrastructure Security owns network policy requirements; Kubernetes renders least-privilege bidirectional flow rules for actual gateway, engine, sync, database, broker and telemetry dependencies. Do not substitute network trust for application authorisation. |
| OVL-133 | External — preserve owner | Monitoring owns telemetry discovery and operational health; deployment manifests supply actual targets and environment identity. Runtime and applications emit measured health, not fabricated Admin status. |
| OVL-134 | External — preserve owner | Monitoring owns versioned metric catalogue and dashboard provisioning; retain distinct dashboards only for distinct audiences, with canonical metric units and labels. |
| OVL-135 | External — preserve owner | Monitoring owns operational alert expressions; use measured usage divided by applicable capacity or resource limit; define missing or unlimited capacity explicitly. |
| OVL-136 | External — preserve owner | Docker owns reproducible image construction; Kubernetes and Compose consume approved immutable release identities; Infrastructure Security owns provenance and vulnerability policy. Preserve locked Cargo build. |
| OVL-137 | External — preserve owner | Runtime owns durable execution leases and fencing; Worker reports real progress and graceful drain; Kubernetes owns placement/restarts. Single replica is not proof of exactly-once effects. |
| OVL-138 | External — preserve owner | Applications expose distinct liveness/readiness and dependency state; Docker and deployment profiles bind probes to actual configured ports; Monitoring consumes truthful status. |
| OVL-139 | External — preserve owner | Infrastructure Security owns secret provisioning, rotation and deployment trust boundaries; Identity owns signing policy; Database owns connection configuration. Explicitly isolate development defaults from production; verify credential names and actual consumers. |
| OVL-140 | External — preserve owner | Platform Identity owns enrolment, proof verification and replay protection. Consolidate all MFA paths on genuine factor verification; retire legacy acceptance, invalidate untrusted historical factor evidence and provide secure re-enrolment. Security consumes verified factor evidence, not caller assertions. |
| OVL-141 | External — preserve owner | RBAC owns permission grants; Capabilities owns capability identifiers and availability, Identity authenticates and issues scoped claims. Security and Application enforce current policy with explicit revocation and offline freshness rules. |
| OVL-142 | External — preserve owner | Identity owns session lifecycle and evidence. Runtime and Database provide concurrency and atomic persistence; Gateway consumes session validity. Define rotation races, revocation, trusted time and response minimisation. |
| OVL-143 | External — preserve owner | RBAC owns immutable assignment identity and grant/revoke lifecycle; Tenancy supplies scope, Identity supplies actor, Security authorises elevation and Audit independently verifies history. Database enforces uniqueness and atomicity. |
| OVL-144 | External — preserve owner | ABAC owns typed predicates; Common Money and Units supply exact comparisons. Security combines outcomes, treating missing or invalid mandatory evidence as indeterminate rather than permission. |
| OVL-145 | Direct — retained | Identity owns protocol semantics, Common owns shared vetted primitives where appropriate; Infrastructure Security owns deployment key protection. Preserve protocol-specific encodings and independent verification; avoid unnecessary custom crypto. |
| OVL-146 | External — preserve owner | Identity owns versioned password and recovery policy; Security supplies assurance requirements, Runtime resource budgets, Infrastructure Security secret protection. Review applicable standards and support safe algorithm upgrades without truncation. |
| OVL-147 | External — preserve owner | Security owns final business enforcement outcome, ABAC predicates, RBAC grants, Identity verified authentication and Tenancy scope. Application binds decision and obligations to exact operation and policy version before mutation. |
| OVL-148 | External — preserve owner | Accounting owns IAS 36 recognition and CGU policy; Assets supplies carrying amounts; Valuation supplies evidenced fair value less disposal costs and value in use; Group Accounting owns consolidation-specific goodwill allocation. |
| OVL-149 | External — preserve owner | Accounting owns framework-specific classification; Contracts and Investment supply instrument terms and actual business model evidence; IFRS calculation implements versioned tests. |
| OVL-150 | External — preserve owner | Risk owns evidenced credit models; Accounting owns applicable impairment methodology and stage determination; IFRS calculation consumes versioned scenarios, exposure and discount inputs. |
| OVL-151 | External — preserve owner | Valuation owns measurement methods, Market Data observations, Financial Math effective-interest schedules, Accounting classification and recognition; Investment supplies holdings. |
| OVL-152 | External — preserve owner | Liabilities owns obligation facts; Contracts supplies contractual evidence; Risk supplies uncertainty; Accounting owns IAS 37 recognition and measurement; Taxation owns uncertain tax facts under applicable tax rules. |
| OVL-153 | External — preserve owner | Accounting owns recognition; Contracts owns enforceable agreements; Sales and Projects supply fulfilment evidence; Invoicing bills; Receivables owns collection obligations; IFRS calculation performs framework-specific allocation. |
| OVL-154 | External — preserve owner | Taxation determines statutory tax and tax bases; Accounting owns current/deferred recognition and opening-to-closing reconciliation; Tax Reporting consumes canonical results; Jurisdiction and Standards supply effective rules. |
| OVL-155 | External — preserve owner | Extend existing classifier and approved dependency rules before introducing Runtime and specialist Common packages. Specify acyclic shared vocabulary dependencies; do not allow arbitrary Common coupling. |
| OVL-156 | Direct — retained | Preserve the documented read-side exception, subject to ADR review; Ledger Core stays store-free. Do not broaden the exception to financial posting or other kernel packages. |
| OVL-157 | External — preserve owner | Extend existing graph checker with complete resolved Cargo metadata verification, including aliases, workspace inheritance, target conditions, features and build dependencies. Preserve offline bootstrap scanner and compare results when metadata is available. |
| OVL-158 | External — preserve owner | Retain store purity and distinguish persistence adapters from wire/gateway composition. Specify allowed package-level interfaces and financial mutation ownership; family permissions alone do not confer authority. |
| OVL-159 | External — preserve owner | Keep discovered ownership as evidence, compare against approved capability and operation authority register; mixed prefixes must have operation-level owners, not majority-derived normative ownership. |
| OVL-160 | External — preserve owner | Expand existing reachability tooling to distinguish public exports, route registration, authenticated invocation and committed effects. Do not infer current reachability from historical comments. |
| OVL-161 | External — preserve owner | Preserve membership checks; separately track design-only, implemented, wired and verified maturity. Register new packages only during authorised implementation. |
| OVL-162 | External — preserve owner | Extend existing CI rather than duplicate it; enforce locked dependency resolution, explicit test execution evidence, backend conformance and architecture gates. |
| OVL-163 | External — preserve owner | Application owns stable operation identity; Accounting defines recognition intent; Database enforces durable uniqueness and returns the original receipt on identical retry. Remove module allowlist as the authority; distinguish conflicting payloads from identical retries. |
| OVL-164 | Direct — retained | Keep low-level storage tests, but restrict production journal writes to a validated commit contract carrying Ledger Core evidence and authoritative scope. Generic record CRUD must not be an alternative financial writer. |
| OVL-165 | Direct — retained | Preserve atomic predecessor compare-and-append; Application retries only after rereading and revalidating state, Runtime bounds retry work, Database serialises commitment within Book scope. |
| OVL-166 | External — preserve owner | Accounting owns period policy; Database must atomically check period version with append; Application enforces authorised close/reopen and dependency completion. |
| OVL-167 | External — preserve owner | Application defines operation transaction boundary; Database atomically persists journal, required business state, operation receipt and durable event intent, or uses explicit recoverable workflow for external effects. |
| OVL-168 | Direct — retained | Preserve these regression tests; reconcile generic numeric ingress with journal-specific parsing. Independent suite must verify all mandatory backend and transport paths, not only MemoryGraph. |
| OVL-169 | External — preserve owner | Database owns durable commit and recovery configuration; Runtime owns restart orchestration; Application resolves uncertain outcomes by operation receipt. Audit verifies recovered chain and business state. |
| OVL-170 | External — preserve owner | Extend OVL-108: extract reusable governed transport assembly into an appropriate shared library; Runtime owns execution, Application owns use cases, app roots select profiles. Preserve existing route compatibility. |
| OVL-171 | External — preserve owner | Common supplies exact typed values and identifiers; ABAC owns comparison semantics, RBAC role grants. Introduce only necessary lower-level dependencies; do not duplicate Money or import Accounting. |
| OVL-172 | External — preserve owner | Move authoritative Book and membership contracts to Books/Tenancy, preserving NPO-specific governance and Offline Sync replication. Use Application for cross-domain operations. |
| OVL-173 | External — preserve owner | Extend OVL-115/129/158: canonical Application use-case dispatch; Wire handles transport encoding. Pure calculations may remain exposed through explicitly governed stateless contracts. Update dependency rules before introducing any new edge. |
| OVL-174 | Direct — retained | Extend OVL-157/161: xtask must reconcile actual package inventory, normal/build/dev/target/optional edges and aliases with Cargo metadata and locked resolution. Maintain independent suite dependencies without treating dev-only edges as runtime violations. |
| OVL-175 | External — preserve owner | Consolidate valid requirements into IDENTITY-DESIGN.md after approval; retain historical provenance and mark the other document superseded or archive it under approved governance. Do not delete either now. |
| OVL-176 | External — preserve owner | Retain verified PLATFORM-IDENTITY-DESIGN.md as canonical unless an approved rename is required; update internal target and references. |
| OVL-177 | External — preserve owner | Clarify Accounting consumes verified evidence; Platform Identity authenticates, access-control evaluates permissions, domain Security evaluates final policy and obligations, Application enforces; shared cryptographic primitives remain separately governed. |
| OVL-178 | Direct — retained | Ledger Services may expose ledger-facing lifecycle views and validation; Accounting owns financial recognition and correction policy, Workflow owns approval processes, Application coordinates, Database commits. |
| OVL-179 | Direct — retained | Separate historical evidence, pinned current baseline, proposed target and verified readiness; explicitly track unavailable local contracts without assuming implementation or absence. Remove conversational process residue in approved rewrites. |
| OVL-180 | External — preserve owner | RBAC and ABAC resolve permission evidence; Security composes protective obligations with authoritative identity and tenancy evidence; Application enforces before commitment. Incomplete policy enumeration or unavailable mandatory evidence must not grant access. Refines OVL-094/147. |
| OVL-181 | External — preserve owner | Preserve the stated reuse requirement; obtain actual contract and source before defining integration APIs. Do not infer absence locally or invent interfaces. Security owns protective policy; Application composes it. |
| OVL-182 | External — preserve owner | Tenancy owns association and membership authority; Books owns lifecycle; RBAC owns grants; Offline Sync transports authorised changes and preserves compatibility during migration. Preserve no-detachment rule subject to ADR verification. Refines OVL-095/102/172. |
| OVL-183 | External — preserve owner | Books owns portable container manifest and lifecycle; Data owns retention and backup governance; Database owns physical snapshot and restoration; Security owns protection policy and Identity owns authenticated device evidence; Offline Sync transfers authorised encrypted material. No duplicate snapshot engine. |
| OVL-184 | Direct — retained | Common owns exact representation; Accounting owns recognition and rounding policy; Ledger Core validates exact invariants; Wire owns serialization contract; Database preserves exact values. Separate internal precision from current journal boundary. No silent coercion or rounding. MONEY.md is governing contract, not an automatically authorised rewrite. Refines OVL-082/122/168. |
| OVL-185 | External — preserve owner | Refresh evidence without claiming implementation; Books owns type applicability, Capabilities owns catalogue, Monetization owns entitlement, Access Control owns permission and Security owns protective conditions. Verify ADR-014 before normative rewrite. |
| OVL-186 | Direct — retained | Preserve ADR-002 as normative; Accounting prepares authorised intent, Core validates, Database atomically enforces validated commitment, Application coordinates operation receipt. No independent balance or posting rules. Refines OVL-083/086/164. |
| OVL-187 | External — preserve owner | Accounting owns applicability, recognition, measurement basis and evidence; delegate numerical algorithms to Common valuation/financial math or appropriate calculation library; standards registry supplies versioned references. |
| OVL-188 | Direct — retained | Accounting owns account lifecycle and classification; Ledger Services resolves and reads accounts through canonical contracts, Core validates structural invariants. Database enforces identity and uniqueness. Refines OVL-091. |
| OVL-189 | External — preserve owner | Preserve ADR-010; Books owns lifecycle, Tenancy association and access; Offline Sync replicates authoritative state without granting rights; gateway and direct API reuse same rule. Refines OVL-095/182; actual detachment reachability not verified. |
| OVL-190 | External — preserve owner | Tenancy defines logical scope; Database enforces scoped persistence; Application and gateway bind verified scope; infrastructure deployment provides physical separation where required. Do not claim existing storage-layer tenant isolation or invent a competing membership engine. |
| OVL-191 | Direct — retained | Retain existing ACCOUNTING-DESIGN.md as canonical; no second normative design. Accounting owns statement semantics, Reporting renders canonical snapshot, Database supplies consistent revision, Application publishes committed receipt. Period closure not prerequisite. |
| OVL-192 | Direct — retained | Preserve the scoped exception; distinguish verification findings from journal mutations. No new read port merely for layering; evaluate with data-layer split. |
| OVL-193 | Direct — retained | Books and Accounting own versioned configuration; Ledger Core retains immutable financial invariants; xtask guards business vocabulary. |
| OVL-194 | External — preserve owner | Remove conflicting proposed requirements after document verification; distinguish operational security/health alarms from prohibited financial measure nudges; no exception without approved ADR. |
| OVL-195 | Direct — retained | Accounting owns account eligibility and classification; Ledger Services resolves purposes; Database atomically commits eligible provisional account and journal; Ledger Core validates posting. |
| OVL-196 | External — preserve owner | Accounting and Books coordinate opening chart; missing control account yields explicit policy refusal; Ledger Services resolves configured account. |
| OVL-197 | External — preserve owner | Accounting owns purpose catalogue and chart; Ledger Services provides shared resolution; Database enforces uniqueness; xtask guards new name-based lookups. Reconcile OVL-081 and OVL-091 without inventing business-specific roles. |
| OVL-198 | External — preserve owner | Database owns semantic operations and capability declaration; Runtime selects supported profiles; infrastructure configures deployment. Preserve the migration tool and do not promise multi-store routing as implemented. Extends OVL-125/131. |
| OVL-199 | External — preserve owner | Database owns schema steps; Data and infrastructure govern recovery. Distinguish reversible schema tests from permission to erase production financial history. Extends OVL-126. |
| OVL-200 | External — preserve owner | Preserve Banking rate authority under current ADR; Common Market Data supplies observations, Currency supplies exact primitives, Accounting selects policy and recognises differences. Any relocation requires an approved ADR amendment. Extends OVL-052/065/066. |
| OVL-201 | External — preserve owner | Accounting owns recognised financial views and pending status; Application orchestrates fact-to-posting; Reporting renders consistent revisions. Runtime executes due work without requiring a user to start it. Extends OVL-118/191. |
| OVL-202 | External — preserve owner | Automation owns rules; Application automation-hands binds approved actions; Runtime and worker execute durable claims; Accounting owns financial policy; Books coordinates initialisation. Verify exact default activation policy before rewrite. Extends OVL-111/117/118/119. |
| OVL-203 | External — preserve owner | Accounting owns canonical financial measure evaluation; Books owns configuration lifecycle; Reporting and Analytics consume results; Intelligence cannot substitute guessed values or prohibited threshold nudges. Any vocabulary extension requires decision reconciliation. |
| OVL-204 | External — preserve owner | Preserve exact monetary contracts; replace obsolete Python-oracle requirements with independently specified Rust verification vectors and supported client contract tests. Record dependency unsafe-code review separately from crate-root prohibition. |
| OVL-205 | External — preserve owner | Retain canonical Common types; add modules or independently justified packages only with an approved dependency direction and migration. Preserve one business domain per crate. |
| OVL-206 | External — preserve owner | Runtime and infrastructure define deployment profiles, not one service per domain. Keep generated route catalogue authoritative; capability metadata must reference it without duplicating routes. |
| OVL-207 | External — preserve owner | Root contracts/ owns published schemas; Application owns operation identity, adapters own transport mapping. Replace capped financial reads with complete cursor-backed queries; preserve old clients via versioned migration without weakening mandatory security. |
| OVL-208 | External — preserve owner | Payments records external financial facts and till operations; Accounting recognises effects; do not expand into custody or execution. Preserve the accepted scope unless formally revised. |
| OVL-209 | External — preserve owner | Keep internal integration contracts and identity infrastructure distinct from deferred public developer products. Do not interpret a proposed directory as authorisation to implement deferred features. |
| OVL-210 | External — preserve owner | Normalise master keys to calculations/ without renaming repository paths; merge duplicate index rows, preserve all finding IDs, verify actual design filenames before rewriting. |
| OVL-211 | Direct — retained | Accounting derives canonical lifecycle state from typed command; Ledger Core validates commitment state; Database refuses invalid transitions. |
| OVL-212 | Direct — retained | Ledger Core owns versioned canonical commitment schema; Accounting supplies typed financial facts; distinguish mutable annotations from committed facts and preserve historical verification. |
| OVL-213 | Direct — retained | Isolate versioned historical verifier from exact posting and reporting; classify malformed historical evidence explicitly; no silent repair or new legacy commitments. |
| OVL-214 | Direct — retained | Accounting defines account and period policy; Database checks versioned preconditions atomically with journal commitment; Application handles conflicts and retries. |
| OVL-215 | Direct — retained | Application defines operation identity; Accounting uses same typed posting validation for all entry doors; Database binds receipt to committed operation and result. |
| OVL-216 | External — preserve owner | Database provides scoped indexed lookup by immutable draft ID; Accounting uses it for promotion/edit/delete; Application distinguishes absence from failure. |
| OVL-217 | External — preserve owner | Accounting defines draft revision and lifecycle; Database atomically compares revision, consumes draft and commits posting/receipt; Application recovers original outcome. |
| OVL-218 | External — preserve owner | Database exposes typed absence, unavailable, forbidden and corruption outcomes; Accounting falls back only on confirmed absence; Application maps errors consistently. |
| OVL-219 | Direct — retained | Ledger Core owns mirror validation and immutable commitment semantics; Accounting supplies original and correction intent; Database enforces unique reversal and prohibits deletion of committed rows regardless of display status. |
| OVL-220 | Direct — retained | Database unifies atomic commitment invariants across all seven receipt variants and ordinary posting; Accounting supplies typed business effects; Application owns replay and recovery. |
| OVL-221 | Direct — retained | Preserve Database coordination and Ledger Core preconditions; Accounting supplies period policy; Runtime handles bounded conflict retry without duplicate effects. |
| OVL-222 | Direct — retained | Preserve atomic reversal uniqueness in Database; Ledger Core owns exact mirror semantics, Accounting correction intent. |
| OVL-223 | Direct — retained | Database must expose a single validated commitment boundary; generic CRUD cannot substitute for it. Application and Accounting use typed intent; Ledger Core defines invariants. |
| OVL-224 | External — preserve owner | Database owns snapshot consumption and receipt atomicity; Application owns replay; Accounting owns lifecycle. Refines OVL-217 and OVL-220 rather than claiming absent mechanisms. |
| OVL-225 | Direct — retained | Database enforces immutable ownership and committed journal protection at every reachable mutation boundary; Tenancy provides authoritative scope and Application supplies authorised commands. |
| OVL-226 | Direct — retained | Database must select protected write semantics by authoritative record kind and typed operation, never optional payload fields. Ledger Core validates commitment; Application supplies authorised operation. Refines OVL-223. |
| OVL-227 | Direct — retained | Preserve existing Core authority; Database owns scoped original retrieval and atomic uniqueness, Accounting correction policy. Refines OVL-222; no competing reversal algorithm. |
| OVL-228 | External — preserve owner | Common Calendar owns date parsing; Accounting determines effective period; Database requires validated period identity for every financial commit. Refines OVL-214 and OVL-221. |
| OVL-229 | Direct — retained | Database must enforce immutable identity/scope, protected financial record kinds and versioned conditional updates; Tenancy and Application provide verified authority. Refines OVL-225. |
| OVL-230 | External — preserve owner | Preserve existing transactional receipt architecture; Database owns durable atomic effect and receipt, Accounting recognition, Application replay. Refines OVL-220 and OVL-224. |
| OVL-231 | External — preserve owner | Database owns typed conflict categories; Runtime retry budgets and Application revalidation/replay. Preserve per-Book coordination; do not assume isolation level alone guarantees correctness. |
| OVL-232 | Direct — retained | Database must enforce account existence and stable identity at commit; Ledger Core defines financial invariants and Accounting owns chart policy. Refines OVL-214. |
| OVL-233 | External — preserve owner | Preserve coordinated close/append; Accounting owns period policy, Database atomic versioned close/reopen transition, Application and Security bind authorised actor and evidence. |
| OVL-234 | External — preserve owner | Use indexed complete period queries and validated Calendar dates; Accounting explicitly defines permitted early closure policy, Database enforces committed period state. Refines OVL-228. |
| OVL-235 | Direct — retained | Preserve atomic receipt effects; Accounting and Banking define cash register semantics, Ledger Core remains sole financial authority; Database maintains reconcilable projections, Ledger Services reads and verifies. |
| OVL-236 | Direct — retained | Preserve wrapper sanitisation and existing atomic receipt architecture. Narrow direct Graph mutation authority and protect journal kinds at all entry points; do not claim wrapper scope protection absent. Refines OVL-223/226/229/230. |
| OVL-237 | Direct — retained | Accounting owns opening recognition and correction policy; Database preserves transactional uniqueness and immutable provenance. Distinguish initial migration from later adjustments. |
| OVL-238 | External — preserve owner | Assets owns asset facts; Accounting owns recognition; Database owns atomic register transition and durable operation identity. Preserve existing checks; explicitly prevent re-posting an already linked register. |
| OVL-239 | Direct — retained | Accounting owns accrual lifecycle; Ledger Core validates reversal; Database atomically binds the original accrual and reversal with explicit allowed-state preconditions. |
| OVL-240 | External — preserve owner | Accounting owns schedule and release eligibility; Database applies validated transition atomically with journal and receipt. Preserve shared implementation until ownership migration is verified. |
| OVL-241 | External — preserve owner | Accounting owns repair eligibility; Database owns atomic evidence recheck and register-only restoration; Audit independently verifies original journal and repair provenance. Replace reference-prefix inference with explicit links when compatible migration approved. |
| OVL-242 | Direct — retained | Accounting owns recognition and receipt policy; Ledger Core owns universal movement invariants; Database consumes validated policy evidence and rechecks persisted preconditions without a domain dependency. Application orchestrates. Preserve existing checks until equivalent contracts are proven. |
| OVL-243 | External — preserve owner | Accounting owns schedule, allocation, release timing and history semantics; Common Calendar owns dates; Database atomically applies validated transition and enforces unique release identity. Do not infer that month-end-only policy supports all reporting requirements. |
| OVL-244 | External — preserve owner | Accounting owns repair eligibility and explicit evidence identity; Database owns atomic snapshot checks and register-only persistence; Audit verifies provenance. Legacy description recognition is migration evidence, not a universal business identity. Preserve conservative refusal for ambiguous history. |
| OVL-245 | Direct — retained | Banking owns cash account facts and projection; Accounting owns posting mapping; Database enforces atomic projection update and validated mapping; Ledger Core remains journal authority. Preserve exact arithmetic and distinguish wire boundary from internal precision. |
| OVL-246 | Direct — retained | Database owns mandatory semantic capability contract; unsupported production backends refuse financial writes and draft promotion rather than silently degrade. Keep legacy/test compatibility isolated; Runtime selects approved profile; Application enforces capability and operation identity. |
| OVL-247 | Direct — retained | Preserve Database transactional tip check; Ledger Core owns chain verification, Audit independently verifies full history and checkpoints. Define recovery quarantine and distinguish empty Book from damaged history. |
| OVL-248 | Direct — retained | Preserve delegation and stable routes; Application owns shared authorised operation envelope, Accounting owns recognition, Ledger Core invariants, Database commitment. |
| OVL-249 | Direct — retained | Offline Sync owns encrypted replication and transport acknowledgements; Application owns authorised financial command replay; Accounting and Ledger Core validate before Database commitment. Do not equate sync acknowledgement with posting. |
| OVL-250 | External — preserve owner | Assets supplies register facts and calculations; Application orchestrates Accounting posting and requires durable receipt before declaring financial completion. Preserve independent per-asset progress. |
| OVL-251 | External — preserve owner | Automation owns run and per-item state; Application resolves durable operation identity and typed outcomes; Runtime resumes outstanding work; Database preserves receipts. |
| OVL-252 | External — preserve owner | Assets provides complete paginated eligible snapshot; Application refuses malformed responses and tracks coverage; Automation reports incomplete runs explicitly. |
| OVL-253 | Direct — retained | Assets owns asset facts; Accounting recognises charges; Application coordinates register and journal; Database atomically commits or supports explicit recoverable pending state. |
| OVL-254 | External — preserve owner | Database indexed asset-period uniqueness and scoped cursor queries; Assets enumerates complete eligible population; automation checkpoints each operation. |
| OVL-255 | External — preserve owner | Assets separates physical disposal from depreciation exhaustion; Accounting owns recognition policy; Common exact Money comparisons; no silent invalid rate fallback. |
| OVL-256 | External — preserve owner | Offline Sync binds immutable envelope digest and claim to scoped operation ID; Database enforces durable uniqueness; Application distinguishes transport acceptance from financial commitment. |
| OVL-257 | External — preserve owner | Tenancy owns membership authority; Offline Sync checks it before every Book read including empty requests; Application enforces trusted scope. |
| OVL-258 | External — preserve owner | Offline Sync defines versioned deterministic metadata merge for nonfinancial data; Identity/Security own protected key evidence; Database conditional update; financial records never LWW. |
| OVL-259 | Direct — retained | Books owns deletion lifecycle; Tenancy authorises; Database atomic exclusion of concurrent posting and deletion; Audit retention and evidence policy preserved; Sync removes only eligible replication data. |
| OVL-260 | External — preserve owner | Offline Sync owns batch semantics; Database provides a single atomic commit or an explicitly journalled recoverable protocol; Application distinguishes replication from financial commitment. |
| OVL-261 | External — preserve owner | Database owns atomic per-Book sequence allocation and uniqueness; Offline Sync owns cursor semantics and device acknowledgement; Runtime coordinates bounded retries. |
| OVL-262 | External — preserve owner | Offline Sync owns conflict decisions; Database validates expected versions and commits entries and version changes together. |
| OVL-263 | External — preserve owner | Offline Sync replaces running picture with keyed latest state; preserve deterministic input ordering and explicit conflicts. |
| OVL-264 | Direct — retained | Offline Sync owns authenticated envelope and conflict policy; Security verifies declaration provenance; Application and Ledger Core validate financial effects at authorised plaintext execution boundary. Do not require server decryption of private Books. |
| OVL-265 | External — preserve owner | Common supplies strict integer/version primitives as appropriate; Offline Sync owns protocol representation and Database exact storage; checked overflow and malformed input refusal. |
| OVL-266 | External — preserve owner | Offline Sync owns versioned conflict policy; Books and Security define protected settings; financial drafts require explicit revision semantics; no last-write-wins for financial commitments or security policy. |
| OVL-267 | External — preserve owner | Tenancy and Access Control establish authoritative scope; Application supplies operation-bound evidence; Database requires verified scope for protected records, with narrowly defined bootstrap and internal capabilities. Preserve Book ownership separate from authorship. |
| OVL-268 | External — preserve owner | Tenancy owns membership discovery; Database exposes purpose-limited cross-Book query capability; Application authorises subject and purpose, Audit records privileged discovery. |
| OVL-269 | External — preserve owner | Database owns immutable record identity and protected-kind field constraints; Offline Sync owns permitted semantic transitions. Reject identity changes at every write door. |
| OVL-270 | External — preserve owner | Application declares operation scope; API and Gateway apply exact method/route policies derived from the same contract; Tenancy retains allows as canonical membership authority. |
| OVL-271 | External — preserve owner | Identity establishes actor evidence; Application requires declared operation scope; API/Gateway/Runtime enforce trusted ingress and local actor binding, not arbitrary client headers. |
| OVL-272 | External — preserve owner | Tenancy owns existence and membership decision; Books lifecycle bootstrap uses explicit operation capability; Application rejects missing Book for ordinary financial mutations, preserving legitimate creation. |
| OVL-273 | External — preserve owner | Database must enforce immutable identity and scope at every native mutation door; Tenancy supplies verified scope and Application restricts mutation capability. |
| OVL-274 | External — preserve owner | Database owns atomic compare-and-update; Offline Sync owns expected-version protocol; Application handles typed conflicts. |
| OVL-275 | Direct — retained | Database owns unambiguous edge endpoint identity and referential integrity; Ledger Core defines immutable financial relationships; Ledger Services reads verified relationships. |
| OVL-276 | External — preserve owner | Database owns indexed seek and bounded streaming; Offline Sync consumes resumable pages; Application distinguishes complete processing from partial results. |
| OVL-277 | External — preserve owner | Database owns canonical identity and stable cursor semantics; Ledger Services consumes complete verified read windows. |
| OVL-278 | Direct — retained | Accounting owns account numbering policy; Database enforces scoped uniqueness and refuses ambiguous account resolution; Ledger Core validates authoritative account references. |
| OVL-279 | Direct — retained | Database owns durable constraints and atomic commitment; Ledger Core defines predecessor and reversal invariants; Accounting defines applicable reference policy. Preserve legitimate reference reuse and migrate existing conflicts without rewriting history. |
| OVL-280 | External — preserve owner | Accounting owns chart identity policy; Database enforces unique canonical account identity and rejects ambiguous historical records; Audit verifies migration. |
| OVL-281 | Direct — retained | Database owns typed scoped endpoints and referential integrity; Ledger Core owns financial relationship invariants. Choose global identity or composite endpoint identity through approved design. |
| OVL-282 | External — preserve owner | Database enforces kind-specific scope and canonical identity consistency; preserve valid global records; Security supplies verified scope, not a second identity store. |
| OVL-283 | External — preserve owner | Database migration machinery must atomically update schema and version in both directions; Runtime coordinates maintenance; Audit preserves recovery evidence. Append migration steps, do not edit shipped history. |
| OVL-284 | External — preserve owner | Database owns bounded active connection acquisition and typed timeout; Runtime owns admission/deadline and blocking execution budgets. No duplicate pools. |
| OVL-285 | External — preserve owner | Database owns stable ordering with unique tie-breaker or transactional sequence; Offline Sync owns protocol sequence; Runtime/Common supply clock evidence without treating wall time as causality. |
| OVL-286 | External — preserve owner | Infrastructure Security owns deployment transport requirements; Database implements verified secure connection profiles; explicit approved local exception only, no silent downgrade. |
| OVL-287 | External — preserve owner | Offline Sync owns sequence semantics; Database supplies typed durable sequence retrieval; Runtime handles transient failures. |
| OVL-288 | External — preserve owner | Books owns lifecycle, Tenancy initial ownership, Identity/Security key policy, Application orchestrates, Database commits bootstrap atomically or uses recoverable intent. |
| OVL-289 | External — preserve owner | Tenancy owns owner transitions and ADR-010 last-owner rule; Security and Application enforce authorised transition; Offline Sync replicates it, Database compares membership revision. |
| OVL-290 | External — preserve owner | Tenancy owns invitation state; Identity/Security own recipient-bound key evidence; Application coordinates activation and Database atomic transition; Offline Sync delivers encrypted material. |
| OVL-291 | External — preserve owner | Identity owns device credential evidence; Tenancy membership; Security enrolment policy; Offline Sync replication cursor; Database and Application coordinate durable registration. |
| OVL-292 | External — preserve owner | Tenancy owns revocation and last-owner policy; Security invalidates access evidence; Database commits transition and audit intent; Offline Sync handles revocation propagation. |
| OVL-293 | External — preserve owner | Offline Sync owns cursor semantics; Database indexed seek; Runtime configurable resource budgets; Application validates request contract. Preserve compatible defaults under ADR-004. |
| OVL-294 | External — preserve owner | Platform Identity verifies credentials; Application accepts authenticated actor context; API translates trusted ingress evidence, never raw client assertions. Preserve missing-header refusals. |
| OVL-295 | External — preserve owner | Tenancy owns target membership policy; Application enforces operation-specific invitation/bootstrap exceptions; API resolves target before enforcement. |
| OVL-296 | External — preserve owner | API pagination owns cursor validation and binding to actor, Book, query and snapshot; Database performs indexed seek. Preserve published pagination contract. |
| OVL-297 | External — preserve owner | API maps typed errors to stable public envelope; Runtime and Security govern redacted protected diagnostics and correlation IDs. |
| OVL-298 | External — preserve owner | Runtime owns explicit deployment profile and readiness; Database exposes capabilities; API composition refuses unsupported financial writes. Preserve legacy read/migration access. |
| OVL-299 | External — preserve owner | Database owns complete snapshot export/import and manifest verification; Runtime coordinates resumable migration; Audit verifies counts and commitments. |
| OVL-300 | External — preserve owner | Database owns durable migration state and verified restoration; Runtime gates readiness and recovery; API exposes explicit migration status. Never declare an unverified destination authoritative. |

### Qualification and unresolved evidence

All 300 master identifiers have a disposition; 62 directly name the kernel and retain full finding text. This is coverage of the register, not proof that all requirements are implemented or all indirect dependencies have been audited. Preserve the existing six-decimal interchange contract until approved amendment; internal Money remains arbitrary precision. Complete original requirement-level comparison, caller reachability, cross-document consistency, roadmap and approval checks remain required. No implementation changes or tests were performed.


### Master-only controlling implementation crosswalk

This crosswalk consolidates the 62 directly applicable findings into seven shared contracts, not seven new modules. It is subordinate to approved ADRs and MONEY.md; where older illustrative file lists differ, reuse the canonical owner and existing interface. The master register is the reconciliation evidence, not an approved amendment or proof of implementation.

Master SHA-256: `f5490ca8a24eb14ffa7af5bccd0a9bc9a96daeae4817cd0751ffe7182195a6c7`. Evidence baseline: `ed207525a2c1f32eebb9f021ac54d264f00c1562`. No repository rescan.

#### Exact money and shared primitives

Findings: OVL-082, OVL-088, OVL-145, OVL-168, OVL-184. Governing sections: 14, 21, 22, 59, 64.

Common supplies exact Money and reviewed primitive operations; Core supplies financial predicates and commitment schema. Wire retains the six-decimal journal boundary until approved amendment. Reject excess nonzero precision, never silently round. Legacy decoding cannot issue new commitments.

Future acceptance (from the master register; not executed):

- **OVL-082:** No float or arbitrary precision cap in authoritative validation.
- **OVL-088:** One production primitive policy; independent verification permitted.
- **OVL-145:** Strict protocol parsing, known-answer vectors, malformed input rejection, secure entropy failures and versioned compatibility tested; no claim that existing JWT signature verification is broken without inspection.
- **OVL-168:** Execute exact arithmetic, wire round-trip, tamper, reversal and backend parity tests with recorded evidence; no silent skips.
- **OVL-184:** Test huge amounts, excess scale refusal, trailing zeros, allocation, exact round trips and authoritative ratio use; reconcile legacy parity without preserving known monetary loss.

#### Business facts, analytics and read authority

Findings: OVL-021, OVL-040, OVL-056, OVL-083, OVL-084, OVL-085, OVL-086, OVL-178, OVL-188, OVL-191, OVL-192, OVL-193. Governing sections: 3, 17, 19, 29, 71–82.

Accounting owns recognition and account lifecycle; Receivables owns operational writeoff; Common owns occurrence representation; Events delivers; Ledger Services reads and reconciles; Audit assures. Core owns only universal financial invariants. Ageing uses one exclusive bucket rule outside Core. No tolerance or analytical score can override exact balance.

Future acceptance (from the master register; not executed):

- **OVL-021:** Typed evidence provenance and independent verification; verify persistence overlap.
- **OVL-040:** Operation identity not debtor/day; verified writeoff and recovery commitment.
- **OVL-056:** Separate event occurrence, delivery and financial commitment.
- **OVL-083:** Balanced statements including period profit; all writers enforce invariants and idempotency.
- **OVL-084:** No defective analytical validator used for commitment; correct metrics.
- **OVL-085:** No overlapping buckets; reconcile total overdue amounts.
- **OVL-086:** Exact financial integrity; provenance and snapshot evidence.
- **OVL-178:** Each transition has one authority and durable evidence; no generic state transition can bypass posting invariants.
- **OVL-188:** No competing chart mutation; resolve account identity and classification at the committed revision.
- **OVL-191:** Report arbitrary as-of dates from one committed revision; pending operations excluded or explicitly labelled; no duplicate normative design.
- **OVL-192:** Gate permits only the documented exception; no posting authority or independent balance comparison in Ledger Services.
- **OVL-193:** Rename accounts, change currency and fiscal calendar without changing engine code or weakening invariants.

#### Single durable writer and operation identity

Findings: OVL-110, OVL-121, OVL-124, OVL-156, OVL-164, OVL-165, OVL-186, OVL-195, OVL-211, OVL-214, OVL-215, OVL-220, OVL-221, OVL-223, OVL-225, OVL-226, OVL-229, OVL-232, OVL-236, OVL-246, OVL-248, OVL-275, OVL-278, OVL-279, OVL-281. Governing sections: 12, 13, 24, 25, 74–77, 83.

Application coordinates typed operation identity; Accounting prepares facts; Core validates exact effects and expected state; Database atomically enforces scope, kind, account identity, predecessor, uniqueness, and receipt. Every ordinary and specialised writer uses this boundary. Generic CRUD cannot substitute; test seams remain isolated. Retry after uncertain outcome resolves durable receipt first; conflicts require fresh context. Ledger Services storage exception remains read/verification-finding only.

Future acceptance (from the master register; not executed):

- **OVL-110:** Retries through different transports do not duplicate financial commitments; crash after commit before response recovers receipt; changed semantic input conflicts; verify all financial writer paths and claim atomicity.
- **OVL-121:** Both designs agree on package boundaries, commitment evidence and migration sequence; proposed modules distinguished from implemented modules.
- **OVL-124:** Prove every reachable financial writer validates exact balanced lines, authorised accounts and canonical hash before commit; concurrent append and failure injection demonstrate no partial writes or forks.
- **OVL-156:** Exact exception is documented and tested; stale exceptions fail; Core has no storage dependency.
- **OVL-164:** Enumerate all mutation call sites; negative tests reject unvalidated append, update, delete and import paths across backends.
- **OVL-165:** Run on SQLite and PostgreSQL with separate connections, many writers, process restart and independent Books; prove no forks or lost acknowledged writes.
- **OVL-186:** Prove all writer paths invoke canonical validation; reject unchained, unbalanced or duplicate reversal commits across supported backends.
- **OVL-195:** Concurrent account creation avoids duplicates; failed posting leaves no provisional account; reclassification is a transfer entry.
- **OVL-211:** Test arbitrary status, receipt path, draft promotion and reversal; only valid posted commitments enter journal.
- **OVL-214:** Race account changes and period close against posting; no stale-policy commitment; retry revalidates.
- **OVL-215:** Trace all callers; compare draft, direct, reversal and receipt paths; verify atomic receipt, replay and changed-payload refusal.
- **OVL-220:** Compare all receipt doors for chain, period, account, reversal and uniqueness enforcement; inject crash and retry.
- **OVL-221:** Concurrent close versus append, separate connections, independent Books and stale predecessor tests; verify all period mutations share coordination.
- **OVL-223:** Trace all public and trait doors, verify missing predecessor and generic journal mutation refusal; preserve legitimate draft and migration operations.
- **OVL-225:** Attempt forbidden scope changes and journal mutations through all public doors; verify typed refusal and unchanged records.
- **OVL-226:** Missing or malformed predecessor, generic creation and unsupported status must refuse without mutation; preserve genesis and migration semantics.
- **OVL-229:** Direct and wrapped mutation tests reject ownership changes, journal edits/deletes and stale updates; verify cross-Book isolation.
- **OVL-232:** Concurrent account deletion or change cannot produce an orphan posting; exact line/account relationship parity.
- **OVL-236:** Negative tests for generic journal writes/deletes and direct scope changes; all seven receipts rollback and replay consistently.
- **OVL-246:** Unsupported backend refuses before mutation; test doubles cannot masquerade as production; conformance proves atomic draft consumption, uniqueness and receipt parity.
- **OVL-248:** HTTP and local execution produce equivalent receipts and refuse unauthorised operations; verify middleware and route coverage.
- **OVL-275:** Test same-ID records across kinds and Books; deletion and traversal must never affect unrelated edges. Preserve transactional deletion for eligible records only.
- **OVL-278:** Prove unique account number per Book or explicit versioned mapping; ambiguous or absent account must refuse posting atomically.
- **OVL-279:** Concurrent and alternative writer tests prove one successor and one permitted reversal; operation identity uniqueness is scoped and policy-aware.
- **OVL-281:** Orphan and cross-scope edges refused; deletion cannot remove unrelated edges; migration detects ambiguity.

#### Commitment, correction and recovery

Findings: OVL-089, OVL-090, OVL-212, OVL-213, OVL-219, OVL-222, OVL-227, OVL-237, OVL-239, OVL-247. Governing sections: 20–22, 30, 60, 61, 83.

Core defines canonical committed fields and exact reversal multiplicity; Database enforces unique reversal and immutable history. Historical encodings remain read-only verifiable; distinguish annotations from committed facts. Accounting owns opening and accrual policy. Tip validation is not full history assurance; Audit uses independently trusted checkpoints. No silent repair or destructive correction.

Future acceptance (from the master register; not executed):

- **OVL-089:** Authenticated checkpoints, versioned encoding and recovery evidence.
- **OVL-090:** Repeated accounts handled; concurrent duplicate reversal rejected.
- **OVL-212:** Golden vectors across backends; mutation tests for committed fields; explicit annotation integrity policy; old hashes remain verifiable.
- **OVL-213:** Verify historical fixtures, malformed amounts and precision loss; report legacy assurance limits without changing stored history.
- **OVL-219:** Verify exact mirror, duplicate-line multiplicity, concurrent reversal, invalid status and generic deletion refusal.
- **OVL-222:** Inspect shared helper; test mismatched mirrors, duplicate reversals across connections and rollback.
- **OVL-227:** Concurrent reversals, repeated accounts, large exact amounts, wrong Book and mismatched lines; exactly one committed correction.
- **OVL-237:** Concurrent opening attempts yield one effect; retry returns original receipt; corrections use authorised journal entries.
- **OVL-239:** Repeated reversal and competing changes cannot replace the original reversal linkage; original entry remains immutable.
- **OVL-247:** Detect disconnected or damaged history independently of tip count; no silent repair or genesis reset; preserve valid chain extension.

#### Specialised effects and projections

Findings: OVL-235, OVL-242, OVL-245, OVL-253. Governing sections: 74, 78, 81, 83.

Accounting owns receipt and recognition policy; Banking owns cash facts; Assets owns asset facts. Core validates universal effects; Database atomically binds register/projection and journal, or exposes explicitly recoverable pending outcome where authorised. Existing specialised checks remain until equivalent contracts are demonstrated.

Future acceptance (from the master register; not executed):

- **OVL-235:** Exact cash-to-journal reconciliation, concurrent updates, rollback and rebuild from authoritative history.
- **OVL-242:** Reject inconsistent accounts, amounts, references and source evidence on both backends; demonstrate no weaker alternative writer.
- **OVL-245:** Expense and prepayment mapping parity, exact balances and independent journal reconciliation; invalid amount and stale projection refuse.
- **OVL-253:** Inject failure between writes; no double charge or false completion; receipt links journal and register.

#### Offline authority and lifecycle

Findings: OVL-103, OVL-249, OVL-259, OVL-264. Governing sections: 26–28, 63, 77.

Offline Sync owns replication and conflict classification; Security supplies verified provenance; Books owns lifecycle; Tenancy authorises. Application validates authorised plaintext through Accounting and Core before Database commitment. Encrypted acknowledgement is not posting. No forced server decryption, silent LWW or deletion race with posting.

Future acceptance (from the master register; not executed):

- **OVL-103:** Sync acceptance not financial commitment; no untrusted server key disclosure.
- **OVL-249:** Test replay, changed payload under same identity, revoked device, conflicting financial operations and distinct sync versus posting receipts.
- **OVL-259:** Race deletion against posting and membership changes; interruption cannot leave partially deleted Book; retain required evidence.
- **OVL-264:** Mismatched or missing declarations cannot authorise financial mutation; encrypted replication acknowledgement never substitutes for financial commitment.

#### Design governance and dependency evidence

Findings: OVL-174, OVL-179. Governing sections: 1, 44, 47, 49, 70, 85–89.

Distinguish evidence baselines and proposed design. xtask owns dependency enforcement against resolved Cargo graph including aliases and edge kinds. No new package or duplicate implementation is authorised by a proposed filename. No fresh scan or execution was performed in this pass.

Future acceptance (from the master register; not executed):

- **OVL-174:** Generate machine-readable resolved graph per supported profile; check strongly connected components, forbidden directions, exception scope and missing members. Do not certify cycle freedom from this manual manifest review.
- **OVL-179:** Every rewritten design has canonical path, baseline commit, evidence scope, requirement traceability and explicit unverified dependencies.

**Qualification:** All 62 direct findings are assigned once in this crosswalk; all 238 external dispositions remain unchanged. This verifies documentary coverage, not exhaustive clause equivalence, current symbol reachability, resolved dependencies, or approval. No implementation or repository mutation is authorised.


## Individual qualification — batch 3

These obligations refine the controlling design; they do not establish executed evidence or transfer external ownership.

### RT-Q01 — Canonical resolution

**Parent invariants:** LC-008, LC-043.

**Normative requirement:** Resolve aliases transitively to one active inventory path; retain original path and obligation identifiers as historical references.

**Minimum acceptance scenario:** A cycle or unresolved destination blocks inventory approval.

**Evidence status:** pending execution and independent review.

### RT-Q02 — Coverage semantics

**Parent invariants:** LC-019, LC-020.

**Normative requirement:** Record requirement, applicability, predicate, evidence and acceptance separately; never infer satisfaction from a path link.

**Minimum acceptance scenario:** A mapped but untested requirement remains unverified.

**Evidence status:** pending execution and independent review.

### RT-Q03 — External ownership

**Parent invariants:** LC-039, LC-040, LC-041, LC-042.

**Normative requirement:** For each external OVL retain original owner, interface evidence and enforcement location or justified non-applicability.

**Minimum acceptance scenario:** A candidate interface link cannot authorize moving external logic into core.

**Evidence status:** pending execution and independent review.

### RT-Q04 — Revision lineage

**Parent invariants:** LC-033, LC-049.

**Normative requirement:** Bind requirement revisions to approved historical profiles and preserve superseded clauses and their dispositions.

**Minimum acceptance scenario:** A changed format cannot silently replace old verification requirements.

**Evidence status:** pending execution and independent review.

### RT-Q05 — Bidirectional evidence

**Parent invariants:** LC-047, LC-050.

**Normative requirement:** Require each executable acceptance result to identify requirement IDs and each applicable requirement to identify evidence or an explicit gap.

**Minimum acceptance scenario:** Orphan tests and unmapped requirements appear in the gap register.

**Evidence status:** pending execution and independent review.

### RT-Q06 — Inventory accounting

**Parent invariants:** LC-035, LC-036.

**Normative requirement:** Distinguish physical paths, historical aliases, documentation and test vectors; recompute counts from the active register.

**Minimum acceptance scenario:** Repeated references must not inflate physical file counts.

**Evidence status:** pending execution and independent review.

## Cross-document consistency qualification — pass 1

The controlling physical inventory is LEDGER-DESIGN.md sections 88.14–88.18 and 88.23. Earlier paths are historical requirement references, not instructions to create additional files. Resolve the following aliases before assigning implementation or verification work. All original obligations remain binding.

| Historical reference | Canonical implementation destination |
|---|---|
| `src/journal/entry.rs` | `src/model/entry.rs` |
| `src/journal/line.rs` | `src/model/line.rs` |
| `src/posting/context.rs` | `src/validation/context.rs` |
| `src/transaction/intent.rs` | `src/posting/intent.rs` |
| `src/posting/receipt_contract.rs` | `src/transaction/receipt.rs` |
| `src/posting/batch/effect_set.rs` | `src/posting/effect_set.rs` |
| `src/concurrency_contracts/atomic_group.rs` | `src/transaction/atomic_group.rs` |
| `src/validation/financial/double_entry.rs` | `src/invariants/double_entry/balance.rs` |
| `src/invariants/double_entry/exact_totals.rs` | `src/monetary/exact_totals.rs` |
| `src/performance/incremental_totals.rs` | `src/monetary/exact_totals.rs` |
| `src/foundation/limits.rs` | `src/resource_management/budget.rs` |
| `src/verification/invariant_verifier.rs` | `src/invariants/composition.rs` |
| `src/invariants/history/continuity.rs` | `src/integrity/history/continuity.rs` |
| `src/invariants/history/correction_linkage.rs` | `src/corrections/original_binding.rs` |
| `src/compatibility/historical_formats.rs` | `src/canonicalisation/historical_formats.rs` |
| `src/reconciliation_contracts/control_total.rs` | `src/balance_integrity/control_totals.rs` |
| `src/persistence_contracts/commit_receipt.rs` | `src/transaction/receipt.rs` |
| `src/invariants/conservation/monetary.rs` | `src/monetary/conservation.rs` |
| `src/balance_integrity/conservation.rs` | `src/monetary/conservation.rs` |
| `src/recovery_contracts/checkpoint_verification.rs` | `src/integrity/checkpoints/verification.rs` |
| `src/verification/checkpoint_verifier.rs` | `src/integrity/checkpoints/verification.rs` |
| `src/recovery_contracts/migration_verification.rs` | `src/compatibility/verification.rs` |
| `src/verification/migration_verifier.rs` | `src/compatibility/verification.rs` |
| `src/verification/snapshot_verifier.rs` | `src/persistence_contracts/snapshot_contract.rs` |
| `src/performance/streaming_validation.rs` | `src/performance/incremental_validation.rs` |
| `src/verification/journal_verifier.rs` | `src/journal/verification.rs` |
| `src/verification/transaction_verifier.rs` | `src/transaction/verification/transaction.rs` |
| `src/verification/reversal_verifier.rs` | `src/corrections/reversal/verification.rs` |
| `src/verification/balance_verifier.rs` | `src/balance_integrity/verification.rs` |
| `src/verification/temporal_verifier.rs` | `src/temporal/verification.rs` |
| `src/verification/chain_verifier.rs` | `src/integrity/hash_chains/verification.rs` |
| `src/verification/proof_verifier.rs` | `src/integrity/proofs/verification.rs` |

The parent design controls ownership; approved ADRs control compatibility. This review does not certify semantic equivalence or executed conformance.

## Cross-document consistency qualification — pass 2

Apply the controlling interpretations in LEDGER-DESIGN.md section 88.24, including protected absence before retry, current authorization for receipt disclosure, observational verification and external activation authority. The following minimum evidence dependencies supplement, not replace, the local acceptance scenarios. Historical test references resolve through the canonical inventory. Execution remains pending.

| Local obligation | Parent LC dependencies | Minimum verification targets |
|---|---|---|
| RT-Q01 | LC-008, LC-043 | `tests/regression_tests.rs` |
| RT-Q02 | LC-019, LC-020 | `tests/accounting_constraints.rs`, `tests/resource_exhaustion.rs` |
| RT-Q03 | LC-039, LC-040, LC-041, LC-042 | `tests/offline_contracts.rs`, `tests/regression_tests.rs`, `tests/security_contracts.rs` |
| RT-Q04 | LC-033, LC-049 | `tests/canonicalisation.rs`, `tests/compatibility.rs` |
| RT-Q05 | LC-047, LC-050 | `tests/regression_tests.rs` |
| RT-Q06 | LC-035, LC-036 | `tests/resource_exhaustion.rs` |

## Cross-document consistency qualification — pass 3

Use the four rows as bidirectional requirement links; no extra physical files or duplicate predicate owners are authorized.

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

- XO-01 (Common): Equivalent decimal representations produce the same versioned financial meaning; unsupported precision fails explicitly.
- XO-02 (Calculations): A calculated allocation with a missing residual is rejected even if the calculation provider reports success.
- XO-03 (Accounting): An otherwise balanced but incomplete declared effect set cannot be committed.
- XO-04 (Ledger-services): A stale projection is labelled incomplete and cannot substitute for committed history.
- XO-05 (Database): Crash after commit before response resolves the original outcome without duplicate effects.
- XO-06 (Application): Concurrent policy change invalidates a prepared plan before durable commitment.
- XO-07 (Security and access control): A valid authorization for a different book cannot authorize commitment.
- XO-08 (Identity and tenancy): Revoked or wrong-scope membership cannot be reused to commit.
- XO-09 (Books): Changing book configuration cannot reinterpret an existing committed entry.
- XO-10 (Runtime): Cancellation after submission is not reported as durable failure without outcome evidence.
- XO-11 (Offline-sync): Two divergent provisional histories cannot both become final by local validation alone.
- XO-12 (Wire and gateway): A wire representation with excess unsupported fractional precision is rejected rather than rounded.
- XO-13 (Audit and reporting): A valid hash chain with an untrusted anchor cannot be reported as independently authenticated.
- XO-14 (Events and automation): Redelivery of an automation event cannot produce a second committed effect for the same operation.
- XO-15 (Infrastructure and host apps): Equivalent supported offline and hosted inputs produce equivalent financial validation results.


## Specialised domain interface qualification (section 88.27)

The following register is a traceability view of the controlling parent contracts; it does not establish a second authority.

| ID | Owner boundary | Master anchors | LC anchors | External responsibility | Core interface | Minimum acceptance scenario |
|---|---|---|---|---|---|---|
| XO-16 | Assets | OVL-006, OVL-028, OVL-255 | LC-003, LC-019, LC-034 | Asset identity, custody, condition and explicit disposal; Accounting determines carrying value and recognition. | Asset/version reference, effective event and complete depreciation or disposal effects. | Fully depreciated active asset remains active; explicit disposal uses a distinct event; invalid rate cannot become zero. |
| XO-17 | Inventory and Costing | OVL-006, OVL-007, OVL-064, OVL-079 | LC-002, LC-004, LC-018, LC-019, LC-024 | Inventory owns stock and cost layers; Costing owns allocation policy; Accounting selects permitted measurement; Common Units and Calculations supply primitives and algorithms. | Bind movement and allocation evidence; validate exact monetary conservation and complete declared effects. | Fractional stock issue with missing residual or unsupported valuation policy fails; stock eligibility is established externally. |
| XO-18 | Equity and Ownership | OVL-008, OVL-014 | LC-010, LC-011, LC-019, LC-024 | Ownership owns legal interests; Equity owns issuance facts; Accounting prepares recognition; Ledger-services resolves accounts. | Bind issuance identity, scoped account evidence and complete effects. | Missing issuance terms or wrong-book account fails; no fixed nominal value or duplicate shareholder register. |
| XO-19 | Partnerships | OVL-009 | LC-018, LC-019, LC-024 | Partnerships owns lifecycle and allocations; Contracts owns agreements; Ownership owns interests; Accounting recognises capital. | Check allocation conservation and versioned agreement evidence. | Allocation omitting a residual fails; a capital posting does not change legal ownership by itself. |
| XO-20 | Investment and Finance | OVL-010, OVL-015 | LC-016, LC-019, LC-043 | Investment owns holdings and portfolio performance; Finance owns planning and feasibility. Accounting recognises effects. | Bind instrument, currency, valuation provenance and applicable policy evidence. | A forecast or unapproved valuation cannot become a committed holding or recognised balance. |
| XO-21 | Liabilities and Treasury | OVL-011, OVL-015, OVL-022 | LC-019, LC-021, LC-024 | Liabilities owns debt obligations and schedules; Treasury owns liquidity, funding and exposure. | Validate complete debt-related effects and protected obligation version. | Concurrent settlement against stale obligation evidence is refused; a funding forecast is not a debt balance. |
| XO-22 | Banking | OVL-012 | LC-010, LC-025, LC-029, LC-043 | Banking owns matching and reconciliation policy; Accounting supplies posted cash facts and prepares adjustments. | Verify scoped committed evidence and adjustment effects; no matching algorithm. | An unmatched statement item cannot be silently treated as reconciled; tolerance does not excuse unbalanced posting. |
| XO-23 | Insurance | OVL-016, OVL-017 | LC-019, LC-021, LC-024 | Insurance owns policies, coverage, claims and settlement terms; Accounting recognises financial effects. | Bind authoritative policy and claim versions and validate complete effects. | Caller-supplied coverage without authoritative evidence cannot validate settlement; duplicate claim retry cannot duplicate effects. |
| XO-24 | Pensions | OVL-016, OVL-018 | LC-002, LC-003, LC-019, LC-024 | Pensions owns entitlement facts; Actuarial supplies models; canonical calculation supplies measurement; Accounting recognises. | Validate exact monetary effects and bind measurement provenance. | Actual zero return remains distinct from absent return; missing measurement cannot be accepted as zero. |
| XO-25 | Taxation | OVL-003, OVL-061, OVL-062, OVL-078, OVL-154 | LC-004, LC-019, LC-024, LC-034 | Taxation determines statutory obligations and tax bases; Accounting owns recognition; Risk assesses exposure; Reporting presents; Jurisdiction and Standards supply effective rules. | Bind effective tax evidence, currency and complete recognition effects. | Missing applicable rate fails; current/deferred balance versus movement and OCI/equity effects reconcile without default rate. |
| XO-26 | Payroll and HR | OVL-002 | LC-010, LC-018, LC-019, LC-024 | HR owns enrolment and leave quantities; Payroll values remuneration; Accounting recognises. | Bind payroll run, versioned workforce facts and complete declared effects. | Missing enrolment or stale leave evidence blocks applicable commitment; net pay and deductions reconcile exactly. |
| XO-27 | Public Finance and Budgeting | OVL-022 | LC-019, LC-021, LC-024 | Public Finance owns fiscal positions; Budgeting owns appropriations; Treasury owns liquidity; Liabilities owns debt. | Validate applicable appropriation evidence and complete financial effects, not fiscal policy. | A budget allocation alone cannot create a committed expense; required stale appropriation evidence blocks commitment. |
| XO-28 | NPO | OVL-028 | LC-019, LC-029, LC-043 | NPO owns mission metrics; Assets owns register; Accounting owns recognised statements; Reporting composes. | Verify scoped history and financial evidence completeness. | Missing liabilities or depreciation cannot be replaced by fabricated balances. |
| XO-29 | Payables and Receivables | Section 81; proposed interface, no specific master anchor asserted | LC-010, LC-019, LC-021, LC-022, LC-024 | Payables and Receivables own respective obligation and collection lifecycle facts; Accounting prepares recognition and settlement effects. | Bind obligation, operation identity, scope and protected version; verify complete effects. | Concurrent settlement or allocation cannot consume the same protected obligation twice; equivalent retry resolves original outcome. |



## Operational and supporting domain interfaces (XO-30–XO-43)

These proposed contracts refine XO-03, XO-06 and XO-14. Application assembles trusted evidence; Accounting determines recognition; Core validates financial integrity; Database protects dependency versions and commits atomically. External eligibility checks are not implemented in Core. Master anchors indicate relevant findings, not proof of existing source interfaces. All acceptance scenarios are unexecuted. No new source paths or dependencies are authorised.

| ID | Owner boundary | Master anchors | LC anchors | External responsibility | Core interface | Minimum acceptance scenario |
|---|---|---|---|---|---|---|
| XO-30 | Manufacturing | OVL-063, OVL-064 | LC-018, LC-019, LC-024 | Production orders, output, scrap and work-in-progress facts; Costing owns allocation policy and Accounting recognition. | Bind production event, quantities, allocation evidence and complete declared effects; do not calculate production schedules. | Reject missing scrap allocation or stale production version; no output fact alone creates a journal. |
| XO-31 | Procurement and Purchases | OVL-004, OVL-046 | LC-010, LC-021, LC-024 | Procurement owns sourcing; Purchases owns acquisition orders; Contracts owns agreements; Inventory owns receipt and Payables obligations. | Bind order/receipt/obligation versions and recognised effects; do not infer liability from an order alone. | Duplicate receipt retry cannot duplicate liability; partial delivery cannot silently settle entire order. |
| XO-32 | Transport and Logistics | OVL-005, OVL-046 | LC-010, LC-019, LC-024 | Transport owns carriage, fleet and trips; Logistics owns shipments and distribution. | Bind trip or shipment identity and recognised charge evidence; no routing or consignment state machine. | Trip completion without recognised charge evidence cannot fabricate revenue; repeated shipment event is idempotent. |
| XO-33 | Maintenance | OVL-005, OVL-006 | LC-019, LC-021, LC-034 | Maintenance owns condition and work orders; Assets owns asset register; Accounting decides expense or capitalisation. | Bind work-order and asset evidence and recognised effects. | Completed repair does not automatically capitalise expenditure; stale asset version is rejected where protected. |
| XO-34 | Catalogue and Sales | OVL-032 | LC-003, LC-004, LC-019 | Catalogue owns offers and promotions; Sales owns negotiated prices; Costing owns feasibility. | Validate exact declared financial effects and policy references, not price selection. | Expired offer or unsupported price is rejected by external owner; rounding residual cannot disappear from committed effects. |
| XO-35 | Invoicing | OVL-032, OVL-040, OVL-041 | LC-010, LC-018, LC-024 | Invoicing applies approved price and discount terms and owns document lifecycle; Accounting recognises receivables and adjustments. | Bind document revision, exact totals, tax evidence and complete effects. | Invoice revision cannot rewrite committed history; repeated issuance cannot duplicate recognised receivable. |
| XO-36 | Payments and POS | OVL-043, OVL-208 | LC-022, LC-023, LC-024 | Record external payment evidence and till facts only; Application coordinates relevant domains. No custody or transfer execution. | Validate scoped settlement effects and durable receipt evidence; external payment reference is not a ledger receipt. | Caller-supplied synced flag cannot establish commitment; lost response resolves original operation before retry. |
| XO-37 | Contracts | OVL-033, OVL-070 | LC-019, LC-021, LC-034 | Common supplies typed primitives; Contracts owns agreement lifecycle; Accounting determines recognition. | Bind agreement version and applicable financial policy; no contract lifecycle or lease measurement engine. | Amended terms cannot change historical journal meaning; missing applicable agreement evidence fails closed. |
| XO-38 | Environmental | OVL-039 | LC-016, LC-019, LC-043 | Environmental owns operational emissions and resource facts; Assets and Liabilities own respective recognised items; Accounting recognises effects. | Bind measurement provenance and monetary recognition evidence; physical quantities are not money. | Emissions quantity cannot be summed with currency or treated as a recognised liability without policy evidence. |
| XO-39 | Compliance | OVL-019, OVL-020 | LC-019, LC-020, LC-041 | Compliance owns obligations and assessments; Audit owns independent assurance; Risk owns risk register. | Consume applicable authoritative policy evidence, not compliance scoring or certification. | Empty assessment cannot certify compliance; absent required evidence cannot yield verified posting. |
| XO-40 | Risk | OVL-019, OVL-062, OVL-077 | LC-019, LC-034, LC-043 | Risk owns methodology, exposures and scenario assessment; Accounting owns recognised impairment; Calculations supplies algorithms. | Bind approved measurement evidence and exact effects; no risk score engine. | Forecast loss cannot silently become posted impairment; historical scenario version remains traceable. |
| XO-41 | Analytics | OVL-084, OVL-085, OVL-073 | LC-008, LC-043, LC-044 | Analytics owns analytical models; Ledger-services supplies committed read evidence; Reporting presents results. | Expose verification contracts, not ratios, ageing or forecasting engines. | Analytical estimate cannot mutate balances or override failed double-entry validation. |
| XO-42 | Workflow and Automation | OVL-030, OVL-178 | LC-012, LC-013, LC-022, LC-024 | Workflow owns approvals and compensation processes; Automation triggers; Runtime executes; Application orchestrates. | Validate new correction effects and operation identity; workflow status is not commitment evidence. | Simulated compensation cannot mark financial reversal complete; retry must resolve durable outcome. |
| XO-43 | Trade | OVL-046, OVL-047 | LC-016, LC-019, LC-024 | Trade owns customs, origin and import/export evidence; order and shipment authorities remain external; Finance owns instruments. | Bind recognised duty, currency and instrument evidence where applicable. | Customs clearance alone cannot create settlement; missing currency provenance fails applicable validation. |

Evidence status: specified, not executed. See main design section 88.28 for controlling integration evidence requirements.


## Common specialist ownership traceability

| ID | Owner boundary | Master anchors | LC anchors | External responsibility | Core interface | Minimum acceptance scenario |
|---|---|---|---|---|---|---|
| XO-44 | Currency | OVL-052, OVL-184, OVL-200 | LC-003, LC-016, LC-017, LC-034 | Own versioned currency identity, denomination and conversion primitives; Banking retains approved dated rate authority under ADR-012. | Bind currency identity and rate provenance; validate exact declared effects without selecting rates. | Redenomination with reused code must not merge historical balances; absent approved rate refuses recognition. |
| XO-45 | Financial instruments | OVL-058, OVL-149, OVL-151 | LC-019, LC-024, LC-034 | Supply typed instrument terms; Accounting owns framework classification, Investment holdings, Contracts lifecycle. | Bind instrument and classification evidence; no SPPI or pricing engine. | A changed instrument category alone cannot establish valid recognition; missing terms refuse verified status. |
| XO-46 | Units | OVL-055 | LC-003, LC-018, LC-019 | Own quantity identity, dimensional compatibility and exact conversion. | Validate declared monetary allocation evidence; never sum incompatible quantities as money. | Mass and volume cannot be added without evidenced conversion; allocation residual remains explicit. |
| XO-47 | Commodities | OVL-055 | LC-010, LC-016, LC-034 | Own commodity reference identity and grade; Catalogue owns commercial product. | Bind commodity and quantity references where financial policy requires them. | Same product label with different commodity grade cannot silently replace committed evidence. |
| XO-48 | Jurisdiction | OVL-054 | LC-019, LC-034 | Own versioned legal authority references; Compliance and Taxation interpret applicable obligations. | Bind jurisdiction reference and policy version without deciding legal applicability. | Changed jurisdiction registry does not rewrite historical tax recognition. |
| XO-49 | Calendar | OVL-053, OVL-112 | LC-019, LC-021, LC-034, LC-044 | Own civil dates and versioned business calendars; Runtime supplies clock, Accounting periods. | Validate temporal evidence using canonical dates; no scheduler. | Invalid civil date refused; holiday revision cannot change historical effective date. |
| XO-50 | Classification | OVL-054, OVL-081 | LC-011, LC-019, LC-034 | Own versioned classification schemes; Accounting owns account classification and recognition. | Bind account identity and classification evidence; no independent chart taxonomy. | Renamed classification label cannot change committed account identity. |
| XO-51 | Standards | OVL-054, OVL-149 | LC-019, LC-034, LC-049 | Own standard editions and semantic references; Accounting interprets applicable framework. | Bind policy edition and evidence; no IFRS or IPSAS recognition engine. | Unknown edition cannot be reported as verified; historical edition remains resolvable. |
| XO-52 | Market data | OVL-050, OVL-052, OVL-200 | LC-019, LC-021, LC-034 | Own sourced observations, timestamps and revisions; Banking owns approved exchange rates. | Bind selected observation provenance when required; no feed ingestion or price fallback. | Revised market quote cannot silently replace committed valuation evidence. |
| XO-53 | Valuation | OVL-050, OVL-151 | LC-003, LC-004, LC-019 | Own reusable valuation method contracts; Calculations implements specialist models subject to approved ownership. | Validate exact recognised effects and declared precision evidence; no pricing algorithm. | Missing price cannot become zero or fabricated gain; valuation approximation explicitly disclosed. |
| XO-54 | Financial mathematics | OVL-058, OVL-150, OVL-151 | LC-002, LC-003, LC-004, LC-018 | Own reusable time-value, discount and rate primitives; specialist calculations own model application. | Consume exact results and explicit quantisation evidence; no parallel interest engine. | Nonterminating division requires explicit precision policy; residual reconciles. |
| XO-55 | Actuarial | OVL-058 | LC-002, LC-019, LC-034 | Proposed reusable actuarial primitives; Insurance and Pensions own administration, specialist models require approved allocation. | Bind model version, assumptions and recognised effects; no mortality or reserve engine. | Missing mortality assumption is not zero; changed assumptions require new recognition evidence. |
| XO-56 | Economic events | OVL-056 | LC-022, LC-023, LC-024 | Own occurrence representation; domains own lifecycle and Platform Events delivery. | Bind occurrence identity to operation and effect set; delivery acknowledgement is not commitment. | Duplicate event delivery cannot duplicate journal effects; event occurrence alone is not a receipt. |
| XO-57 | Contracts primitives | OVL-033 | LC-019, LC-021, LC-034 | Own typed agreement primitives; domain Contracts owns lifecycle and persistence. | Bind agreement revision and recognised effects; no agreement state machine. | Amendment cannot mutate original commitment; stale protected revision refuses commit. |
| XO-58 | Statistics | OVL-050, OVL-150 | LC-002, LC-019, LC-044 | Own reusable probability and statistical primitives; Risk owns evidenced models. | Bind model output and approximation evidence; no competing statistical implementation. | Invalid scenario weights or missing probability cannot be silently accepted as verified recognition. |
| XO-59 | Internationalisation | OVL-057 | LC-003, LC-016, LC-033, LC-044 | Own locale presentation; Currency and Calendar own semantic values. | Canonical financial bytes independent of locale; no presentation parser as commitment authority. | Locale switch changes display only; ambiguous decimal input requires explicit parsing before validation. |

See LEDGER-DESIGN.md section 88.29. Proposed design obligations; no executed evidence.


## Platform interface qualification (XO-60–XO-76)

See `LEDGER-DESIGN.md` section 88.30 for controlling ownership and master anchors. These are unexecuted design obligations.

- **XO-60 — access-control:** Bind scoped decision and protected version; never evaluate roles independently. Acceptance: Revoked grant between preparation and commitment refuses stale plan. Invariants: LC-010, LC-021, LC-041.
- **XO-61 — admin:** Require ordinary financial validation for any financial effect; no privileged bypass. Acceptance: Administrator cannot rewrite committed journal or manufacture receipt. Invariants: LC-012, LC-023, LC-041.
- **XO-62 — alerts:** Expose typed integrity failure only; no alert policy engine. Acceptance: Alert acknowledgement cannot clear failed financial verification. Invariants: LC-019, LC-037, LC-043.
- **XO-63 — books:** Bind book identity, policy revision and authority scope. Acceptance: Book closure or configuration change cannot silently invalidate historical commitments. Invariants: LC-010, LC-021, LC-034.
- **XO-64 — cache:** Require authoritative evidence for posting; cached views are not financial truth. Acceptance: Stale cached balance cannot authorize conflicting commitment. Invariants: LC-021, LC-043.
- **XO-65 — capabilities:** Consume externally enforced capability evidence where required; no catalogue. Acceptance: Enabled capability cannot bypass financial invariant failure. Invariants: LC-019, LC-041.
- **XO-66 — documents:** Bind immutable evidence digest and version; no document parser. Acceptance: Replacing an invoice attachment cannot alter committed evidence digest. Invariants: LC-026, LC-034.
- **XO-67 — events:** Bind operation identity and complete effects; no broker. Acceptance: Repeated delivery produces one durable financial outcome; acknowledgement alone proves nothing. Invariants: LC-022, LC-023, LC-024.
- **XO-68 — identity:** Consume verified actor and device references, never client assertions as proof. Acceptance: Forged device claim cannot satisfy required evidence. Invariants: LC-010, LC-041.
- **XO-69 — integrations:** Require validated intent and authoritative context; no connector execution. Acceptance: Repeated external import with changed payload is conflicting reuse. Invariants: LC-022, LC-043.
- **XO-70 — intelligence:** Treat recommendations as uncommitted inputs; no recognition or scoring engine. Acceptance: Suggested account or amount cannot bypass missing account evidence. Invariants: LC-011, LC-019, LC-043.
- **XO-71 — monetization:** No subscription logic; preserve committed history and financial integrity. Acceptance: Entitlement change cannot mutate journal or fabricate financial receipt. Invariants: LC-012, LC-023, LC-041.
- **XO-72 — notifications:** Expose sanitized outcome references only; no delivery implementation. Acceptance: Failed notification after commit cannot cause duplicate posting. Invariants: LC-022, LC-037.
- **XO-73 — offline-sync:** Validate causal, authority and finality evidence; no sync engine. Acceptance: Partitioned shared writer cannot claim finality without authority evidence. Invariants: LC-031, LC-032, LC-042, LC-045.
- **XO-74 — reference-data:** Bind authoritative reference identity and version; no duplicate registry. Acceptance: Updated reference value cannot rewrite historical monetary meaning. Invariants: LC-016, LC-034.
- **XO-75 — tenancy:** Bind book and organization scope and protected authority revision. Acceptance: Cross-tenant replay refuses even with otherwise balanced journal. Invariants: LC-010, LC-021, LC-041.
- **XO-76 — webhooks:** Accept only validated financial intents through application; no webhook listener. Acceptance: Replayed webhook cannot duplicate committed effects. Invariants: LC-022, LC-023, LC-041.


## Calculations interface qualification (XO-77–XO-92)


The following proposed contracts refine XO-02 and the Common specialist boundaries. The wildcard is a shared contract, not a seventeenth package or a physical path. Exact design filenames remain discovery-required in the master. Accounting owns recognition and policy selection; Calculations owns reusable methods; Common owns primitives; ledger-core owns financial integrity; Database owns atomic execution. No new dependency is authorized.

| ID | Calculations index key | Master anchors | LC anchors | External responsibility | Core interface | Minimum acceptance scenario |
|---|---|---|---|---|---|---|
| XO-77 | `calculations/*` | OVL-058, OVL-069, OVL-204, OVL-210 | LC-002, LC-003, LC-044, LC-048 | Shared deterministic calculation contracts, explicit precision and dependency boundaries | Bind method version, input provenance and exact effects; no duplicate algorithms | Different partition orders produce equivalent exact effects; unsupported precision refuses. |
| XO-78 | `calculations/advisory` | OVL-075 | LC-019, LC-043 | Scenario and advisory calculations | Treat recommendations as non-authoritative until recognized and validated | A forecast cannot create a journal or receipt. |
| XO-79 | `calculations/assurance` | OVL-076 | LC-020, LC-029, LC-050 | Reusable assurance calculations and sampling methods | Verify actual financial evidence; sampling cannot establish complete history | A sample with omitted entries cannot yield complete verification. |
| XO-80 | `calculations/capital_valuation` | OVL-048, OVL-049, OVL-116 | LC-003, LC-004, LC-019 | Discounted cash flows and capital valuation methods | Bind approved valuation evidence and exact recognized amounts | Missing discount assumption refuses recognition rather than defaulting to zero. |
| XO-81 | `calculations/cost_accounting` | OVL-063, OVL-064 | LC-001, LC-018 | Cost allocation and costing calculations | Check exact allocation conservation and complete effects | Allocation residual must be explicitly assigned under policy; missing residual refuses. |
| XO-82 | `calculations/equity_payroll` | OVL-018, OVL-060 | LC-001, LC-022, LC-024 | Equity compensation and payroll calculations | Validate complete remuneration effects and operation identity | Retry of payroll settlement produces one durable outcome. |
| XO-83 | `calculations/group_accounting` | OVL-018, OVL-059, OVL-060, OVL-065, OVL-148 | LC-010, LC-017, LC-024 | Consolidation and elimination calculations | Validate scoped effects without merging unrelated books or currencies | Cross-book elimination cannot bypass authority or currency evidence. |
| XO-84 | `calculations/ifrs` | OVL-070, OVL-071, OVL-072, OVL-149, OVL-150, OVL-151, OVL-152, OVL-153 | LC-019, LC-034 | Reusable standards-specific measurement algorithms | Bind applicable approved policy and method edition; no recognition engine | New standards edition cannot silently reinterpret historical commitment. |
| XO-85 | `calculations/market_risk` | OVL-050, OVL-051, OVL-077 | LC-003, LC-019, LC-043 | Risk exposure and sensitivity calculations | Distinguish estimates from recognized financial effects | Stress loss alone cannot become committed impairment. |
| XO-86 | `calculations/performance_measures` | OVL-066, OVL-079, OVL-080 | LC-019, LC-043 | Book-defined performance measure calculations | Consume committed facts; no financial threshold policy or posting authority | Measure change cannot mutate historical journals. |
| XO-87 | `calculations/ratios_statements` | OVL-059, OVL-071, OVL-072, OVL-073, OVL-075 | LC-017, LC-020, LC-043 | Ratio and statement calculation primitives | Require scoped complete financial evidence; no reporting engine | Zero denominator produces explicit undefined result, not fabricated zero. |
| XO-88 | `calculations/reporting` | OVL-074 | LC-029, LC-034, LC-043 | Reusable report calculations | Expose committed evidence with effective and recording cutoffs | Arbitrary report window cannot require artificial period closure. |
| XO-89 | `calculations/tax` | OVL-061, OVL-062 | LC-004, LC-019, LC-034 | Tax calculation methods | Bind jurisdiction, applicable rate version and exact effects | Historical tax recalculation uses original applicable evidence. |
| XO-90 | `calculations/tax_reporting` | OVL-061, OVL-062, OVL-074, OVL-078, OVL-154 | LC-017, LC-020, LC-043 | Tax reporting aggregation and reconciliation methods | Validate recognized effects, not statutory filing conclusions | Incomplete tax evidence cannot be represented as complete verified totals. |
| XO-91 | `calculations/treasury_fx` | OVL-050, OVL-065 | LC-016, LC-017, LC-018 | Treasury and foreign exchange calculations | Bind approved rate evidence and exact functional currency effects | Missing rate refuses conversion; market observation cannot silently replace approved rate. |
| XO-92 | `calculations/variance` | OVL-063 | LC-018, LC-043 | Variance decomposition calculations | Verify conservation only for recognized effects; no variance posting policy | Unexplained residual cannot disappear from recognized allocation. |

All monetary outputs use Common Money, exact decimal or exact rational intermediates with explicit quantisation; approximation methods declare precision, error and version. No authoritative floating-point money, implicit rounding, default zero for missing evidence, or fixed internal scale. The existing versioned six-decimal interchange contract remains unchanged. Actuarial methods remain within approved Common/Calculations ownership; no separate Calculations package is inferred. Tests must record method version, input evidence, scope, exact effects and outcome; read-only calculations must demonstrate no financial mutation, while posting scenarios require durable receipt or explicit non-commit evidence. Independent verification may reproduce results without becoming a competing production authority.



## Operational infrastructure and composition — XO-93 through XO-111

| ID | Master index key | Master anchors | LC anchors | External responsibility | Core interface | Minimum acceptance scenario |
|---|---|---|---|---|---|---|
| XO-93 | `adapters` | OVL-036, OVL-083, OVL-089, OVL-090, OVL-091, OVL-097, OVL-104 | LC-039, LC-043, LC-048 | Adapter-wide translation and capability boundaries | Accept typed evidence only; no alternate writer or financial predicate | Attempt raw adapter posting; reject before durable effects. |
| XO-94 | `adapters/database` | OVL-110, OVL-111, OVL-113, OVL-119, OVL-121, OVL-122, OVL-123, OVL-124, OVL-125, OVL-126, OVL-127, OVL-130, OVL-131, OVL-139, OVL-142, OVL-143, OVL-147, OVL-156, OVL-158, OVL-162, OVL-163, OVL-164, OVL-165, OVL-166, OVL-167, OVL-168, OVL-169, OVL-174, OVL-183, OVL-184, OVL-186, OVL-188, OVL-189, OVL-190, OVL-191, OVL-192, OVL-195, OVL-196, OVL-197, OVL-198, OVL-199, OVL-207, OVL-211, OVL-212, OVL-214, OVL-215, OVL-216, OVL-217, OVL-218, OVL-219, OVL-220, OVL-221, OVL-222, OVL-223, OVL-224, OVL-225, OVL-226, OVL-227, OVL-228, OVL-229, OVL-230, OVL-231, OVL-232, OVL-233, OVL-234, OVL-235, OVL-236, OVL-237, OVL-238, OVL-239, OVL-240, OVL-241, OVL-242, OVL-243, OVL-244, OVL-245, OVL-246, OVL-247, OVL-248, OVL-249, OVL-250, OVL-251, OVL-253, OVL-254, OVL-256, OVL-258, OVL-259, OVL-260, OVL-261, OVL-262, OVL-265, OVL-267, OVL-268, OVL-269, OVL-272, OVL-273, OVL-274, OVL-275, OVL-276, OVL-277, OVL-278, OVL-279, OVL-280, OVL-281, OVL-282, OVL-283, OVL-284, OVL-285, OVL-286, OVL-287, OVL-288, OVL-289, OVL-290, OVL-291, OVL-292, OVL-293, OVL-296, OVL-297, OVL-298, OVL-299, OVL-300 | LC-021, LC-022, LC-023, LC-024, LC-032 | Atomic persistence, isolation, fencing and durable outcomes | Supply deterministic plan and verify receipt binding; database rechecks protected dependencies atomically | Crash after commit before response; retry resolves same receipt and one effect set. |
| XO-95 | `adapters/gateway` | OVL-114, OVL-128, OVL-132, OVL-140, OVL-142, OVL-158, OVL-159, OVL-189, OVL-190, OVL-207, OVL-209, OVL-270, OVL-271 | LC-010, LC-041, LC-043 | Trusted ingress, routing and authenticated context propagation | Consume authoritative scoped context via application; never trust caller headers | Spoof book and user headers; no cross-book commitment. |
| XO-96 | `adapters/wire` | OVL-122, OVL-129, OVL-130, OVL-144, OVL-158, OVL-160, OVL-173, OVL-184, OVL-204, OVL-207 | LC-003, LC-033, LC-044, LC-049 | Versioned decimal-string and evidence serialization | Bind canonical financial bytes independently of transport representation | Round-trip historical decimal and reject unsupported precision without truncation. |
| XO-97 | `application` | OVL-043, OVL-083, OVL-087, OVL-094, OVL-097, OVL-103, OVL-105, OVL-110, OVL-115, OVL-116, OVL-117, OVL-118, OVL-119, OVL-121, OVL-123, OVL-124, OVL-129, OVL-130, OVL-140, OVL-141, OVL-147, OVL-158, OVL-159, OVL-160, OVL-163, OVL-164, OVL-165, OVL-166, OVL-167, OVL-169, OVL-170, OVL-172, OVL-173, OVL-177, OVL-178, OVL-180, OVL-181, OVL-182, OVL-186, OVL-190, OVL-191, OVL-195, OVL-201, OVL-205, OVL-207, OVL-209, OVL-211, OVL-214, OVL-215, OVL-216, OVL-217, OVL-218, OVL-220, OVL-223, OVL-224, OVL-225, OVL-226, OVL-229, OVL-230, OVL-231, OVL-233, OVL-236, OVL-238, OVL-240, OVL-241, OVL-242, OVL-243, OVL-244, OVL-246, OVL-247, OVL-248, OVL-249, OVL-250, OVL-251, OVL-252, OVL-253, OVL-256, OVL-257, OVL-260, OVL-264, OVL-267, OVL-268, OVL-270, OVL-271, OVL-272, OVL-273, OVL-274, OVL-276, OVL-288, OVL-289, OVL-290, OVL-291, OVL-292, OVL-293, OVL-294, OVL-295, OVL-298, OVL-300 | LC-019, LC-020, LC-021, LC-024, LC-043 | Orchestrate business facts, authorization, validation and persistence | Return validated plan or typed rejection; no domain orchestration in core | Change protected policy after preparation; stale plan cannot commit. |
| XO-98 | `application/automation-hands` | OVL-111, OVL-117, OVL-118, OVL-119, OVL-120, OVL-121, OVL-137, OVL-202, OVL-250, OVL-251, OVL-252, OVL-253, OVL-254 | LC-022, LC-024, LC-043 | Execute approved scheduled business actions and retry orchestration | Validate each recognized effect set with stable operation identity | Redeliver scheduled action after lost response; no duplicate posting. |
| XO-99 | `apps/api-server` | OVL-108, OVL-109, OVL-110, OVL-113, OVL-125, OVL-128, OVL-131, OVL-138, OVL-160, OVL-163, OVL-170, OVL-173, OVL-189, OVL-207, OVL-248, OVL-270, OVL-271, OVL-272, OVL-294, OVL-295, OVL-296, OVL-297, OVL-298, OVL-299, OVL-300 | LC-010, LC-022, LC-041 | Compose authenticated API and enforce scope and request contracts | Use application commitment path; no handler-local financial validation | Submit identical operation through route alias; one durable outcome. |
| XO-100 | `apps/local-runtime` | OVL-108, OVL-109, OVL-113, OVL-114, OVL-125, OVL-128, OVL-170 | LC-045, LC-046, LC-031 | Compose offline device execution and local storage | Validate offline evidence and distinguish standalone authority from provisional shared effects | Disconnect network; standalone authorized posting works, shared unauthorized finality fails. |
| XO-101 | `apps/sync-server` | OVL-108, OVL-109, OVL-113, OVL-114, OVL-125, OVL-128, OVL-131, OVL-138, OVL-170 | LC-031, LC-032, LC-025 | Compose replication transport and conflict orchestration | Verify causal and authority evidence without implementing replication | Deliver divergent histories; no silent overwrite or false finality. |
| XO-102 | `apps/worker` | OVL-108, OVL-111, OVL-112, OVL-113, OVL-125, OVL-131, OVL-137, OVL-202 | LC-022, LC-024, LC-036 | Execute queued work with retry and resource controls | Use canonical plan and operation identity; cancellation is not rollback evidence | Terminate worker during commitment; resolve durable outcome before retry. |
| XO-103 | `infrastructure` | OVL-036 | LC-039, LC-043, LC-048 | Deployment-wide operational composition | No deployment-specific financial semantics or dependencies | Change deployment topology; canonical validation result unchanged. |
| XO-104 | `infrastructure/compose` | OVL-131, OVL-133, OVL-134, OVL-136, OVL-138, OVL-139, OVL-198, OVL-206 | LC-023, LC-030, LC-032 | Local multi-service deployment and persistent volume configuration | Require durable evidence and verified recovery regardless of topology | Restart database and application containers; committed receipt and history remain verifiable. |
| XO-105 | `infrastructure/docker` | OVL-136, OVL-138 | LC-038, LC-044, LC-048 | Reproducible container packaging and isolation | No container-specific financial policy or unsafe bypass | Run same versioned vector on native and container hosts; identical canonical result. |
| XO-106 | `infrastructure/kubernetes` | OVL-131, OVL-132, OVL-133, OVL-136, OVL-137, OVL-138, OVL-139, OVL-198, OVL-206 | LC-021, LC-023, LC-032 | Orchestration, rollout, failover and workload fencing | Require current authority and protected state at commitment | Fail over while old writer remains alive; stale epoch cannot commit. |
| XO-107 | `infrastructure/monitoring` | OVL-133, OVL-134, OVL-135, OVL-137, OVL-138 | LC-023, LC-037, LC-050 | Operational telemetry and incident signals | Emit bounded redacted diagnostics; health metrics are not financial proof | Inject failed commitment and healthy service probe; no success receipt or financial readiness claim. |
| XO-108 | `infrastructure/security` | OVL-132, OVL-136, OVL-139, OVL-145, OVL-146, OVL-199, OVL-286 | LC-027, LC-028, LC-037, LC-041 | Deployment secrets, network isolation and trust configuration | Consume versioned trust evidence; no key custody or network policy engine | Rotate trust configuration; unsupported downgrade or untrusted anchor cannot verify. |
| XO-109 | `runtime` | OVL-030, OVL-036, OVL-037, OVL-045, OVL-053, OVL-097, OVL-098, OVL-099, OVL-101, OVL-108, OVL-109, OVL-110, OVL-111, OVL-112, OVL-113, OVL-114, OVL-115, OVL-117, OVL-118, OVL-120, OVL-125, OVL-133, OVL-134, OVL-135, OVL-137, OVL-142, OVL-146, OVL-155, OVL-161, OVL-165, OVL-167, OVL-169, OVL-170, OVL-198, OVL-201, OVL-202, OVL-205, OVL-206, OVL-221, OVL-231, OVL-246, OVL-251, OVL-261, OVL-271, OVL-283, OVL-284, OVL-285, OVL-287, OVL-293, OVL-297, OVL-298, OVL-299, OVL-300 | LC-021, LC-036, LC-044, LC-045 | Scheduling, cancellation, concurrency and execution budgets | Pure deterministic validation with cumulative budget and typed incomplete outcome | Vary worker count and chunk size; same result or explicit resource exhaustion, never partial success. |
| XO-110 | `workflows` | OVL-162, OVL-168, OVL-204 | LC-038, LC-048, LC-050 | CI build, test and release gates | Publish reproducible conformance evidence; no readiness by workflow presence | Fail a required invariant test; release qualification remains blocked. |
| XO-111 | `xtask` | OVL-155, OVL-156, OVL-157, OVL-158, OVL-159, OVL-160, OVL-161, OVL-162, OVL-164, OVL-168, OVL-170, OVL-171, OVL-173, OVL-174, OVL-175, OVL-176, OVL-179, OVL-192, OVL-193, OVL-197, OVL-204, OVL-205, OVL-206, OVL-207, OVL-210 | LC-008, LC-039, LC-040, LC-048 | Dependency and architectural enforcement tooling | Keep one financial predicate authority and approved dependency graph | Introduce prohibited domain or database dependency in core; architecture gate fails. |

All anchors are inherited from the master reverse index, not individually adjudicated interface links. The adapters and infrastructure umbrella entries are shared architectural boundaries, not additional packages. Existing XO contracts remain binding; these refinements do not authorize new dependencies. Each scenario requires initial state, protected versions, observed outcome, resulting state and durable evidence or explicit unresolved status. No test has been executed.


## External finding qualification — batch 1

### 88.33 Individual external finding qualification — batch 1

This design-level review refines 88.13 for the first 40 external findings. Original master ownership and acceptance remain binding. XO references are supporting contracts, not new dependency permissions. LC references resolve through 88.11 and subsequent canonical alias dispositions. External-only findings do not require new kernel APIs. All acceptance evidence is pending.

| Finding | Supporting ownership contracts | LC anchors | Qualified Core boundary | Additional acceptance scenario |
|---|---|---|---|---|
| OVL-001 | XO-08, XO-60, XO-68 | LC-010,LC-041 | Bind authenticated operator and economic party as distinct scoped references; never authenticate in Core. | Substitute an economic party identifier for authenticated operator; refuse authority evidence. |
| OVL-002 | XO-03, XO-26 | LC-019,LC-024 | Consume approved remuneration effects, not leave or workforce plans. | Change leave evidence after preparation; require refreshed recognition before commitment. |
| OVL-003 | XO-03, XO-25 | LC-019,LC-025 | Validate scoped recognized tax effects and correction linkage, not statutory assessment. | Reconcile dated tax adjustment to immutable original and posted outcome. |
| OVL-004 | XO-31, XO-29 | LC-043 | External lifecycle only; no kernel order registry. Any later recognition uses XO-03. | Demonstrate one purchase order identity across fulfilment; no order status creates journal. |
| OVL-005 | XO-32, XO-33, XO-16 | LC-043 | External lifecycle only; no fleet or shipment registry. | Repeated consignment update cannot create a second trip or implicit journal. |
| OVL-006 | XO-16, XO-17 | LC-019,LC-043 | Consume recognized stock effects only; no asset stock register. | Migrated stock and asset records reconcile without duplicate recognized balance. |
| OVL-007 | XO-17, XO-03, XO-81 | LC-018,LC-019 | Check exact allocation conservation and supplied recognition evidence; not stock valuation method. | Reject missing allocation residual in recognized inventory effects. |
| OVL-008 | XO-18, XO-03 | LC-019,LC-024 | Bind issuance effects to scoped ownership facts; no legal register. | Repeated issuance fact cannot create a second committed effect set. |
| OVL-009 | XO-19, XO-18, XO-37 | LC-019,LC-043 | Validate recognized capital allocation effects, not partnership agreement lifecycle. | Reconcile partner allocation totals to recognized capital without competing balances. |
| OVL-010 | XO-20 | LC-043 | External holdings and advisory boundary; no portfolio registry. | Finance reads investment holdings without independent authoritative copy. |
| OVL-011 | XO-21 | LC-043 | External debt and funding lifecycle; financial posting remains XO-03. | Treasury funding view reconciles to debt schedule without creating debt records. |
| OVL-012 | XO-22, XO-03 | LC-019,LC-029 | Verify scoped committed cash evidence; no bank matching algorithm. | Incomplete history cannot be reported as fully reconciled. |
| OVL-013 | XO-18, XO-21, XO-03 | LC-019,LC-024 | Validate complete recognized conversion effects with protected source references. | Debt conversion cannot commit only the equity leg of declared effects. |
| OVL-014 | XO-18, XO-03, XO-04 | LC-019,LC-011 | Validate supplied account evidence and exact issuance amounts; no nominal value policy. | Missing account evidence refuses even when issuance amounts balance. |
| OVL-015 | XO-20, XO-21 | LC-043 | External planning versus funding boundary. | Forecast funding decision does not itself produce a committed entry. |
| OVL-016 | XO-23, XO-24 | LC-043 | External insurance and pension lifecycle only. | Linked coverage and entitlement retain separate identities without duplicated entitlement. |
| OVL-017 | XO-20, XO-23 | LC-043 | External claim lifecycle; settlement recognition uses canonical posting separately. | Unverified policy terms cannot establish settlement approval. |
| OVL-018 | XO-24, XO-55, XO-82, XO-83, XO-03 | LC-009,LC-019 | Consume exact recognized pension effects with versioned measurement evidence; no actuarial engine. | Absent measurement cannot be substituted with zero and treated as verified. |
| OVL-019 | XO-39, XO-40 | LC-043 | External risk register and compliance assessment only. | Compliance references risk identity without creating competing risk register. |
| OVL-020 | XO-13, XO-39 | LC-029 | Supply scoped financial verification evidence only; no compliance conclusion. | Empty assessment cannot yield complete financial assurance. |
| OVL-022 | XO-27, XO-21 | LC-043 | External fiscal planning and debt lifecycle; no sovereign debt registry. | Budget and debt views reference single authoritative obligation. |
| OVL-023 | XO-03, XO-28, XO-27 | LC-019,LC-010 | Validate scoped fund effects and supplied restriction evidence. | Donor restricted effect cannot use evidence for another fund. |
| OVL-024 | XO-28, XO-27 | LC-043 | External budget version ownership. | Programme references approved budget version without creating competing budget. |
| OVL-025 | XO-28, XO-13, XO-39 | LC-029 | Provide financial evidence completeness status, not audit conclusion. | Missing financial history remains incomplete in audit evidence. |
| OVL-026 | XO-28 | LC-043 | External programme/project linkage; Projects remains owner per master, no new Core interface. | Programme and project records link without duplicating project lifecycle. |
| OVL-027 | XO-28, XO-26 | LC-043 | External volunteer administration and assignment only. | One volunteer identity and service history across assignments. |
| OVL-028 | XO-28, XO-16, XO-03, XO-13 | LC-019,LC-029 | Verify recognized facts and completeness; no mission metric computation. | Statement derived from incomplete history cannot claim completeness. |
| OVL-029 | XO-41, XO-20, XO-27, XO-21, XO-40, XO-58 | LC-009,LC-029 | Verify committed inputs where used; forecasts remain external. | Scenario output cannot masquerade as committed balance. |
| OVL-030 | XO-42, XO-67, XO-109 | LC-023,LC-022 | Require durable outcome evidence for financial compensation; no workflow execution. | Lost compensation response resolves original operation before retry. |
| OVL-031 | XO-27, XO-03, XO-41, XO-25 | LC-019,LC-029 | Distinguish committed actuals from forecast evidence. | Forecast cannot be used as proof of recognized actuals. |
| OVL-032 | XO-34, XO-35, XO-17 | LC-019,LC-004 | Validate exact recognized invoice effects and rounding evidence; no promotion policy. | Invoice rounding residual must be explicit and conserved. |
| OVL-033 | XO-37, XO-57 | LC-009 | Reuse typed contract references; no lifecycle storage in Core or Common. | Historical contract version remains identifiable after amendment. |
| OVL-034 | XO-17, XO-03 | LC-019,LC-010 | Validate supplied allocation scope; Departmental owns hierarchy per master. | Cross-department effect with wrong scope evidence refuses. |
| OVL-035 | XO-17, XO-03, XO-27 | LC-018,LC-022,LC-023 | Validate allocation conservation and operation identity; no allocation driver selection. | Repeated allocation operation yields original durable outcome, not duplicate effects. |
| OVL-036 | XO-93, XO-94, XO-103, XO-109 | LC-023,LC-030 | Verify financial restoration equivalence; Data owns policy per master. | Metadata-only restore cannot pass financial activation verification. |
| OVL-037 | XO-42, XO-109 | LC-023 | Require actual durable evidence only when transformation commits financial effects; Data owns lineage. | Transformation completion flag cannot substitute for financial receipt. |
| OVL-038 | XO-41, XO-58 | LC-009,LC-029 | No percentile algorithm in Core; verify committed input provenance if claimed. | Invalid percentile rejected by Statistics; Core does not certify analytical method. |
| OVL-039 | XO-38, XO-16, XO-21, XO-03 | LC-019,LC-043 | Validate recognized environmental financial effects, not emissions or obligation measurement. | Operational emissions record cannot independently create recognized liability. |
| OVL-041 | XO-29, XO-40, XO-03 | LC-019,LC-024 | Validate recognized allowance effects and versioned evidence; no risk grade model. | Changed risk evidence requires revalidation before commitment. |
| OVL-042 | XO-35, XO-34, XO-70, XO-29 | LC-043 | External customer billing and platform entitlement separation. | Platform entitlement change cannot create customer invoice or alter history. |


## External finding qualification — batch 2
The next 40 external findings are reviewed below. Original ownership and acceptance in 88.13 remain binding. XO links are candidate supporting contracts selected from explicit finding references, not verified dependency paths or exhaustive owner assignments. External-only scenarios are enforced externally; no new Core APIs are authorized. All acceptance evidence remains pending.

| Finding | Supporting ownership references | LC anchors | Qualified Core boundary | Additional acceptance scenario |
|---|---|---|---|---|
| OVL-043 | XO-36, XO-97 | LC-019, LC-023 | Bind external payment evidence to complete recognized effects and durable outcome; no custody. | Lose response after commit; retry resolves original receipt, not another sale. |
| OVL-044 | XO-66 | LC-043 | External document and extraction lifecycle only; no Core OCR API. | Reprocess same scan; preserve document lineage without creating a journal. |
| OVL-045 | XO-70, XO-109 | LC-023 | Consume approved evidence only, never extraction confidence as commitment proof. | Submit high-confidence extraction without recognized effects; no receipt. |
| OVL-046 | XO-31, XO-32, XO-43 | LC-019 | Validate recognized trade effects and scope, not customs or order lifecycle. | Repeat customs update; no duplicate recognized liability. |
| OVL-047 | XO-43 | LC-043 | External instrument and risk lifecycle only; settlement requires canonical posting if recognized. | Mark trade settled without receipt; no authoritative financial settlement. |
| OVL-048 | XO-80 | LC-019, LC-009 | Validate exact recognized amounts and method references, not time-value algorithms. | Change compounding assumption; stale recognition evidence cannot be reused. |
| OVL-049 | XO-80 | LC-019, LC-009 | No Core solver; consume explicitly selected approved measurement. | Multiple roots or no solution must not silently become a recognized zero. |
| OVL-050 | XO-52, XO-53, XO-58, XO-85, XO-91 | LC-019, LC-009 | Validate recognized valuation effects, not pricing or Greeks. | Supply sensitivity in incompatible units; external calculation rejects before recognition. |
| OVL-051 | XO-85 | LC-019, LC-009 | No probability implementation in Core; reuse canonical measurement evidence. | Compare shared CDF consumers against same reference vectors. |
| OVL-052 | XO-44, XO-52 | LC-019, LC-009 | Bind currency identity, rate provenance and measurement date. | Substitute current rate for historical rate; reject mismatched evidence. |
| OVL-053 | XO-49, XO-109 | LC-019, LC-023, LC-009 | Consume validated effective dates and protected period evidence, not calendar engine. | Change holiday version; historical commitment remains unchanged. |
| OVL-054 | XO-48, XO-50, XO-51 | LC-009 | Consume versioned semantic references, no registry duplication. | Unknown standards edition cannot be represented as verified policy. |
| OVL-055 | XO-46, XO-47 | LC-019, LC-009 | Validate monetary effects and quantity reference compatibility, not commodity registry. | Fractional quantity conversion preserves exact recognized total. |
| OVL-057 | XO-59 | LC-019, LC-009 | Canonical financial values independent of locale. | Switch decimal display locale; canonical commitment bytes unchanged. |
| OVL-058 | XO-02, XO-45, XO-54, XO-55, XO-77 | LC-009 | Reuse Common primitives; no specialist algorithm migration into Core. | Compare old and replacement calculation fixtures before activation. |
| OVL-059 | XO-83, XO-87 | LC-019, LC-029, LC-009 | Verify recognized elimination effects and scoped evidence, not consolidation policy. | Missing subsidiary evidence prevents complete consolidation claim. |
| OVL-060 | XO-82, XO-83 | LC-019, LC-009 | Validate recognized allocation effects, not buyout calculation. | Buyout and profit allocation remain separately identified and conserved. |
| OVL-061 | XO-25, XO-89, XO-90 | LC-019, LC-029, LC-009 | Validate recognized tax effects and dated policy evidence, not group tax determination. | Duplicate jurisdiction tax effect cannot commit as same operation twice. |
| OVL-062 | XO-25, XO-40, XO-89, XO-90 | LC-019, LC-029, LC-009 | No exposure model in Core; validate recognized effects only. | Unrecognized tax risk scenario creates no journal. |
| OVL-063 | XO-30, XO-81, XO-92 | LC-019, LC-009 | Validate exact recognized variance allocations, not variance algorithm. | Components with inconsistent sign convention fail external reconciliation. |
| OVL-064 | XO-17, XO-30, XO-81 | LC-019, LC-009 | No target-cost engine; validate recognized effects if any. | Infeasible target cost remains scenario, not posted amount. |
| OVL-065 | XO-83, XO-91 | LC-019, LC-009 | Validate complete recognized FX effects and dated references. | Omit declared translation adjustment; refuse incomplete effect set. |
| OVL-066 | XO-86 | LC-019, LC-009 | Require explicit rate availability for recognized conversion evidence. | Missing historical rate cannot default to one or zero. |
| OVL-067 | XO-03 (conditional recognition boundary) | LC-009 | External forecasting only; no Core statistical model. | Forecast with missing parameters cannot create committed balance. |
| OVL-068 | XO-03 (conditional recognition boundary) | LC-009 | External cash forecast only; no Core recurrence engine. | Omitted recurring cash flow fails forecast reconciliation, not ledger mutation. |
| OVL-069 | XO-02, XO-77 | LC-019, LC-009 | Preserve historical commitment versions; corrected calculation requires explicit recognition. | Recalculate historical amount; original committed bytes remain unchanged. |
| OVL-070 | XO-37, XO-84 | LC-019, LC-009 | Validate complete lease recognition effects and protected references. | Commit only liability leg of declared lease effects; refuse. |
| OVL-071 | XO-84, XO-87 | LC-019, LC-029, LC-009 | Verify scoped committed facts and completeness evidence, not statement composition. | Request arbitrary period; missing comparatives remain missing. |
| OVL-072 | XO-84, XO-87 | LC-019, LC-029, LC-009 | Consume scoped segment references, not segment threshold policy. | Zero denominator cannot fabricate segment eligibility or complete coverage. |
| OVL-073 | XO-41, XO-87 | LC-029, LC-009 | Verify source completeness; no ratio engine. | Undefined ratio cannot be reported as verified zero. |
| OVL-074 | XO-88, XO-90 | LC-019, LC-029, LC-009 | Verify committed facts and scope, not taxonomy generation. | Duplicate reporting context fails external reconciliation without rewriting history. |
| OVL-075 | XO-78, XO-87 | LC-019, LC-029, LC-009 | No audit materiality or tax ratio engine; supply scoped evidence. | Incorrect ratio definition fails audit calculation acceptance. |
| OVL-076 | XO-79 | LC-029, LC-009 | Supply integrity evidence without asserting audit independence. | Valid hash alone cannot establish sufficient audit evidence. |
| OVL-077 | XO-40, XO-85 | LC-019, LC-009 | Validate recognized impairment effects, not PD/LGD/EAD models. | Risk scenario without approved recognition produces no journal. |
| OVL-078 | XO-25, XO-90 | LC-019, LC-029, LC-009 | Validate recognized tax effects, not statutory eligibility. | Wrong effective legislation fails external policy evidence validation. |
| OVL-079 | XO-17, XO-86 | LC-019, LC-009 | Validate exact recognized inventory effects, not costing method. | Fractional quantity allocation reconciles without silent rounding. |
| OVL-080 | XO-86 | LC-019, LC-009 | Validate recognized write-down effects and explicit measurement evidence. | Malformed amount cannot become zero-valued write-down. |
| OVL-081 | XO-50 | LC-019, LC-029, LC-009 | Validate account scope and eligibility evidence, not account suggestion engine. | Unknown classification cannot authorize a suggested journal. |
| OVL-087 | XO-68, XO-97 | LC-019, LC-023, LC-041, LC-029 | Require actual durable outcome and trusted delegation evidence. | Approval status without receipt cannot be marked posted. |
| OVL-091 | XO-93 | LC-019, LC-029 | Consume scoped account evidence, not indexed chart lookup. | Eligible account beyond first page remains discoverable; incomplete lookup cannot prove absence. |


## External finding qualification — batch 3
The next 40 external findings are reviewed below. Original ownership and acceptance in 88.13 remain binding. XO links are candidate supporting contracts selected from explicit finding references, not verified dependency paths or exhaustive owner assignments. External-only scenarios are enforced externally; no new Core APIs are authorized. All acceptance evidence remains pending.

| Finding | Supporting ownership references | LC anchors | Qualified Core boundary | Additional acceptance scenario |
|---|---|---|---|---|
| OVL-092 | XO-03 (conditional recognition boundary) | LC-019, LC-029 | Consume complete scoped subsidiary evidence; do not implement reconciliation policy. | Omit one subsidiary snapshot; reconciliation cannot claim completeness. |
| OVL-093 | XO-03 (conditional recognition boundary) | LC-029, LC-009 | Reuse exact accumulation and validate replay evidence, not subsidiary movement policy. | Malformed movement must not become zero during replay. |
| OVL-094 | XO-07, XO-60, XO-68, XO-75, XO-97 | LC-023, LC-041 | Consume authoritative combined authorization evidence, never evaluate roles independently. | Mandatory security obligation unmet despite role grant; no commitment. |
| OVL-095 | XO-09, XO-60, XO-63, XO-73, XO-75 | LC-031, LC-041 | Consume membership and authority evidence independently of replication status. | Revoked member with synchronized copy cannot authorize new effects. |
| OVL-096 | XO-14, XO-67, XO-69, XO-76 | LC-043 | External delivery lifecycle only; no webhook engine in Core. | Retry webhook without creating another journal. |
| OVL-097 | XO-67, XO-93, XO-97, XO-109 | LC-023 | Bind committed effect identity to durable outcome; outbox execution remains Database and Events. | Crash after commit before publication; recover event without reposting. |
| OVL-098 | XO-67, XO-75, XO-109 | LC-023, LC-041 | Require scoped committed evidence; delivery ordering is external. | Reconnect with another book cursor; deny cross-scope delivery. |
| OVL-099 | XO-62, XO-109 | LC-023 | No alert rule evaluator in Core; protected financial actions require canonical commitment. | Override alert without posting authority; no financial mutation. |
| OVL-100 | XO-62, XO-67, XO-72 | LC-043 | External communication and classification only. | Repeated notification does not change ledger state. |
| OVL-101 | XO-64, XO-109 | LC-019, LC-023, LC-041 | Require authoritative protected versions, never cached balances as commitment evidence. | Stale cache after concurrent posting cannot authorize stale plan. |
| OVL-102 | XO-08, XO-60, XO-63, XO-68, XO-73, XO-75 | LC-031, LC-041 | Verify scoped history and authority evidence; lifecycle and replication external. | Restore another book's encrypted history; reject scope mismatch. |
| OVL-104 | XO-66, XO-93 | LC-041 | Consume approved document evidence only; no recognition or storage engine. | Fabricated OCR confidence cannot establish financial validity. |
| OVL-105 | XO-69, XO-97 | LC-019, LC-023, LC-009 | Validate recognized effects and actual outcome, not connector execution. | Missing rate or failed persistence cannot produce success receipt. |
| OVL-106 | XO-08, XO-60, XO-61, XO-63, XO-65, XO-71 | LC-041 | Consume trusted authorization evidence; entitlement and availability remain external. | Enabled capability without permission cannot commit. |
| OVL-107 | XO-74 | LC-019, LC-009 | Bind historical semantic versions; no reference registry in Core. | Update currency dataset; old commitment retains original meaning. |
| OVL-108 | XO-10, XO-15, XO-99, XO-100, XO-101, XO-102, XO-109 | LC-023, LC-031 | Keep pure financial semantics independent of host runtime and topology. | Same validated input across supported hosts yields equivalent plan. |
| OVL-109 | XO-10, XO-99, XO-100, XO-101, XO-109 | LC-023, LC-031, LC-029 | Distinguish cancellation from durable outcome; runtime owns deadline enforcement. | Timeout after durable commit resolves original outcome. |
| OVL-111 | XO-94, XO-98, XO-102, XO-109 | LC-023 | Require stable financial operation identity and protected fencing evidence. | Crash after worker commit before completion; resumed run cannot repost. |
| OVL-112 | XO-49, XO-102, XO-109 | LC-023, LC-009 | Consume validated occurrence identity and effective time, not recurrence algorithm. | Distinct supported instants cannot collapse into one operation identity. |
| OVL-113 | XO-10, XO-68, XO-94, XO-99, XO-100, XO-101, XO-102, XO-109 | LC-023, LC-031, LC-041 | Consume validated context and budgets; no environment configuration in Core. | Invalid host configuration fails before protected posting. |
| OVL-114 | XO-61, XO-63, XO-65, XO-95, XO-100, XO-101, XO-109 | LC-023, LC-031 | No routing or capability catalogue in Core; same invariants across profiles. | Reduced deployment profile cannot bypass authorization or validation. |
| OVL-115 | XO-97, XO-109 | LC-023 | Expose pure validation contracts; Application owns use-case orchestration. | Equivalent recognized effects from different routes use same predicates. |
| OVL-116 | XO-80, XO-97 | LC-019, LC-023, LC-009 | Validate exact recognized effects, not specialist calculations or routes. | Identical typed inputs yield equivalent recognized amounts without float conversion. |
| OVL-117 | XO-14, XO-60, XO-97, XO-98, XO-109 | LC-019, LC-023, LC-041 | Require scoped authority and operation identity for protected effects. | Unsupported automated action cannot manufacture a commitment receipt. |
| OVL-118 | XO-97, XO-98, XO-109 | LC-019, LC-023 | Validate protected period and effect evidence, not scheduling or close policy. | Incomplete required adjustment blocks configured close; reporting remains available. |
| OVL-119 | XO-06, XO-63, XO-94, XO-97, XO-98 | LC-023 | No automation template registry in Core; recognized actions use stable operation identity. | Concurrent template installation and rename cannot duplicate scheduled financial effects. |
| OVL-120 | XO-63, XO-98, XO-109 | LC-019, LC-023, LC-009 | Consume validated period and occurrence references, not calendar policy. | Non-calendar fiscal period remains valid; invalid period cannot authorize posting. |
| OVL-122 | XO-12, XO-94, XO-96 | LC-019, LC-023, LC-009 | Reuse exact Common Money and versioned wire semantics. | Malformed or absent required decimal never becomes zero; large exact amount round-trips. |
| OVL-123 | XO-07, XO-60, XO-63, XO-75, XO-94, XO-97 | LC-019, LC-023, LC-041 | Validate book scope and trusted authority evidence, not membership policy. | Revoked caller cannot commit to shared book; authorized members see same facts externally. |
| OVL-125 | XO-15, XO-94, XO-99, XO-100, XO-101, XO-102, XO-109 | LC-023, LC-031 | Require atomic persistence capability and durable receipt evidence, not backend selection. | Separate processes contend on same operation; only one financial effect commits. |
| OVL-126 | XO-09, XO-63, XO-94 | LC-023 | Verify historical equivalence and activation evidence; migration execution external. | Interrupted schema migration cannot silently erase committed history. |
| OVL-127 | XO-63, XO-94 | LC-023 | Verify scoped completeness and exact historical commitments; export transport external. | Missing record kind or edge prevents complete restoration claim. |
| OVL-128 | XO-60, XO-68, XO-75, XO-95, XO-99, XO-100, XO-101 | LC-023, LC-031, LC-041 | Consume trusted ingress evidence, not route matching or token verification. | Forged identity header cannot authorize protected posting. |
| OVL-129 | XO-12, XO-96, XO-97 | LC-019, LC-023, LC-009 | Validate exact recognized effects; no wire-specific calculation implementation. | Equivalent native and HTTP inputs yield equivalent typed outcomes. |
| OVL-130 | XO-12, XO-94, XO-96, XO-97 | LC-023, LC-029, LC-009 | Verify actual durable outcome; request echoes are not receipts. | Failed persistence with echoed payload cannot claim commitment. |
| OVL-131 | XO-15, XO-94, XO-99, XO-101, XO-102, XO-104, XO-106 | LC-023, LC-031 | Require backend capability and scope evidence; deployment store selection external. | Split store configuration fails integration qualification before posting. |
| OVL-132 | XO-95, XO-106, XO-108 | LC-023, LC-041 | No network policy implementation in Core; application authority still required. | Permitted network flow without financial authorization cannot commit. |
| OVL-133 | XO-61, XO-104, XO-106, XO-107, XO-109 | LC-023 | Emit safe typed diagnostics; no monitoring discovery or fabricated health. | Absent telemetry cannot be represented as verified healthy ledger. |
| OVL-134 | XO-104, XO-107, XO-109 | LC-023 | No dashboard provisioning in Core; diagnostics have explicit units and scope. | Metric unit mismatch fails monitoring conformance without changing financial state. |
| OVL-135 | XO-107, XO-109 | LC-023 | No operational alert threshold engine in Core; resource budget evidence remains explicit. | Missing capacity cannot be reported as healthy or authorize unbounded validation. |


## External finding qualification — batch 4
The next 40 external findings are reviewed below. Original ownership and acceptance in 88.13 remain binding. XO links are candidate supporting contracts selected from explicit finding references, not verified dependency paths or exhaustive owner assignments. External-only scenarios are enforced externally; no new Core APIs are authorized. All acceptance evidence remains pending.

| Finding | Supporting ownership references | LC anchors | Qualified Core boundary | Additional acceptance scenario |
|---|---|---|---|---|
| OVL-136 | XO-104, XO-105, XO-106, XO-108 | LC-041 | Release provenance is external; historical verification must remain compatible with approved releases. | Rollback to verified image must not reinterpret existing commitments. |
| OVL-137 | XO-98, XO-102, XO-106, XO-107, XO-109 | LC-023 | Require stable operation identity and fencing evidence, not replica-count assumptions. | Overlapping workers after restart cannot commit the same effect twice. |
| OVL-138 | XO-15, XO-99, XO-101, XO-104, XO-105, XO-106, XO-107 | LC-023, LC-031 | No deployment probe engine in Core; typed financial outcomes remain distinct from health. | Missing store prevents commitment success even when process is live. |
| OVL-139 | XO-68, XO-94, XO-104, XO-106, XO-108 | LC-023, LC-041 | Consume trusted authority evidence; no secret provisioning or rotation engine. | Missing production credentials cannot yield authenticated posting evidence. |
| OVL-140 | XO-07, XO-60, XO-68, XO-95, XO-97 | LC-023, LC-041 | Consume verified factor evidence bound to protected operation; no MFA implementation. | Replayed challenge cannot authorize a second protected effect. |
| OVL-141 | XO-60, XO-65, XO-68, XO-97 | LC-023, LC-041 | Require current scoped authority evidence under approved freshness policy. | Revoked grant cannot authorize a new commitment outside permitted freshness bounds. |
| OVL-142 | XO-68, XO-94, XO-95, XO-109 | LC-023, LC-041 | Consume session-derived authority evidence, not session lifecycle implementation. | Concurrent rotation cannot resurrect revoked authority for posting. |
| OVL-143 | XO-60, XO-68, XO-75, XO-94 | LC-023, LC-041, LC-029 | Bind grant evidence to scope and revision; no RBAC assignment store. | Colliding grant identifiers cannot substitute another book's authority. |
| OVL-144 | XO-60, XO-96 | LC-041, LC-009 | Consume typed authorization outcome; exact Money remains Common-owned. | Threshold above 2^53 with fractional difference must not be collapsed by float conversion. |
| OVL-146 | XO-68, XO-108, XO-109 | LC-023, LC-041 | No password hashing or recovery policy in Core; consume verified assurance evidence. | Recovery without mandatory assurance cannot authorize a protected effect. |
| OVL-147 | XO-07, XO-60, XO-68, XO-75, XO-94, XO-97 | LC-023, LC-041, LC-029 | Require operation-bound decision and fulfilled obligations; no second policy evaluator. | Conflicting deny or missing approval prevents protected commitment. |
| OVL-148 | XO-83 | LC-019, LC-009 | Validate exact recognized impairment effects and allocation evidence, not IAS 36 valuation models. | Loss allocation with missing evidence or nonconserved residual cannot be accepted as verified. |
| OVL-149 | XO-45, XO-51, XO-84 | LC-019, LC-009 | Consume versioned classification evidence; no instrument classification algorithm. | Unsupported classification cannot be represented as verified recognition. |
| OVL-150 | XO-54, XO-58, XO-84 | LC-019, LC-009 | Validate recognized impairment effects, not credit stage or probability models. | Missing scenario evidence cannot be substituted with zero loss. |
| OVL-151 | XO-45, XO-53, XO-54, XO-84 | LC-019, LC-009 | Validate exact recognized movements and measurement references; no effective-interest engine. | Fabricated market observation cannot establish verified valuation provenance. |
| OVL-152 | XO-84 | LC-019, LC-009 | Consume recognized obligation and measurement evidence, not probability or tax policy. | Missing obligation evidence cannot be represented as verified provision recognition. |
| OVL-153 | XO-84 | LC-019, LC-009 | Validate exact allocation conservation and recognized effects; no revenue recognition engine. | Residual allocation mismatch prevents complete verified effect set. |
| OVL-154 | XO-25, XO-90 | LC-019, LC-029, LC-009 | Validate recognized tax effects and reconciliation evidence; no tax rate or recoverability model. | Opening-to-closing tax movements must reconcile exactly without silently mixing balances and movements. |
| OVL-155 | XO-109, XO-111 | LC-023, LC-009 | No dependency classifier in Core; enforce approved lower-level dependency boundaries externally. | New nested package cannot bypass forbidden Core dependency checks. |
| OVL-157 | XO-111 | LC-043 | External graph qualification only; no new Core interface. | Incomplete resolved graph cannot pass architecture qualification. |
| OVL-158 | XO-12, XO-94, XO-95, XO-96, XO-97, XO-111 | LC-023, LC-009 | Keep Core independent of persistence and transport implementations. | Negative dependency fixture rejects a direct database import into Core. |
| OVL-159 | XO-95, XO-97, XO-111 | LC-023 | External operation ownership register; no route registry in Core. | Unattributed mutation route cannot pass ownership gate. |
| OVL-160 | XO-96, XO-97, XO-99, XO-111 | LC-023, LC-009 | Pure Core validation is not proof of authenticated route reachability. | Exported validator alone cannot qualify an end-to-end posting path. |
| OVL-161 | XO-109, XO-111 | LC-023 | External workspace maturity and membership tracking only. | Design-only package cannot be counted as implemented Core functionality. |
| OVL-162 | XO-94, XO-110, XO-111 | LC-023 | External locked build and conformance gates; no readiness claim from design alone. | Skipped mandatory backend test prevents qualification. |
| OVL-163 | XO-94, XO-97, XO-99 | LC-019, LC-023 | Require stable operation identity, payload equivalence and durable outcome evidence. | Concurrent changed-payload retry conflicts rather than returning unrelated receipt. |
| OVL-166 | XO-94, XO-97 | LC-019, LC-023, LC-041 | Bind protected period revision to commitment preconditions; no close policy engine. | Concurrent close and posting must resolve to an authorized serial order. |
| OVL-167 | XO-67, XO-94, XO-97, XO-109 | LC-019, LC-023 | Validate complete financial effect set and durable receipt contract; orchestration external. | Crash between journal and required business state cannot be reported as atomic success. |
| OVL-169 | XO-94, XO-97, XO-109 | LC-023, LC-029 | Verify recovered history and receipt evidence; database recovery execution external. | Acknowledged commitment missing after restoration fails recovery qualification. |
| OVL-170 | XO-97, XO-99, XO-100, XO-101, XO-109, XO-111 | LC-023, LC-031 | Keep financial semantics independent of app composition and transport assembly. | Local and server profiles cannot apply different financial invariants to identical evidence. |
| OVL-171 | XO-60, XO-111 | LC-041, LC-009 | Reuse Common exact typed values; no ABAC predicate engine. | Currency mismatch cannot satisfy monetary authorization threshold. |
| OVL-172 | XO-63, XO-73, XO-75, XO-97 | LC-023, LC-031, LC-041 | Consume authoritative membership evidence; no membership or replication ownership. | Synchronized stale membership cannot override revocation policy. |
| OVL-173 | XO-96, XO-97, XO-99, XO-111 | LC-023, LC-009 | Use one typed validation contract across native and HTTP dispatch. | Equivalent recognized inputs cannot diverge because of transport-specific rounding. |
| OVL-175 | XO-68, XO-111 | LC-041 | External identity document consolidation only; no new Core interface. | Supersession must preserve original identity requirements and provenance. |
| OVL-176 | XO-68, XO-111 | LC-041 | External canonical document path governance only. | Renamed reference cannot create a competing identity authority. |
| OVL-177 | XO-68, XO-97 | LC-019, LC-023, LC-041 | Consume authenticated evidence and policy obligations; no authentication engine. | Caller assertion without verified evidence cannot authorize recognized effects. |
| OVL-180 | XO-60, XO-68, XO-75, XO-97 | LC-023, LC-041 | Require complete operation-bound enforcement evidence; no policy enumeration in Core. | Incomplete policy enumeration cannot produce verified permit evidence. |
| OVL-181 | XO-60, XO-75, XO-97 | LC-023, LC-041 | Do not invent integration API; retain conditional evidence boundary until source contract verified. | Unknown contract version prevents interface qualification. |
| OVL-182 | XO-60, XO-63, XO-73, XO-75, XO-97 | LC-023, LC-031, LC-041 | Consume scoped membership revision and authority evidence; no book lifecycle engine. | Revoked membership cannot be replaced by stale offline membership evidence. |
| OVL-183 | XO-63, XO-68, XO-73, XO-94 | LC-023, LC-031, LC-041, LC-029 | Verify scoped snapshot commitments and restoration equivalence; no backup or encryption engine. | Wrong-book or incomplete snapshot cannot pass activation verification. |


## External finding qualification — batch 5
The next 40 external findings are reviewed below. Original ownership and acceptance in 88.13 remain binding. XO links are candidate supporting contracts selected from explicit finding references, not verified dependency paths or exhaustive owner assignments. External-only scenarios are enforced externally; no new Core APIs are authorized. All acceptance evidence remains pending.

| Finding | Supporting ownership references | LC anchors | Qualified Core boundary | Additional acceptance scenario |
|---|---|---|---|---|
| OVL-185 | XO-08, XO-60, XO-63, XO-65, XO-71 | LC-041 | Consume applicable book and protective decision evidence; entitlement is not financial authority. | New book type cannot bypass scoped posting authorization or require a new kernel policy engine. |
| OVL-187 | XO-03 (conditional recognition boundary) | LC-019, LC-009 | Validate recognized measurement effects and versioned evidence, not valuation algorithms. | Unsupported measurement basis cannot pass verified recognition even when journal balances. |
| OVL-189 | XO-63, XO-73, XO-75, XO-94, XO-95, XO-99 | LC-023, LC-031, LC-041 | Require scoped current authority; association and membership remain external. | Stale replicated membership cannot authorize a cross-book commitment. |
| OVL-190 | XO-75, XO-94, XO-95, XO-97 | LC-023, LC-041 | Bind scope to intent, preconditions and receipt; storage isolation remains Database-owned. | Identical operation IDs in separate tenants cannot disclose or substitute receipts. |
| OVL-194 | XO-62, XO-63, XO-67, XO-70, XO-72 | LC-029 | No financial measure nudges or dashboard policy in Core; distinguish integrity diagnostics from advice. | Operational integrity failure may be reported without introducing financial threshold recommendations. |
| OVL-196 | XO-63, XO-94 | LC-019, LC-023, LC-029 | Require eligible account evidence; no chart initialization in Core. | Missing control account refuses complete posting rather than inventing an account. |
| OVL-197 | XO-94, XO-111 | LC-019, LC-023, LC-029, LC-009 | Consume resolved immutable account identity and purpose evidence; no role resolver in Core. | Renaming an account preserves valid posting while ambiguous purpose evidence refuses. |
| OVL-198 | XO-94, XO-104, XO-106, XO-109 | LC-023 | Define persistence capability preconditions, not backend selection. | Backend lacking required atomic capability cannot acknowledge successful commitment. |
| OVL-199 | XO-94, XO-108 | LC-023, LC-041 | Verify historical equivalence across migration; schema execution remains external. | Interrupted migration cannot activate a history missing acknowledged entries. |
| OVL-200 | XO-44, XO-52 | LC-019, LC-029, LC-009 | Validate exact recognized currency effects and dated rate references, not rate selection. | Rate revision cannot silently reinterpret a previously committed exchange difference. |
| OVL-201 | XO-97, XO-109 | LC-019, LC-023, LC-029 | Expose verified history revision and effective-time semantics, not statement generation. | Open-period report can reference committed revision without treating pending effects as committed. |
| OVL-202 | XO-63, XO-98, XO-102, XO-109 | LC-019, LC-023 | Require stable operation identity and durable receipt for recognized automated effects. | Repeated initialization and scheduled execution cannot duplicate a journal. |
| OVL-203 | XO-63, XO-70 | LC-019, LC-029 | Supply exact scoped financial facts; measure evaluation remains external. | Missing source evidence cannot become a verified zero measure. |
| OVL-204 | XO-02, XO-77, XO-96, XO-110, XO-111 | LC-009 | Use Common exact types and independent specification vectors; no alternate monetary implementation. | Independent Rust vectors detect rounding loss without relying on obsolete Python oracle. |
| OVL-205 | XO-97, XO-109, XO-111 | LC-023, LC-009 | Preserve one canonical Money and identifier contract; package governance external. | Proposed package split cannot introduce a competing authoritative monetary representation. |
| OVL-206 | XO-61, XO-65, XO-104, XO-106, XO-109, XO-111 | LC-023 | Keep financial validation topology-independent; no route catalogue in Core. | Identical evidence yields identical validation across deployment profiles. |
| OVL-207 | XO-75, XO-94, XO-95, XO-96, XO-97, XO-99, XO-111 | LC-023, LC-041, LC-009 | Require canonical typed operation identity and exact interchange; transport and pagination external. | Retry through alternate transport preserves payload identity and durable outcome. |
| OVL-208 | XO-36, XO-69, XO-71 | LC-019 | Validate recognized external payment facts only; no custody or execution authority. | External payment notification alone cannot fabricate a committed financial receipt. |
| OVL-209 | XO-65, XO-68, XO-69, XO-95, XO-97 | LC-023, LC-041 | No deferred developer product API in Core; integration governance external. | Unapproved product scope cannot become a mandatory kernel dependency. |
| OVL-210 | XO-02, XO-77, XO-111 | LC-009 | External index normalization only; no new Core interface. | All original calculation finding identifiers survive canonical index consolidation. |
| OVL-216 | XO-94, XO-97 | LC-019, LC-023 | Consume scoped draft identity when required; draft lookup remains Database-owned. | Large draft population cannot cause promotion of a different draft or false absence. |
| OVL-217 | XO-94, XO-97 | LC-019, LC-023 | Bind draft revision and consumption to complete commitment plan. | Concurrent edit and promotion cannot commit stale draft effects or duplicate receipt. |
| OVL-218 | XO-94, XO-97 | LC-019, LC-023 | Preserve typed failure versus absence in commitment outcomes. | Unavailable backend cannot be treated as absent draft and trigger alternate posting. |
| OVL-224 | XO-94, XO-97 | LC-019, LC-023 | Require atomic effect, draft consumption and receipt evidence for applicable variants. | Crash after draft consumption cannot leave an acknowledged incomplete financial effect. |
| OVL-228 | XO-94 | LC-019, LC-023, LC-009 | Require validated effective period and revision; Calendar parsing external. | Invalid date or concurrent closure cannot bypass posting preconditions. |
| OVL-230 | XO-94, XO-97 | LC-019, LC-023 | Verify durable receipt binding and complete effect set across supported variants. | Lost response followed by retry returns original outcome without duplicate effects. |
| OVL-231 | XO-94, XO-97, XO-109 | LC-023 | Distinguish safe rejection from uncertain commitment; retry scheduling external. | Unknown outcome cannot be retried as new operation before durable resolution. |
| OVL-233 | XO-94, XO-97 | LC-019, LC-023, LC-041, LC-029 | Bind authorized period transition evidence to revision and protected posting preconditions. | Stale reopen evidence cannot authorize append after a later closure. |
| OVL-234 | XO-94 | LC-019, LC-023, LC-009 | Require validated period evidence; no capped historical period lookup or closure policy in Core. | Closure outside a paginated window still prevents unauthorized posting. |
| OVL-238 | XO-94, XO-97 | LC-019, LC-023 | Validate recognized depreciation effects and stable recognition identity, not asset calculation. | Concurrent depreciation of same authorized asset-period cannot commit twice. |
| OVL-240 | XO-94, XO-97 | LC-019, LC-023 | Validate exact scheduled release effect and transition evidence; schedule policy external. | Concurrent release cannot consume the same recognized entitlement twice. |
| OVL-241 | XO-94, XO-97 | LC-019, LC-023, LC-029 | Verify original journal linkage and restoration equivalence; no new posting for register-only repair. | Ambiguous original evidence refuses restoration; successful repair leaves journal unchanged. |
| OVL-243 | XO-94, XO-97 | LC-019, LC-023, LC-009 | Validate exact allocation conservation and versioned release evidence; timing policy external. | Partial reporting does not force release or closure; duplicate release conflicts. |
| OVL-244 | XO-94, XO-97 | LC-019, LC-023, LC-029 | Require explicit historical linkage for register-only repair; legacy inference external. | Conflicting historical links cannot justify new cash or journal movement. |
| OVL-250 | XO-14, XO-94, XO-97, XO-98 | LC-019, LC-023 | Require durable commitment receipt for each recognized automated asset effect. | Interrupted run cannot mark an asset-period financially complete without its receipt. |
| OVL-251 | XO-94, XO-97, XO-98, XO-109 | LC-023 | Preserve typed committed, refused and uncertain outcomes; run checkpoints external. | Resume after lost response resolves original operation before further posting. |
| OVL-252 | XO-97, XO-98 | LC-023 | Require complete evidence for any claimed atomic effect set; population enumeration external. | Malformed or incomplete eligible snapshot cannot qualify whole-run completion. |
| OVL-254 | XO-94, XO-98 | LC-023 | Bind stable asset-period recognition identity to financial operation; indexing external. | Concurrent duplicates across large paginated register produce at most one authorized effect. |
| OVL-255 | XO-16 | LC-019, LC-009 | Validate exact recognized amounts and evidence; physical disposal and rate policy external. | Fully depreciated active asset is not silently treated as disposed; invalid rate cannot become zero. |
| OVL-256 | XO-73, XO-94, XO-97 | LC-023, LC-031, LC-041 | Bind immutable envelope identity, scope and digest to operation evidence; replication external. | Same scoped ID with changed content conflicts; identical retry resolves original receipt. |


## External finding qualification — batch 6
The remaining 38 external findings are reviewed below. Original ownership and acceptance in 88.13 remain binding. XO links are candidate supporting contracts selected from explicit finding references, not verified dependency paths or exhaustive owner assignments. External-only scenarios are enforced externally; no new Core APIs are authorized. All acceptance evidence remains pending.

| Finding | Supporting ownership references | LC anchors | Qualified Core boundary | Additional acceptance scenario |
|---|---|---|---|---|
| OVL-257 | XO-73, XO-75, XO-97 | LC-023, LC-031, LC-041 | Require authoritative scope before exposing financial sequence evidence; empty requests confer no authority. | Unauthorized empty and nonempty requests return no financial head or receipt evidence. |
| OVL-258 | XO-68, XO-73, XO-94 | LC-023, LC-031, LC-041 | Keep metadata merge outside Core; immutable financial commitments cannot be overwritten by metadata policy. | Concurrent metadata changes leave committed financial bytes and protected key references unchanged. |
| OVL-260 | XO-73, XO-94, XO-97 | LC-023, LC-031, LC-029 | Require complete financial effect and durable outcome evidence for any claimed atomic batch; replication orchestration external. | Failure between financial and replication writes cannot yield a falsely complete batch receipt. |
| OVL-261 | XO-73, XO-94, XO-109 | LC-023, LC-031 | Consume exact scoped sequence evidence; allocation remains Database-owned. | Concurrent allocation cannot bind two distinct committed entries to the same authoritative sequence. |
| OVL-262 | XO-73, XO-94 | LC-023, LC-031 | Bind financial preconditions to expected revisions; conflict planning external. | Two plans based on the same protected revision cannot both consume it. |
| OVL-263 | XO-73 | LC-031 | Require current evidence for each dependent financial transition; batch state tracking external. | Three successive revisions cannot validate the third against the first when the second changed its preconditions. |
| OVL-265 | XO-73, XO-94 | LC-023, LC-031, LC-009 | Use Common exact checked sequence and version types; no fractional coercion. | Malformed or overflowing version evidence refuses validation rather than wrapping or defaulting. |
| OVL-266 | XO-63, XO-73 | LC-031, LC-041 | Refuse destructive financial conflict resolution; nonfinancial merge policy external. | A newer timestamp cannot overwrite a committed journal or silently authorize a changed draft. |
| OVL-267 | XO-60, XO-73, XO-75, XO-94, XO-97 | LC-023, LC-031, LC-041 | Bind verified scope to financial intent and receipt; Database enforces every mutation door. | A valid receipt from another Book cannot authorize or verify this operation. |
| OVL-268 | XO-75, XO-94, XO-97 | LC-023, LC-041, LC-029 | No cross-Book discovery engine in Core; only consume explicitly authorized scoped evidence. | Membership discovery cannot expose unrelated financial history through verification interfaces. |
| OVL-269 | XO-73, XO-94 | LC-023, LC-031, LC-041 | Require immutable committed identity and scope; generic record mutation external. | Changing stored ownership or identity cannot preserve a valid commitment binding. |
| OVL-270 | XO-75, XO-95, XO-97, XO-99 | LC-023, LC-041 | No route exemptions in Core; require applicable verified authority evidence regardless of transport. | An exempt route prefix cannot substitute for financial authorization evidence. |
| OVL-271 | XO-75, XO-95, XO-97, XO-99, XO-109 | LC-023, LC-041 | Require trusted operation-bound actor and scope; credential verification external. | Forged client headers cannot satisfy the financial authorization precondition. |
| OVL-272 | XO-63, XO-75, XO-94, XO-97, XO-99 | LC-023, LC-041 | Require existing authorized financial scope; bootstrap lifecycle external. | Ordinary posting cannot create a missing Book as a side effect of validation. |
| OVL-273 | XO-75, XO-94, XO-97 | LC-023, LC-041 | Bind immutable financial identity to scope and canonical content; backend field enforcement external. | Mismatched indexed and serialized identity cannot qualify a financial record as verified. |
| OVL-274 | XO-73, XO-94, XO-97 | LC-023, LC-031 | Require revision-bound commitment preconditions; compare-and-update execution external. | A stale financial plan cannot receive a successful durable receipt after a competing update. |
| OVL-276 | XO-73, XO-94, XO-97 | LC-023, LC-031 | Use bounded resumable financial verification with explicit completeness; indexed queries external. | Exhausting a page budget cannot produce a complete-history verification result. |
| OVL-277 | XO-94 | LC-023, LC-029 | Consume canonical scoped read identities and snapshot evidence; cursor implementation external. | A mismatched record identity or missing page prevents complete financial verification. |
| OVL-280 | XO-94 | LC-019, LC-023, LC-029 | Require unambiguous resolved account evidence; chart numbering policy external. | Duplicate account numbers cannot cause silent selection of a different account for posting. |
| OVL-282 | XO-94 | LC-023, LC-041 | Refuse inconsistent canonical financial identity evidence; global record policy external. | Stored scope or ID disagreement with committed content prevents verified history. |
| OVL-283 | XO-94, XO-109 | LC-023, LC-029 | Require historical equivalence and supported schema evidence before activation; migration execution external. | Interrupted rollback cannot qualify a mixed schema/version state as recovered financial history. |
| OVL-284 | XO-94, XO-109 | LC-023 | No connection pool in Core; consume typed persistence outcomes and execution budgets. | Connection timeout cannot be translated into a successful or absent financial commitment. |
| OVL-285 | XO-73, XO-94, XO-109 | LC-023, LC-031 | Require explicit authoritative ordering evidence; timestamps alone do not establish causality. | Equal timestamps or clock regression cannot silently omit a committed entry from verified history. |
| OVL-286 | XO-94, XO-108 | LC-023, LC-041 | No transport implementation in Core; require trusted provenance where financial evidence crosses boundaries. | An unverified remote connection cannot be used to claim trusted financial persistence evidence. |
| OVL-287 | XO-73, XO-94, XO-109 | LC-023, LC-031 | Distinguish initial sequence from missing or unavailable evidence. | Failed sequence retrieval cannot be interpreted as genesis or permit a conflicting append. |
| OVL-288 | XO-63, XO-68, XO-73, XO-75, XO-94, XO-97 | LC-023, LC-031, LC-041, LC-029 | Require valid scope and authority before financial activation; bootstrap orchestration external. | Partially initialized Book cannot accept an authoritative financial commitment. |
| OVL-289 | XO-73, XO-75, XO-94, XO-97 | LC-023, LC-031, LC-041, LC-029 | Consume current membership authority evidence; owner transition policy external. | A revoked or superseded owner revision cannot authorize a new financial commitment. |
| OVL-290 | XO-68, XO-73, XO-75, XO-94, XO-97 | LC-023, LC-031, LC-041, LC-029 | Require applicable activation and authority evidence; invitation and key delivery external. | An incomplete encrypted membership activation cannot authorize financial posting. |
| OVL-291 | XO-68, XO-73, XO-75, XO-94, XO-97 | LC-023, LC-031, LC-041, LC-029 | Bind applicable device and principal authority evidence to operation scope; enrolment external. | A revoked device cannot claim current shared financial authority using an old enrolment receipt. |
| OVL-292 | XO-73, XO-75, XO-94, XO-97 | LC-023, LC-031, LC-041, LC-029 | Require valid authority revision and durable financial outcomes; departure and audit orchestration external. | A stale membership after departure cannot authorize a shared append under the approved authority policy. |
| OVL-293 | XO-73, XO-94, XO-97, XO-109 | LC-023, LC-031 | Require complete scoped verification windows and explicit continuation; sync pagination external. | Malformed cursor or interrupted traversal cannot yield a complete verified financial history. |
| OVL-294 | XO-68, XO-97, XO-99 | LC-023, LC-041 | Consume verified actor evidence, not raw ingress assertions. | Identical forged headers across direct and gateway ingress cannot satisfy financial authorization. |
| OVL-295 | XO-75, XO-97, XO-99 | LC-023, LC-041 | Bind target Book to operation evidence; invitation exceptions external. | Header and path scope disagreement cannot authorize posting to either unintended Book. |
| OVL-296 | XO-94, XO-99 | LC-023, LC-041 | No API cursor implementation in Core; require scope and snapshot binding for supplied history evidence. | A cursor from another Book cannot establish completeness of the target financial history. |
| OVL-297 | XO-94, XO-99, XO-109 | LC-023, LC-041 | Return typed redacted financial errors; public envelope and protected diagnostics external. | Backend failure cannot leak credentials or private financial content through Core diagnostics. |
| OVL-298 | XO-94, XO-97, XO-99, XO-109 | LC-023 | Require declared persistence capabilities for authoritative commitment; backend selection external. | Read-only legacy storage cannot issue a valid authoritative financial commitment receipt. |
| OVL-299 | XO-94, XO-99, XO-109 | LC-023, LC-029 | Verify complete historical commitments and restoration equivalence; export enumeration external. | A truncated large migration cannot qualify as complete even if its exported subset balances. |
| OVL-300 | XO-94, XO-97, XO-99, XO-109 | LC-023, LC-029 | Require verified recovery and explicit activation evidence; migration lifecycle external. | Failure before verification leaves destination nonauthoritative and preserves original financial history. |



## Comprehensive semantic consistency — section 88.39

These controlling interpretations refine existing obligations; no prior requirement is removed. Acceptance remains pending execution.

- **SC-01:** Common Money is arbitrary precision; six decimal places constrain the active interchange profile only. Legacy ten-place float behavior is historical, not new posting authority. Acceptance: Reject nonzero seventh fractional digit at old wire boundary; preserve exact internal value and historical bytes.
- **SC-02:** Currency identity includes version and denomination; exact rational subdivision metadata does not authorize a second Money representation. Nonterminating decimal conversion requires explicit approved policy. Acceptance: A redenomination or one-third subdivision cannot silently change committed amount or currency.
- **SC-03:** Allocation residual is an explicit conserved component, not an unrecorded tolerance. If posted, it must be included exactly once in the complete effect set. Acceptance: Reject allocations whose rounded parts plus authorized residual do not equal the original.
- **SC-04:** Full reversal matches original line multiset with exchanged sides and atomic uniqueness. Partial reversal remains conditional; compensation is a new authorized operation. Acceptance: Two concurrent full reversals cannot both commit; aggregated lines cannot substitute for exact multiplicity.
- **SC-05:** Validation certificate binds intent and preconditions, not durability. Only authoritative persistence execution can supply durable receipt evidence; Core verifies its binding. Acceptance: Crash after validation but before persistence must not return committed status.
- **SC-06:** Unknown outcome is not rejection. Retry requires authoritative outcome resolution or atomic idempotency enforcement; receipt disclosure requires current authorization. Acceptance: Lost response plus revoked actor must not duplicate effects or disclose receipt.
- **SC-07:** Standalone offline authority is distinct from provisional shared-scope processing. Finality requires evidence under the applicable authority and participant protocol. Acceptance: Partitioned stale epoch cannot produce final shared-scope commitment.
- **SC-08:** Effective date and recording order are independent. Arbitrary reporting windows do not imply permission to post into a protected period. Acceptance: Backdated adjustment changes applicable report view without rewriting prior recording order.
- **SC-09:** Digest validity, completeness, trusted anchor and activation are distinct claims. Core verifies evidence; external recovery owns restoration and activation. Acceptance: Valid digest of incomplete history cannot establish complete trusted recovery.
- **SC-10:** Resource exhaustion is explicit incomplete verification, not success. Resume binds prior coverage, profile, scope and cumulative budget. Acceptance: Resuming after exhaustion cannot reset cumulative accounting or skip unchecked records.
- **SC-11:** Identity, access and protective policy decisions are external authoritative evidence. Core binds evidence to operation and scope; it does not infer permission from balanced entries. Acceptance: Valid balanced journal with mismatched scope or stale authorization refuses commitment eligibility.
- **SC-12:** Independent verification is not a competing production writer. Design traceability and proposed scenarios are not executable evidence or D4 qualification. Acceptance: Missing backend fault-injection results block D4 even if every design identifier is mapped.


## Interface and ownership consistency — section 88.40

Controlling design interpretations; executable acceptance pending.

- **SC-13 — Validated types:** Public raw inputs and decoded evidence are untrusted; only the canonical validator constructs a validated posting. Private fields and controlled constructors preserve bindings; deserialization must revalidate, not restore authority. Acceptance: Attempt to deserialize a forged validated posting or mutate its amount after validation; neither can yield a usable plan. (Main design: 41.1–41.3; 12–13; 75.)
- **SC-14 — Shared type ownership:** Common owns Money, shared identifiers and primitive versions; Core owns ledger-specific semantic wrappers and predicates. Wrappers preserve exact values and do not introduce independent monetary arithmetic or identity generation. Acceptance: Round-trip a large exact amount and typed identifier through Core without conversion to float or a second monetary representation. (Main design: 14; 41; 44; XO-01.)
- **SC-15 — Commitment interface:** Pure preparation binds the validated effect set and expected state. Database executes the complete plan atomically; receipt verification checks evidence rather than minting a receipt. Final signature names remain subject to consumer review. Acceptance: A caller with only a prepared plan cannot obtain a committed outcome without authoritative persistence evidence. (Main design: 41.2; 75; 83.)
- **SC-16 — Dependency direction:** Core cannot import Services, Database, domains, Platform or Application, directly or through transitive dependencies. Services database exception does not propagate to Core. Proposed Common specialists require classification approval. Acceptance: Reject a resolved Core dependency graph that reaches Database through an intermediate helper or enabled feature. (Main design: 44; 84–85; ADR-002/003/009.)
- **SC-17 — Canonical schema ownership:** Common supplies generic encoding primitives, Core specifies financial commitment schema, Wire maps transport. Transport normalization cannot alter committed semantics or substitute transport bytes for historical commitment bytes. Acceptance: Different transport encodings of equivalent inputs yield the same commitment under the same profile; historical bytes remain verifiable. (Main design: 21; 35; 41.3.)
- **SC-18 — Version dispatch:** Select canonicalization and hash rules by explicit supported historical profile; do not fall back to current rules on unknown versions. Preserve meaningful order, multiplicity and absent/null distinctions as specified by that profile. Acceptance: Unknown profile refuses verification; reordered meaningful movements cannot pass by accidental sorting. (Main design: 21; 22; 60; 65.)
- **SC-19 — Error propagation:** Core exposes typed deterministic failures; Wire and Application map them to the existing error envelope without losing refusal, incomplete verification or uncertain commitment semantics. Proposed codes require existing convention review. Acceptance: A backend timeout after possible commit is not mapped to definite rejection or successful commitment. (Main design: 36; 41.3; ADR-004.)
- **SC-20 — Concurrency interface:** Plan binds all financial read dependencies and effect set; persistence protects them through invariant-preserving isolation. Core specifies predicates, not locks or MVCC. Fresh context is required when dependencies change. Acceptance: Concurrent period closure and posting cannot both succeed in an ordering that violates period eligibility. (Main design: 24; 25; 83.)
- **SC-21 — Retry and resource interface:** Runtime owns scheduling and cancellation; Core receives explicit deterministic budgets and context. Retry equivalence uses the canonical idempotency predicate. Cancellation does not establish rollback or reset cumulative verification budget. Acceptance: Cancel after possible commit, retry same identity and resolve outcome without duplicate effects or falsely reporting rollback. (Main design: 13; 24; 32; 41.)
- **SC-22 — Trust boundary:** External identity and policy decisions are evidence bound to actor, operation, scope and applicable revision. Core does not implement policy evaluation; Application and persistence enforce authoritative context and commit-time conditions. Acceptance: A valid decision for another operation or obsolete authority revision cannot authorize this plan. (Main design: 28; 42.4; 77.)
- **SC-23 — Verification interface:** Verification report distinguishes checked range, completeness, predicate results and independent trust. A valid partial proof or digest cannot imply full history coverage; read errors must propagate rather than terminate iteration as success. Acceptance: Inject a read failure between valid records; report incomplete or error, never complete verified history. (Main design: 34; 41.1; 64.)
- **SC-24 — Consumer migration:** Existing facades remain historical compatibility surfaces until approved migration. No new authoritative float path; breaking changes require approved version and consumer transition. Verify actual consumers before choosing final signatures. Acceptance: Legacy input cannot bypass exact validation; incompatible change without version and consumer evidence blocks release. (Main design: 41.3; 35; 65; ADR-004.)
- **SC-25 — Single implementation ownership:** Historical alias paths preserve obligations but are not additional physical implementations. Facades delegate to canonical predicates; independent test oracles are not production authorities. Acceptance: Architecture and call-path review finds two production balance or reversal predicates; qualification fails even if outputs agree on samples. (Main design: 87; 88.14–88.18; 85.)
- **SC-26 — Diagnostics boundary:** Core returns safe structured diagnostic values and stable semantic categories; external monitoring owns collection and alerts. Detailed evidence disclosure requires external authorization; no raw confidential journal in public errors. Acceptance: Trigger cross-scope validation failure and inspect public error and telemetry for leaked financial data. (Main design: 36; 28; 42.)


## Physical responsibility uniqueness — section 88.41

- **SC-27:** `posting/batch/dependencies.rs` / `transaction/dependencies.rs`. Consolidate delegation-only path. Batch supplies its dependency graph to the canonical graph validator; preserve batch scope and cycle rejection. Acceptance (pending): A cyclic batch fails through the same predicate as a cyclic transaction.
- **SC-28:** `transaction/effect.rs` / `posting/effect.rs`. Consolidate delegation-only path. Transaction envelope references the canonical exact financial effect; no second effect type or arithmetic. Acceptance (pending): A substituted effect cannot pass transaction binding; exact amount survives without conversion.
- **SC-29:** `posting/verification/receipt_binding.rs` / `transaction/verification/outcome.rs`. Consolidate delegation-only path. Posting supplies expected intent and effects to canonical outcome verification; never infer durability from preparation. Acceptance (pending): Receipt for a different effect set or scope fails.
- **SC-30:** `transaction/idempotency/receipt_binding.rs` / `transaction/verification/outcome.rs`. Retain distinct composition candidate: bind prior outcome to original operation and payload using canonical receipt verification; do not implement receipt checks again. Acceptance (pending): Valid receipt for a different operation fails retry equivalence.
- **SC-31:** `posting/provenance.rs` / `transaction/provenance.rs`. Retain pending type review: posting binds source recognition evidence; transaction binds envelope-level authority and operation provenance. Shared fields must reuse types; no independent authority engine. Acceptance (pending): Correct transaction authority with substituted source evidence fails posting binding.
- **SC-32:** `recovery_contracts/snapshot_verification.rs` / `persistence_contracts/snapshot_contract.rs`. Retain composition candidate only for recovery-specific history coverage and snapshot linkage; delegate snapshot predicates. Do not equate a valid snapshot with activation eligibility. Acceptance (pending): Valid snapshot with missing subsequent history cannot establish complete recovery.
- **SC-33:** `resource_management/streaming_budget.rs` / `resource_management/consumption.rs`. Retain streaming composition candidate: cumulative accounting across chunks uses one consumption mechanism; no separate resettable budget. Acceptance (pending): Split identical work into chunks; total consumption and exhaustion semantics remain equivalent.
- **SC-34:** `resource_management/verification.rs` / `verification/completeness.rs`. Retain resource-specific evidence predicate; completeness composes its result with history and requested coverage, not a second resource counter. Acceptance (pending): Work within budget but missing records cannot be declared complete.
- **SC-35:** `canonicalisation/verification.rs` / `canonicalisation/encoding.rs`. Retain verification composition for supplied historical bytes; use canonical versioned encoding and compare evidence without independent serializer. Acceptance (pending): Unknown historical format or changed meaningful ordering cannot pass.
- **SC-36:** `verification/recovery_verifier.rs` / `recovery_contracts/activation_verification.rs`. Retain portable recovery composition distinct from activation gate, as in 88.18; reuse all canonical predicates. Acceptance (pending): Portable verification succeeds for requested coverage but activation is refused when authority evidence is absent.
- **SC-37:** `verification/scope_verifier.rs` / `invariants/scope/cross_scope.rs`. Retain scope composition across book, organisation, account and cross-scope predicates; never treat cross-scope check alone as complete. Acceptance (pending): Substituted account within otherwise valid organisation and book fails.
- **SC-38:** `verification/evidence_bundle_verifier.rs` / `verification/report.rs`. Retain orchestration candidate; report is result model, not independent verifier. Dispatch requested guarantees to canonical predicates and preserve incomplete results. Acceptance (pending): One successful proof cannot mask an unsupported requested guarantee.


## Monetary and distributed responsibility uniqueness — section 88.42

- **SC-39:** `src/monetary/rounding/conservation.rs` / `src/monetary/conservation.rs`. Consolidate delegation-only path; rounding evidence retains policy and residual binding, but exact conservation is checked by the canonical predicate. Acceptance (pending): A residual omitted from rounded allocations fails exact conservation.
- **SC-40:** `src/monetary/sign.rs` / `src/invariants/double_entry/line_structure.rs`. Retain only as composition candidate if a monetary profile requires sign interpretation distinct from conventional debit/credit; conventional line structure and non_negative predicates remain authoritative. Acceptance (pending): A negative debit cannot become valid through an alternative sign interpretation.
- **SC-41:** `src/journal/identity.rs` / `src/invariants/identity/journal_identity.rs`. Retain composition candidate only for journal envelope identity and source/line bindings; reuse canonical identity checks. Acceptance (pending): Duplicate line identity fails even with a unique journal identity.
- **SC-42:** `src/accounting_constraints/verification.rs` / `src/accounting_constraints/evaluation.rs`. Retain reporting boundary only if it adds evidence coverage distinct from evaluation; evaluation owns predicate composition and unknown constraint refusal. Acceptance (pending): An unsupported recognition constraint cannot be reported verified.
- **SC-43:** `src/concurrency_contracts/write_effects.rs` / `src/posting/effect_set.rs`. Retain only for concurrency-specific write footprint and dependency binding; no second effect set or plan. Acceptance (pending): A changed write footprint invalidates the expected-state evidence.
- **SC-44:** `src/persistence_contracts/predecessor_requirements.rs` / `src/integrity/history/predecessor.rs`. Retain backend obligation boundary for atomic predecessor protection; delegate actual predecessor comparison. Acceptance (pending): A valid predecessor at preparation but stale at commit must conflict.
- **SC-45:** `src/distributed_contracts/fencing_requirements.rs` / `src/concurrency_contracts/fencing.rs`. Retain only for distributed authority and participant applicability; fence comparison uses canonical concurrency predicate. Acceptance (pending): An obsolete authority epoch cannot establish distributed finality.
- **SC-46:** `src/offline_contracts/duplicate_equivalence.rs` / `src/transaction/idempotency/duplicate_equivalence.rs`. Consolidate delegation-only path; offline origin binding supplies canonical scoped identity and payload, without redefining equivalence. Acceptance (pending): Same offline operation with changed payload is conflicting reuse, not a retry.
- **SC-47:** `src/offline_contracts/history_segment.rs` / `src/distributed_contracts/replication/segment_contract.rs`. Consolidate delegation-only path; offline transport references canonical segment contract and separately supplies authority and origin evidence. Acceptance (pending): An imported segment with a missing boundary cannot become complete by offline relabeling.
- **SC-48:** `src/offline_contracts/local_ledger_identity.rs` / `src/distributed_contracts/ledger_identity.rs`. Consolidate delegation-only path; permanent lineage is unchanged by device or connectivity transition. Acceptance (pending): Reconnection cannot silently substitute a new lineage identity.
- **SC-49:** `src/offline_contracts/conflict_classification.rs` / `src/concurrency_contracts/conflict_classification.rs`. Retain composition candidate only for combining canonical concurrency and divergent-history categories with offline authority status; no independent conflict resolver. Acceptance (pending): A divergent committed branch cannot be resolved by treating it as a stale draft.
- **SC-50:** `src/offline_contracts/replica_identity.rs` / `src/distributed_contracts/replica_reference.rs`. Consolidate delegation-only path; device identity and delegated authority remain distinct evidence from replica reference. Acceptance (pending): A valid replica reference alone cannot authorize posting.


## Portable, recovery and integrity ownership — section 88.43

- **SC-51:** `src/interoperability/history_segment.rs` / `src/distributed_contracts/replication/segment_contract.rs`. Consolidate. Portable envelope references canonical segment; preserve declared coverage and boundary evidence. Acceptance (pending): A missing predecessor fails portable and replication verification alike.
- **SC-52:** `src/interoperability/migration_equivalence.rs` / `src/compatibility/verification.rs`. Consolidate. Use canonical pre/post migration comparison; portable transport supplies evidence without a second equivalence algorithm. Acceptance (pending): Equal totals with changed record identity fail equivalence.
- **SC-53:** `src/compatibility/version_negotiation.rs` / `src/interoperability/version_negotiation.rs`. Consolidate. One pure compatibility selection rule; transport negotiation remains external and historical verification uses recorded version. Acceptance (pending): Unsupported version cannot silently downgrade.
- **SC-54:** `src/verification/recovery_verifier.rs` / `src/recovery_contracts/activation_verification.rs`. Consolidate. Route activation requests to canonical activation checks; general recovery requests compose recovery predicates through verification entry point, not activation alone. Acceptance (pending): Valid backup without complete replay cannot authorize activation.
- **SC-55:** `src/compatibility/legacy_hash_chain.rs` / `src/integrity/hash_chains/legacy.rs`. Consolidate. Historical format implementation owns original hash semantics; compatibility facade only if consumer evidence warrants it. Acceptance (pending): Legacy bytes verify under recorded version, never rewritten current encoding.
- **SC-56:** `src/verification/scope_verifier.rs` / `src/invariants/scope/cross_scope.rs`. Consolidate. Dispatch requested scope checks to canonical book, organisation, account and cross-scope predicates; preserve coverage reporting at verification entry point. Acceptance (pending): Matching account identifier in a different Book fails.
- **SC-57:** `src/reconciliation_contracts/balance_evidence.rs` / `src/balance_integrity/verification.rs`. Retain conditional. Reconciliation binds external observation and cutoff to verified ledger balance; canonical balance verification owns arithmetic. Acceptance (pending): Equal balances at different cutoffs cannot establish reconciliation.
- **SC-58:** `src/security_contracts/integrity_requirements.rs` / `src/integrity/commitment.rs`. Retain conditional. Security supplies required evidence profile; commitment verification owns digest semantics; neither substitutes authorization for integrity. Acceptance (pending): Authentic authorization with altered committed bytes fails.
- **SC-59:** `src/performance/streaming_commitments.rs` / `src/integrity/hash_chains/verification.rs`. Retain conditional. Streaming composition must preserve versioned ordering and cumulative resource budget; no alternative hash predicate. Acceptance (pending): Chunk boundary changes cannot change verification result for identical ordered history.
- **SC-60:** `src/performance/incremental_verification.rs` / `src/verification/completeness.rs`. Retain conditional. Reuse prior verified coverage only with matching immutable reference and version; completeness remains canonical. Acceptance (pending): Changed head invalidates stale coverage claim.
- **SC-61:** `src/diagnostics/error_codes.rs` / `src/foundation/errors.rs`. Retain conditional. Stable diagnostic mapping may be separate from typed error representation; no second error taxonomy with contradictory outcomes. Acceptance (pending): Incomplete evidence cannot map to successful verification.
- **SC-62:** `src/recovery_contracts/backup_manifest_binding.rs` / `src/interoperability/integrity_manifest.rs`. Retain conditional. Bind backup manifest to restoration scope and trusted history; reuse integrity manifest types and checks. Acceptance (pending): Manifest from another lineage cannot establish restoration eligibility.


## Canonical inventory baseline — section 88.44

Resolve physical references through the 46 terminal aliases and 617-path register in LEDGER-DESIGN.md §88.44. All existing obligations remain binding at canonical destinations. This document does not authorize separate delegation-only files, new compatibility facades, or source-level readiness claims. Distinct composition, module exports, test coverage and dependency order remain subject to qualification.

- `src/balance_integrity/conservation.rs` → `src/monetary/conservation.rs`; inherit all original obligations.
- `src/compatibility/historical_formats.rs` → `src/canonicalisation/historical_formats.rs`; inherit all original obligations.
- `src/compatibility/legacy_hash_chain.rs` → `src/integrity/hash_chains/legacy.rs`; inherit all original obligations.
- `src/compatibility/version_negotiation.rs` → `src/interoperability/version_negotiation.rs`; inherit all original obligations.
- `src/concurrency_contracts/atomic_group.rs` → `src/transaction/atomic_group.rs`; inherit all original obligations.
- `src/foundation/limits.rs` → `src/resource_management/budget.rs`; inherit all original obligations.
- `src/interoperability/history_segment.rs` → `src/distributed_contracts/replication/segment_contract.rs`; inherit all original obligations.
- `src/interoperability/migration_equivalence.rs` → `src/compatibility/verification.rs`; inherit all original obligations.
- `src/invariants/conservation/monetary.rs` → `src/monetary/conservation.rs`; inherit all original obligations.
- `src/invariants/double_entry/exact_totals.rs` → `src/monetary/exact_totals.rs`; inherit all original obligations.
- `src/invariants/history/continuity.rs` → `src/integrity/history/continuity.rs`; inherit all original obligations.
- `src/invariants/history/correction_linkage.rs` → `src/corrections/original_binding.rs`; inherit all original obligations.
- `src/journal/entry.rs` → `src/model/entry.rs`; inherit all original obligations.
- `src/journal/line.rs` → `src/model/line.rs`; inherit all original obligations.
- `src/monetary/rounding/conservation.rs` → `src/monetary/conservation.rs`; inherit all original obligations.
- `src/offline_contracts/duplicate_equivalence.rs` → `src/transaction/idempotency/duplicate_equivalence.rs`; inherit all original obligations.
- `src/offline_contracts/history_segment.rs` → `src/distributed_contracts/replication/segment_contract.rs`; inherit all original obligations.
- `src/offline_contracts/local_ledger_identity.rs` → `src/distributed_contracts/ledger_identity.rs`; inherit all original obligations.
- `src/offline_contracts/replica_identity.rs` → `src/distributed_contracts/replica_reference.rs`; inherit all original obligations.
- `src/performance/incremental_totals.rs` → `src/monetary/exact_totals.rs`; inherit all original obligations.
- `src/performance/streaming_validation.rs` → `src/performance/incremental_validation.rs`; inherit all original obligations.
- `src/persistence_contracts/commit_receipt.rs` → `src/transaction/receipt.rs`; inherit all original obligations.
- `src/posting/batch/dependencies.rs` → `src/transaction/dependencies.rs`; inherit all original obligations.
- `src/posting/batch/effect_set.rs` → `src/posting/effect_set.rs`; inherit all original obligations.
- `src/posting/context.rs` → `src/validation/context.rs`; inherit all original obligations.
- `src/posting/receipt_contract.rs` → `src/transaction/receipt.rs`; inherit all original obligations.
- `src/posting/verification/receipt_binding.rs` → `src/transaction/verification/outcome.rs`; inherit all original obligations.
- `src/reconciliation_contracts/control_total.rs` → `src/balance_integrity/control_totals.rs`; inherit all original obligations.
- `src/recovery_contracts/checkpoint_verification.rs` → `src/integrity/checkpoints/verification.rs`; inherit all original obligations.
- `src/recovery_contracts/migration_verification.rs` → `src/compatibility/verification.rs`; inherit all original obligations.
- `src/transaction/effect.rs` → `src/posting/effect.rs`; inherit all original obligations.
- `src/transaction/intent.rs` → `src/posting/intent.rs`; inherit all original obligations.
- `src/validation/financial/double_entry.rs` → `src/invariants/double_entry/balance.rs`; inherit all original obligations.
- `src/verification/balance_verifier.rs` → `src/balance_integrity/verification.rs`; inherit all original obligations.
- `src/verification/chain_verifier.rs` → `src/integrity/hash_chains/verification.rs`; inherit all original obligations.
- `src/verification/checkpoint_verifier.rs` → `src/integrity/checkpoints/verification.rs`; inherit all original obligations.
- `src/verification/invariant_verifier.rs` → `src/invariants/composition.rs`; inherit all original obligations.
- `src/verification/journal_verifier.rs` → `src/journal/verification.rs`; inherit all original obligations.
- `src/verification/migration_verifier.rs` → `src/compatibility/verification.rs`; inherit all original obligations.
- `src/verification/proof_verifier.rs` → `src/integrity/proofs/verification.rs`; inherit all original obligations.
- `src/verification/recovery_verifier.rs` → `src/recovery_contracts/activation_verification.rs`; inherit all original obligations.
- `src/verification/reversal_verifier.rs` → `src/corrections/reversal/verification.rs`; inherit all original obligations.
- `src/verification/scope_verifier.rs` → `src/invariants/scope/cross_scope.rs`; inherit all original obligations.
- `src/verification/snapshot_verifier.rs` → `src/persistence_contracts/snapshot_contract.rs`; inherit all original obligations.
- `src/verification/temporal_verifier.rs` → `src/temporal/verification.rs`; inherit all original obligations.
- `src/verification/transaction_verifier.rs` → `src/transaction/verification/transaction.rs`; inherit all original obligations.


## Module hierarchy qualification — section 88.45

Apply MH-01–MH-06 in LEDGER-DESIGN.md §88.45 to this specification. Resolve historical aliases before assigning implementation ownership. Candidate module paths do not authorize public exports or bypasses of validated types. Source declarations, consumer compatibility and executable coverage remain unverified.

The explicit Rust/JSON reference check resolves 643 distinct paths; abbreviated and symbol references require separate qualification.


## Implementation prerequisite alignment (88.46)

Section 88.46 assigns all 617 canonical paths once; all 46 alias obligations follow terminal destinations. Record actual symbols and test evidence before approval. This is a proposed qualification prerequisite, not a verified import graph. Existing obligations remain binding.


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

Record all 617 candidate prerequisites and link actual test evidence when available. All 70 G8 artifact contracts are registered in the main design; no executable evidence is claimed. Existing obligations remain binding.


## Public API boundary qualification (main design §88.54)

Trace each source candidate to section 88.54 and PE-01–12; symbol-level coverage pending. All PE-01–PE-12 rules apply; proposed visibility does not certify actual Rust exports. Preserve earlier obligations and require source-level qualification before release.


## Protected public contract qualification (main design §88.55)

Trace 88 V/E/O/F/B candidate contracts to §88.55 and PT-01–08; actual symbol coverage pending. PT-01–PT-08 apply in addition to earlier obligations. Actual symbol enforcement remains unverified.


## Legacy interface migration qualification (main design §88.56)

Trace nine interface groups and LM-01–08 to §88.56; consumer evidence pending. LM-01–LM-08 supplement earlier requirements; executable qualification remains pending.


## Physical inventory qualification (main design §88.57)

Retain all 617 paths and 46 aliases; any amendment requires explicit responsibility crosswalk. All PI-01–PI-08 gates apply; actual physical approval and executable evidence remain pending.


## Dependency-derived implementation sequencing (main design §88.58)

Track each canonical path and prerequisite through work packages. The semantic waves are planning aids only; actual dependencies, external approvals and applicable G0–G8 qualification gates remain mandatory. Tests accompany implementation; failed checks block promotion.


## Final cross-document consistency (main design §88.59)

Apply CC-01–CC-12 as controlling interpretations of retained historical proposals. This document has 642 distinct explicit Rust/JSON path references: 596 canonical and 46 historical aliases; none unresolved under the stated audit scope. Historical alias references do not authorize duplicate files. All applicable earlier obligations remain binding at their canonical destinations. Structural agreement does not establish executable conformance or D4 readiness.


## Final replacement candidate qualification (main design §88.60)

Apply FR-01–FR-12 and the controlling precedence in §88.60. This specification contributes requirement-to-evidence traceability to the release evidence. Retain all prior obligations and report missing or indeterminate evidence as pending, not passed. Record source revision, configuration, evidence digest and independent reviewer for applicable acceptance results. Owner approval of the documentation does not establish implementation or D4 readiness. No physical creation or incompatible contract change is authorized by this candidate.
