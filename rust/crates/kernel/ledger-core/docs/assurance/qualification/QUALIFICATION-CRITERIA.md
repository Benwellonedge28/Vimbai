# Vimbai Ledger Core — Qualification Criteria

## As built, 2027-01-01

This section states what the code and tests show today. The design below it is kept as written.

### Purpose

What must be shown before the ledger kernel is called ready for real money, and what does not count. Requirements: sections 38, 47 and
70 of [RECONCILED-REQUIREMENTS.md](../../../RECONCILED-REQUIREMENTS.md). Finishing documents never qualifies anything.

### Gates

| Gate | What must be shown | Evidence kept | Refused when |
| --- | --- | --- | --- |
| G0 primitives | Typed errors, budgets, identifiers; no unsafe code | `xtask safety`, unit tests | any unsafe code or untyped failure |
| G1 money and time | Exact Money only; six places; no rounding | LC-002 to LC-004 tests | any float or silent rounding |
| G2 predicates | Each invariant has a passing positive and failing negative test | the invariant catalogue | a Held row without a test |
| G3 canonical bytes | Independent vectors reproduced; historical stamps still verify | golden vectors; Accounting's legacy tests | any vector differs |
| G4 effects | Atomic commit, uncertain outcome resolved by reading | Database's journal append tests | partial commit observable |
| G5 authority and restore | Provisional versus final; verified restore | Offline Sync, Recovery | not built: refused |
| G6 independent verification | A second implementation agrees on every vector | the independent format 1 encoder | disagreement |
| G7 consumers | Every consumer posts through the door | LC-008 row | a second writer |
| G8 evidence | All of the above kept and reproducible | CI runs on the PR | missing evidence |

### Evidence record

Each piece of evidence names: the commit, the command, the platform, the outcome and the date. CI runs on the draft pull request are the
record for G0 to G4 and G6 today.

### Current state

G0 to G3 and G6 are met for the built files. G4 is met by Database's tests for the journal. G5 is refused because it is not built. G7 is
met for Accounting. The kernel is not qualified as a whole, and nothing in this repository should say it is.

### Approval

Qualification needs the owner's approval after an independent review. Neither has happened.

## The design

**Status:** proposed normative design; implementation and independent qualification pending.

**Authority:** `LEDGER-DESIGN.md`, sections 38, 47, 70; latest alias dispositions control physical paths.

## Purpose and scope

Define all qualification gates, evidence schema, refusal criteria, optional scope and approval; never infer D4 from document completion.

## Specific contract and counterexample

Qualification requires reviewed ownership, safe Rust, exact arithmetic, deterministic tests, backend fault injection, migration compatibility, independent verification and reviewed evidence. A failed or missing mandatory gate blocks D4. Optional features must declare scope and cannot conceal missing mandatory guarantees. Record revision, configuration, test command, outcome and reviewer.

## Ownership and assumptions

Common owns exact primitives; ledger-core owns financial predicates and commitment semantics; Database owns durable execution; Application composes authoritative context. External policy, identity, transport and replication are not reimplemented here. Historical evidence is interpreted using its original approved profile.

## Detailed normative requirements

The following retained source sections provide the complete applicable parent requirements. Their original numbering is intentional for traceability; later parent reconciliation decisions take precedence over superseded physical paths.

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

## 47. Acceptance and production qualification

Production qualification requires executable evidence that every authoritative monetary path uses exact amounts; every journal validation path delegates to one engine; all applicable LC invariants pass; historical analytics defects are resolved in their owning components; historical commitments remain verifiable; reversals preserve exact multiplicity; resource exhaustion fails safely; both supported database integrations satisfy the contracts; offline integration preserves correctness; modified effects cannot reuse approval; recovery detects inconsistent history; dependency boundaries and required CI checks pass; and applicable independent reviews are complete. Pure kernel tests must run without database, network or running Vimbai server.

Record commit, test command, environment, dependency lock, fixture versions, expected and observed results, reviewer and unresolved failures for every qualification gate. Include cross-backend race, crash, restoration, migration, security and complete workflow evidence from the owning components. No passing unit suite alone establishes end-to-end durability, security or distributed finality. D4 is a target, not an achieved rating. Design completeness and implementation readiness are separate decisions.

## 70. Final implementation and D4 qualification gates

D4 is a target subject to the repository's authoritative readiness definition. Require approved design and ADR reconciliation; complete per-file contracts; resolved dependency graph and boundary checks; exact-only authoritative paths; all LC and F predicates verified; historical compatibility; both supported backend conformance suites; security and tenancy integration; offline and distributed contracts for supported deployment modes; fault recovery; deterministic cross-platform vectors; independent verification; performance evidence; full consumer and generic-writer reachability audit; and independent review. Record each gate with owner, commit, test command, result and evidence hash. Unsupported optional capabilities must be explicitly excluded from qualification scope, not marked passed. Run repository-required formatting, lint, build, tests and CI under applicable instructions; no failing code pushed. No implementation, proof execution, benchmark or D4 certification is asserted by this design extension. Preserve one pure kernel and all original ownership boundaries.

