# Vimbai Ledger Core — State Transitions

## As built, 2027-01-01

This section states what the code and tests show today. The design below it is kept as written.

### Purpose

The states a posting request passes through and which moves between them are allowed. Requirements: sections 11 to 13, 53 and 58 of
[RECONCILED-REQUIREMENTS.md](../../../RECONCILED-REQUIREMENTS.md).

### States

| State | Meaning | Durable? |
| --- | --- | --- |
| Draft | An entry being written; may be edited or discarded | Yes, in Accounting's drafts, outside the journal |
| Validated | The kernel's door accepted it: scope, lines, balance, reversal, repeat | No: a value in memory (`posting::ValidatedIntent`) |
| Committed | Stored with its commitment linked to the one before it | Yes, in the store |
| Rejected | The door refused it, with a typed reason | No journal record |
| Already posted | The same operation with the same content was committed earlier | No new record; the earlier one is answered |
| Uncertain | The store was asked to commit and no answer came back | Resolved by reading, never by guessing |
| Reversed | A committed entry that a later committed reversal takes back | The entry itself is unchanged |

### Allowed transitions

| From | To | Precondition |
| --- | --- | --- |
| Draft | Validated | The door's checks pass (`validate_posting`, `admit_stored`) |
| Draft | Rejected | Any check fails |
| Validated | Committed | The store writes the entry, its lines and its commitment in one transaction, and the predecessor is still the tip |
| Validated | Uncertain | The write's outcome is unknown |
| Uncertain | Committed or Rejected | A read finds the entry by its operation, or finds it absent and the request is made again |
| Committed | Reversed | A reversal of it is committed; at most once |
| Any request | Already posted | Its operation was committed with the same content |

### Forbidden transitions

- Committed → Draft, Committed → changed, Committed → removed (LC-012, LC-013).
- Reversed → Reversed again (`AlreadyReversed`).
- Validated → Committed when the tip moved since validation: the commitment names the old predecessor and would fork the history; the
  request is validated again against the new tip.
- Uncertain → Committed by assumption (LC-023, LC-024).

### Durable execution

Validation is pure and repeatable; commitment is the only step with an effect, and it is the store's (Database, P18). The kernel never
reports Committed: it returns a validated intent, and only a store receipt says an entry was committed.

## The design

**Status:** proposed normative design; implementation and independent qualification pending.

**Authority:** `LEDGER-DESIGN.md`, sections 11–13, 53, 58; latest alias dispositions control physical paths.

## Purpose and scope

Define draft, validated, committed, rejected, uncertain and correction transitions, preconditions and forbidden transitions; distinguish durable execution.

## Specific contract and counterexample

Draft → validated requires complete evidence; validated → committed requires atomic durable execution against the expected state. Rejection produces no authoritative effects. Uncertain outcome requires authoritative lookup before retry. Committed → corrected means a new linked commitment, never mutation of the original. Counterexample: timeout followed by blind retry can duplicate effects.

## Ownership and assumptions

Common owns exact primitives; ledger-core owns financial predicates and commitment semantics; Database owns durable execution; Application composes authoritative context. External policy, identity, transport and replication are not reimplemented here. Historical evidence is interpreted using its original approved profile.

## Detailed normative requirements

The following retained source sections provide the complete applicable parent requirements. Their original numbering is intentional for traceability; later parent reconciliation decisions take precedence over superseded physical paths.

## 11. Journal integrity model

| File under journal/ | Contract |
|---|---|
| mod.rs | Journal contract exports. |
| header.rs | Header profile and required fields. |
| entry.rs | Reuse model/entry.rs; no competing type. |
| line.rs | Reuse model/line.rs. |
| compound.rs | Compound journal structure using invariant predicates. |
| identity.rs | Reuse model references and identity predicates. |
| source.rs | Source binding rules. |
| classification.rs | Extensible versioned journal category references. |
| metadata.rs | Reuse model metadata; define journal-specific requirements. |
| sequence.rs | Checked sequence contract; no wall-clock ordering assumption. |
| linkage.rs | Predecessor and correction references. |
| lifecycle_contract.rs | Financial intent/validated/prepared/committed distinctions. |
| immutable_payload.rs | Bind exact canonical payload; delegate encoding. |
| draft_constraints.rs | Draft eligibility only, not durable posting. |
| posted_constraints.rs | Require commitment evidence and immutable record. |
| batch.rs | Journal grouping contract; reuse transaction atomic group. |
| verification.rs | Compose authoritative journal predicates. |

