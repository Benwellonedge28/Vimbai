# Vimbai Ledger Core — Proof Obligations

## As built, 2027-01-01

This section states what the code and tests show today. The design below it is kept as written.

### Purpose

The claims the ledger's safety rests on, with what would prove each and what evidence exists. No row claims a proof that has not been
carried out. Requirements: sections 54 and 66 to 70 of [RECONCILED-REQUIREMENTS.md](../../../RECONCILED-REQUIREMENTS.md).

| Id | Obligation | Assumptions | Status | Evidence | Counterexample sought |
| --- | --- | --- | --- | --- | --- |
| PO-01 | post keeps S1 to S5 of the [formal model](../formal/FORMAL-MODEL.md) | Money is exact; the store appends atomically | Argued by construction; tested | `src/tests.rs`, `rust/tests/financial-integrity/tests/posting_door.rs` | An accepted unbalanced or half-reversed entry |
| PO-02 | Equal canonical bytes iff equal facts | Field numbers and framing as specified | Tested | `the_same_facts_give_the_same_bytes_and_different_facts_different_bytes` | Two fact sets giving one byte string |
| PO-03 | A changed entry breaks verification at that entry | SHA-256 collision resistance | Tested | `a_changed_entry_breaks_the_chain_where_it_changed` | A change that still verifies |
| PO-04 | Format 1 bytes are produced identically by an independent encoder | The independent encoder follows the protocol text | Tested | `every_format_one_golden_vector_is_reproduced_exactly` | A vector the crate does not reproduce |
| PO-05 | A kept balance moved forward equals a full recount | Exact addition | Tested over 20,000 entries | `rust/tests/scale/tests/long_chain.rs` | A drift between the two |
| PO-06 | A checkpoint catches truncation and rebuilding, and trust cannot be forged by the rebuilder | The checkpoint is kept where the rebuilder cannot write | Tested | CHK-01 to CHK-07 in `src/integrity/checkpoints/tests.rs` | A rebuilt history reported trusted |
| PO-07 | The stored journal's door refines the kernel's door | Accounting's receipts make operations unique | Argued, partly tested | [FORMAL-MODEL.md](../formal/FORMAL-MODEL.md), "Refinement" | A repeat posted twice through Accounting |
| PO-08 | Allocation conserves the whole | — | Open | `monetary/allocation` not built | — |
| PO-09 | Offline and distributed finality never report a partial commit as final | — | Open | not built | — |

No obligation has a machine-checked proof. Tests show the claims on the cases run; they do not rule out a case not run.

## The design

**Status:** proposed normative design; implementation and independent qualification pending.

**Authority:** `LEDGER-DESIGN.md`, sections 54, 66–70; latest alias dispositions control physical paths.

## Purpose and scope

List theorem assumptions, refinement obligations, proof status, counterexamples and evidence; no claim of executed proof.

## Specific contract and counterexample

Proof obligations: preservation of balance and scope under commit; immutability under correction; uniqueness under concurrent retry; deterministic canonicalisation; completeness under replay; refinement of backend atomic execution. Each obligation requires assumptions, theorem statement, counterexample search, proof artifact and independent review. All remain open until evidence exists.

## Ownership and assumptions

Common owns exact primitives; ledger-core owns financial predicates and commitment semantics; Database owns durable execution; Application composes authoritative context. External policy, identity, transport and replication are not reimplemented here. Historical evidence is interpreted using its original approved profile.

## Detailed normative requirements

The following retained source sections provide the complete applicable parent requirements. Their original numbering is intentional for traceability; later parent reconciliation decisions take precedence over superseded physical paths.

## 54. Proof obligations

