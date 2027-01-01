# Vimbai Ledger Core — Formal Model

## As built, 2027-01-01

This section states what the code and tests show today. The design below it is kept as written.

### Purpose

A typed model of the ledger small enough to reason about: its state, the moves it allows, what must always hold and what must
eventually happen. Requirements: sections 51 to 59 and 69 of [RECONCILED-REQUIREMENTS.md](../../../RECONCILED-REQUIREMENTS.md). The
model is checked by tests, not by a model checker; section "Limits" says what that leaves unproven.

### State

For one Book b, the state is S = (H, R, P) where:

- H = ⟨(E₁, h₁), …, (Eₙ, hₙ)⟩ is the committed history: entries with their commitments, hᵢ = C(Eᵢ, hᵢ₋₁), h₀ = G(b).
- R ⊆ ids(H) × ids(H) is the reversal relation: (o, r) when Eᵣ reverses Eₒ.
- P : OperationId ⇀ (ids(H) × Digest) maps each committed operation to its entry and content digest.

C is the commitment function of the [commitment protocol](../protocols/COMMITMENT-PROTOCOL.md); G is the genesis digest.

### Transition

post(S, E) → S' or refusal:

1. scope(E) = b, else refuse `ScopeMismatch`.
2. If op(E) ∈ dom(P): if content(E) = P(op(E)).digest then S' = S (already posted) else refuse `ConflictingRepeat`.
3. E satisfies the line and balance predicates, else refuse.
4. If E reverses o: o ∈ ids(H), o ∉ dom(R), and lines(E) is the mirror multiset of lines(Eₒ), else refuse.
5. S' = (H · (E, C(E, hₙ)), R ∪ {(o, id(E))} if a reversal, P[op(E) ↦ (id(E), content(E))]).

There is no transition that changes or removes an element of H.

### Safety properties

For every reachable S:

- S1 (balance): every E in H balances in every currency.
- S2 (integrity): every hᵢ = C(Eᵢ, hᵢ₋₁).
- S3 (reversal): R is a partial injection, each pair is a whole mirror, and no entry is reversed twice.
- S4 (idempotence): at most one entry per operation.
- S5 (scope): every entry in H is of b.

Each holds in the initial state (H empty) and is kept by post, by construction of steps 1 to 5.

### Liveness

L1: a request that passes the checks and whose predecessor is still the tip is committed once the store answers. L2: an uncertain
commit is resolved by reading P. Both depend on the store (P18) and are not claims of the kernel alone.

### Refinement

`posting::validate_posting` implements steps 1 to 5 over an in-memory `held` list. `integrity::hash_chains::stored_journal::admit_stored`
implements steps 1, 3 and 4 for Accounting's stored journal; step 2 is carried out by Accounting's receipts and references, and the
sequence is replaced by link order. This difference is recorded in [LEDGER-DESIGN.md](../../../LEDGER-DESIGN.md) as still open.

### Limits

The properties are shown by tests over chosen and generated histories (`src/tests.rs`, `rust/tests/scale`), not proved for all
histories. Concurrency, crash and partition are outside this model; see the [failure model](../../assurance/failure_models/FAILURE-MODEL.md).

## The design

**Status:** proposed normative design; implementation and independent qualification pending.

**Authority:** `LEDGER-DESIGN.md`, sections 51–59, 69; latest alias dispositions control physical paths.

## Purpose and scope

Define typed states, transition relation, assumptions, safety/liveness separation, refinement and bounded-model limitations.

## Specific contract and counterexample

Let S be the committed state, I the immutable intent, C the versioned context and B the resource budget. Validation is a partial deterministic function V(I,C,B); commitment is a refinement of a successful validation, not a mutation by V. For every successful transition S→S′, all applicable invariants hold in S′. A rejected or incomplete transition cannot publish financial effects. Liveness requires available storage and authority; safety does not imply liveness. Counterexample: two plans validated against the same predecessor cannot both commit against it.

## Ownership and assumptions

Common owns exact primitives; ledger-core owns financial predicates and commitment semantics; Database owns durable execution; Application composes authoritative context. External policy, identity, transport and replication are not reimplemented here. Historical evidence is interpreted using its original approved profile.

## Detailed normative requirements

The following retained source sections provide the complete applicable parent requirements. Their original numbering is intentional for traceability; later parent reconciliation decisions take precedence over superseded physical paths.

## 51. Formal mathematical foundations