Support general, compound, subsidiary-reference, opening, closing, reversal, adjustment, reclassification, recurring-reference, consolidation-reference, fund-accounting and statistical-reference entries without a permanently closed category enumeration. Statistical references cannot bypass monetary posting invariants. Accounting constructs business journals and owns operational drafts. Test lifecycle transitions and category extension without changing financial predicates.

## 12. Posting authority

| File under posting/ | Contract |
|---|---|
| mod.rs | Controlled posting API. |
| request.rs | Posting request contract. |
| context.rs | Reuse validation context with execution evidence. |
| intent.rs | Exact financial intent; reuse model entry. |
| validated_intent.rs | Private validated wrapper bound to request and state. |
| effect.rs | Exact financial movement effect. |
| effect_set.rs | Complete indivisible financial effects. |
| preconditions.rs | Compose expected head, versions, uniqueness and authority bindings. |
| postconditions.rs | Required durable record, sequence and receipt relationships. |
| constraints.rs | Compose existing invariant checks. |
| receipt_contract.rs | Reuse transaction/receipt.rs; no competing receipt. |
| rejection.rs | Typed rejection using foundation errors. |
| provenance.rs | Bind source and authority evidence. |
| batch/mod.rs | Batch posting interface. |
| batch/model.rs | Reuse transaction atomic group. |
| batch/validation.rs | Delegate to validation/batch. |
| batch/dependencies.rs | Reuse transaction dependencies. |
| batch/effect_set.rs | Compose complete effects. |
| batch/verification.rs | Verify complete committed group. |
| verification/mod.rs | Posting evidence checks. |
| verification/intent_binding.rs | Compare exact intent commitment. |
| verification/effect_binding.rs | Verify effects correspond to intent. |
| verification/receipt_binding.rs | Delegate receipt verification. |
| verification/committed_record.rs | Verify durable record evidence and postconditions. |

Accounting constructs intent; Application obtains trusted authority and policy evidence; Database supplies authoritative state; Core validates and prepares effects and commitment plan; Database atomically enforces preconditions and persists records, head, uniqueness and receipt; execution layer returns durable outcome; independent verification checks history. Validation is not a reusable permission. Any changed financial content or state requires revalidation. Test altered intent, stale head, partial effects and fabricated receipts. Core does not execute SQL, authenticate, schedule or retry.

## 13. Financial transaction contracts

| File under transaction/ | Contract |
|---|---|
| mod.rs | Transaction contract exports. |
| identity.rs | Scoped operation identity using Common identifiers. |
| envelope.rs | Versioned operation envelope. |
| intent.rs | Bind posting intent without duplicate model. |
| effect.rs | Reuse posting effects. |
| atomic_group.rs | Complete indivisible financial group. |
| dependencies.rs | Validate declared dependency graph; reject cycles where ordering is required. |
| ordering.rs | Deterministic group ordering. |
| lifecycle.rs | Prepared, committed, rejected, conflict and uncertain states. |
| transition_constraints.rs | Permitted transitions and evidence requirements. |
| outcome.rs | Distinguish committed, rejected, conflict and unknown outcomes. |
| receipt.rs | Single durable receipt contract binding scope, identity, fingerprint, records and commitment. |
| provenance.rs | Source and authority bindings. |
| idempotency/mod.rs | Idempotency semantics. |
| idempotency/operation_identity.rs | Reuse scoped transaction identity. |
| idempotency/payload_binding.rs | Versioned canonical fingerprint of operation and payload. |
| idempotency/duplicate_equivalence.rs | Exact same identity and payload equivalence. |
| idempotency/conflicting_reuse.rs | Reject same identity with different payload. |
| idempotency/receipt_binding.rs | Verify returned prior outcome corresponds to original request. |
| verification/mod.rs | Transaction evidence verification. |
| verification/transaction.rs | Verify transaction bindings. |
| verification/atomic_group.rs | Verify complete group evidence. |
| verification/dependencies.rs | Verify required dependency outcomes. |
| verification/outcome.rs | Verify durable outcome evidence; never infer commit from timeout. |