Specify a bounded TLA+ model (subject to tooling approval) with variables history, head, operationIndex, accountVersions, periodVersions, authorityEpoch, prepared, durableReceipts and outcome. Init establishes trusted genesis and empty operation index. Actions Prepare, Commit, Reject, LoseResponse, Retry, Reverse, ChangePeriod, ChangeAuthority and Recover must preserve type correctness, balance, prefix immutability, receipt correspondence, operation uniqueness and scope isolation. Model concurrent writers and crash/restart; fairness assumptions apply only to liveness, never safety. Progress is conditional on available resources, authority and backend connectivity. Include a refinement table mapping abstract actions to kernel contracts and database atomic operations. Counterexamples block qualification until resolved. Independent reviewers must check assumptions, particularly atomic storage and trusted context; the kernel cannot prove a backend durable merely from a receipt-shaped object.

## 66. Independent conformance specifications

Publish backend-neutral input/output fixtures and normative assertions, not a second production ledger. SQLite and PostgreSQL suites must exercise identical exact posting, scope, predecessor, period, reversal, idempotency, atomic account creation, receipt and recovery contracts. Unsupported backend capability fails closed. Independent verifiers may implement published specifications outside the production kernel for assurance; their results cannot become competing posting authority. Portable evidence includes format version, scope, coverage, commitments and trust references. Conformance reports identify tested commit, backend version, configuration, vector hashes and failures. No certification from a mock alone. Cross-backend results must agree on financial semantics, not physical storage layout.

## 67. Fault-injection and adversarial qualification

Inject failures before/after every durable write boundary, receipt creation, transaction commit, response delivery, migration step and replication activation. Test process kill, power-loss simulation, disk exhaustion, corrupted pages, malformed bundles, duplicate requests, stale epochs, concurrent reversals, phantom reads, clock rollback and missing history. Database and runtime own actual fault harnesses; kernel tests pure contracts and error classifications. For each run capture seed, schedule, fault point, backend configuration, expected invariant, recovered head and receipt outcome. Oracle: either complete valid committed effect set or proven absence, with unknown explicitly retained until resolved. Fuzz parsing and resource accounting with bounded budgets; no panics or false successful validation on malformed input. Benchmark exact workloads with declared hardware, no unsupported throughput claims.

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

## 69. Financial assurance and safety cases

Top claim: authoritative financial effects preserve exact ledger invariants within declared trust, durability and authority assumptions. Subclaims: exact arithmetic; immutable history; atomic durable effects; concurrency safety; evidence binding; offline/distributed authority; historical verification; safe recovery; resource-aware refusal. For each claim record argument, supporting tests/proofs, responsible owner, assumptions, residual risk and independent reviewer. Distinguish financial consistency from source-fact truth, authorization, confidentiality and infrastructure availability. Compromised trust anchors, unavailable historical evidence and unsupported backend capabilities limit assurance. No universal guarantee from hash chains or signatures alone. Changes invalidate affected evidence and require requalification. Safety takes precedence over availability when authoritative correctness cannot be established.

## 70. Final implementation and D4 qualification gates

D4 is a target subject to the repository's authoritative readiness definition. Require approved design and ADR reconciliation; complete per-file contracts; resolved dependency graph and boundary checks; exact-only authoritative paths; all LC and F predicates verified; historical compatibility; both supported backend conformance suites; security and tenancy integration; offline and distributed contracts for supported deployment modes; fault recovery; deterministic cross-platform vectors; independent verification; performance evidence; full consumer and generic-writer reachability audit; and independent review. Record each gate with owner, commit, test command, result and evidence hash. Unsupported optional capabilities must be explicitly excluded from qualification scope, not marked passed. Run repository-required formatting, lint, build, tests and CI under applicable instructions; no failing code pushed. No implementation, proof execution, benchmark or D4 certification is asserted by this design extension. Preserve one pure kernel and all original ownership boundaries.

## Acceptance and evidence

Apply the acceptance criteria in the retained sections and the parent sections 88.11–88.18. Record canonical path, test revision, exact input, expected and observed outcome, evidence artifact and reviewer. No test or proof execution is claimed by this document.

## Evidence ledger for proof obligations — PO-01–06

