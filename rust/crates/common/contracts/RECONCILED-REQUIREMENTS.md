> **Second half of the design, not a rival to it.** [CONTRACTS-DESIGN.md](RECONCILED-REQUIREMENTS.md) governs the scope, file paths and module layout. This file adds the reconciled requirements, interfaces and acceptance cases. Any "authoritative", "replacement" or "candidate" wording below describes an earlier proposal. Paths beginning `common/rust/crates/common/` were moved; see [where each file went](../docs/MOVED-FILES.md).

# Contracts — authoritative reconciliation candidate

Batch 307. Design only; no implementation admission. Baseline archive 306; pinned repository 20489782b237c1f0b01303cb5a7a3be3f03eb7d7. Original design blob 295e61934bf3f6b7f895f89fda4acac56a06d970; full targeted confirmation pending. Existing OVL/CO/DA/FC registers and G3 routes remain controlling. OVL-033 and XO-57 remain open. Internal Common module is the default; separate package requires ADR-003/R1 approval.

## Ownership and semantic contract

Common Contracts describes immutable agreements, typed terms, rights, obligations, consideration, conditions, schedules, amendment lineage and evidence correspondence. Any consumer may supply scoped immutable inputs. No consumer registration, Book enumeration, domain imports, subscription dependency, persistent lifecycle service, negotiation, authorization, payment, posting or enforcement. Domain Contracts owns actual agreement lifecycle; Economic Events describes observed performance; Accounting owns recognition; Ledger Core remains untouched. Shared Money, Units, Calendar, identifiers, cryptography and resource contracts remain authoritative; no new dependency admission.

## Evaluation and revision semantics

A stable scoped identity differs from an immutable revision and from a term identifier. Revision resolution is exact, never silently latest. Effective time and knowledge time are separate. Backdated amendments preserve the prior as-known view. Reject missing parents and cycles; retain competing amendments as unresolved conflicts, with external authorized resolution. A termination does not erase accrued rights; novation links distinct predecessor and successor identities. No inferred consent from a digest, signature reference or party identifier. Evidence assessment binds revision, provenance, completeness and source digest; actual authentication and legal effect remain external.

Consideration preserves direction, party, exact amount and denomination or quantity and unit. Noncash promises are not money. Distinguish zero, absent, unknown and not applicable. Conditions are satisfied, unsatisfied or unresolved; missing evidence never activates a conditional obligation. Imported predicates are declarative, not executable code. Schedule evaluation uses explicit pinned calendar and conventions, no wall-clock default or automatic execution. Pure evaluation produces candidate terms, not performance facts. Partial performance is evaluated only against supplied occurrence evidence and compatible units; 100 minus 30 leaves 70; 110 against 100 reports discrepancy rather than silent negative residual. A general evaluation or residual API beyond the inherited signatures is a candidate requiring qualification, not an admitted new FC.

## Resource and failure requirements

Safe Rust only. Explicit WorkBudget, checked exact arithmetic, deterministic traversal and ordering, no arbitrary fixed record counts. Exhaustion returns typed failure, never successful partial Vec. Offline replay uses supplied snapshots and evidence; unavailable revisions remain unavailable. Shared encoding, cryptography, storage and transaction infrastructure are not reimplemented. No network or database dependency in pure term evaluation.

## Canonical file work packages

The following inherited contracts are preserved verbatim. Historical consumer inventory requirements are migration evidence, not a prerequisite for Common consumer-independent design. All compiled evidence and reviewer admission remain pending.

## FC-268 — `src/contracts/amendments/lineage.rs`

- **Responsibility:** Validate amendment lineage
- **Inputs:** Prior revision, successor, effective date, scope
- **Outputs:** Revision graph
- **Invariant:** No destructive rewrite
- **Failure:** Cycle or conflicting successor
- **Semantic prerequisite:** identity/revisions.rs
- **Acceptance:** Backdated amendment preserves earlier knowledge

**Inherited interface:**

```rust
pub fn validate_lineage(revision: &ContractRevision, snapshot: &ContractSnapshot, budget: &mut WorkBudget) -> Result<(), ContractError>;
```
Reject cycles and missing parents; preserve competing amendments.
Acceptance: exercise stated invariant and its negative case, deterministic replay of identical inputs, explicit budget exhaustion.

**Implementation change:** Reject cycles and missing parents; preserve competing amendments. Bind supplied immutable edition and cutoff where applicable; reject ambiguous or missing evidence. Add regression for the canonical counterexample and verify no partial result on failure.

**Dependency routing:**

| FC-268 | `src/contracts/amendments/lineage.rs` | 2 | 6 | FC-273 |  | Backdated amendment preserves earlier knowledge |

**Completion evidence:** source and consumer inventory, compiled Rust interfaces, positive and negative regression results, edition and fixture digests, reviewer admission. Pending.

## FC-269 — `src/contracts/amendments/mod.rs`

- **Responsibility:** Declare and curate contracts/amendments module
- **Inputs:** Qualified child declarations: src/contracts/amendments/lineage.rs
- **Outputs:** Reviewed module namespace
- **Invariant:** No independent algorithms or blanket exports
- **Failure:** Missing or duplicate child declaration
- **Semantic prerequisite:** src/contracts/amendments/lineage.rs
- **Acceptance:** Compile checks resolve each child once and reject private imports

**Inherited interface:**

Assembly only: lineage.rs. Verify visibility and no duplicate implementations.

**Implementation change:** Declare qualified direct children src/contracts/amendments/lineage.rs. Compile intended exports and reject private imports; no duplicated algorithms or types.

**Dependency routing:**

| FC-269 | `src/contracts/amendments/mod.rs` | 3 | 7 | FC-268 |  | Compile checks resolve each child once and reject private imports |

**Completion evidence:** source and consumer inventory, compiled Rust interfaces, positive and negative regression results, edition and fixture digests, reviewer admission. Pending.

## FC-270 — `src/contracts/evidence/mod.rs`

- **Responsibility:** Declare and curate contracts/evidence module
- **Inputs:** Qualified child declarations: src/contracts/evidence/validation.rs
- **Outputs:** Reviewed module namespace
- **Invariant:** No independent algorithms or blanket exports
- **Failure:** Missing or duplicate child declaration
- **Semantic prerequisite:** src/contracts/evidence/validation.rs
- **Acceptance:** Compile checks resolve each child once and reject private imports

**Inherited interface:**

Assembly only: validation.rs. Verify visibility and no duplicate implementations.

**Implementation change:** Declare qualified direct children src/contracts/evidence/validation.rs. Compile intended exports and reject private imports; no duplicated algorithms or types.

**Dependency routing:**

| FC-270 | `src/contracts/evidence/mod.rs` | 3 | 10 | FC-271 |  | Compile checks resolve each child once and reject private imports |

**Completion evidence:** source and consumer inventory, compiled Rust interfaces, positive and negative regression results, edition and fixture digests, reviewer admission. Pending.

## FC-271 — `src/contracts/evidence/validation.rs`

- **Responsibility:** Validate contract evidence references
- **Inputs:** Revision, source digest, provenance, completeness
- **Outputs:** Evidence status
- **Invariant:** Digest not proof of enforceability
- **Failure:** Missing source or mismatch
- **Semantic prerequisite:** identity/revisions.rs; Common cryptography
- **Acceptance:** Matching digest alone cannot establish consent

**Inherited interface:**

```rust
pub fn validate_evidence(evidence: &ContractEvidence, revision: &ContractRevision, budget: &mut WorkBudget) -> Result<EvidenceAssessment, ContractError>;
```
Bind evidence to revision; authenticity external.
Acceptance: exercise stated invariant and its negative case, deterministic replay of identical inputs, explicit budget exhaustion.

**Implementation change:** Bind evidence to revision; authenticity external. Bind supplied immutable edition and cutoff where applicable; reject ambiguous or missing evidence. Add regression for the canonical counterexample and verify no partial result on failure.

**Dependency routing:**

| FC-271 | `src/contracts/evidence/validation.rs` | 2 | 9 | FC-273 | FC-115 | Matching digest alone cannot establish consent |

**Completion evidence:** source and consumer inventory, compiled Rust interfaces, positive and negative regression results, edition and fixture digests, reviewer admission. Pending.

## FC-272 — `src/contracts/identity/mod.rs`

- **Responsibility:** Declare and curate contracts/identity module
- **Inputs:** Qualified child declarations: src/contracts/identity/revisions.rs
- **Outputs:** Reviewed module namespace
- **Invariant:** No independent algorithms or blanket exports
- **Failure:** Missing or duplicate child declaration
- **Semantic prerequisite:** src/contracts/identity/revisions.rs
- **Acceptance:** Compile checks resolve each child once and reject private imports

**Inherited interface:**

Assembly only: revisions.rs. Verify visibility and no duplicate implementations.

**Implementation change:** Declare qualified direct children src/contracts/identity/revisions.rs. Compile intended exports and reject private imports; no duplicated algorithms or types.

**Dependency routing:**

| FC-272 | `src/contracts/identity/mod.rs` | 2 | 6 | FC-273 |  | Compile checks resolve each child once and reject private imports |

**Completion evidence:** source and consumer inventory, compiled Rust interfaces, positive and negative regression results, edition and fixture digests, reviewer admission. Pending.

## FC-273 — `src/contracts/identity/revisions.rs`

- **Responsibility:** Identify contract and immutable revisions
- **Inputs:** Namespace, contract ID, revision, dates
- **Outputs:** Qualified revision reference
- **Invariant:** Revision distinct from identity
- **Failure:** Conflicting revision binding
- **Semantic prerequisite:** Common identifiers and versions
- **Acceptance:** Same contract retains multiple revisions

