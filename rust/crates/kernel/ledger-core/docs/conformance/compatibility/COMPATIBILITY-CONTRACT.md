# Vimbai Ledger Core — Compatibility Contract

## As built, 2027-01-01

This section states what the code and tests show today. The design below it is kept as written.

### Purpose

What stays working for existing callers and existing data as the ledger changes. Requirements: sections 35, 41 and 65 of
[RECONCILED-REQUIREMENTS.md](../../../RECONCILED-REQUIREMENTS.md).

### Historical formats

Every entry stamped under a legacy format keeps its stamp and verifies under it, forever. New entries are stamped under format 1 from
2027-01-01. A history that moves part-way verifies as one (`a_history_that_moves_from_the_old_stamp_to_format_one_verifies_and_a_change_after_the_move_is_found`).
No stored stamp is ever rewritten.

### Legacy facades

`double_entry.rs`, `hash_chain.rs` and `reversal.rs` at the crate root remain for the callers that use them, and give the same answers
they always did. They are retired only after every caller has moved and the owner approves.

### Six-decimal interchange

Amounts cross the kernel's boundary as six-place decimal text. An amount with a nonzero seventh place is refused, never rounded; trailing
zeros are accepted. This holds for every consumer and every export.

### Migration gates

A migration of stored data is allowed only when: the old and new forms of every entry verify; balances computed both ways agree to the
last digit; and the owner has approved it. None is planned now.

### Consumer compatibility

Accounting calls `admit_stored`; its older callers' tests pass unchanged. Any new consumer posts through the door, and a consumer that
cannot is not added.

## The design

**Status:** proposed normative design; implementation and independent qualification pending.

**Authority:** `LEDGER-DESIGN.md`, sections 35, 41, 65; latest alias dispositions control physical paths.

## Purpose and scope

Specify legacy facades, historical formats, approved migration, six-decimal interchange and consumer compatibility gates.

## Specific contract and counterexample

Preserve historical bytes and versioned interpretation. Legacy floating-point facades cannot become authoritative target arithmetic; migration requires approved compatibility evidence. Six-decimal interchange remains binding until amendment; internal Money is not fixed-scale. Reject unsupported versions and nonzero excess precision rather than silently rounding. Test old consumers and historical replay before activation.

## Ownership and assumptions

Common owns exact primitives; ledger-core owns financial predicates and commitment semantics; Database owns durable execution; Application composes authoritative context. External policy, identity, transport and replication are not reimplemented here. Historical evidence is interpreted using its original approved profile.

## Detailed normative requirements

The following retained source sections provide the complete applicable parent requirements. Their original numbering is intentional for traceability; later parent reconciliation decisions take precedence over superseded physical paths.

## 35. Compatibility and migration

Expand the existing crate, not a separate V2 ledger. Preserve historical committed bytes and version-specific verification. Legacy floating-point interfaces are migration liabilities, not permitted target authoritative inputs or outputs. Do not introduce new float conversions. Breaking removal requires approved compatibility migration and consumer inventory. Historical incorrect analytics must not remain authoritative.

| File under compatibility/ | Exclusive contract |
|---|---|
| mod.rs | Export explicitly supported compatibility boundaries. |
| legacy_double_entry.rs | Delegate exact validation after approved lossless input migration; otherwise refuse authoritative use. |
| legacy_journal_line.rs | Identify legacy representation and migration requirements. |
| legacy_validation_report.rs | Adapt report shape without fabricating precision or successful validation. |
| legacy_hash_chain.rs | Delegate historical verification to original format implementation. |
| legacy_reversal.rs | Delegate exact reversal checks; tolerance cannot establish authoritative correctness. |
| legacy_analytics.rs | Temporary compatibility routing to appropriate owners; no competing financial truth. |
| amount_conversion.rs | Use Common exact parsing; reject ambiguous or lossy conversion, never default to zero. |
| response_compatibility.rs | Preserve approved versioned response semantics through adapter contracts. |
| historical_formats.rs | Reference supported immutable canonical format definitions. |
| version_negotiation.rs | Reuse interoperability compatibility rules. |
| deprecation.rs | Document supported migration stages and consumer obligations. |
| migration_requirements.rs | Define financial equivalence, coverage and evidence required before cutover. |
| verification.rs | Verify pre/post migration meaning, identity, receipt linkage and original commitments. |