| ID | Claim | Required evidence | Limitation |
|---|---|---|---|
| PO-01 | Exact monetary conservation | Algebraic argument over Common exact values and property vectors | Does not prove recognition policy. |
| PO-02 | Atomic effect publication | Backend refinement argument and crash-injection results on SQLite and PostgreSQL | Mock success is insufficient. |
| PO-03 | Idempotent durable outcome | Concurrent retry schedules and durable outcome lookup evidence | Requires protected operation uniqueness. |
| PO-04 | Historical immutability | Prefix-preservation argument and mutation rejection tests | Hashes alone do not establish trusted origin. |
| PO-05 | Deterministic validation | Cross-target canonical vectors and partition equivalence | Applies only to supported versioned profiles. |
| PO-06 | Recovery safety | Replay equivalence, trusted coverage and activation guard tests | Recovery availability is not guaranteed. |

Every proof record must identify claim, assumptions, canonical implementation revision, model revision, method, bounds, result, counterexamples, independent reviewer and evidence digest. Status values are proposed, pending, satisfied, failed or invalidated; no pending claim may be counted as satisfied. Changes to dependencies, canonical profiles, backend isolation or authority rules invalidate affected evidence until requalified. Independent reference implementations are test or assurance instruments, never alternative production writers.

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
| PO-01 | LC-001, LC-002, LC-009 | `tests/double_entry.rs`, `tests/exact_money.rs` |
| PO-02 | LC-021, LC-024 | `tests/concurrency_contracts.rs`, `tests/posting_contracts.rs` |
| PO-03 | LC-022, LC-023 | `tests/idempotency.rs`, `tests/persistence_contracts.rs` |
| PO-04 | LC-012, LC-025, LC-028 | `tests/checkpoints.rs`, `tests/hash_chains.rs`, `tests/journal_integrity.rs` |
| PO-05 | LC-033, LC-044 | `tests/canonicalisation.rs`, `tests/deterministic_execution.rs` |
| PO-06 | LC-029, LC-030 | `tests/merkle_proofs.rs`, `tests/recovery_contracts.rs` |

## Cross-document consistency qualification — pass 3

Prove successful preparation implies all four predicates for every monetary line; prove successful commitment preserves the protected account evidence. Counterexamples must not produce a durable receipt.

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


## Comprehensive semantic consistency — section 88.39

These controlling interpretations refine existing obligations; no prior requirement is removed. Acceptance remains pending execution.

- **SC-12:** Independent verification is not a competing production writer. Design traceability and proposed scenarios are not executable evidence or D4 qualification. Acceptance: Missing backend fault-injection results block D4 even if every design identifier is mapped.


## Interface and ownership consistency — section 88.40

Controlling design interpretations; executable acceptance pending.

- **SC-20 — Concurrency interface:** Plan binds all financial read dependencies and effect set; persistence protects them through invariant-preserving isolation. Core specifies predicates, not locks or MVCC. Fresh context is required when dependencies change. Acceptance: Concurrent period closure and posting cannot both succeed in an ordering that violates period eligibility. (Main design: 24; 25; 83.)
- **SC-23 — Verification interface:** Verification report distinguishes checked range, completeness, predicate results and independent trust. A valid partial proof or digest cannot imply full history coverage; read errors must propagate rather than terminate iteration as success. Acceptance: Inject a read failure between valid records; report incomplete or error, never complete verified history. (Main design: 34; 41.1; 64.)
- **SC-25 — Single implementation ownership:** Historical alias paths preserve obligations but are not additional physical implementations. Facades delegate to canonical predicates; independent test oracles are not production authorities. Acceptance: Architecture and call-path review finds two production balance or reversal predicates; qualification fails even if outputs agree on samples. (Main design: 87; 88.14–88.18; 85.)


## Physical responsibility uniqueness — section 88.41

- **SC-34:** `resource_management/verification.rs` / `verification/completeness.rs`. Retain resource-specific evidence predicate; completeness composes its result with history and requested coverage, not a second resource counter. Acceptance (pending): Work within budget but missing records cannot be declared complete.
- **SC-38:** `verification/evidence_bundle_verifier.rs` / `verification/report.rs`. Retain orchestration candidate; report is result model, not independent verifier. Dispatch requested guarantees to canonical predicates and preserve incomplete results. Acceptance (pending): One successful proof cannot mask an unsupported requested guarantee.