**Inherited interface:**

```rust
pub fn resolve_revision(id: &ContractRevisionId, snapshot: &ContractSnapshot, budget: &mut WorkBudget) -> Result<ContractRevision, ContractError>;
```
No silent latest substitution.
Acceptance: exercise stated invariant and its negative case, deterministic replay of identical inputs, explicit budget exhaustion.

**Implementation change:** No silent latest substitution. Bind supplied immutable edition and cutoff where applicable; reject ambiguous or missing evidence. Add regression for the canonical counterexample and verify no partial result on failure.

**Dependency routing:**

| FC-273 | `src/contracts/identity/revisions.rs` | 1 | 5 |  | FC-135, FC-140 | Same contract retains multiple revisions |

**Completion evidence:** source and consumer inventory, compiled Rust interfaces, positive and negative regression results, edition and fixture digests, reviewer admission. Pending.

## FC-274 — `src/contracts/mod.rs`

- **Responsibility:** Declare and curate contracts module
- **Inputs:** Qualified child declarations: src/contracts/amendments/mod.rs, src/contracts/evidence/mod.rs, src/contracts/identity/mod.rs, src/contracts/terms/mod.rs
- **Outputs:** Reviewed module namespace
- **Invariant:** No independent algorithms or blanket exports
- **Failure:** Missing or duplicate child declaration
- **Semantic prerequisite:** src/contracts/amendments/mod.rs; src/contracts/evidence/mod.rs; src/contracts/identity/mod.rs; src/contracts/terms/mod.rs
- **Acceptance:** Compile checks resolve each child once and reject private imports

**Inherited interface:**

Assembly only: amendments, evidence, identity, terms. Verify visibility and no duplicate implementations.

**Implementation change:** Declare qualified direct children src/contracts/amendments/mod.rs, src/contracts/evidence/mod.rs, src/contracts/identity/mod.rs, src/contracts/terms/mod.rs. Compile intended exports and reject private imports; no duplicated algorithms or types.

**Dependency routing:**

| FC-274 | `src/contracts/mod.rs` | 4 | 15 | FC-269, FC-270, FC-272, FC-277 |  | Compile checks resolve each child once and reject private imports |

**Completion evidence:** source and consumer inventory, compiled Rust interfaces, positive and negative regression results, edition and fixture digests, reviewer admission. Pending.

## FC-275 — `src/contracts/terms/consideration.rs`

- **Responsibility:** Describe promised consideration
- **Inputs:** Party reference, amount or quantity, currency or unit
- **Outputs:** Typed consideration term
- **Invariant:** Promise not settlement
- **Failure:** Missing unit or party
- **Semantic prerequisite:** Common Money; Units
- **Acceptance:** Noncash consideration remains noncash

**Inherited interface:**

```rust
pub fn consideration(terms: &ContractTerms, budget: &mut WorkBudget) -> Result<Vec<ConsiderationTerm>, ContractError>;
```
Preserve currency and nonmonetary consideration; no posting.
Acceptance: exercise stated invariant and its negative case, deterministic replay of identical inputs, explicit budget exhaustion.

**Implementation change:** Preserve currency and nonmonetary consideration; no posting. Bind supplied immutable edition and cutoff where applicable; reject ambiguous or missing evidence. Add regression for the canonical counterexample and verify no partial result on failure.

**Dependency routing:**

| FC-275 | `src/contracts/terms/consideration.rs` | 1 | 13 |  | FC-125, FC-176 | Noncash consideration remains noncash |

**Completion evidence:** source and consumer inventory, compiled Rust interfaces, positive and negative regression results, edition and fixture digests, reviewer admission. Pending.

## FC-276 — `src/contracts/terms/contingencies.rs`

- **Responsibility:** Describe conditional terms
- **Inputs:** Predicate reference, triggering evidence, alternative terms
- **Outputs:** Conditional term with unresolved state
- **Invariant:** Unknown condition not false
- **Failure:** Invalid predicate or missing branch
- **Semantic prerequisite:** identity/revisions.rs
- **Acceptance:** Unknown trigger cannot activate payment

**Inherited interface:**

```rust
pub fn contingencies(terms: &ContractTerms, budget: &mut WorkBudget) -> Result<Vec<Condition>, ContractError>;
```
Unknown condition remains unknown.
Acceptance: exercise stated invariant and its negative case, deterministic replay of identical inputs, explicit budget exhaustion.

**Implementation change:** Unknown condition remains unknown. Bind supplied immutable edition and cutoff where applicable; reject ambiguous or missing evidence. Add regression for the canonical counterexample and verify no partial result on failure.

**Dependency routing:**

| FC-276 | `src/contracts/terms/contingencies.rs` | 2 | 6 | FC-273 |  | Unknown trigger cannot activate payment |

**Completion evidence:** source and consumer inventory, compiled Rust interfaces, positive and negative regression results, edition and fixture digests, reviewer admission. Pending.

## FC-277 — `src/contracts/terms/mod.rs`

- **Responsibility:** Declare and curate contracts/terms module
- **Inputs:** Qualified child declarations: src/contracts/terms/consideration.rs, src/contracts/terms/contingencies.rs, src/contracts/terms/rights.rs, src/contracts/terms/schedules.rs
- **Outputs:** Reviewed module namespace
- **Invariant:** No independent algorithms or blanket exports
- **Failure:** Missing or duplicate child declaration
- **Semantic prerequisite:** src/contracts/terms/consideration.rs; src/contracts/terms/contingencies.rs; src/contracts/terms/rights.rs; src/contracts/terms/schedules.rs
- **Acceptance:** Compile checks resolve each child once and reject private imports

**Inherited interface:**

Assembly only: consideration.rs, contingencies.rs, rights.rs, schedules.rs. Verify visibility and no duplicate implementations.

**Implementation change:** Declare qualified direct children src/contracts/terms/consideration.rs, src/contracts/terms/contingencies.rs, src/contracts/terms/rights.rs, src/contracts/terms/schedules.rs. Compile intended exports and reject private imports; no duplicated algorithms or types.

**Dependency routing:**

| FC-277 | `src/contracts/terms/mod.rs` | 3 | 14 | FC-275, FC-276, FC-278, FC-279 |  | Compile checks resolve each child once and reject private imports |

**Completion evidence:** source and consumer inventory, compiled Rust interfaces, positive and negative regression results, edition and fixture digests, reviewer admission. Pending.

## FC-278 — `src/contracts/terms/rights.rs`

- **Responsibility:** Describe rights and obligations
- **Inputs:** Parties, resource, direction, scope, validity
- **Outputs:** Typed term references
- **Invariant:** No legal enforcement decision
- **Failure:** Missing party or invalid scope
- **Semantic prerequisite:** identity/revisions.rs
- **Acceptance:** Right and obligation retain distinct directions

**Inherited interface:**

```rust
pub fn rights(terms: &ContractTerms, budget: &mut WorkBudget) -> Result<Vec<RightReference>, ContractError>;
```
Distinguish right from exercised right.
Acceptance: exercise stated invariant and its negative case, deterministic replay of identical inputs, explicit budget exhaustion.

**Implementation change:** Distinguish right from exercised right. Bind supplied immutable edition and cutoff where applicable; reject ambiguous or missing evidence. Add regression for the canonical counterexample and verify no partial result on failure.

**Dependency routing:**

| FC-278 | `src/contracts/terms/rights.rs` | 2 | 6 | FC-273 |  | Right and obligation retain distinct directions |

**Completion evidence:** source and consumer inventory, compiled Rust interfaces, positive and negative regression results, edition and fixture digests, reviewer admission. Pending.

## FC-279 — `src/contracts/terms/schedules.rs`

- **Responsibility:** Describe contractual schedule
- **Inputs:** Dates, recurrence, calendar edition, term reference
- **Outputs:** Schedule occurrences
- **Invariant:** No posting or automatic settlement
- **Failure:** Invalid recurrence or resource exhaustion
- **Semantic prerequisite:** Calendar; identity/revisions.rs
- **Acceptance:** Holiday adjustment uses pinned calendar

**Inherited interface:**

```rust
pub fn schedule(terms: &ContractTerms, calendar: &CalendarEdition, budget: &mut WorkBudget) -> Result<Vec<ScheduledObligation>, ContractError>;
```
Explicit calendar and date conventions.
Acceptance: exercise stated invariant and its negative case, deterministic replay of identical inputs, explicit budget exhaustion.

**Implementation change:** Explicit calendar and date conventions. Bind supplied immutable edition and cutoff where applicable; reject ambiguous or missing evidence. Add regression for the canonical counterexample and verify no partial result on failure.

**Dependency routing:**

| FC-279 | `src/contracts/terms/schedules.rs` | 2 | 12 | FC-273 | FC-190 | Holiday adjustment uses pinned calendar |

**Completion evidence:** source and consumer inventory, compiled Rust interfaces, positive and negative regression results, edition and fixture digests, reviewer admission. Pending.


## Proposed independent verification vectors

1. Same contract with two revisions resolves each exact ID.
2. Backdated amendment preserves previous knowledge cutoff.
3. Missing parent and cyclic lineage fail; concurrent incompatible amendments remain conflicting.
4. Matching digest without consent evidence cannot establish consent.
5. Missing party or incompatible unit fails typed consideration validation.
6. Noncash consideration remains noncash; zero differs from missing.
7. Unknown condition cannot activate payment; explicit false differs from unresolved.
8. Rights and obligations preserve direction and exercise evidence separately.
9. Pinned holiday edition yields reproducible schedule; invalid recurrence fails.
10. Partial performance 30 of 100 leaves 70; overperformance is discrepancy.
11. Termination preserves accrued rights; novation preserves both identities.
12. Budget exhaustion and missing offline revision do not fabricate output.
13. Identical input replay produces identical semantic results without mutation.
14. No consumer-specific registration or reverse domain dependency; facade visibility checks.