New identity is eligible for validation; identical retry returns the existing authoritative outcome if committed; conflicting payload is rejected; interrupted unknown outcome must be resolved against persistence before another effect. Durable idempotency records and uniqueness constraints are atomically persisted with financial effects. Test concurrent identical requests, conflicting reuse, crash before/after commit and lost response. Database owns execution; Core owns equivalence and receipt semantics.

## 53. Financial state-transition system

| Transition | Preconditions | Postcondition / failure |
|---|---|---|
| Proposed → validated | Typed intent, trusted context, complete exact checks | Immutable validated intent bound to context; otherwise rejected/incomplete |
| Validated → prepared | Expected state, predecessor and effect set | Commitment plan only; no durable claim |
| Prepared → committed | Atomic durable backend transaction rechecks all protected dependencies | Receipt bound to actual committed effects |
| Prepared → indeterminate | Outcome cannot be established | Resolve by durable operation identity; no blind retry |
| Indeterminate → committed/rejected | Authoritative outcome evidence | Original receipt or proven absence/refusal; otherwise remains unknown |
| Committed → verified | Applicable independent evidence | Assurance report, not mutation of committed record |
| Committed → corrected | Authorized new exact reversal or adjustment | New linked record; original preserved |

Draft lifecycle belongs to Accounting/Ledger Services as applicable. Verification is an orthogonal assurance state, not a prerequisite for the existence of a committed record. A failed verification never erases a commit. Cancellation before commit must be distinguished from uncertain cancellation after submission. Approval, context and intent changes invalidate prepared plans where relevant. Test every forbidden transition, including fabricated receipts and reuse of approval after payload change.

## 58. Transaction linearisation and finality

The linearisation point for a local authoritative posting is the backend atomic commit that establishes the complete effect set, predecessor, protected state changes, operation index and durable receipt. Kernel preparation is not this point. Backend durability acknowledgement must match the declared deployment durability contract. A timeout, disconnect or crash after submission produces unknown outcome until resolved by operation identity. An identical retry must not append another entry. A conflicting retry is rejected. Distributed workflows require participant-bound outcome evidence and authority epochs; partial commit and compensation are distinct from atomic finality. Compensation is a new financial effect, not rollback of already committed history. No consensus implementation belongs here. Verify receipt-to-effect bijection and concurrent retry schedules, including lost acknowledgement and authority fencing.

## Acceptance and evidence

Apply the acceptance criteria in the retained sections and the parent sections 88.11–88.18. Record canonical path, test revision, exact input, expected and observed outcome, evidence artifact and reviewer. No test or proof execution is claimed by this document.

## Transition guards and orthogonal evidence — ST-01–06

| ID | Event | Guard and result |
|---|---|---|
| ST-01 | Prepare | Validated immutable intent and current protected versions; no durable receipt. |
| ST-02 | Commit | Backend rechecks protected state and atomically persists complete effects and outcome. |
| ST-03 | Cancel before submission | No commit attempt; cancellation is not a financial reversal. |
| ST-04 | Cancel or timeout after submission | Outcome indeterminate unless durable evidence establishes result. |
| ST-05 | Resolve | Same scoped operation identity; committed returns original receipt; absence must be authoritative before retry. |
| ST-06 | Correct | New authorized operation linked to original; no rewrite or deletion. |

Model workflow status, durable outcome, replication finality and assurance as separate axes. A committed record may be unverified; a verified provisional record is not necessarily final. An indeterminate attempt must not be projected as committed or rejected. An offline standalone authority may commit within its own scope; shared authority requires the appropriate finality evidence.

