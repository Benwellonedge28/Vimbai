# Vimbai Ledger Core — Threat Model

## As built, 2027-01-01

This section states what the code and tests show today. The design below it is kept as written.

### Purpose

How someone could make the ledger say something false, and what stops them. Requirements: sections 28, 55, 60 and 77 of
[RECONCILED-REQUIREMENTS.md](../../../RECONCILED-REQUIREMENTS.md). Keys, signing, access and authentication belong to Security; this page
names where the kernel relies on them rather than setting their policy.

### Assets

The committed history of each Book; the balances derived from it; the evidence that it is complete.

### Actors

A member posting through the app; a member with more rights than they should use; someone who can write to the database directly; an
attacker with a copy of the database; a faulty or malicious synchronising device.

### Threats and controls

| Id | Threat | Control | Status |
| --- | --- | --- | --- |
| T-01 | An entry changed in the database after posting | Its commitment no longer verifies (LC-012, LC-026) | Held |
| T-02 | Entries deleted from the end of the history | Only a trusted checkpoint shows it (LC-029) | Held in the kernel; taking and keeping checkpoints apart is open |
| T-03 | The whole history rebuilt with consistent new commitments | A checkpoint kept apart conflicts; one made by the rebuilder is never trusted (LC-028) | Held in the kernel; as T-02 |
| T-04 | An entry from another Book inserted or replayed | Scope is checked and committed (LC-010, LC-034) | Held |
| T-05 | A request replayed to post twice | Same operation and content posts once; other content is refused (LC-022) | Held |
| T-06 | A half reversal to move part of a balance quietly | Whole reversals only (LC-014, LC-015) | Held |
| T-07 | A reversal in another currency to profit from a rate | A reversal is in the original's currency (LC-016) | Held |
| T-08 | Amounts with hidden extra places rounded in someone's favour | Seven places are refused, nothing is rounded (LC-003, LC-004) | Held |
| T-09 | A downgrade to an older, weaker stamp for new entries | New entries are format 1; an entry that says format 1 is checked only as format 1 (LC-027) | Held |
| T-10 | A valid signature over other bytes offered for a checkpoint | The signature must be over this checkpoint's digest | Held |
| T-11 | Amounts or account names leaked through error messages | Errors name positions and currencies, not amounts (LC-037) | Held in code; no redaction test |
| T-12 | A work-heavy request to exhaust the server | Every check spends a caller's budget (LC-036) | Held in code; no exhaustion test |
| T-13 | A device replaying old state during sync | Offline Sync and distributed contracts | Open |

### Residual risk

Until checkpoints are taken, signed and kept apart by Security and Ledger Services, a person who can rewrite the whole database can
rebuild a Book's history without the kernel noticing. This is the largest open risk.

## The design

**Status:** proposed normative design; implementation and independent qualification pending.

**Authority:** `LEDGER-DESIGN.md`, sections 28, 55, 60, 77; latest alias dispositions control physical paths.

## Purpose and scope

Model financial evidence substitution, replay, compromised anchors, cross-scope effects and malicious history; refer security policy to its owner.

## Specific contract and counterexample

Trust boundaries: client intent is untrusted; authoritative context comes from its owning service; storage receipts require durable evidence; external anchors require independent trust. Threat cases include replay, substituted scope, omitted effects, forged receipts, downgraded versions and replaced history. Refuse or mark incomplete; never grant permissions or manage keys inside ledger-core.

## Ownership and assumptions

Common owns exact primitives; ledger-core owns financial predicates and commitment semantics; Database owns durable execution; Application composes authoritative context. External policy, identity, transport and replication are not reimplemented here. Historical evidence is interpreted using its original approved profile.

## Detailed normative requirements

The following retained source sections provide the complete applicable parent requirements. Their original numbering is intentional for traceability; later parent reconciliation decisions take precedence over superseded physical paths.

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

## 60. Long-term cryptographic verification

Canonical commitments bind version, domain tag, scope, sequence, predecessor, exact financial payload and required evidence references. Use unambiguous framing; historical encodings remain verifiable byte-for-byte. Common/approved providers own primitives; kernel owns commitment semantics. Algorithm changes require versioned transition evidence linking old and new commitments without rewriting history. Key rotation, revocation and compromise evidence must distinguish signing-time validity from current trust. Unknown algorithms or missing trust evidence yield unsupported or incomplete assurance, not downgrade. Independent checkpoint provenance and coverage are mandatory for claims of authenticity/completeness. Selective disclosure proofs are optional only under approved protocol and provider; prove exactly the disclosed predicate, never imply undisclosed balance or completeness. Golden vectors cover cross-version transitions, malformed proofs and domain substitution.