All vectors are proposed, not executed. Existing evidence below remains historical and subordinate to canonical registers and consumer independence. No consumer migration or code changes performed.

## Retained source evidence

### Retained: common/rust/crates/common/assurance/CONTRACTS-ORIGINAL-CLOSURE-REVIEW.md

# Contracts — original design closure review (Batch 86)

Status: proposed architectural reconciliation, not formal closure or implementation. Fresh repository retrieval at commit a8b5ac33941a5a008718c45c6771f0d78de503d3, path rust/crates/common/contracts/CONTRACTS-DESIGN.md, blob 295e61934bf3f6b7f895f89fda4acac56a06d970. Reviewed opening 14,000 characters; original document cites older commit c629ebf952b49db2e21caa0c94833d78f0afaafc. Consumer findings below are historical reports, not freshly verified source. Full clause comparison remains pending.

## Ownership and original anchors
OVL-033 and XO-57 remain open. Common Contracts owns typed terms, immutable revision references, conditions and pure obligation evaluation. Domain Contracts owns negotiation, lifecycle transitions, authorised amendments, persistence and enforcement orchestration. Economic Events owns occurrence evidence; Accounting determines recognition; Ledger Core validates authorised entries and binds evidence under existing LC-019/021/034. No ledger amendment. Financial Instruments owns instrument-specific terms; Calendar owns schedules and conventions; Money owns exact arithmetic; Units owns dimensions; Financial Mathematics owns amortisation; Actuarial owns contingent-life models; Valuation owns measurement. Identity and Security establish party authority, not Common. Jurisdiction supplies authority metadata, not legal verdicts. No sibling Cargo edges approved under R1.

## Proposed evaluation contract
Inputs: immutable scoped contract/revision reference, typed parties and capacities, obligation and condition definitions, effective and knowledge cutoffs, evidence references, policy version and budget. Output: candidate obligations and residuals with provenance and satisfied/unsatisfied/unresolved condition results. No posting, payment, enforceability decision or persisted state mutation. Stable term identifiers survive amendments only when explicitly linked. Conflicting concurrent amendments remain unresolved until authorised external resolution. Distinguish explicit zero, absent, unknown and not applicable. Termination preserves accrued obligations; novation links predecessor and successor without overwriting history. External domain validates signatures, capacity, authorisation and actual settlement. Pure evaluation must be deterministic with immutable inputs; cancellation returns incomplete without claiming fulfilment.

## Historical consumer risks and migration
Original design reports construction calculations treating missing estimated costs as apparent completion; lease management artificial maturity distribution and principal/interest allocation; partnership and insurance record limits; insurance missing deductible/coverage defaults. Reinspect actual source before changing behaviour. Migrate through typed adapters, retain raw legacy evidence, compare results with authorised policy, quarantine ambiguous records; do not manufacture terms. Domain owners fix lifecycle and persistence, calculation owners fix numerical algorithms. Preserve old API until verified migration and explicit retirement approval.

## Proposed acceptance vectors (not executed)
1. Amendment A to B retains A bytes and historical replay.
2. Concurrent incompatible amendments return conflict independent of input order.
3. Unknown condition returns unresolved, not satisfied.
4. Partial delivery 30 of 100 compatible units leaves 70.
5. Delivery 110 of 100 reports discrepancy, not silent negative residual.
6. Incompatible dimensions reject residual calculation.
7. Termination retains accrued rights and obligations.
8. Novation preserves predecessor and successor evidence.
9. Missing estimated total cost never implies completion.
10. Contract without performance does not automatically generate a journal.
11. Stale protected revision refuses authorised commit through existing ledger/service boundary.
12. Missing offline revision or exhausted budget returns explicit unavailable/incomplete outcome.

## Admission gates
Full original clause mapping, fresh consumer source audit, per-file FC prerequisite binding, approved package allocation, independent conformance and migration evidence remain pending. No new FC or dependency edges; no original status changes; no code or tests executed. D4 unverified.


### Retained: common/rust/crates/common/specifications/contracts/TERM-SEMANTICS.md

# Contract term semantics

Status: proposed normative design; not source verification or approved API. Governing Common ownership and exact numerical specifications apply.

Contract identity is independent of immutable revision. Terms bind parties, direction, resource, scope and validity. Consideration may be monetary or nonmonetary; a promise is not a settlement. Conditions evaluate to satisfied, unsatisfied or unresolved using supplied evidence; unresolved never activates an obligation. Schedules use pinned calendar conventions and explicit resource budgets. Amendment lineage preserves effective and recorded time, rejects cycles and retains historical terms. Evidence digests establish byte correspondence only, not consent or enforceability. Acceptance: backdated amendment, missing party, unknown trigger, noncash consideration and calendar revision. Legal enforcement, workflow, settlement and accounting remain external.

## Batch 47 supplemental contract
See `OBLIGATION-LIFECYCLE-CONTRACT.md` for lifecycle, evidence and boundary acceptance cases. Existing semantics remain controlling.


## Batch 108 reconciliation

## Boundary and processing contract
Contracts define obligations; Instruments define financial terms and payoff semantics; Economic Events describe actual occurrences. Application orchestration obtains authoritative identity and evidence, selects immutable revisions as of explicit cutoffs, validates typed facts, and submits recognition candidates to Accounting. Accounting selects policy and prepares instructions; Ledger Core alone commits. Storage enforces durable uniqueness; Security validates authority; Platform Events transports messages. No Common event bus, posting engine, ownership register or persistent lifecycle service. A replay of identical occurrence content is not a second economic event; changed content under same identity is a conflict, not an overwrite. Corrections reference prior occurrence and preserve history. Unknown conditions cannot be treated as false or satisfied. Resource exhaustion yields typed incomplete outcome, never a successful partial posting.


See `common/rust/crates/common/assurance/INSTRUMENT-CONTRACT-OCCURRENCE-CLOSURE.md` for the 21 individual contract dispositions and 5150 arithmetic reference checks. No status promotion.


### Retained: common/rust/crates/common/specifications/contracts/OBLIGATION-LIFECYCLE-CONTRACT.md

# Obligation Lifecycle Contract

Batch 47 — proposed supplemental design; not implementation evidence.

Repository opening inspected at a8b5ac33941a5a008718c45c6771f0d78de503d3; blob 295e61934bf3f6b7f895f89fda4acac56a06d970. Full source design comparison pending. Governing specification: TERM-SEMANTICS.md. Existing OVL/CO/DA/FC registers remain controlling.

Inputs: scoped contract identity, immutable revision, party roles, typed terms, effective and recorded timestamps, evidence references and evaluation budget. Outputs: obligation candidates with stable term references, condition result and schedule provenance; never a posting or legal enforceability verdict.

A revision supersedes a named predecessor without mutating it. Concurrent incompatible amendments remain conflicting until an external authorised resolution is supplied. Evaluation selects a revision by explicit effective and knowledge cutoffs. Conditions are satisfied, unsatisfied or unresolved; unresolved cannot authorise performance. Partial performance references observed events and retains residual quantity with compatible units; overperformance is a discrepancy, not a silently negative balance. Termination does not erase accrued rights. Settlement authority is external.

Candidate file responsibilities (not new FC identifiers): revision selection in existing contract revision owner; condition evaluation in existing term owner; schedule calculation delegates Calendar; residual arithmetic delegates Common numerical primitives. Do not add parallel stores or workflow engines.

Acceptance: backdated amendment replay; concurrent amendment conflict; unknown trigger; partial performance 30 of 100 leaves 70; incompatible units reject; termination retains prior accrual evidence; budget exhaustion returns incomplete evaluation without fabricated results.



## B308 — Original source confirmation: institutional purpose and boundaries

Evidence: repository Benwellonedge28/Vimbai, pinned commit 20489782b237c1f0b01303cb5a7a3be3f03eb7d7, original rust/crates/common/contracts/CONTRACTS-DESIGN.md, blob 295e61934bf3f6b7f895f89fda4acac56a06d970, characters 1–15000 of 125993. Original audit commit c629ebf952b49db2e21caa0c94833d78f0afaafc is historical; its absent-directory and design-count statements are not current findings. Proposed standalone vimbai_contracts package remains subject to ADR003/R1. Existing canonical contracts and signatures govern.

### Semantic coverage confirmation

FC273 retains agreement identity, immutable revisions, party references and capacities; FC278 retains rights, obligations, commitments, performance requirements, guarantees, security arrangements, covenants, restrictions, remedies and dispute-related contractual information. FC275 represents consideration including goods, services, labour, intellectual property, natural resources, financial instruments, rights and responsibilities, alone or combined. FC276 represents conditions and contingencies; FC279 represents contractual schedules and deadlines using qualified shared Calendar semantics. FC268 preserves amendment, renewal, extension, assignment, delegation, novation, expiration, termination and discharge lineage. FC271 preserves evidence references and validation. These allocations are semantic obligations within existing contracts, not authorization for additional public functions or files. Actual negotiation, enforcement, dispute resolution, authorization, performance recording and lifecycle orchestration remain external. A contract need not cause an event; an event need not have a contract; an obligation is not automatically an accounting liability.

### Engineering objectives