Forbidden transitions include prepared directly to verified durable success, unknown directly to rejected by timeout, committed to erased, provisional to final without authority evidence, and historical verification to automatic repair. Test every forbidden edge and repeated resolution; verify unchanged committed history on failed guards.

## Revision history

- Initial supporting design: derived from Semantic Review 4 and the frozen 300-finding master reconciliation. Open source-level qualification remains binding.
- Qualification batch 1: explicit local obligations and counterexamples; execution evidence pending.

## Cross-document consistency qualification — pass 1

The controlling physical inventory is LEDGER-DESIGN.md sections 88.14–88.18 and 88.23. Earlier paths are historical requirement references, not instructions to create additional files. Resolve the following aliases before assigning implementation or verification work. All original obligations remain binding.

No explicit reference to the 32 reconciled source aliases was detected in this document by literal path matching.

The parent design controls ownership; approved ADRs control compatibility. This review does not certify semantic equivalence or executed conformance.

## Cross-document consistency qualification — pass 2

Apply the controlling interpretations in LEDGER-DESIGN.md section 88.24, including protected absence before retry, current authorization for receipt disclosure, observational verification and external activation authority. The following minimum evidence dependencies supplement, not replace, the local acceptance scenarios. Historical test references resolve through the canonical inventory. Execution remains pending.

| Local obligation | Parent LC dependencies | Minimum verification targets |
|---|---|---|
| ST-01 | LC-020, LC-021 | `tests/concurrency_contracts.rs`, `tests/resource_exhaustion.rs` |
| ST-02 | LC-021, LC-023, LC-024 | `tests/concurrency_contracts.rs`, `tests/persistence_contracts.rs`, `tests/posting_contracts.rs` |
| ST-03 | LC-012, LC-013 | `tests/adjustments.rs`, `tests/journal_integrity.rs` |
| ST-04 | LC-022, LC-023 | `tests/idempotency.rs`, `tests/persistence_contracts.rs` |
| ST-05 | LC-022, LC-023 | `tests/idempotency.rs`, `tests/persistence_contracts.rs` |
| ST-06 | LC-012, LC-013, LC-014, LC-015 | `tests/adjustments.rs`, `tests/exact_reversals.rs`, `tests/journal_integrity.rs` |


## Comprehensive semantic consistency — section 88.39

These controlling interpretations refine existing obligations; no prior requirement is removed. Acceptance remains pending execution.

- **SC-04:** Full reversal matches original line multiset with exchanged sides and atomic uniqueness. Partial reversal remains conditional; compensation is a new authorized operation. Acceptance: Two concurrent full reversals cannot both commit; aggregated lines cannot substitute for exact multiplicity.
- **SC-05:** Validation certificate binds intent and preconditions, not durability. Only authoritative persistence execution can supply durable receipt evidence; Core verifies its binding. Acceptance: Crash after validation but before persistence must not return committed status.


## Interface and ownership consistency — section 88.40

Controlling design interpretations; executable acceptance pending.

- **SC-13 — Validated types:** Public raw inputs and decoded evidence are untrusted; only the canonical validator constructs a validated posting. Private fields and controlled constructors preserve bindings; deserialization must revalidate, not restore authority. Acceptance: Attempt to deserialize a forged validated posting or mutate its amount after validation; neither can yield a usable plan. (Main design: 41.1–41.3; 12–13; 75.)
- **SC-15 — Commitment interface:** Pure preparation binds the validated effect set and expected state. Database executes the complete plan atomically; receipt verification checks evidence rather than minting a receipt. Final signature names remain subject to consumer review. Acceptance: A caller with only a prepared plan cannot obtain a committed outcome without authoritative persistence evidence. (Main design: 41.2; 75; 83.)


## Physical responsibility uniqueness — section 88.41

- **SC-27:** `posting/batch/dependencies.rs` / `transaction/dependencies.rs`. Consolidate delegation-only path. Batch supplies its dependency graph to the canonical graph validator; preserve batch scope and cycle rejection. Acceptance (pending): A cyclic batch fails through the same predicate as a cyclic transaction.