Normative extension to sections 7–22. These contracts refine existing predicates; they do not authorize a second validator. Let J be a finite ordered collection of lines, S a Book/ledger authority scope, C its versioned functional currency, and M the exact Common Money value domain. For each conventional monetary line l, debit(l), credit(l) are nonnegative and exactly one is positive. For every independently balanced posting group g, sum(debit(l)) = sum(credit(l)) over g in C. Equality is exact, not tolerance-based. Original transaction currencies are separately identified; unrelated currency values must never be summed to establish balance. Statistical quantities are separately typed. Zero-value metadata is not a monetary movement. No universal positive account-balance rule is imposed.

Define delta(a,J) as the exact sum of debit minus credit for account a under its stable identity. For a complete verified history H and trusted opening state B0, B(a,H)=B0(a)+sum(delta(a,J) for J in H). This is a verification relation, not a second production balance store. Reversal R of J must match the multiset of canonical line identities and financial attributes with debit and credit exchanged, preserving multiplicity; aggregate equality alone is insufficient. For allocations, sum(parts)+explicit residual=original, with any residual disposition authorized by policy. No implicit rounding is allowed.

Define transition Commit(H,J,e) only when the authoritative context, scope, exact predicate, expected predecessor, operation identity and commit evidence e satisfy sections 12–30. H' = H concatenated with J; every prior record is byte-identical under its historical commitment version. A rejected operation has no committed financial effects. Unknown outcome is not rejection. A retry of an already committed identical operation returns its original receipt, not H concatenated with J again. These relations are independent of execution order, storage engine and device. Common owns arithmetic; Accounting owns recognition; database owns durable transition execution.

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

## 54. Proof obligations

Specify a bounded TLA+ model (subject to tooling approval) with variables history, head, operationIndex, accountVersions, periodVersions, authorityEpoch, prepared, durableReceipts and outcome. Init establishes trusted genesis and empty operation index. Actions Prepare, Commit, Reject, LoseResponse, Retry, Reverse, ChangePeriod, ChangeAuthority and Recover must preserve type correctness, balance, prefix immutability, receipt correspondence, operation uniqueness and scope isolation. Model concurrent writers and crash/restart; fairness assumptions apply only to liveness, never safety. Progress is conditional on available resources, authority and backend connectivity. Include a refinement table mapping abstract actions to kernel contracts and database atomic operations. Counterexamples block qualification until resolved. Independent reviewers must check assumptions, particularly atomic storage and trusted context; the kernel cannot prove a backend durable merely from a receipt-shaped object.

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

## 59. Advanced monetary representation contracts

Common Money remains the sole authoritative monetary value type. Exact decimal strings are the interchange target; arbitrary supported precision and magnitude are not a promise of infinite memory. Historical, current, future, custom and redenominated currencies require stable versioned identity, subdivision and effective-date evidence from Common Currency. Non-decimal subdivisions may require exact rational conversion evidence; a non-terminating rational must not be silently coerced into Money. Reject or obtain explicit authorized rounding/residual treatment before posting. No float inputs or outputs in target authoritative APIs; legacy float paths isolated and retired under compatibility governance. Test huge coefficients, tiny scales, trailing zeros, signed zero, malformed exponent, unknown currency, redenomination and residual conservation. Existing six-decimal wire contract remains binding pending approved amendment; internal arithmetic is not capped by that boundary. Never silently accept an incompatible wire amount.

## 69. Financial assurance and safety cases

Top claim: authoritative financial effects preserve exact ledger invariants within declared trust, durability and authority assumptions. Subclaims: exact arithmetic; immutable history; atomic durable effects; concurrency safety; evidence binding; offline/distributed authority; historical verification; safe recovery; resource-aware refusal. For each claim record argument, supporting tests/proofs, responsible owner, assumptions, residual risk and independent reviewer. Distinguish financial consistency from source-fact truth, authorization, confidentiality and infrastructure availability. Compromised trust anchors, unavailable historical evidence and unsupported backend capabilities limit assurance. No universal guarantee from hash chains or signatures alone. Changes invalidate affected evidence and require requalification. Safety takes precedence over availability when authoritative correctness cannot be established.

## Acceptance and evidence

Apply the acceptance criteria in the retained sections and the parent sections 88.11–88.18. Record canonical path, test revision, exact input, expected and observed outcome, evidence artifact and reviewer. No test or proof execution is claimed by this document.

## Formal refinement contract — FM-01–06

Define state as (scope, authority epoch, committed history, operation outcomes, protected dependency versions). Derived balances are functions of history and trusted opening evidence, not independent mutable truth. An operation key is scoped by the authority namespace and operation kind. Its intent binding includes the versioned canonical payload; an equal digest alone is insufficient where canonical equivalence cannot be established.