Preserve all sixteen original objectives: universality, extensibility, correctness, historical integrity, determinism, monetary integrity, temporal integrity, sovereignty, offline-first operation, scalability, privacy, security, interoperability, maintainability, resource awareness and Safe Rust. Scale from informal agreements to institutional workloads is a design objective, not measured throughput. No mandatory external provider, network connection, consumer registration or arbitrary record-count ceiling. Explicit resource budgets, typed errors, immutable input revisions and reproducible evaluation apply. Shared providers must be collectively qualified before binding; conceptual original dependency diagram does not approve graph edges.

### Historical migration evidence (not a fresh source audit)

Original audit cites calculations/advisory/src/contracts.rs (missing estimated total costs may imply 100% completion; floating-point calculations); domains/partnerships/src/agreement.rs (loose JSON and 2000-record listing limit); calculations/ifrs/src/lease_management.rs (artificial five-year maturity distribution, placeholder 70/30 principal-interest allocation, documented fixed remaining balance 100000); domains/finance/src/insurance_claims.rs (string policy number, missing coverage/deductible defaulting to zero, 500-record listing limit). Other original source references: calculations/ifrs/src/lease_accounting.rs, domains/assets/src/lease_termination.rs, calculations/equity_payroll/src/pension.rs, calculations/group_accounting/src/pension.rs, kernel/ledger-core/src/lib.rs. Retain as migration evidence only; respective owners must independently verify and remediate. Common must distinguish absent from zero and unresolved from satisfied, but must not implement completion percentages, lease amortisation, insurance claims or pension calculations.

### Non-duplication and verification obligations

No competing ledger, accounting, financial mathematics, actuarial, valuation, currency or instrument registry, document storage, electronic-signature cryptography, identity, legal advice, payment processing, insurance/pension administration, workflow execution, blockchain/smart-contract VM, database or distributed transaction manager. Contract references to other foundations do not require reverse dependencies. Generic consumers supply evidence and context; no named consumer is required to use Contracts.

Proposed regression obligations (not executed): (1) nonmonetary agreement valid without fabricated money; (2) mixed consideration retains separate quantity and money semantics; (3) contract without event remains valid; (4) event without contract remains possible outside Contracts; (5) obligation does not emit accounting recognition; (6) missing consideration evidence is not zero; (7) historical revision replay deterministic; (8) party capacity reference not authorization; (9) dispute reference not legal adjudication; (10) offline evaluation without external provider; (11) unknown extension typed unsupported; (12) resource exhaustion explicit, not truncated success. No new canonical contracts, edges or implementation admission. Next source offset 15001.


## B309 — Original directory feature disposition (15001–30000)
Source: pinned commit 20489782b237c1f0b01303cb5a7a3be3f03eb7d7, blob 295e61934bf3f6b7f895f89fda4acac56a06d970. Original proposed tree is a logical capability inventory, not physical file admission. Existing FC268–279 remain authoritative. No direct Ledger Core dependency or circular package dependency with Financial Instruments; shared reference contracts only subject to existing graph approval.

| Canonical owner | Preserved logical capabilities |
|---|---|
| FC273 | Contract definition, descriptor, context, envelope, schema, capabilities, constraints, references; contract/type/revision/agreement/clause/term/right/obligation/condition/covenant/amendment IDs; namespace and external/source identifiers; classification category/family/nature/characteristics and mapping references; sections, clauses, subclauses, paragraphs, schedules, annexes, appendices, exhibits, definition sections, incorporation by reference, document locators, explicit clause precedence; scoped/versioned defined terms, contextual meanings, external definitions; express, implied, incorporated, mandatory, optional, negotiated and standard terms, effectivity and dependencies. Generic classification and identity services remain shared. |
| FC271 | Party references, role assignments, capacity, groups, principals, agents, representatives, beneficiaries, guarantors, trustees, third parties, authority and capacity evidence; formation records, offers, counteroffers, acceptance, consent, intention, capacity, formation requirements and conditions, oral/written/implied agreement evidence. Validate supplied evidence, not legal enforceability or identity authority. |
| FC275 | Monetary, nonmonetary, mixed, deferred, contingent, variable, nominal and gratuitous consideration; adjustments; fixed/variable/unit/tiered/volume/cost-plus/indexed price, formula reference, cap/floor, discounts, rebates, escalation and tax-treatment references; payment/settlement currency, instalments, advances, deferred/milestone/retention payments, deposits, grace, late-payment terms, interest and settlement-method references. No pricing feed, tax engine, payment execution or amortisation engine. |
| FC278 | Subject/resource/asset/commodity/instrument/service/IP/digital resource references, quantity/quality/specification requirements; right holder/scope/exercise/transferability/restriction/duration/expiration/waiver, conditional/contingent/exclusive/nonexclusive rights; obligor/obligee, subject/scope/duration/priority/dependency, monetary/nonmonetary/conditional/contingent/continuing/joint/several/joint-and-several/alternative/divisible/indivisible obligations; reciprocal/minimum/maximum/take-or-pay/future commitments; performance standards, deliverables, milestones, delivery, acceptance, inspection, service levels, partial/alternative/substitute performance, evidence and fulfilment references. No actual performance register. |
| FC276 | Precedent/subsequent/suspensive/resolutive/continuing/compound conditions, evidence/status/waiver; affirmative/negative/financial/operational/information/environmental/reporting covenants, thresholds, test dates, measurement references, waivers and status; contingent payments/performance/entitlements, force majeure, hardship, material change and evidence. Restricted declarative semantics only. |
| FC278 with FC276 | Personal/corporate/bank/performance/payment guarantee references, limits, duration, triggers and release; collateral, security interest, pledge, mortgage, lien, priority, substitution and release; representations, scope/date/disclosures; warranties, period/exclusions/remedies; indemnity scope/trigger/limit/exclusion; contractual liability cap/floor/exclusion, limitation, liquidated damages and penalty terms. No enforcement, legal ranking inference, valuation or accounting liability determination. |
| FC279 | Formation/execution/effective/commencement/expiration/maturity dates, notice/cure/renewal/survival periods, performance intervals and schedule references. Calendar computes dates; no scheduler execution. |
| FC268 | Amendment lineage for changes to any of the above, preserving prior revisions and explicit evidence. |

### Contract family schemas
Commercial: sale, purchase, supply, distribution, agency, franchise, consignment, framework. Services: service, consultancy, outsourcing, maintenance, SLA, subscription. Employment: employment, fixed term, independent contractor, collective, remuneration, benefits, termination. Financing: loan, credit facility, revolving credit, syndicated loan, mortgage, restructuring, intercreditor, guarantee. Leasing: property, equipment, vehicle, sublease, purchase/renewal options, residual guarantee. Construction: fixed price, cost plus, design-build, subcontract, variation, retention, completion. Insurance: life/general/health, coverage, premium, deductible, exclusions, beneficiary, reinsurance. Pensions: defined benefit/contribution/hybrid, contributions, vesting, benefit formula reference, retirement, survivor benefits. Generic extensible schemas and typed terms, not hardcoded consumers or separate engines. Remaining original family inventory starts at 30001.

### Proposed regression obligations (not executed)
1. New valid family schema requires no consumer registration. 2. Unknown computational semantics rejected explicitly. 3. Same clause label in different revisions remains distinct. 4. Incorporated reference pins revision; missing reference unresolved. 5. Conflicting clause precedence not resolved by ordering alone. 6. Oral evidence does not prove legal formation. 7. Party role does not grant authority. 8. Missing deductible differs from zero. 9. Indexed price without observation remains unresolved. 10. Joint-and-several obligations do not multiply aggregate exposure. 11. Alternative performance not counted twice. 12. Guarantee trigger does not execute payment. 13. Notice and cure periods preserve distinct anchors. 14. Waiver requires scoped evidence and does not erase history. 15. Collateral reference does not prove priority or ownership. 16. Liability cap does not determine accounting recognition. All mappings are semantic dispositions within existing contracts; additional signatures or physical modules require collective admission.


## B310 — Original feature confirmation, characters 30001–45000

Source: pinned commit 20489782b237c1f0b01303cb5a7a3be3f03eb7d7, blob 295e61934bf3f6b7f895f89fda4acac56a06d970. Original proposed file tree is a logical feature inventory, not physical file admission. Retain existing FC268–279 and all shared provider gates.

### Additional family schemas

- Organisational: partnership, shareholder, joint venture, consortium, cooperative, capital contributions, profit sharing, voting.
- Acquisitions: asset/share purchase, merger, business transfer, earnout, completion adjustment.
- Intellectual property: software, patent, trademark, copyright licences, royalties, technology transfer.
- International trade: import/export, carriage, freight, warehousing, Incoterms and documentary credit references.
- Islamic finance: Murabaha, Mudarabah, Musharakah, Ijara, Salam, Istisna, Wakala, Qard. Representation is not religious or legal certification.
- Public sector: procurement, concession, PPP, grant, sovereign financing, development.
- Agriculture: farming, crop supply, livestock, outgrower, land use, offtake.
- Natural resources: mining, extraction, concession, production sharing, offtake, restoration.
- Energy: power purchase, supply, capacity, performance.
- Environmental: carbon credit, conservation, restoration, environmental service.
- Digital: digital/cloud service, data processing, data licence, tokenised agreement and smart contract references; no VM.
- Personal: informal loan, personal service, household, rental, instalment purchase.
- Community: mutual support, collective contribution, donation, shared resource.
- Nonprofit: donor, restricted funding, sponsorship, programme.
- Confidentiality: nondisclosure and permitted disclosure.
- Custom: versioned contract, clause and term schemas; restricted declarative semantics, explicit unsupported extensions.

These 16 plus eight previously confirmed families are data-driven, composable and consumer-neutral. No Book-specific branching or consumer registration. Specialist legal, financial, actuarial and operational execution remains external.