## Monetary and distributed responsibility uniqueness — section 88.42

- **SC-45:** `src/distributed_contracts/fencing_requirements.rs` / `src/concurrency_contracts/fencing.rs`. Retain only for distributed authority and participant applicability; fence comparison uses canonical concurrency predicate. Acceptance (pending): An obsolete authority epoch cannot establish distributed finality.
- **SC-48:** `src/offline_contracts/local_ledger_identity.rs` / `src/distributed_contracts/ledger_identity.rs`. Consolidate delegation-only path; permanent lineage is unchanged by device or connectivity transition. Acceptance (pending): Reconnection cannot silently substitute a new lineage identity.


## Portable, recovery and integrity ownership — section 88.43

- **SC-54:** `src/verification/recovery_verifier.rs` / `src/recovery_contracts/activation_verification.rs`. Consolidate. Route activation requests to canonical activation checks; general recovery requests compose recovery predicates through verification entry point, not activation alone. Acceptance (pending): Valid backup without complete replay cannot authorize activation.


## Canonical inventory baseline — section 88.44

Resolve physical references through the 46 terminal aliases and 617-path register in LEDGER-DESIGN.md §88.44. All existing obligations remain binding at canonical destinations. This document does not authorize separate delegation-only files, new compatibility facades, or source-level readiness claims. Distinct composition, module exports, test coverage and dependency order remain subject to qualification.


## Module hierarchy qualification — section 88.45

Apply MH-01–MH-06 in LEDGER-DESIGN.md §88.45 to this specification. Resolve historical aliases before assigning implementation ownership. Candidate module paths do not authorize public exports or bypasses of validated types. Source declarations, consumer compatibility and executable coverage remain unverified.


## Implementation prerequisite alignment (88.46)

G4 plans and receipts depend on validated intent; uncertain outcome is not rollback (DP-04/05). This is a proposed qualification prerequisite, not a verified import graph. Existing obligations remain binding.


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

Test forbidden transitions and uncertain outcomes without assuming rollback. All 70 G8 artifact contracts are registered in the main design; no executable evidence is claimed. Existing obligations remain binding.


## Public API boundary qualification (main design §88.54)

State transitions require verified evidence, never caller-minted state. All PE-01–PE-12 rules apply; proposed visibility does not certify actual Rust exports. Preserve earlier obligations and require source-level qualification before release.


## Protected public contract qualification (main design §88.55)

Protected intent and plan cannot assert durable success. PT-01–PT-08 apply in addition to earlier obligations. Actual symbol enforcement remains unverified.


## Legacy interface migration qualification (main design §88.56)

Cutover and rollback preserve acknowledged state transitions. LM-01–LM-08 supplement earlier requirements; executable qualification remains pending.


## Physical inventory qualification (main design §88.57)

Keep validation, preparation and durable execution distinct even if physical layout changes. All PI-01–PI-08 gates apply; actual physical approval and executable evidence remain pending.


## Dependency-derived implementation sequencing (main design §88.58)

Validate transition preconditions before execution integration. The semantic waves are planning aids only; actual dependencies, external approvals and applicable G0–G8 qualification gates remain mandatory. Tests accompany implementation; failed checks block promotion.


## Final cross-document consistency (main design §88.59)

Apply CC-01–CC-12 as controlling interpretations of retained historical proposals. This document has 14 distinct explicit Rust/JSON path references: 12 canonical and 2 historical aliases; none unresolved under the stated audit scope. Historical alias references do not authorize duplicate files. All applicable earlier obligations remain binding at their canonical destinations. Structural agreement does not establish executable conformance or D4 readiness.


## Final replacement candidate qualification (main design §88.60)

Apply FR-01–FR-12 and the controlling precedence in §88.60. This specification contributes state transition and failure evidence to the release evidence. Retain all prior obligations and report missing or indeterminate evidence as pending, not passed. Record source revision, configuration, evidence digest and independent reviewer for applicable acceptance results. Owner approval of the documentation does not establish implementation or D4 readiness. No physical creation or incompatible contract change is authorized by this candidate.