## Acceptance and evidence

Apply the acceptance criteria in the retained sections and the parent sections 88.11–88.18. Record canonical path, test revision, exact input, expected and observed outcome, evidence artifact and reviewer. No test or proof execution is claimed by this document.

## Revision history

- Initial supporting design: derived from Semantic Review 4 and the frozen 300-finding master reconciliation. Open source-level qualification remains binding.


## Individual qualification — batch 3

These obligations refine the controlling design; they do not establish executed evidence or transfer external ownership.

### QC-Q01 — Readiness authority

**Parent invariants:** LC-047, LC-050.

**Normative requirement:** Use the approved readiness definition and record scope, revision, reviewer and evidence for each gate.

**Minimum acceptance scenario:** A design-only archive cannot establish D4.

**Evidence status:** pending execution and independent review.

### QC-Q02 — Build and dependency gates

**Parent invariants:** LC-002, LC-038, LC-048.

**Normative requirement:** Require resolved dependency graph, safe Rust checks, exact monetary path audit and approved exceptions.

**Minimum acceptance scenario:** A passing unit test cannot waive an unauthorized dependency.

**Evidence status:** pending execution and independent review.

### QC-Q03 — Backend gates

**Parent invariants:** LC-021, LC-024, LC-030.

**Normative requirement:** Require each supported backend and deployment mode to pass concurrency, crash and recovery conformance independently.

**Minimum acceptance scenario:** SQLite success cannot qualify PostgreSQL.

**Evidence status:** pending execution and independent review.

### QC-Q04 — Compatibility gates

**Parent invariants:** LC-033, LC-044, LC-049.

**Normative requirement:** Require historical vectors and deterministic results across supported targets and profiles.

**Minimum acceptance scenario:** A changed canonical byte sequence without approved migration blocks release.

**Evidence status:** pending execution and independent review.

### QC-Q05 — Integration gates

**Parent invariants:** LC-010, LC-037, LC-041.

**Normative requirement:** Require authoritative scope and security evidence, redacted diagnostics and caller reachability review.

**Minimum acceptance scenario:** A client-supplied authorization assertion must not qualify.

**Evidence status:** pending execution and independent review.

### QC-Q06 — Performance and release gates

**Parent invariants:** LC-035, LC-036, LC-050.

**Normative requirement:** Record workloads, resource budgets, environment, measured results and unsupported capabilities; keep failures and unknowns visible.

**Minimum acceptance scenario:** An unmeasured scalability claim cannot be marked passed.

**Evidence status:** pending execution and independent review.

## Cross-document consistency qualification — pass 1

The controlling physical inventory is LEDGER-DESIGN.md sections 88.14–88.18 and 88.23. Earlier paths are historical requirement references, not instructions to create additional files. Resolve the following aliases before assigning implementation or verification work. All original obligations remain binding.

No explicit reference to the 32 reconciled source aliases was detected in this document by literal path matching.

The parent design controls ownership; approved ADRs control compatibility. This review does not certify semantic equivalence or executed conformance.

## Cross-document consistency qualification — pass 2

Apply the controlling interpretations in LEDGER-DESIGN.md section 88.24, including protected absence before retry, current authorization for receipt disclosure, observational verification and external activation authority. The following minimum evidence dependencies supplement, not replace, the local acceptance scenarios. Historical test references resolve through the canonical inventory. Execution remains pending.

| Local obligation | Parent LC dependencies | Minimum verification targets |
|---|---|---|
| QC-Q01 | LC-047, LC-050 | `tests/regression_tests.rs` |
| QC-Q02 | LC-002, LC-038, LC-048 | `tests/exact_money.rs`, `tests/regression_tests.rs` |
| QC-Q03 | LC-021, LC-024, LC-030 | `tests/concurrency_contracts.rs`, `tests/posting_contracts.rs`, `tests/recovery_contracts.rs` |
| QC-Q04 | LC-033, LC-044, LC-049 | `tests/canonicalisation.rs`, `tests/compatibility.rs`, `tests/deterministic_execution.rs` |
| QC-Q05 | LC-010, LC-037, LC-041 | `tests/foundation.rs`, `tests/security_contracts.rs` |
| QC-Q06 | LC-035, LC-036, LC-050 | `tests/regression_tests.rs`, `tests/resource_exhaustion.rs` |


## Comprehensive semantic consistency — section 88.39

These controlling interpretations refine existing obligations; no prior requirement is removed. Acceptance remains pending execution.

- **SC-12:** Independent verification is not a competing production writer. Design traceability and proposed scenarios are not executable evidence or D4 qualification. Acceptance: Missing backend fault-injection results block D4 even if every design identifier is mapped.


## Interface and ownership consistency — section 88.40

Controlling design interpretations; executable acceptance pending.