Inventory callers, fixtures and public contracts before changes; migrate exact decimal representations end to end; run cross-backend conformance; retain historical verification; refuse activation on missing evidence. Existing six-decimal interchange and ten-decimal legacy validation must be reconciled through formal governance; do not silently alter deployed formats. No historical commitment rewrite, including during currency redenomination. Acceptance: old-format golden vectors, lossless decimal migration, rejected ambiguous inputs, rollback rehearsal, consumer compatibility and unchanged original commitment verification.

**Original requirement preservation review (35).** Compatibility wrappers shall preserve version-specific historical verification without granting legacy float or tolerance paths authoritative posting status. Wire owns public response adaptation; Core owns financial format interpretation. Any breaking migration requires consumer inventory, approved version transition and equivalence evidence; never rewrite committed history.

## 41. Public API design

The following target signatures retain the original design's illustrative interfaces. They are proposed, not existing compiled APIs.

```rust
pub fn validate_posting(
    intent: &PostingIntent,
    context: &ValidationContext,
    budget: &ResourceBudget,
) -> Result<ValidatedPosting, LedgerError>;

pub fn verify_history(
    history: impl Iterator<Item = JournalRecord>,
    reference: &TrustedHistoryReference,
    budget: &ResourceBudget,
) -> Result<VerificationReport, LedgerError>;

pub fn verify_exact_reversal(
    original: &JournalRecord,
    reversal: &JournalRecord,
    context: &ReversalContext,
) -> Result<ReversalVerification, LedgerError>;
```

### 41.1 Contract semantics

`validate_posting` consumes explicit immutable context and budget; returns a validated intent/effect binding with commit preconditions, never a durable receipt. `verify_history` consumes ordered records, reports scope, version, checked range, invariant outcomes, completeness and independent trust separately; exhaustion or missing evidence cannot yield full verification. `verify_exact_reversal` delegates to the sole exact reversal predicate and binds original identity, multiplicity, scope, currency and dimensions. Any resource-dependent reversal path must accept an explicit budget through its context or a reviewed signature extension. All financial amounts use Common Money; no public authoritative f32/f64 input or output.

### 41.2 Additional proposed contract operations

A pure commitment preparation operation binds validated effects, expected head and versions to a commitment plan. A receipt verification operation checks authoritative commit evidence against that plan; it cannot manufacture durability. An uncertain-outcome classification operation identifies the need for persistence resolution without retrying or writing. Final names, types and signatures require consumer inspection and compatibility review. These operations extend existing posting and transaction modules, not separate implementations.

### 41.3 Existing interface preservation and migration

The existing reserved definitions `validate_lines`, `validate_money_lines`, `compute_entry_hash` and `check_reversal` remain under Core authority. Inspect `validate_exact_lines`, `check_exact_reversal`, chain state/report types, genesis and all current callers before changing signatures. Legacy floating-point facades are migration-only, excluded from authoritative posting; their eventual removal or breaking change requires approved versioning and consumer migration. Historical hash verification dispatches by original format. New validated types must have controlled constructors; deserialization alone cannot mint validated or committed authority. No public mutable field may invalidate a previously validated binding. Use typed errors, explicit unsupported/incomplete outcomes, deterministic context and no implicit I/O, global mutable state or clock reads. Document ownership, invariants, preconditions, failure semantics, versioning and examples for every public item. Final API acceptance requires compile-tested consumers, exact cross-backend conformance and repository architecture checks.

## 65. Financial protocol versioning