## 77. Financial authority and finality contracts

Bind authority reference, scope, epoch, delegated capability and required freshness to intent and commitment. Identity, Tenancy and Security determine authority; Core validates binding and required evidence; Database enforces commit-time fencing. Independent offline Books may commit locally under their authority; shared replicas remain provisional unless approved authority and finality evidence permit commitment. Reject stale epochs, mismatched participants, replayed approvals and conflicting authoritative histories. Finality outcomes distinguish proposed, prepared, provisional, committed, partially committed, aborted, compensated and indeterminate. Compensation is a new authorised effect, never erasure. No consensus or network protocol in Core. Test partition, authority revocation, split-brain, stale fencing and ambiguous commit; external protocol conformance required.

## Acceptance and evidence

Apply the acceptance criteria in the retained sections and the parent sections 88.11–88.18. Record canonical path, test revision, exact input, expected and observed outcome, evidence artifact and reviewer. No test or proof execution is claimed by this document.

## Revision history

- Initial supporting design: derived from Semantic Review 4 and the frozen 300-finding master reconciliation. Open source-level qualification remains binding.

## Individual qualification — batch 2

These proposed obligations refine the retained requirements. They do not create a second implementation authority. Acceptance scenarios are mandatory future evidence, not executed tests.

### TM-Q01 — Cross-scope substitution

**Parent invariants:** LC-010, LC-041.

**Normative obligation:** Treat client-provided scope and authorization as untrusted. Application supplies authoritative context; kernel binds evidence to operation and Book; Database enforces scope.

**Acceptance scenario:** Substitute another Book identifier into a valid intent; no commitment.

**Evidence:** record canonical owner, revision, input and observed result; status pending.

### TM-Q02 — Replay and stale authority

**Parent invariants:** LC-021, LC-022, LC-031.

**Normative obligation:** Bind operation fingerprint, protected versions and authority epoch; external security owns credential validity and revocation.

**Acceptance scenario:** Replay an approval after epoch change; stale evidence cannot authorize commit.

**Evidence:** record canonical owner, revision, input and observed result; status pending.

### TM-Q03 — Receipt forgery

**Parent invariants:** LC-023, LC-026.

**Normative obligation:** Verify receipt binding to durable outcome, intent, complete effects and predecessor; a syntactically valid digest alone proves neither durability nor permission.

**Acceptance scenario:** Construct receipt from prepared plan without durable evidence; reject success.

**Evidence:** record canonical owner, revision, input and observed result; status pending.

### TM-Q04 — History replacement

**Parent invariants:** LC-025, LC-028, LC-029.

**Normative obligation:** Require independently trusted anchor and coverage evidence for trusted history claims. A self-consistent attacker-generated chain is not independently trusted.

**Acceptance scenario:** Replace entire chain and recompute hashes; trusted verification must not pass.

**Evidence:** record canonical owner, revision, input and observed result; status pending.

### TM-Q05 — Downgrade and parser abuse

**Parent invariants:** LC-027, LC-033, LC-036.

**Normative obligation:** Reject unsupported profiles, ambiguous encodings and resource exhaustion; no fallback to weaker validation. Common owns encoding primitives; kernel owns financial schema.

**Acceptance scenario:** Submit oversized or ambiguous canonical input; bounded refusal without panic.

**Evidence:** record canonical owner, revision, input and observed result; status pending.

### TM-Q06 — Confidential evidence

**Parent invariants:** LC-037, LC-041.

**Normative obligation:** Expose only scoped diagnostic identifiers and safe classifications; Security owns disclosure policy, encryption and key custody. No raw financial payload or secret in routine diagnostics.

**Acceptance scenario:** Trigger malformed confidential entry; diagnostic output contains no protected values.

**Evidence:** record canonical owner, revision, input and observed result; status pending.

## Cross-document consistency qualification — pass 1

The controlling physical inventory is LEDGER-DESIGN.md sections 88.14–88.18 and 88.23. Earlier paths are historical requirement references, not instructions to create additional files. Resolve the following aliases before assigning implementation or verification work. All original obligations remain binding.

No explicit reference to the 32 reconciled source aliases was detected in this document by literal path matching.

The parent design controls ownership; approved ADRs control compatibility. This review does not certify semantic equivalence or executed conformance.

## Cross-document consistency qualification — pass 2