### Semantic ownership and lifecycle

FC273: master/framework/subcontract/parent/subsidiary/linked/dependent/reciprocal relationships, cross-default and cross-collateral references, instrument and event references; typed endpoints and revision scope. Composite agreements, bundles, component dependencies and obligation groups retain constituent identity; do not infer duplication or accounting aggregation. Cycles prohibited only where relationship semantics require acyclicity. Formation, execution, effectivity, performance, dispute and revision statuses are independent axes, not a single state machine.

FC275: contractual consideration allocation, completion adjustment, earnout and royalty terms; exact Money and quantity references; no accounting allocation or fabricated observations. FC278: purchase/extension/renewal/termination options and exercise conditions; scope, holder, duration, expiry and evidence. Remedies include damages, restitution, replacement, repair, refund and specific performance references with limitations. Breach definition, allegation, confirmed determination reference, delayed/defective/nonperformance, default, cure requirement and evidence; allegation is not adjudication. Disputed clause, negotiation/mediation/arbitration/litigation/settlement/determination references; no legal verdict. FC276: condition/covenant/obligation/deadline/performance evaluation context, fact references, explanation and budget; generic evaluator qualification remains pending. Cross-default is a reference, not automatic enforcement.

FC268: amendment reason/scope, clause/obligation/consideration change, prospective/retrospective effect, supplemental agreement and explicit precedence; assignment/delegation/novation/succession, partial assignment, consent and restrictions; distinguish transfer of right from delegation of duty and replacement of party. Suspension, reinstatement, renewal, extension, expiration, partial/mutual/for-cause/for-convenience termination, rescission/discharge references and surviving obligations. Preserve prior revisions, effective history and knowledge history; no automatic release or legal effect. FC279: option exercise windows, notices, cure periods and survival intervals via Calendar.

FC271: governing law, forum, place of performance, mandatory rule, conflict-of-laws and capacity references; no legal advice or inferred enforceability. Execution record, signatory, signature, signing capacity, execution requirement, witness, notarisation and registration evidence. Evidence roles original/amendment document, consent, authority, performance, notice and verification. Provenance source/document/clause/extraction/import/revision lineage. Integrity canonical reference, content digest, signature evidence and revision integrity via shared providers. Privacy confidential clause/private party references, minimum data, disclosure projection and redaction reference; external authorization, no implicit permission from valid evidence.

### Supporting infrastructure

Registry contract type, clause definition, template and schema registries, versioned snapshots, lookup and validation, indexes by type/clause/jurisdiction/namespace; international/national/industry/organisation/private overlays are generic scoped namespaces. Shared registry provider qualification pending; persistence and atomic activation external. Validation structural/semantic/party/clause/obligation/temporal/consideration/relationship/amendment/conflict/schema/resource diagnostics routed to existing owners; no second validation engine. Diagnostics distinguish missing party/term/evidence, ambiguous/conflicting clause, inconsistent obligation, unresolved condition, unsupported type, incompatible amendment and uncertain effectivity.

Interchange candidates LegalRuleML rule/obligation mapping, Valueflows agreement/commitment mapping, ACTUS term/instrument mapping, OCDS procurement mapping, JSON/JSON-LD/XML/CSV. Preserve source version, unmapped fields and mapping report; adapters do not define authoritative semantics. Legacy contract/agreement/lease/policy/party/amount/date mappings and schema migration preserve originals and unresolved values. Definition/template/schema updates use manifest, validation, compatibility and immutable candidate snapshot; external activation and recovery. Logical data families contract definitions and clause definitions; remaining source tree confirmation pending. No new dependency edges, files, or admitted interfaces.

### Proposed regression obligations (not executed)

1. New family schema requires no consumer registration. 2. Unsupported executable extension rejected. 3. Bundle retains component IDs without duplicate obligations. 4. Cross-default reference alone cannot enforce default. 5. Reciprocal relation not rejected merely for a cycle. 6. Option outside exercise window distinguished from unknown evidence. 7. Assignment does not silently delegate duties. 8. Novation requires supplied authority/consent evidence. 9. Retrospective amendment preserves prior knowledge view. 10. Partial termination preserves surviving obligations. 11. Alleged breach not confirmed determination. 12. Valid signature reference not proof of legal capacity. 13. Confidential projection does not disclose unauthorized clause. 14. Unknown interchange field preserved or explicitly reported. 15. Failed candidate activation preserves previous snapshot. 16. Conflicting clauses remain explicit, not last-write-wins.

Source confirmation now 45000/125993 characters; next offset 45001. No Rust tests run; collective provider qualification and freeze remain pending.


## B311 — Original source confirmation: canonical model and terms

Source: pinned 20489782b237c1f0b01303cb5a7a3be3f03eb7d7, blob 295e61934bf3f6b7f895f89fda4acac56a06d970, characters 45001–60000 of 125993. Original sections 7–19 (section 19 continues). No new canonical files or dependency edges.

### Logical data and verification inventory
Clause definitions: formation, consideration, payment, performance, conditions, covenants, guarantees, confidentiality, amendments, termination, disputes. Other data: party roles, obligation/right/relationship definitions, jurisdiction profiles, standards references, classification/interoperability mappings, historical definitions, localisation, schemas, snapshots, manifests, licenses. These are logical families, not approved physical packages. Documentation covers architecture, contracts, decisions, contract/party/clause models, rights and obligations, conditions and covenants, performance, consideration, temporal model, families, lifecycle, amendments, jurisdiction, evidence, provenance, interoperability, governance, licensing, privacy, security, performance, migration, verification and file specifications. Test inventory covers each semantic family plus conformance, regression, property, fuzz, concurrency, offline, recovery, scale, integration and fixtures. Twelve benchmark obligations: construction, validation, clause resolution, obligation resolution, condition evaluation, covenant evaluation, amendment resolution, historical resolution, registry lookup, canonical encoding, streaming validation, concurrent validation. No benchmarks executed. Ordinary types and templates data-driven; separate files only for distinct behavior.

### FC273 — canonical model and identity
Preserve original Contract fields: identity: ContractIdentity; definition: ContractDefinitionReference; context: ContractContext; parties: Vec<PartyAssignment>; clauses: Vec<ContractualClause>; rights: Vec<ContractualRight>; obligations: Vec<ContractualObligation>; consideration: Consideration; conditions: Vec<ContractualCondition>; covenants: Vec<ContractualCovenant>; temporal: ContractTemporalContext; relationships: Vec<ContractRelationship>; evidence: Vec<EvidenceReference>; provenance: ContractProvenance. Original broader model also includes formation, terminology, subject matter, pricing, payment, commitments, performance, guarantees, collateral, representations, warranties, indemnities, contingencies, lifecycle, amendments, execution, integrity and extensions. Required fields depend on pinned schema. Context organisation/book references are opaque generic scope references, never mandatory consumer registration. Private fields and validated constructors; immutable revisions. Ten identity concepts: contract, contract type, revision, clause, right, obligation, condition, covenant, amendment, external ID. Shared identity generation; title, parties, amount, format and numbering are not identity. Nested clause trees with explicit budgets, cycle rejection for containment, source locators and revision-pinned incorporated references. No arbitrary depth limit. Preserve original ContractValidator::validate(&self, contract: &Contract, context: &ValidationContext) -> Result<ValidationReport, ContractError> and ConditionEvaluator::evaluate(&self, condition: &ContractualCondition, context: &EvaluationContext) -> Result<EvaluationResult, ContractError> as candidate semantic evidence only; existing canonical signatures take precedence. Generic predicate provider qualification pending.

### FC271 — party and formation evidence
Roles buyer, seller, borrower, lender, lessor, lessee, employer, employee, insurer, insured, guarantor, beneficiary, trustee, agent, licensor, licensee are illustrative extensible definitions. Parties are opaque references; capacity, representation and authority evidence scoped to act and revision. Role never grants application permissions. Offers, counteroffers, acceptance, consent, capacity and execution evidence; written, oral, electronic, implied and other forms. No universal consideration or signature prerequisite. Structural validity is not legal enforceability. No identity or legal adjudication engine.

### FC278 — terms and obligations
Nine categories: express, implied reference, incorporated, mandatory reference, negotiated, standard, optional, conditional, surviving. Preserve source and scope; inferred terms remain candidates. Rights and obligations independently identified, reciprocal links do not imply posting. Performance may require action, delivery, abstention, information, confidentiality or preservation. Ten obligation types: joint, several, joint and several, conditional, contingent, continuing, alternative, divisible, indivisible, reciprocal. Joint obligations not multiplied by party count; several shares require explicit terms; alternatives do not all become due. Legal liability and remedies remain external. FC276 owns condition evidence semantics; FC268 owns revision lineage.

### FC275 / FC279 — consideration, pricing and schedules
Monetary and nonmonetary consideration; fixed, variable, unit, tiered, volume, cost-plus, indexed, capped, floored, contingent, formula and mixed pricing. Distinguish denomination from settlement currency; pin agreed FX mechanism and source, never assume parity. External observations and calculation providers. Advances, deposits, instalments, milestones, deferred and recurring payments, retention, grace and late-payment terms. Six distinct amounts: contractual, scheduled, actual payment, outstanding contractual, recognised liability, ledger balance. Schedule is not occurrence. Example USD 10000, 20% advance = 2000, remaining 8000, four equal instalments = 2000 each, no interest/fees; use exact Money and explicit rounding policy. This is a reference vector, not executed Rust evidence. Calendar owns date computation, Financial Mathematics owns amortisation, external domains own execution and persistence.