- **SC-16 — Dependency direction:** Core cannot import Services, Database, domains, Platform or Application, directly or through transitive dependencies. Services database exception does not propagate to Core. Proposed Common specialists require classification approval. Acceptance: Reject a resolved Core dependency graph that reaches Database through an intermediate helper or enabled feature. (Main design: 44; 84–85; ADR-002/003/009.)
- **SC-24 — Consumer migration:** Existing facades remain historical compatibility surfaces until approved migration. No new authoritative float path; breaking changes require approved version and consumer transition. Verify actual consumers before choosing final signatures. Acceptance: Legacy input cannot bypass exact validation; incompatible change without version and consumer evidence blocks release. (Main design: 41.3; 35; 65; ADR-004.)
- **SC-25 — Single implementation ownership:** Historical alias paths preserve obligations but are not additional physical implementations. Facades delegate to canonical predicates; independent test oracles are not production authorities. Acceptance: Architecture and call-path review finds two production balance or reversal predicates; qualification fails even if outputs agree on samples. (Main design: 87; 88.14–88.18; 85.)


## Physical responsibility uniqueness — section 88.41

- **SC-36:** `verification/recovery_verifier.rs` / `recovery_contracts/activation_verification.rs`. Retain portable recovery composition distinct from activation gate, as in 88.18; reuse all canonical predicates. Acceptance (pending): Portable verification succeeds for requested coverage but activation is refused when authority evidence is absent.


## Monetary and distributed responsibility uniqueness — section 88.42

- **SC-42:** `src/accounting_constraints/verification.rs` / `src/accounting_constraints/evaluation.rs`. Retain reporting boundary only if it adds evidence coverage distinct from evaluation; evaluation owns predicate composition and unknown constraint refusal. Acceptance (pending): An unsupported recognition constraint cannot be reported verified.


## Portable, recovery and integrity ownership — section 88.43

- **SC-60:** `src/performance/incremental_verification.rs` / `src/verification/completeness.rs`. Retain conditional. Reuse prior verified coverage only with matching immutable reference and version; completeness remains canonical. Acceptance (pending): Changed head invalidates stale coverage claim.
- **SC-61:** `src/diagnostics/error_codes.rs` / `src/foundation/errors.rs`. Retain conditional. Stable diagnostic mapping may be separate from typed error representation; no second error taxonomy with contradictory outcomes. Acceptance (pending): Incomplete evidence cannot map to successful verification.


## Canonical inventory baseline — section 88.44

Resolve physical references through the 46 terminal aliases and 617-path register in LEDGER-DESIGN.md §88.44. All existing obligations remain binding at canonical destinations. This document does not authorize separate delegation-only files, new compatibility facades, or source-level readiness claims. Distinct composition, module exports, test coverage and dependency order remain subject to qualification.


## Module hierarchy qualification — section 88.45

Apply MH-01–MH-06 in LEDGER-DESIGN.md §88.45 to this specification. Resolve historical aliases before assigning implementation ownership. Candidate module paths do not authorize public exports or bypasses of validated types. Source declarations, consumer compatibility and executable coverage remain unverified.


## Implementation prerequisite alignment (88.46)

G8 aggregates executable evidence developed throughout G0–G7; unresolved dependencies block qualification. This is a proposed qualification prerequisite, not a verified import graph. Existing obligations remain binding.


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

Require reproducible results and explicit skipped-case dispositions. All 70 G8 artifact contracts are registered in the main design; no executable evidence is claimed. Existing obligations remain binding.


## Public API boundary qualification (main design §88.54)

Require feature/target export audit, consumer compilation and negative tests. All PE-01–PE-12 rules apply; proposed visibility does not certify actual Rust exports. Preserve earlier obligations and require source-level qualification before release.


## Protected public contract qualification (main design §88.55)

Require feature/target symbol inventory and external compile-fail tests. PT-01–PT-08 apply in addition to earlier obligations. Actual symbol enforcement remains unverified.


## Legacy interface migration qualification (main design §88.56)

Require actual consumer inventory and successful feature/target compilation. LM-01–LM-08 supplement earlier requirements; executable qualification remains pending.


## Physical inventory qualification (main design §88.57)

PI-01–08 are creation and retention gates, not executable qualification. All PI-01–PI-08 gates apply; actual physical approval and executable evidence remain pending.


## Dependency-derived implementation sequencing (main design §88.58)

Require executable evidence and block failed promotion. The semantic waves are planning aids only; actual dependencies, external approvals and applicable G0–G8 qualification gates remain mandatory. Tests accompany implementation; failed checks block promotion.


## Final cross-document consistency (main design §88.59)

Apply CC-01–CC-12 as controlling interpretations of retained historical proposals. This document has 17 distinct explicit Rust/JSON path references: 17 canonical and 0 historical aliases; none unresolved under the stated audit scope. Historical alias references do not authorize duplicate files. All applicable earlier obligations remain binding at their canonical destinations. Structural agreement does not establish executable conformance or D4 readiness.


## Final replacement candidate qualification (main design §88.60)

Apply FR-01–FR-12 and the controlling precedence in §88.60. This specification contributes D4 gate evidence and reviewer decision to the release evidence. Retain all prior obligations and report missing or indeterminate evidence as pending, not passed. Record source revision, configuration, evidence digest and independent reviewer for applicable acceptance results. Owner approval of the documentation does not establish implementation or D4 readiness. No physical creation or incompatible contract change is authorized by this candidate.