Apply the controlling interpretations in LEDGER-DESIGN.md section 88.24, including protected absence before retry, current authorization for receipt disclosure, observational verification and external activation authority. The following minimum evidence dependencies supplement, not replace, the local acceptance scenarios. Historical test references resolve through the canonical inventory. Execution remains pending.

| Local obligation | Parent LC dependencies | Minimum verification targets |
|---|---|---|
| TM-Q01 | LC-010, LC-041 | `tests/foundation.rs`, `tests/security_contracts.rs` |
| TM-Q02 | LC-021, LC-022, LC-031 | `tests/concurrency_contracts.rs`, `tests/idempotency.rs`, `tests/offline_contracts.rs` |
| TM-Q03 | LC-023, LC-026 | `tests/hash_chains.rs`, `tests/persistence_contracts.rs` |
| TM-Q04 | LC-025, LC-028, LC-029 | `tests/checkpoints.rs`, `tests/hash_chains.rs`, `tests/merkle_proofs.rs` |
| TM-Q05 | LC-027, LC-033, LC-036 | `tests/canonicalisation.rs`, `tests/compatibility.rs`, `tests/resource_exhaustion.rs` |
| TM-Q06 | LC-037, LC-041 | `tests/security_contracts.rs` |


## Comprehensive semantic consistency — section 88.39

These controlling interpretations refine existing obligations; no prior requirement is removed. Acceptance remains pending execution.

- **SC-07:** Standalone offline authority is distinct from provisional shared-scope processing. Finality requires evidence under the applicable authority and participant protocol. Acceptance: Partitioned stale epoch cannot produce final shared-scope commitment.
- **SC-11:** Identity, access and protective policy decisions are external authoritative evidence. Core binds evidence to operation and scope; it does not infer permission from balanced entries. Acceptance: Valid balanced journal with mismatched scope or stale authorization refuses commitment eligibility.


## Interface and ownership consistency — section 88.40

Controlling design interpretations; executable acceptance pending.

- **SC-13 — Validated types:** Public raw inputs and decoded evidence are untrusted; only the canonical validator constructs a validated posting. Private fields and controlled constructors preserve bindings; deserialization must revalidate, not restore authority. Acceptance: Attempt to deserialize a forged validated posting or mutate its amount after validation; neither can yield a usable plan. (Main design: 41.1–41.3; 12–13; 75.)
- **SC-18 — Version dispatch:** Select canonicalization and hash rules by explicit supported historical profile; do not fall back to current rules on unknown versions. Preserve meaningful order, multiplicity and absent/null distinctions as specified by that profile. Acceptance: Unknown profile refuses verification; reordered meaningful movements cannot pass by accidental sorting. (Main design: 21; 22; 60; 65.)
- **SC-22 — Trust boundary:** External identity and policy decisions are evidence bound to actor, operation, scope and applicable revision. Core does not implement policy evaluation; Application and persistence enforce authoritative context and commit-time conditions. Acceptance: A valid decision for another operation or obsolete authority revision cannot authorize this plan. (Main design: 28; 42.4; 77.)
- **SC-26 — Diagnostics boundary:** Core returns safe structured diagnostic values and stable semantic categories; external monitoring owns collection and alerts. Detailed evidence disclosure requires external authorization; no raw confidential journal in public errors. Acceptance: Trigger cross-scope validation failure and inspect public error and telemetry for leaked financial data. (Main design: 36; 28; 42.)


## Physical responsibility uniqueness — section 88.41

- **SC-31:** `posting/provenance.rs` / `transaction/provenance.rs`. Retain pending type review: posting binds source recognition evidence; transaction binds envelope-level authority and operation provenance. Shared fields must reuse types; no independent authority engine. Acceptance (pending): Correct transaction authority with substituted source evidence fails posting binding.
- **SC-37:** `verification/scope_verifier.rs` / `invariants/scope/cross_scope.rs`. Retain scope composition across book, organisation, account and cross-scope predicates; never treat cross-scope check alone as complete. Acceptance (pending): Substituted account within otherwise valid organisation and book fails.


## Monetary and distributed responsibility uniqueness — section 88.42