| ID | Obligation | Counterexample to reject |
|---|---|---|
| FM-01 | Initial state satisfies the invariant catalogue, or is explicitly unqualified pending opening evidence. | Import with an unexplained opening balance marked verified. |
| FM-02 | Validation returns a typed decision and never changes committed state. | Validation allocates a durable journal sequence. |
| FM-03 | Commitment is a single abstract transition from expected protected state to new state and durable outcome. | Receipt exists without all effects. |
| FM-04 | Rejected operations preserve financial state; uncertain outcomes do not assert rejection. | Timeout treated as proof of absence. |
| FM-05 | Repeated equivalent operations preserve history and return the original durable receipt. | Retry appends a second entry. |
| FM-06 | Historical verification is observational and cannot alter authority or financial state. | Failed proof deletes a committed entry. |

Refinement map: backend transaction histories must admit a legal abstract order consistent with observed completed operations and protected dependency checks. Unrelated scopes need not share a global order. A multi-scope atomic guarantee requires an explicitly supported authority and backend contract; otherwise refuse that guarantee. The model does not imply distributed consensus or progress during partitions.

Proof method: establish initialization, preservation by each legal transition, noninterference for rejected transitions, and correspondence of durable outcomes to abstract transitions. Explore bounded interleavings of two competing intents, retries, authority changes and crash boundaries; record bounds and unresolved assumptions. Arbitrary precision arithmetic and unbounded history require separate reasoning beyond bounded exploration.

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
| FM-01 | LC-019, LC-020, LC-029 | `tests/accounting_constraints.rs`, `tests/merkle_proofs.rs`, `tests/resource_exhaustion.rs` |
| FM-02 | LC-012, LC-044 | `tests/deterministic_execution.rs`, `tests/journal_integrity.rs` |
| FM-03 | LC-021, LC-023, LC-024 | `tests/concurrency_contracts.rs`, `tests/persistence_contracts.rs`, `tests/posting_contracts.rs` |
| FM-04 | LC-022, LC-023, LC-024 | `tests/idempotency.rs`, `tests/persistence_contracts.rs`, `tests/posting_contracts.rs` |
| FM-05 | LC-022, LC-023 | `tests/idempotency.rs`, `tests/persistence_contracts.rs` |
| FM-06 | LC-012, LC-029, LC-030 | `tests/journal_integrity.rs`, `tests/merkle_proofs.rs`, `tests/recovery_contracts.rs` |


## Comprehensive semantic consistency — section 88.39

These controlling interpretations refine existing obligations; no prior requirement is removed. Acceptance remains pending execution.

- **SC-05:** Validation certificate binds intent and preconditions, not durability. Only authoritative persistence execution can supply durable receipt evidence; Core verifies its binding. Acceptance: Crash after validation but before persistence must not return committed status.
- **SC-07:** Standalone offline authority is distinct from provisional shared-scope processing. Finality requires evidence under the applicable authority and participant protocol. Acceptance: Partitioned stale epoch cannot produce final shared-scope commitment.
- **SC-10:** Resource exhaustion is explicit incomplete verification, not success. Resume binds prior coverage, profile, scope and cumulative budget. Acceptance: Resuming after exhaustion cannot reset cumulative accounting or skip unchecked records.


## Interface and ownership consistency — section 88.40

Controlling design interpretations; executable acceptance pending.

- **SC-13 — Validated types:** Public raw inputs and decoded evidence are untrusted; only the canonical validator constructs a validated posting. Private fields and controlled constructors preserve bindings; deserialization must revalidate, not restore authority. Acceptance: Attempt to deserialize a forged validated posting or mutate its amount after validation; neither can yield a usable plan. (Main design: 41.1–41.3; 12–13; 75.)
- **SC-21 — Retry and resource interface:** Runtime owns scheduling and cancellation; Core receives explicit deterministic budgets and context. Retry equivalence uses the canonical idempotency predicate. Cancellation does not establish rollback or reset cumulative verification budget. Acceptance: Cancel after possible commit, retry same identity and resolve outcome without duplicate effects or falsely reporting rollback. (Main design: 13; 24; 32; 41.)


## Physical responsibility uniqueness — section 88.41

- **SC-28:** `transaction/effect.rs` / `posting/effect.rs`. Consolidate delegation-only path. Transaction envelope references the canonical exact financial effect; no second effect type or arithmetic. Acceptance (pending): A substituted effect cannot pass transaction binding; exact amount survives without conversion.
- **SC-31:** `posting/provenance.rs` / `transaction/provenance.rs`. Retain pending type review: posting binds source recognition evidence; transaction binds envelope-level authority and operation provenance. Shared fields must reuse types; no independent authority engine. Acceptance (pending): Correct transaction authority with substituted source evidence fails posting binding.