## Monetary and distributed responsibility uniqueness — section 88.42

- **SC-41:** `src/journal/identity.rs` / `src/invariants/identity/journal_identity.rs`. Retain composition candidate only for journal envelope identity and source/line bindings; reuse canonical identity checks. Acceptance (pending): Duplicate line identity fails even with a unique journal identity.


## Portable, recovery and integrity ownership — section 88.43

- **SC-58:** `src/security_contracts/integrity_requirements.rs` / `src/integrity/commitment.rs`. Retain conditional. Security supplies required evidence profile; commitment verification owns digest semantics; neither substitutes authorization for integrity. Acceptance (pending): Authentic authorization with altered committed bytes fails.
- **SC-60:** `src/performance/incremental_verification.rs` / `src/verification/completeness.rs`. Retain conditional. Reuse prior verified coverage only with matching immutable reference and version; completeness remains canonical. Acceptance (pending): Changed head invalidates stale coverage claim.


## Canonical inventory baseline — section 88.44

Resolve physical references through the 46 terminal aliases and 617-path register in LEDGER-DESIGN.md §88.44. All existing obligations remain binding at canonical destinations. This document does not authorize separate delegation-only files, new compatibility facades, or source-level readiness claims. Distinct composition, module exports, test coverage and dependency order remain subject to qualification.


## Module hierarchy qualification — section 88.45

Apply MH-01–MH-06 in LEDGER-DESIGN.md §88.45 to this specification. Resolve historical aliases before assigning implementation ownership. Candidate module paths do not authorize public exports or bypasses of validated types. Source declarations, consumer compatibility and executable coverage remain unverified.


## Implementation prerequisite alignment (88.46)

DP-09 requires actual import and feature evidence; gate assignment is not a proof of cycle freedom. This is a proposed qualification prerequisite, not a verified import graph. Existing obligations remain binding.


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

Separate executable evidence from proof obligations and record gaps. All 70 G8 artifact contracts are registered in the main design; no executable evidence is claimed. Existing obligations remain binding.


## Public API boundary qualification (main design §88.54)

Compile-fail and negative evidence tests are required proof obligations. All PE-01–PE-12 rules apply; proposed visibility does not certify actual Rust exports. Preserve earlier obligations and require source-level qualification before release.


## Protected public contract qualification (main design §88.55)

Require compile-fail and adversarial evidence tests; do not infer enforcement from visibility. PT-01–PT-08 apply in addition to earlier obligations. Actual symbol enforcement remains unverified.


## Legacy interface migration qualification (main design §88.56)

Require old/new consumer and historical equivalence evidence. LM-01–LM-08 supplement earlier requirements; executable qualification remains pending.


## Physical inventory qualification (main design §88.57)

A retained path is not a discharged proof; demonstrate distinct obligations and evidence. All PI-01–PI-08 gates apply; actual physical approval and executable evidence remain pending.


## Dependency-derived implementation sequencing (main design §88.58)

Discharge proofs against actual implementation, not wave completion. The semantic waves are planning aids only; actual dependencies, external approvals and applicable G0–G8 qualification gates remain mandatory. Tests accompany implementation; failed checks block promotion.


## Final cross-document consistency (main design §88.59)

Apply CC-01–CC-12 as controlling interpretations of retained historical proposals. This document has 23 distinct explicit Rust/JSON path references: 23 canonical and 0 historical aliases; none unresolved under the stated audit scope. Historical alias references do not authorize duplicate files. All applicable earlier obligations remain binding at their canonical destinations. Structural agreement does not establish executable conformance or D4 readiness.


## Final replacement candidate qualification (main design §88.60)

Apply FR-01–FR-12 and the controlling precedence in §88.60. This specification contributes proof obligations and independent review to the release evidence. Retain all prior obligations and report missing or indeterminate evidence as pending, not passed. Record source revision, configuration, evidence digest and independent reviewer for applicable acceptance results. Owner approval of the documentation does not establish implementation or D4 readiness. No physical creation or incompatible contract change is authorized by this candidate.