### Proposed regression obligations (not executed)
1. Renumbering clause preserves identity. 2. Same title does not merge contracts. 3. Unknown schema fails explicitly; valid custom schema needs no consumer registration. 4. Nested containment cycles rejected and budget exhaustion typed. 5. Incorporated reference pinned to revision. 6. Contract role does not grant authorization. 7. Missing authority evidence remains unresolved. 8. Oral agreement not universally rejected. 9. Inferred implied term not authoritative. 10. Joint obligation not multiplied. 11. Alternative performance not double counted. 12. Indivisible obligation not silently discharged by partial evidence. 13. Missing FX observation not parity. 14. Scheduled payment not actual payment. 15. Exact example conserves 10000. 16. Contractual outstanding amount not recognised liability. Existing FC/OVL/CO/DA and G3 routes unchanged; no implementation admission.


## B312 — Detailed contractual evaluation and specialist semantics

Source confirmation: pinned commit 20489782b237c1f0b01303cb5a7a3be3f03eb7d7, blob 295e61934bf3f6b7f895f89fda4acac56a06d970, characters 60001–75000 of 125993, sections 20–36 and partial 37. Original requirements are preserved as semantic obligations, not new admitted signatures or dependencies.

### FC-276 — Conditions and covenants
Conditions may affect formation, effectivity, performance or termination; examples include regulatory and financing approval, delivery acceptance, construction completion, performance targets and insured events. Preserve seven distinct outcomes: Satisfied (evidence satisfies predicate), Unsatisfied (evidence establishes failure), Pending (occurrence not established), Indeterminate (insufficient/conflicting evidence), Waived (authoritative waiver reference), Not applicable (context excludes condition), Unsupported (capability unavailable). Missing evidence never establishes satisfaction; pending is not false; waiver is not performance. Evaluate against pinned revision, supplied facts and cutoff, using shared resource budget and deterministic typed predicates. No implicit clock or external I/O. Financial, operational, informational, environmental, affirmative and negative covenants include debt ratio, liquidity, periodic reporting, additional borrowing restriction, environmental performance and insurance coverage. Preserve threshold, measurement definition, test date, comparator and evidence; measurements are supplied by generic providers, not hardcoded consumers. Breach indication never automatically accelerates debt or executes remedy.

### FC-278 — Performance, guarantees and exposure
Represent deliverables, milestones, acceptance criteria, service levels, quality, inspection and fulfilment conditions. Distinguish occurrence from accepted performance and discharge. Example 1000 units agreed, 600 recorded, 400 remaining only under compatible quantity basis and applicable performance evidence; no accounting conclusion. Preserve guarantee limit, trigger, duration, release, pledged resource reference, priority claim and substitution conditions. No registration of security interests, ownership determination, collateral valuation, third-party legal priority determination, seizure, guarantee execution or money transfer. Representation is a factual assertion; warranty is a defined assurance obligation; indemnity is an obligation to compensate specified losses; liability limitation restricts specified exposure; exclusion removes specified circumstances. Preserve scope, duration, limitations, exceptions and evidence; no legal effectiveness verdict.

### Composable family profiles — FC-273/275/276/278/279
Commercial and service profiles reuse party, consideration, payment, condition and termination semantics; performance differs. Retail, wholesale, manufacturing, distribution, professional services, logistics, telecom, healthcare and education are illustrative scopes, never consumer registrations. Financing profiles retain principal, drawdown conditions, repayment, interest references, collateral, covenants, maturity, default and restructuring. No effective interest, amortised cost, impairment, expected credit loss, fair value or regulatory capital engine. Instrument identity, issue/series and instrument-specific coupon terms remain Financial Instruments semantics; generic obligations and covenants remain Contracts; coupon calculation, observed payment, valuation, recognition and journal validation are distinct external responsibilities. No circular package dependency.

Lease profiles: property/machinery/vehicles, fixed or indefinite duration, fixed/variable/indexed payments, renewal and purchase rights, early termination, residual guarantees, subleasing and maintenance allocation. Historical placeholder lease allocations are external migration evidence, not fresh source audit; no IFRS 16 engine. Construction: fixed price, cost plus, subcontract, variation, milestones, retention, completion, defect correction and guarantees. Agreed value and changes distinct from actual progress; missing cost estimate cannot imply completion. Insurance: coverage, insured risks, premiums, deductibles, limits, exclusions, beneficiaries, waiting periods, duration, renewal, reinsurance and notification requirements. Policy distinct from claim; claim evidence references applicable policy revision and coverage; missing deductible/limit is not zero. No claims administration or reserves. Pensions: defined benefit/contribution/hybrid, occupational/personal; eligibility, contributions, vesting, benefit formula reference, retirement, survivors and indexation. Preserve legislative, scheme-rule or agreement origin of obligation. No participant balances or liability calculation. Actuarial assumptions, model revisions and result references may be supplied; no mortality, survival, stochastic or projection engine, and actuarial results cannot redefine agreement.

Organisational profiles: partnerships, shareholders, joint ventures, consortiums, cooperatives; capital contributions, ownership arrangements, profit/loss sharing, voting, admission, withdrawal, dissolution and dispute terms. Actual ownership and capital balances external. Islamic finance profiles: Murabaha (disclosed cost-plus sale), Mudarabah (investment/profit sharing), Musharakah (partnership), Ijara (lease), Salam (advance purchase/future delivery), Istisna (manufacture/construction), Wakala (agency), Qard (loan). No universal interest assumption; versioned AAOIFI and jurisdiction references; representation is not Sharia certification. Public sector: procurement, concessions, infrastructure, grants, PPP, sovereign financing, development; transparency, reporting, public interest, performance and resource requirements; no procurement administration/public finance accounting. Natural resources/environment: mining, agriculture, water, forestry, energy, conservation, extraction, carbon credits, restoration; physical quantities, production shares, royalties, extraction limits, environmental obligations and future restoration commitments; no resource reserve or environmental impact calculation. Digital: digital services, software licences, cloud, data processing, tokenised rights and externally executed smart contract references. Legal agreement, structured representation, executable code and observed execution result are distinct. Section 37 continues in next source segment; no executable VM admitted.

### Proposed regression obligations (not executed)
1. Missing condition evidence never yields Satisfied. 2. Conflicting evidence yields Indeterminate. 3. Pending differs from Unsatisfied. 4. Waiver requires attributable authority evidence and does not establish performance. 5. Unsupported predicate cannot pass. 6. Covenant test uses pinned measurement definition and date. 7. Breach indication has no execution side effects. 8. Compatible 1000 minus 600 yields 400, incompatible quantities reject or remain unresolved. 9. Delivery occurrence does not imply acceptance. 10. Guarantee priority claim is not legal priority proof. 11. Warranty and indemnity remain distinct. 12. Missing construction cost does not imply completion. 13. Missing insurance deductible is not zero. 14. Claim references historical policy revision. 15. Pension obligation preserves source and model references without calculating liabilities. 16. Non-interest financing is representable without fabricated interest. 17. Smart contract code is not executed by Common. 18. Family schema additions require no consumer registration.

All obligations reuse existing FC-268–279 ownership and shared providers subject to collective qualification. No new canonical contracts, dependency edges, Rust implementation or consumer-specific registry. Accounting and Ledger Core unchanged.


## B313 — Original sections 38–56 and partial 57: lifecycle, history, evidence and evaluation

Source: pinned commit `20489782b237c1f0b01303cb5a7a3be3f03eb7d7`, blob `295e61934bf3f6b7f895f89fda4acac56a06d970`, characters 75001–90000 of 125993. This is feature confirmation, not implementation verification. Existing canonical contracts and prerequisite routes take precedence; no new interface or dependency is admitted.

### Semantic disposition