Version intent, canonical encoding, commitment, receipt, evidence and portable bundle contracts independently where necessary. Maintain compatibility matrix of readable, writable, verifiable and unsupported versions. Negotiate only approved versions; reject unknown required fields and unsupported semantics rather than defaulting. Additive optional fields must not change historical commitment meaning. Breaking changes follow ADR-004 and explicit architectural approval; six-decimal interchange amendment remains unresolved. Historical verification remains available even when historical write formats are retired. Migration requires reversible deployment planning where feasible, verified old-history readability and no downgrade of financial guarantees. Wire owns transport encoding; kernel owns financial schema semantics.

## Acceptance and evidence

Apply the acceptance criteria in the retained sections and the parent sections 88.11–88.18. Record canonical path, test revision, exact input, expected and observed outcome, evidence artifact and reviewer. No test or proof execution is claimed by this document.

## Revision history

- Initial supporting design: derived from Semantic Review 4 and the frozen 300-finding master reconciliation. Open source-level qualification remains binding.


## Individual qualification — batch 3

These obligations refine the controlling design; they do not establish executed evidence or transfer external ownership.

### CT-Q01 — Historical exactness

**Parent invariants:** LC-003, LC-004, LC-033.

**Normative requirement:** Preserve original canonical bytes and numeric semantics; use explicit approved conversion and residual evidence.

**Minimum acceptance scenario:** Legacy precision cannot be silently rounded to current interchange scale.

**Evidence status:** pending execution and independent review.

### CT-Q02 — Policy versioning

**Parent invariants:** LC-019, LC-034.

**Normative requirement:** Bind historical financial meaning to original currency, account and policy references; do not reinterpret using current configuration.

**Minimum acceptance scenario:** Renamed account cannot change historical commitment meaning.

**Evidence status:** pending execution and independent review.

### CT-Q03 — Algorithm evolution

**Parent invariants:** LC-027, LC-033.

**Normative requirement:** Select approved algorithm by explicit profile; retain historical verification and prohibit silent downgrade.

**Minimum acceptance scenario:** Unknown algorithm must not fall back to an older one.

**Evidence status:** pending execution and independent review.

### CT-Q04 — Migration equivalence

**Parent invariants:** LC-025, LC-049.

**Normative requirement:** Require source and destination history, operation identity, effect and receipt equivalence with explicit mapping evidence.

**Minimum acceptance scenario:** A migration dropping a receipt or reversal link fails.

**Evidence status:** pending execution and independent review.

### CT-Q05 — Consumer transition

**Parent invariants:** LC-022, LC-023.

**Normative requirement:** Preserve operation identity across supported adapter versions and reject incompatible payload reuse.

**Minimum acceptance scenario:** A version upgrade must not turn a retry into a new financial effect.

**Evidence status:** pending execution and independent review.

### CT-Q06 — Activation and rollback

**Parent invariants:** LC-047, LC-050.

**Normative requirement:** Require approved compatibility matrix, tested migration and recovery path, consumer evidence and explicit unsupported cases.

**Minimum acceptance scenario:** A failed migration cannot activate or silently rewrite committed history.

**Evidence status:** pending execution and independent review.

## Cross-document consistency qualification — pass 1

The controlling physical inventory is LEDGER-DESIGN.md sections 88.14–88.18 and 88.23. Earlier paths are historical requirement references, not instructions to create additional files. Resolve the following aliases before assigning implementation or verification work. All original obligations remain binding.

No explicit reference to the 32 reconciled source aliases was detected in this document by literal path matching.

The parent design controls ownership; approved ADRs control compatibility. This review does not certify semantic equivalence or executed conformance.

## Cross-document consistency qualification — pass 2

Apply the controlling interpretations in LEDGER-DESIGN.md section 88.24, including protected absence before retry, current authorization for receipt disclosure, observational verification and external activation authority. The following minimum evidence dependencies supplement, not replace, the local acceptance scenarios. Historical test references resolve through the canonical inventory. Execution remains pending.