- **SC-45:** `src/distributed_contracts/fencing_requirements.rs` / `src/concurrency_contracts/fencing.rs`. Retain only for distributed authority and participant applicability; fence comparison uses canonical concurrency predicate. Acceptance (pending): An obsolete authority epoch cannot establish distributed finality.
- **SC-49:** `src/offline_contracts/conflict_classification.rs` / `src/concurrency_contracts/conflict_classification.rs`. Retain composition candidate only for combining canonical concurrency and divergent-history categories with offline authority status; no independent conflict resolver. Acceptance (pending): A divergent committed branch cannot be resolved by treating it as a stale draft.
- **SC-50:** `src/offline_contracts/replica_identity.rs` / `src/distributed_contracts/replica_reference.rs`. Consolidate delegation-only path; device identity and delegated authority remain distinct evidence from replica reference. Acceptance (pending): A valid replica reference alone cannot authorize posting.


## Portable, recovery and integrity ownership — section 88.43

- **SC-53:** `src/compatibility/version_negotiation.rs` / `src/interoperability/version_negotiation.rs`. Consolidate. One pure compatibility selection rule; transport negotiation remains external and historical verification uses recorded version. Acceptance (pending): Unsupported version cannot silently downgrade.
- **SC-56:** `src/verification/scope_verifier.rs` / `src/invariants/scope/cross_scope.rs`. Consolidate. Dispatch requested scope checks to canonical book, organisation, account and cross-scope predicates; preserve coverage reporting at verification entry point. Acceptance (pending): Matching account identifier in a different Book fails.
- **SC-58:** `src/security_contracts/integrity_requirements.rs` / `src/integrity/commitment.rs`. Retain conditional. Security supplies required evidence profile; commitment verification owns digest semantics; neither substitutes authorization for integrity. Acceptance (pending): Authentic authorization with altered committed bytes fails.


## Canonical inventory baseline — section 88.44

Resolve physical references through the 46 terminal aliases and 617-path register in LEDGER-DESIGN.md §88.44. All existing obligations remain binding at canonical destinations. This document does not authorize separate delegation-only files, new compatibility facades, or source-level readiness claims. Distinct composition, module exports, test coverage and dependency order remain subject to qualification.


## Module hierarchy qualification — section 88.45

Apply MH-01–MH-06 in LEDGER-DESIGN.md §88.45 to this specification. Resolve historical aliases before assigning implementation ownership. Candidate module paths do not authorize public exports or bypasses of validated types. Source declarations, consumer compatibility and executable coverage remain unverified.


## Implementation prerequisite alignment (88.46)

G3 evidence authenticity and G5 authority/finality remain distinct; digest presence never grants authorization. This is a proposed qualification prerequisite, not a verified import graph. Existing obligations remain binding.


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

Exercise substituted evidence, stale authority and malformed inputs. All 70 G8 artifact contracts are registered in the main design; no executable evidence is claimed. Existing obligations remain binding.


## Public API boundary qualification (main design §88.54)

Audit serde, trait conversions, feature gates and evidence substitution as bypass surfaces. All PE-01–PE-12 rules apply; proposed visibility does not certify actual Rust exports. Preserve earlier obligations and require source-level qualification before release.


## Protected public contract qualification (main design §88.55)

Audit derives, traits, builders, FFI and forged trust context. PT-01–PT-08 apply in addition to earlier obligations. Actual symbol enforcement remains unverified.


## Legacy interface migration qualification (main design §88.56)

Reject legacy bypasses, forged formats and unsafe downgrade. LM-01–LM-08 supplement earlier requirements; executable qualification remains pending.


## Physical inventory qualification (main design §88.57)

Review visibility and evidence substitution after any physical change. All PI-01–PI-08 gates apply; actual physical approval and executable evidence remain pending.


## Dependency-derived implementation sequencing (main design §88.58)

Review evidence trust before exposing public operations. The semantic waves are planning aids only; actual dependencies, external approvals and applicable G0–G8 qualification gates remain mandatory. Tests accompany implementation; failed checks block promotion.


## Final cross-document consistency (main design §88.59)

Apply CC-01–CC-12 as controlling interpretations of retained historical proposals. This document has 24 distinct explicit Rust/JSON path references: 21 canonical and 3 historical aliases; none unresolved under the stated audit scope. Historical alias references do not authorize duplicate files. All applicable earlier obligations remain binding at their canonical destinations. Structural agreement does not establish executable conformance or D4 readiness.


## Final replacement candidate qualification (main design §88.60)

Apply FR-01–FR-12 and the controlling precedence in §88.60. This specification contributes trust boundaries and adversarial evidence to the release evidence. Retain all prior obligations and report missing or indeterminate evidence as pending, not passed. Record source revision, configuration, evidence digest and independent reviewer for applicable acceptance results. Owner approval of the documentation does not establish implementation or D4 readiness. No physical creation or incompatible contract change is authorized by this candidate.