- FC273: simple informal agreements require only schema-applicable parties, subject, terms, dates and evidence; complex agreements use the same model. No mandatory commercial document, monetary consideration or consumer-specific schema. Composition retains each agreement identity, parties, terms and lifecycle. Master, subsidiary, framework, subcontract, linked, reciprocal and dependent relations are typed; reject cycles only where the relation requires acyclicity. Traversal is explicitly budgeted, deterministic and reports incomplete results. Bundling does not merge identities or imply shared liability.
- FC278: contractual options preserve holder, exercise conditions, period, consideration, expiry and evidence. Instrument-specific options and valuation remain external. Assignment transfers specified rights; delegation arranges performance; novation substitutes relationships subject to evidence; succession references applicable mechanism. Partial transfers preserve remaining scope. Do not infer release of original obligor, consent, or legal effect. Termination for cause, convenience, mutual agreement, expiration, partial termination, rescission and discharge references preserve surviving confidentiality, warranties, indemnities, payments and dispute terms. No automatic extinction.
- FC268: prospective, retrospective, conditional, partial and supplemental amendments retain original documents and immutable revision lineage. Example original USD100000 plus amendment A USD20000 and amendment B extending deadline yields USD120000 only when both applicable revisions and evidence are selected. Conflicting amendments remain explicit; no last-write-wins or historical journal rewrite. Effective and knowledge cutoffs are independent. March amendment effective January: February as-known view selects original terms; later knowledge may select revised February terms subject to authority. Recording date remains March. Accounting corrections external.
- FC273/268: independent lifecycle dimensions: formation (draft, proposed, agreed, withdrawn); execution (unsigned, partially executed, executed, indeterminate); effectivity (pending, effective, suspended, expired, terminated); performance (not commenced, partial, fulfilled, disputed); revision (current, superseded, corrected); dispute (undisputed, alleged, disputed, resolved). These are semantic states, not approved enum layouts. Signed does not imply effective; fulfilled does not imply undisputed; terminated does not imply discharged. Transition authority and persistence external.
- FC276/278: breach evidence distinguishes suspected, alleged, disputed, determined, cured and waived; preserve nonperformance, delayed/defective performance, cure periods and remedy terms (replacement, repair, refund, damages, restitution, specific performance references). No automatic legal determination or remedy execution. Governing law, forum, place of performance, legal system, arbitration location and mandatory-rule references use authoritative jurisdiction references. Choice of law does not automatically override mandatory rules.
- FC279: formation, execution, effective, commencement, due, maturity, expiration, termination, recording, knowledge and amendment dates are distinct. Calendar owns arithmetic, timezone, business-day conventions, recurrence and schedule computation. Explicit calendar revision and convention; missing acceptance evidence cannot generate a fabricated deadline. Example payment within 30 calendar days of verified delivery acceptance requires applicable acceptance fact and calendar context; no payment execution or breach determination.
- FC271: electronic and handwritten signatures, witnesses, notarisation, registration, consent and signing authority references must bind exact revision and scope. Signature reference is not authenticity; earlier signature cannot authorize later amendment. Shared verification provider supplies evidence; no cryptographic engine or identity authority duplication. Provenance preserves source system, document, document revision, locator, extraction reference, capture method, mapping version, import lineage, amendment lineage, signature references, verification references and integrity references. Original text, translation, extraction, structured interpretation, verified terms and disputed interpretations remain distinct; OCR candidate is not authoritative.
- FC276/278/279: deterministic evaluation of explicitly structured conditions and obligations uses supplied facts. Result carries rule version, contract revision, input references, evaluation date, result, uncertainty and explanation. Missing, conflicting and unsupported inputs remain explicit. Generic predicate provider qualification pending; no arbitrary executable code or hidden network/filesystem access. Resource exhaustion must not become a successful evaluation.
- FC273/271: declarative definition retains permanent type ID, namespace, version, family, required/optional roles, subject requirements, required clauses, permitted consideration/rights/obligations, conditions, performance requirements, lifecycle constraints, evidence requirements, extension fields and validation rules. Registry contains international, national, industry, organisation and private generic scopes, clause definitions, templates, historical definitions, schema versions and immutable snapshots. Scope is opaque and not tied to named consumers. Actual private contract instances remain in external storage. Registry mechanics reuse shared providers pending qualification; no competing database or unauthorized overlay replacement.
- FC275: exact Money authority; six-decimal journal wire boundary only, not universal contractual arithmetic precision. Zero, unknown, missing, variable, contingent and not applicable are distinct. Invalid values never become zero. Quantities, rates, probabilities and ratios use appropriate exact or explicitly controlled representations. Original JSON example (USD10000, 1000 units, delivery acceptance plus 30 calendar days, original document evidence) is illustrative only; identifiers, decimal strings and schema version must follow admitted Wire contracts. No debit, credit, journal account or execution instruction.
- Economic Events owns actual occurrences (disbursement, repayment, accrual occurrence, fulfilment, default occurrence); Contracts owns agreed terms and references. No duplicate event history. Accounting framework treatment remains external. Section 57 is only partially inspected; no claim of complete framework coverage.

### Proposed regression obligations (not executed)

1. Minimal informal agreement validates under applicable schema without invented consideration.
2. Composite agreement retains distinct identities and lifecycle.
3. Reject cyclic containment while allowing valid reciprocal relationships.
4. Option expiry does not imply exercise or fair value.
5. Amendment example reconstructs exact USD120000 and revised deadline.
6. Conflicting amendments cannot silently overwrite original terms.
7. Assignment does not imply novation or release.
8. Partial delegation preserves original remaining obligations.
9. Signed but pending effectivity remains representable.
10. Fulfilled but disputed remains representable.
11. Termination preserves explicitly surviving obligations.
12. Allegation does not become determined breach.
13. Governing law does not erase mandatory-rule references.
14. March/January amendment yields distinct as-known and effective views.
15. Earlier signature cannot authenticate later revision.
16. OCR extraction and disputed interpretation cannot become verified terms without evidence.
17. Missing acceptance date yields unresolved deadline, not invented date.
18. Identical pinned facts and rules yield reproducible evaluation with provenance.
19. Custom schema cannot execute arbitrary code or bypass authorization.
20. Private registry scope cannot overwrite unrelated authoritative definitions.
21. Missing or invalid monetary amount is not zero; variable and contingent remain distinct.
22. Scheduled obligation is not an actual economic occurrence or ledger entry.

All obligations remain subject to collective provider qualification, approved physical placement, compiled verification and independent freeze approval. Accounting and Ledger Core remain unchanged.


## B314 — Original feature confirmation, characters 90001–105000

Source: pinned commit `20489782b237c1f0b01303cb5a7a3be3f03eb7d7`, original `rust/crates/common/contracts/CONTRACTS-DESIGN.md`, blob `295e61934bf3f6b7f895f89fda4acac56a06d970`. Sections 57–70 and opening of 71. Historical consumer examples are migration evidence, not dependency declarations. Existing FC-268–279 signatures and admission status take precedence.

### Recognition and processing boundaries
IFRS 15 customer contracts/performance obligations; IFRS 16 lease terms; IFRS 9 contractual cash flows; IFRS 17 insurance terms; IAS 19 employee/pension benefits; IAS 37 commitments/potential obligations; IPSAS public-sector agreements; AAOIFI Islamic arrangements. These are reference contexts only; no recognition, measurement, presentation or disclosure engine. Immediate authorised processing and minute/hour/day/year reporting without period closure are external requirements. Signing alone does not imply recognition. Pending/completed/failed/indeterminate processing status belongs to orchestration, not contractual effectivity. No journal generation, debit-credit validation, ledger balances, hash chains, reversal, database atomicity, ledger recovery or financial transfer. No bypass of ledger validation.

### Interoperability and rights
Preserve versioned references and mapping semantics for UNIDROIT Principles, CISG, Incoterms, UNCITRAL instruments, LegalRuleML, ACTUS, Valueflows, OCDS, ISO 20022, W3C PROV, JSON Schema, JSON-LD and national frameworks. Standards owns metadata. Mapping records retain source/target versions, provenance, unmapped fields and loss diagnostics; no claim of conformance from mapping support. Proprietary templates and normative content require verified rights. Wire and external adapters own encoding and transport; no new dependency edge or parser admitted.

### Offline and federation
Eight offline capabilities: draft construction, installed contract inspection, installed schema validation, term representation, condition evaluation from available facts, local execution evidence representation, installed historical resolution, custom draft definitions. Remote signature status depends on available verification evidence; remote amendment sync belongs to external infrastructure. Offline creation is not remote acceptance. Independently operated deployments may reference the same agreement while retaining separate private records. Stable namespaces, external IDs, revisions and reconciliation evidence; no global database. Concurrent amendments retain both branches and explicit conflict until authorised resolution; no silent merge. Shared snapshot and cutoff pin evaluation, freshness and validity remain separate.

### Security and privacy
Eleven threats: fabricated agreement/evidence provenance; forged signature/external verification; unauthorised amendment/external authorisation; clause manipulation/canonical integrity; identity collision/shared IDs; malicious custom schema/restricted declarative validation; confidentiality breach/external access and tenancy controls; historical manipulation/immutable revisions; resource exhaustion/WorkBudget; conflicting amendments/explicit conflicts; unauthorised financial execution/strict boundaries. Safe Rust, no duplicate RBAC/ABAC/authentication/zero-trust/crypto/key management. Minimum necessary information, opaque private party references, confidential clause identification, permitted disclosure projections and protected document references. Projection must carry scope and completeness metadata, never masquerade as full authoritative agreement; omitted terms are not absent terms. No automatic disclosure to all parties. Enforcement, encryption, retention and authorised deletion external.

### Concurrency, resilience and scale
Nine cases: concurrent inspection resolves consistent revision; concurrent amendment explicit conflict; registry update retains pinned evaluation snapshot; invalid contract isolated; missing external reference incomplete/indeterminate; unsupported type explicit; interruption processing state external; resource exhaustion controlled failure; organisation failure external isolation. No transaction manager. Indexed resolution, lazy clause loading, streaming validation, incremental evaluation, explicit configurable budgets and independent parallel processing. No fixed business counts for contracts, parties, clauses, rights, obligations, amendments, conditions, relationships. Bound actual memory, arithmetic, depth and work through shared resource contracts; incomplete traversal cannot claim completeness. Scale targets are design objectives, not measured throughput.

### Generic diagnostics and extraction
Twelve original intelligence use cases: upcoming deadlines, outstanding commitments, renewal opportunities, conflicting clauses, covenant violations, missing signatures, incomplete agreements, possible duplicates, expired rights, surviving obligations, contractual exposure, missing evidence. Supply structured diagnostics and evidence without embedding Intelligence. OCR/Multimodal extraction from paper/PDF/scans/legacy systems is external; retain original document locator, extraction uncertainty, mapping version and candidate status; authorised verification external. No OCR engine. Personal, household, community, sole trader, company, government, nonprofit, agriculture, insurance, pensions, international organisations and future Books are historical usage examples only. No consumer registry, Book enum or subscription/monetisation dependency.