| Local obligation | Parent LC dependencies | Minimum verification targets |
|---|---|---|
| CT-Q01 | LC-003, LC-004, LC-033 | `tests/canonicalisation.rs`, `tests/exact_money.rs` |
| CT-Q02 | LC-019, LC-034 | `tests/accounting_constraints.rs`, `tests/temporal_integrity.rs` |
| CT-Q03 | LC-027, LC-033 | `tests/canonicalisation.rs`, `tests/compatibility.rs` |
| CT-Q04 | LC-025, LC-049 | `tests/compatibility.rs`, `tests/hash_chains.rs` |
| CT-Q05 | LC-022, LC-023 | `tests/idempotency.rs`, `tests/persistence_contracts.rs` |
| CT-Q06 | LC-047, LC-050 | `tests/regression_tests.rs` |


## Comprehensive semantic consistency — section 88.39

These controlling interpretations refine existing obligations; no prior requirement is removed. Acceptance remains pending execution.

- **SC-01:** Common Money is arbitrary precision; six decimal places constrain the active interchange profile only. Legacy ten-place float behavior is historical, not new posting authority. Acceptance: Reject nonzero seventh fractional digit at old wire boundary; preserve exact internal value and historical bytes.


## Interface and ownership consistency — section 88.40

Controlling design interpretations; executable acceptance pending.

- **SC-17 — Canonical schema ownership:** Common supplies generic encoding primitives, Core specifies financial commitment schema, Wire maps transport. Transport normalization cannot alter committed semantics or substitute transport bytes for historical commitment bytes. Acceptance: Different transport encodings of equivalent inputs yield the same commitment under the same profile; historical bytes remain verifiable. (Main design: 21; 35; 41.3.)
- **SC-18 — Version dispatch:** Select canonicalization and hash rules by explicit supported historical profile; do not fall back to current rules on unknown versions. Preserve meaningful order, multiplicity and absent/null distinctions as specified by that profile. Acceptance: Unknown profile refuses verification; reordered meaningful movements cannot pass by accidental sorting. (Main design: 21; 22; 60; 65.)
- **SC-19 — Error propagation:** Core exposes typed deterministic failures; Wire and Application map them to the existing error envelope without losing refusal, incomplete verification or uncertain commitment semantics. Proposed codes require existing convention review. Acceptance: A backend timeout after possible commit is not mapped to definite rejection or successful commitment. (Main design: 36; 41.3; ADR-004.)
- **SC-24 — Consumer migration:** Existing facades remain historical compatibility surfaces until approved migration. No new authoritative float path; breaking changes require approved version and consumer transition. Verify actual consumers before choosing final signatures. Acceptance: Legacy input cannot bypass exact validation; incompatible change without version and consumer evidence blocks release. (Main design: 41.3; 35; 65; ADR-004.)


## Physical responsibility uniqueness — section 88.41

- **SC-35:** `canonicalisation/verification.rs` / `canonicalisation/encoding.rs`. Retain verification composition for supplied historical bytes; use canonical versioned encoding and compare evidence without independent serializer. Acceptance (pending): Unknown historical format or changed meaningful ordering cannot pass.


## Monetary and distributed responsibility uniqueness — section 88.42

- **SC-47:** `src/offline_contracts/history_segment.rs` / `src/distributed_contracts/replication/segment_contract.rs`. Consolidate delegation-only path; offline transport references canonical segment contract and separately supplies authority and origin evidence. Acceptance (pending): An imported segment with a missing boundary cannot become complete by offline relabeling.


## Portable, recovery and integrity ownership — section 88.43