## Monetary and distributed responsibility uniqueness — section 88.42

- **SC-40:** `src/monetary/sign.rs` / `src/invariants/double_entry/line_structure.rs`. Retain only as composition candidate if a monetary profile requires sign interpretation distinct from conventional debit/credit; conventional line structure and non_negative predicates remain authoritative. Acceptance (pending): A negative debit cannot become valid through an alternative sign interpretation.
- **SC-41:** `src/journal/identity.rs` / `src/invariants/identity/journal_identity.rs`. Retain composition candidate only for journal envelope identity and source/line bindings; reuse canonical identity checks. Acceptance (pending): Duplicate line identity fails even with a unique journal identity.
- **SC-48:** `src/offline_contracts/local_ledger_identity.rs` / `src/distributed_contracts/ledger_identity.rs`. Consolidate delegation-only path; permanent lineage is unchanged by device or connectivity transition. Acceptance (pending): Reconnection cannot silently substitute a new lineage identity.


## Portable, recovery and integrity ownership — section 88.43

- **SC-61:** `src/diagnostics/error_codes.rs` / `src/foundation/errors.rs`. Retain conditional. Stable diagnostic mapping may be separate from typed error representation; no second error taxonomy with contradictory outcomes. Acceptance (pending): Incomplete evidence cannot map to successful verification.


## Canonical inventory baseline — section 88.44

Resolve physical references through the 46 terminal aliases and 617-path register in LEDGER-DESIGN.md §88.44. All existing obligations remain binding at canonical destinations. This document does not authorize separate delegation-only files, new compatibility facades, or source-level readiness claims. Distinct composition, module exports, test coverage and dependency order remain subject to qualification.


## Module hierarchy qualification — section 88.45

Apply MH-01–MH-06 in LEDGER-DESIGN.md §88.45 to this specification. Resolve historical aliases before assigning implementation ownership. Candidate module paths do not authorize public exports or bypasses of validated types. Source declarations, consumer compatibility and executable coverage remain unverified.


## Implementation prerequisite alignment (88.46)

Separate immutable input vocabulary from predicates and orchestration (DP-02); formal validity must not depend on a posting side effect. This is a proposed qualification prerequisite, not a verified import graph. Existing obligations remain binding.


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

Require independently derived model counterexamples and explicit assumptions. All 70 G8 artifact contracts are registered in the main design; no executable evidence is claimed. Existing obligations remain binding.


## Public API boundary qualification (main design §88.54)

Raw model construction must not establish a validated state. All PE-01–PE-12 rules apply; proposed visibility does not certify actual Rust exports. Preserve earlier obligations and require source-level qualification before release.


## Protected public contract qualification (main design §88.55)

Separate structural validity from authoritative state transitions. PT-01–PT-08 apply in addition to earlier obligations. Actual symbol enforcement remains unverified.


## Legacy interface migration qualification (main design §88.56)

Preserve historical state interpretation; migration cannot mint commitment. LM-01–LM-08 supplement earlier requirements; executable qualification remains pending.


## Physical inventory qualification (main design §88.57)

Preserve distinct state and transition contracts; module boundaries do not prove mathematical independence. All PI-01–PI-08 gates apply; actual physical approval and executable evidence remain pending.


## Dependency-derived implementation sequencing (main design §88.58)

Verify state and transition definitions before dependent proofs. The semantic waves are planning aids only; actual dependencies, external approvals and applicable G0–G8 qualification gates remain mandatory. Tests accompany implementation; failed checks block promotion.


## Final cross-document consistency (main design §88.59)

Apply CC-01–CC-12 as controlling interpretations of retained historical proposals. This document has 18 distinct explicit Rust/JSON path references: 17 canonical and 1 historical aliases; none unresolved under the stated audit scope. Historical alias references do not authorize duplicate files. All applicable earlier obligations remain binding at their canonical destinations. Structural agreement does not establish executable conformance or D4 readiness.


## Final replacement candidate qualification (main design §88.60)

Apply FR-01–FR-12 and the controlling precedence in §88.60. This specification contributes formal state and invariants to the release evidence. Retain all prior obligations and report missing or indeterminate evidence as pending, not passed. Record source revision, configuration, evidence digest and independent reviewer for applicable acceptance results. Owner approval of the documentation does not establish implementation or D4 readiness. No physical creation or incompatible contract change is authorized by this candidate.