### Typed error coverage
Preserve original 44 meanings (names historical, not new public variants): InvalidContractIdentity, InvalidContractDefinition, UnknownContractType, UnsupportedSchema, InvalidNamespace, MissingParty, InvalidPartyRole, MissingCapacityEvidence, InvalidFormationRecord, MissingClause, InvalidClauseReference, ConflictingClause, AmbiguousTerm, InvalidConsideration, InvalidMonetaryAmount, CurrencyMismatch, InvalidPaymentTerms, InvalidRight, InvalidObligation, InvalidCommitment, InvalidCondition, IndeterminateCondition, InvalidCovenant, InvalidPerformanceRequirement, InvalidGuarantee, InvalidCollateralReference, InvalidTemporalContext, InvalidContractRelationship, InvalidAmendment, RevisionConflict, InvalidAssignment, InvalidNovation, InvalidLifecycleTransition, InvalidTermination, MissingEvidence, ConflictingEvidence, InvalidJurisdictionReference, MissingExecutionEvidence, InvalidProvenance, IntegrityReferenceFailure, UnsupportedExtension, ResourceBudgetExceeded, CompatibilityFailure, HistoricalResolutionFailure. Bind to existing shared error contract during collective qualification; stable machine-readable codes and localisation, no silent success. Distinguish invalid input from valid indeterminate evaluation outcome.

### Proposed regression obligations (not executed)
1. Signing without recognition evidence emits no journal instruction.
2. Standards mapping does not imply conformance.
3. Restricted template redistribution is rejected absent rights.
4. Offline draft does not imply remote acceptance.
5. Missing remote verification remains unresolved.
6. Concurrent amendment branches remain intact.
7. Pinned evaluation survives registry replacement.
8. Invalid contract does not corrupt unrelated evaluation.
9. Unsupported schema does not report success.
10. Budget exhaustion returns explicit incomplete/failure outcome.
11. Disclosure projection cannot validate as full agreement.
12. Confidential clause data does not leak through diagnostics.
13. OCR candidate preserves locator and uncertainty.
14. Duplicate candidate is not automatic identity merge.
15. New Book requires no Common change.
16. Unknown or missing evidence cannot silently become zero or satisfied.
17. Interrupted external processing is not contractual completion.
18. Streaming and complete evaluation agree for identical pinned inputs when both complete.

Migration section 71 continues in the next source range. No new files, interfaces, graph edges or implementation admission. Accounting independently reconciled; Ledger Core untouched.


## B315 — Final source confirmation and collective review handoff

Source: pinned commit 20489782b237c1f0b01303cb5a7a3be3f03eb7d7, blob 295e61934bf3f6b7f895f89fda4acac56a06d970, characters 105001–125993; complete original document 125993 characters, 83 sections. Historical audit at c629ebf952b49db2e21caa0c94833d78f0afaafc is not a fresh implementation audit. Historical 14/15 coverage and absent Contracts directory statements are superseded by the pinned design inventory.

### Migration disposition
Partnership administration, persistence, capital calculations and balances remain external; typed agreement roles and contribution obligations may migrate after compatibility verification. Listing limits belong to storage/domain owners. Construction value, milestones and terms may consume generic contracts; costs, progress, revenue and loss provisions remain external. Missing costs cannot imply completion. Lease duration, payments and options may consume definitions; fabricated principal/interest splits and maturity distributions must not migrate. Insurance claims reference verified policy revision; missing coverage is not zero; claims decisions, settlement and payments remain external. Lease accounting, asset lease termination and pension calculations remain historical migration candidates, not frozen consumer contracts. No consumer registration, reverse dependency or mandatory consumer audit for independent Common design acceptance. Preserve original source and unresolved fields during migration.

### Mandatory invariants (16)
Permanent identity; traceable revisions; stable clauses; explicit roles and capacities; identifiable obligors and obligees; identifiable entitlement holders; no unintended monetary precision loss; independent temporal dimensions; claims distinct from verification; reproducible history; unknown is not satisfied; no silent amendment overwrite; minimum disclosure; approved declarative schemas; validation distinct from legal enforceability; no direct journal mutation.

### Original regression obligations (23; not executed)
1. Missing required party fails validation.
2. Unknown capacity is indeterminate.
3. Missing consideration stays missing or explicitly nonmonetary.
4. Known zero remains zero.
5. Nonmonetary agreements valid under applicable schema.
6. Multiple currencies preserve denominations.
7. Missing construction cost does not imply completion (external integration).
8. Missing insurance coverage remains missing.
9. Lease terms do not fabricate principal-interest split.
10. Original signature does not automatically cover amendment.
11. Concurrent amendments yield conflict.
12. Retrospective amendment preserves effective and knowledge history.
13. Unfulfilled condition not automatically satisfied.
14. Missing covenant measurement yields indeterminate.
15. Partial performance preserves remaining requirement.
16. Termination preserves surviving obligations.
17. Alleged breach not automatically confirmed.
18. Assignment does not automatically transfer all obligations.
19. Contract without journal entry remains representable.
20. Historical correction does not mutate ledger.
21. Unsupported custom definition returns explicit unsupported.
22. Offline agreement does not fabricate remote acceptance.
23. Unauthorized disclosure prevented by external access enforcement.

Verification suites: unit, property, regression, conformance, fuzz, integration, concurrency, offline, compatibility, historical reproducibility, recovery, scale. Seven independent verification levels: structural, semantic, evidence, contractual evaluation, legal review, accounting verification, ledger verification. Passing one never implies another. Legal, accounting, ledger and authority enforcement remain external.

### Original implementation sequence (historical obligations, not a new admission order)
CT01 governance; CT02 source inventory; CT03 consumer audit; CT04 boundaries; CT05 identity; CT06 Money/Currency/Units; CT07 Calendar/Jurisdiction; CT08 canonical model; CT09 contract identity; CT10 parties/capacity; CT11 formation; CT12 document/clause structure; CT13 terms; CT14 subject matter; CT15 consideration/pricing; CT16 payments; CT17 rights; CT18 obligations; CT19 commitments; CT20 conditions; CT21 covenants; CT22 performance; CT23 guarantees/collateral; CT24 warranties/indemnities; CT25 contingencies; CT26 temporal; CT27 commercial/services; CT28 financing/leasing; CT29 construction; CT30 insurance/pensions; CT31 organisational; CT32 public sector; CT33 international trade; CT34 Islamic finance; CT35 resource/environment; CT36 digital/IP; CT37 personal/community; CT38 custom schemas; CT39 relationships; CT40 amendments/transfers; CT41 lifecycle/termination; CT42 breach/remedies; CT43 jurisdiction/execution evidence; CT44 deterministic evaluation; CT45 history; CT46 registry/schema versions; CT47 provenance/integrity; CT48 interoperability; CT49 compatibility; CT50 domain integration; CT51 Economic Events; CT52 Actuarial/Financial Instruments; CT53 Accounting; CT54 Intelligence/OCR+; CT55 Ledger isolation; CT56 security/privacy; CT57 offline/concurrency; CT58 scale; CT59 independent semantic verification; CT60 acceptance. CT03 and CT50–54 are external migration/integration obligations, not independent Common admission dependencies. Existing canonical graph and gates govern execution.

### Acceptance targets (not achieved measurements)
100% approved definition coverage, approved semantic validation coverage, applicable conformance passing, historical traceability, applicable provenance, applicable migration reconciliation (external), declared offline functionality. Zero silent monetary substitutions, fabricated validation success, unauthorized historical overwrites, duplicate accounting/Money/actuarial/financial mathematics/economic event/ledger/storage engines, unsafe crate-owned Rust, arbitrary hardcoded business limits, mandatory external contract providers.

### File specification requirements (24)
PURPOSE, STATUS, SCOPE, NON_SCOPE, PUBLIC_CONTRACTS, DEPENDENCIES, INVARIANTS, DATA_MODEL, CONTRACTUAL_SEMANTICS, LEGAL_BOUNDARIES, VALIDATION, TEMPORAL_SEMANTICS, IDENTITY_SEMANTICS, ERROR_SEMANTICS, SECURITY, PRIVACY, CONCURRENCY, RESOURCE_MANAGEMENT, PROVENANCE, INTEROPERABILITY, COMPATIBILITY, VERIFICATION, ACCEPTANCE_CRITERIA, FREEZE_CRITERIA. Apply to existing FC268–279, not every historical proposed filename. Additional interface candidates remain unadmitted.

### Original 40 D4 acceptance obligations — proposed disposition
Independent design/conformance: 4 boundaries, 6 identity, 7 model, 8 parties/capacity, 9 formation, 10 clause structure, 11 terms, 12 rights/obligations, 13 consideration/payment, 14 conditions/covenants, 15 performance, 16 guarantees/collateral, 17 taxonomy, 18 temporal, 19 relationships, 20 amendments, 21 assignment/novation, 22 lifecycle/termination, 23 breach/remedy, 24 jurisdiction boundaries, 25 execution evidence, 26 evaluation, 27 history, 28 extensibility, 29 registry/versioning, 34 Ledger isolation, 35 security/privacy contracts, 36 offline/distributed contracts, 38 file specifications, 39 independent semantic verification.
Collective/external: 1 governance audit, 2 source audit, 3 consumer dependency audit (migration only), 5 acyclic graph approval, 30 Economic Events integration, 31 Actuarial integration, 32 Financial Instruments integration, 33 Accounting integration, 37 existing implementation migration. Final: 40 independent D4 acceptance. This classification does not mark any criterion passed or amend admission gates.

### Handoff
Original feature confirmation complete. Individual authoritative consolidation ready for collective review, not frozen or implemented. Standalone package proposal remains unapproved; preserve root Common package and legacy source until approved migration. Collective provider binding, final interface qualification, licensing, physical placement, compiled verification and independent approval remain outstanding. No new canonical contracts, dependency edges, implementation admission, Accounting or Ledger Core changes. No tests or benchmarks executed. Next specialist: Economic Events, archive-first consolidation followed by targeted original feature confirmation.