- **SC-51:** `src/interoperability/history_segment.rs` / `src/distributed_contracts/replication/segment_contract.rs`. Consolidate. Portable envelope references canonical segment; preserve declared coverage and boundary evidence. Acceptance (pending): A missing predecessor fails portable and replication verification alike.
- **SC-52:** `src/interoperability/migration_equivalence.rs` / `src/compatibility/verification.rs`. Consolidate. Use canonical pre/post migration comparison; portable transport supplies evidence without a second equivalence algorithm. Acceptance (pending): Equal totals with changed record identity fail equivalence.
- **SC-53:** `src/compatibility/version_negotiation.rs` / `src/interoperability/version_negotiation.rs`. Consolidate. One pure compatibility selection rule; transport negotiation remains external and historical verification uses recorded version. Acceptance (pending): Unsupported version cannot silently downgrade.
- **SC-55:** `src/compatibility/legacy_hash_chain.rs` / `src/integrity/hash_chains/legacy.rs`. Consolidate. Historical format implementation owns original hash semantics; compatibility facade only if consumer evidence warrants it. Acceptance (pending): Legacy bytes verify under recorded version, never rewritten current encoding.


## Canonical inventory baseline — section 88.44

Resolve physical references through the 46 terminal aliases and 617-path register in LEDGER-DESIGN.md §88.44. All existing obligations remain binding at canonical destinations. This document does not authorize separate delegation-only files, new compatibility facades, or source-level readiness claims. Distinct composition, module exports, test coverage and dependency order remain subject to qualification.


## Module hierarchy qualification — section 88.45

Apply MH-01–MH-06 in LEDGER-DESIGN.md §88.45 to this specification. Resolve historical aliases before assigning implementation ownership. Candidate module paths do not authorize public exports or bypasses of validated types. Source declarations, consumer compatibility and executable coverage remain unverified.


## Implementation prerequisite alignment (88.46)

G7 legacy migration and public exports require actual consumer evidence; historical bytes remain versioned. This is a proposed qualification prerequisite, not a verified import graph. Existing obligations remain binding.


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

Preserve legacy golden bytes and approved consumer compatibility. All 70 G8 artifact contracts are registered in the main design; no executable evidence is claimed. Existing obligations remain binding.


## Public API boundary qualification (main design §88.54)

Legacy paths remain subject to versioned consumer migration and historical byte preservation. All PE-01–PE-12 rules apply; proposed visibility does not certify actual Rust exports. Preserve earlier obligations and require source-level qualification before release.


## Protected public contract qualification (main design §88.55)

No incompatible public change without consumer migration and historical preservation. PT-01–PT-08 apply in addition to earlier obligations. Actual symbol enforcement remains unverified.


## Legacy interface migration qualification (main design §88.56)

Additive rollout, approved deprecation and safe rollback are mandatory. LM-01–LM-08 supplement earlier requirements; executable qualification remains pending.


## Physical inventory qualification (main design §88.57)

Preserve legacy paths until approved migration and retirement. All PI-01–PI-08 gates apply; actual physical approval and executable evidence remain pending.


## Dependency-derived implementation sequencing (main design §88.58)

Coordinate consumer migration and historical formats before retirement. The semantic waves are planning aids only; actual dependencies, external approvals and applicable G0–G8 qualification gates remain mandatory. Tests accompany implementation; failed checks block promotion.


## Final cross-document consistency (main design §88.59)

Apply CC-01–CC-12 as controlling interpretations of retained historical proposals. This document has 18 distinct explicit Rust/JSON path references: 13 canonical and 5 historical aliases; none unresolved under the stated audit scope. Historical alias references do not authorize duplicate files. All applicable earlier obligations remain binding at their canonical destinations. Structural agreement does not establish executable conformance or D4 readiness.


## Final replacement candidate qualification (main design §88.60)

Apply FR-01–FR-12 and the controlling precedence in §88.60. This specification contributes historical compatibility and consumer migration to the release evidence. Retain all prior obligations and report missing or indeterminate evidence as pending, not passed. Record source revision, configuration, evidence digest and independent reviewer for applicable acceptance results. Owner approval of the documentation does not establish implementation or D4 readiness. No physical creation or incompatible contract change is authorized by this candidate.
