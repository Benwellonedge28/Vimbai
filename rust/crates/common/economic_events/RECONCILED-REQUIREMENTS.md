> **Second half of the design, not a rival to it.** [ECONOMIC-EVENTS-DESIGN.md](RECONCILED-REQUIREMENTS.md) governs the scope, file paths and module layout. This file adds the reconciled requirements, interfaces and acceptance cases. Any "authoritative", "replacement" or "candidate" wording below describes an earlier proposal. Paths beginning `common/rust/crates/common/` were moved; see [where each file went](../docs/MOVED-FILES.md).

# Economic Events — authoritative reconciliation design

Batch 316. Consolidated design candidate; original full feature confirmation and collective freeze pending. Existing archive is primary baseline. No new contracts, dependency edges, or implementation admission. Root-internal semantic modules remain default under ADR-003/R1. Existing OVL, CO, DA, FC and G3 registers control; XO-56 / OVL-056 retained. No consumer registration or hardcoded consumer names in runtime semantics.

## Semantic requirements

Occurrence identity is scoped to originating authority, independent of amount, transport delivery, operation idempotency and journal identity. Identical canonical content under the same scoped identity is replay; changed content is conflict, not overwrite. Comparing payloads requires supplied prior evidence; persistent uniqueness is external. Distinct identities with equal amounts are not duplicates. Corrections are new evidence referencing previous occurrences; historical knowledge cutoffs remain reproducible. A correction is not an automatic journal reversal.

Facts describe parties, resources, direction, quantity, denomination and provenance. Missing, unknown, zero and nonmonetary facts remain distinct. No implicit conversion, rounding or fabricated values. Reuse authoritative Money, Units and exact arithmetic; six-decimal journal interchange is not a universal internal scale. Unknown taxonomy kinds are explicit failures or unresolved imported evidence, not zero movement. Taxonomy is versioned and extensible. No consumer-specific dispatch.

Occurrence, effective, observed and recorded times remain distinct; no inferred ledger order. Historical resolution uses supplied immutable evidence and explicit cutoff, never wall clock or network. Causal edges require evidence and valid endpoints; strict causal precedence is acyclic, correlation is not causation. Unresolved endpoints must not be silently dropped. Traversal is deterministic and budgeted. Exhaustion is incomplete/error, not authoritative partial success.

Effect references distinguish intended, observed and externally verified committed effects. Transport acknowledgement cannot establish commitment. An occurrence affecting multiple books does not imply cross-book atomicity. Recognition and journal effects are external. A digest or signature reference is not authorization; only supplied authoritative verification evidence can establish its corresponding claim. No persistent event store, bus, posting engine, ownership register, transaction manager, scheduling, authentication or trust engine. Safe Rust; no arbitrary business limits; explicit resource budgets and typed errors. No floating point in new authoritative arithmetic.

## Canonical individual file specifications (retained)

### FC-294 — `src/economic_events/effects/mod.rs`

- **Responsibility:** Declare and curate economic_events/effects module
- **Inputs:** Qualified child declarations: src/economic_events/effects/references.rs
- **Outputs:** Reviewed module namespace
- **Invariant:** No independent algorithms or blanket exports
- **Failure:** Missing or duplicate child declaration
- **Semantic prerequisite:** src/economic_events/effects/references.rs
- **Acceptance:** Compile checks resolve each child once and reject private imports

### FC-295 — `src/economic_events/effects/references.rs`

- **Responsibility:** Reference proposed or observed effects
- **Inputs:** Occurrence ID, effect ID, status, evidence
- **Outputs:** Typed effect reference
- **Invariant:** No ledger receipt fabrication
- **Failure:** Missing occurrence or contradictory status
- **Semantic prerequisite:** identity/occurrence.rs
- **Acceptance:** Proposed effect not committed

### FC-296 — `src/economic_events/evidence/mod.rs`

- **Responsibility:** Declare and curate economic_events/evidence module
- **Inputs:** Qualified child declarations: src/economic_events/evidence/provenance.rs
- **Outputs:** Reviewed module namespace
- **Invariant:** No independent algorithms or blanket exports
- **Failure:** Missing or duplicate child declaration
- **Semantic prerequisite:** src/economic_events/evidence/provenance.rs
- **Acceptance:** Compile checks resolve each child once and reject private imports

### FC-297 — `src/economic_events/evidence/provenance.rs`

- **Responsibility:** Bind occurrence source evidence
- **Inputs:** Source ID, digest, acquisition context, revision
- **Outputs:** Provenance reference
- **Invariant:** Digest not truth or authorization
- **Failure:** Missing source or digest mismatch
- **Semantic prerequisite:** Common cryptography
- **Acceptance:** Conflicting observations retained

### FC-298 — `src/economic_events/facts/mod.rs`

- **Responsibility:** Declare and curate economic_events/facts module
- **Inputs:** Qualified child declarations: src/economic_events/facts/resources.rs
- **Outputs:** Reviewed module namespace
- **Invariant:** No independent algorithms or blanket exports
- **Failure:** Missing or duplicate child declaration
- **Semantic prerequisite:** src/economic_events/facts/resources.rs
- **Acceptance:** Compile checks resolve each child once and reject private imports

### FC-299 — `src/economic_events/facts/resources.rs`

- **Responsibility:** Describe resource changes
- **Inputs:** Resource ID, quantity, unit, direction, parties
- **Outputs:** Typed resource fact
- **Invariant:** No accounting recognition
- **Failure:** Missing unit or ambiguous direction
- **Semantic prerequisite:** Units; identity/occurrence.rs
- **Acceptance:** Physical movement not automatically expense

### FC-300 — `src/economic_events/identity/mod.rs`

- **Responsibility:** Declare and curate economic_events/identity module
- **Inputs:** Qualified child declarations: src/economic_events/identity/occurrence.rs
- **Outputs:** Reviewed module namespace
- **Invariant:** No independent algorithms or blanket exports
- **Failure:** Missing or duplicate child declaration
- **Semantic prerequisite:** src/economic_events/identity/occurrence.rs
- **Acceptance:** Compile checks resolve each child once and reject private imports

### FC-301 — `src/economic_events/identity/occurrence.rs`

- **Responsibility:** Identify economic occurrence
- **Inputs:** Namespace, occurrence ID, source reference
- **Outputs:** Stable occurrence reference
- **Invariant:** Not ledger idempotency authority
- **Failure:** Conflicting identity binding
- **Semantic prerequisite:** Common identifiers
- **Acceptance:** Two identical amounts may be distinct occurrences

### FC-302 — `src/economic_events/mod.rs`

- **Responsibility:** Declare and curate economic_events module
- **Inputs:** Qualified child declarations: src/economic_events/effects/mod.rs, src/economic_events/evidence/mod.rs, src/economic_events/facts/mod.rs, src/economic_events/identity/mod.rs, src/economic_events/relationships/mod.rs, src/economic_events/taxonomy/mod.rs, src/economic_events/temporal/mod.rs
- **Outputs:** Reviewed module namespace
- **Invariant:** No independent algorithms or blanket exports
- **Failure:** Missing or duplicate child declaration
- **Semantic prerequisite:** src/economic_events/effects/mod.rs; src/economic_events/evidence/mod.rs; src/economic_events/facts/mod.rs; src/economic_events/identity/mod.rs; src/economic_events/relationships/mod.rs; src/economic_events/taxonomy/mod.rs; src/economic_events/temporal/mod.rs
- **Acceptance:** Compile checks resolve each child once and reject private imports

### FC-303 — `src/economic_events/relationships/causality.rs`

- **Responsibility:** Describe causal relationships
- **Inputs:** Occurrence IDs, relation, evidence
- **Outputs:** Typed causal graph
- **Invariant:** Temporal order alone not causation
- **Failure:** Dangling edge or causal cycle
- **Semantic prerequisite:** identity/occurrence.rs
- **Acceptance:** Later observation may describe earlier cause

### FC-304 — `src/economic_events/relationships/mod.rs`

- **Responsibility:** Declare and curate economic_events/relationships module
- **Inputs:** Qualified child declarations: src/economic_events/relationships/causality.rs
- **Outputs:** Reviewed module namespace
- **Invariant:** No independent algorithms or blanket exports
- **Failure:** Missing or duplicate child declaration
- **Semantic prerequisite:** src/economic_events/relationships/causality.rs
- **Acceptance:** Compile checks resolve each child once and reject private imports

### FC-305 — `src/economic_events/taxonomy/kinds.rs`

- **Responsibility:** Resolve versioned event kind
- **Inputs:** Scheme, edition, kind ID
- **Outputs:** Qualified event classification
- **Invariant:** No automatic journal mapping
- **Failure:** Unknown kind or edition
- **Semantic prerequisite:** Classification
- **Acceptance:** New kind extensible without hardcoded enum

### FC-306 — `src/economic_events/taxonomy/mod.rs`

- **Responsibility:** Declare and curate economic_events/taxonomy module
- **Inputs:** Qualified child declarations: src/economic_events/taxonomy/kinds.rs
- **Outputs:** Reviewed module namespace
- **Invariant:** No independent algorithms or blanket exports
- **Failure:** Missing or duplicate child declaration
- **Semantic prerequisite:** src/economic_events/taxonomy/kinds.rs
- **Acceptance:** Compile checks resolve each child once and reject private imports

### FC-307 — `src/economic_events/temporal/mod.rs`

- **Responsibility:** Declare and curate economic_events/temporal module
- **Inputs:** Qualified child declarations: src/economic_events/temporal/occurrence.rs
- **Outputs:** Reviewed module namespace
- **Invariant:** No independent algorithms or blanket exports
- **Failure:** Missing or duplicate child declaration
- **Semantic prerequisite:** src/economic_events/temporal/occurrence.rs
- **Acceptance:** Compile checks resolve each child once and reject private imports

### FC-308 — `src/economic_events/temporal/occurrence.rs`

- **Responsibility:** Represent occurrence and knowledge times
- **Inputs:** Effective interval, observed time, recorded time
- **Outputs:** Temporal evidence
- **Invariant:** No ledger ordering inferred
- **Failure:** Invalid interval or missing required time
- **Semantic prerequisite:** Common temporal
- **Acceptance:** Late recording preserves effective date

## Existing signature candidates (verbatim)

### FC-294 — `src/economic_events/effects/mod.rs`
Assembly only: references.rs. Verify visibility and no duplicate implementations.

### FC-295 — `src/economic_events/effects/references.rs`
```rust
pub fn validate_effect_refs(event: &EconomicOccurrence, refs: &[EffectReference], budget: &mut WorkBudget) -> Result<(), EventError>;
```
References only; no journal creation.
Acceptance: exercise stated invariant and its negative case, deterministic replay of identical inputs, explicit budget exhaustion.

### FC-296 — `src/economic_events/evidence/mod.rs`
Assembly only: provenance.rs. Verify visibility and no duplicate implementations.

### FC-297 — `src/economic_events/evidence/provenance.rs`
```rust
pub fn validate_provenance(event: &EconomicOccurrence, evidence: &OccurrenceEvidence, budget: &mut WorkBudget) -> Result<EvidenceAssessment, EventError>;
```
Bind occurrence and evidence revision.
Acceptance: exercise stated invariant and its negative case, deterministic replay of identical inputs, explicit budget exhaustion.

### FC-298 — `src/economic_events/facts/mod.rs`
Assembly only: resources.rs. Verify visibility and no duplicate implementations.

### FC-299 — `src/economic_events/facts/resources.rs`
```rust
pub fn validate_resources(facts: &[ResourceFact], budget: &mut WorkBudget) -> Result<(), EventError>;
```
Qualified quantities and currency; no inventory mutation.
Acceptance: exercise stated invariant and its negative case, deterministic replay of identical inputs, explicit budget exhaustion.

### FC-300 — `src/economic_events/identity/mod.rs`
Assembly only: occurrence.rs. Verify visibility and no duplicate implementations.

### FC-301 — `src/economic_events/identity/occurrence.rs`
```rust
pub fn validate_occurrence(event: &EconomicOccurrence, budget: &mut WorkBudget) -> Result<OccurrenceId, EventError>;
```
Distinct occurrence and idempotency identity.
Acceptance: exercise stated invariant and its negative case, deterministic replay of identical inputs, explicit budget exhaustion.

### FC-302 — `src/economic_events/mod.rs`
Assembly only: effects, evidence, facts, identity, relationships, taxonomy, temporal. Verify visibility and no duplicate implementations.

### FC-303 — `src/economic_events/relationships/causality.rs`
```rust
pub fn validate_causality(graph: &CausalGraph, budget: &mut WorkBudget) -> Result<(), EventError>;
```
Reject cycles in asserted causal precedence; no inferred causation.
Acceptance: exercise stated invariant and its negative case, deterministic replay of identical inputs, explicit budget exhaustion.

### FC-304 — `src/economic_events/relationships/mod.rs`
Assembly only: causality.rs. Verify visibility and no duplicate implementations.

### FC-305 — `src/economic_events/taxonomy/kinds.rs`
```rust
pub fn resolve_kind(id: &EventKindId, snapshot: &EventTaxonomy, budget: &mut WorkBudget) -> Result<EventKind, EventError>;
```
Versioned taxonomy; unknown kind fails.
Acceptance: exercise stated invariant and its negative case, deterministic replay of identical inputs, explicit budget exhaustion.

### FC-306 — `src/economic_events/taxonomy/mod.rs`
Assembly only: kinds.rs. Verify visibility and no duplicate implementations.

### FC-307 — `src/economic_events/temporal/mod.rs`
Assembly only: occurrence.rs. Verify visibility and no duplicate implementations.

### FC-308 — `src/economic_events/temporal/occurrence.rs`
```rust
pub fn validate_occurrence_time(time: &OccurrenceTime, budget: &mut WorkBudget) -> Result<OccurrenceTime, EventError>;
```
Separate effective, observed and recorded times.
Acceptance: exercise stated invariant and its negative case, deterministic replay of identical inputs, explicit budget exhaustion.



## Consolidated evidence and acceptance


### Retained source: `common/rust/crates/common/assurance/ECONOMIC-EVENTS-ORIGINAL-CLOSURE-REVIEW.md`

# Economic Events — original closure review (Batch 87)

Status: proposed design reconciliation, not D4 or implementation. Fresh repository retrieval at a8b5ac33941a5a008718c45c6771f0d78de503d3, rust/crates/common/economic_events/ECONOMIC-EVENTS-DESIGN.md, blob 20cd9052b778ea455d540bd00769872ce47399e0. Reviewed opening 14,000 characters; full clause comparison pending. Original embedded historical commit is c46b748b2e433428bcc80b7a6454d3401802418d, not current inspection commit. Earlier source findings on ids.rs and ledger.rs are historical evidence, not fresh consumer inspection.

## Ownership and interface closure proposals
Economic Events owns semantic occurrence envelopes, scoped identity, typed facts, relationships and provenance references. Contracts owns agreed terms; domains establish actual fact validity; Calendar owns validated time; Classification owns schemes; Money and Units own numeric semantics; Accounting owns recognition; Ledger Core owns authoritative commitment and journal integrity. Platform Events owns transport, subscriptions and delivery; storage owns durable deduplication; Security owns trust decisions. No event bus, journal, persistent store or posting engine in this foundation. Recognition, accrual and revaluation descriptions must distinguish actual observations from accounting decisions and model outputs. A correction is new evidence, not mutation or automatic reversal.

## Existing contract bindings (proposed, no new FC or edges)
EE-01 / FC-301 scoped occurrence identity; EE-02 / FC-305 versioned taxonomy; EE-03 / FC-299 typed resource facts; EE-04 / FC-308 occurrence and knowledge times; EE-05 / FC-303 causal/correction relationships; EE-06 / FC-297 provenance; EE-07 / FC-295 effect references. FC-476–478 retain specification, portable vectors and executable test obligations. All 18 candidate contracts remain pending individual prerequisite qualification. No original register status changes.

## Acceptance vectors (proposed, not executed)
| Case | Expected result |
|---|---|
| Same authority and occurrence ID, identical canonical payload | Replay, not a new occurrence |
| Same scoped ID, changed payload | Conflict; preserve both evidence references |
| Equal amounts, distinct occurrence IDs | Distinct occurrences |
| Missing amount versus explicit zero | Distinct typed facts |
| Nonmonetary delivery | Valid without invented money or journal |
| Late observation | Preserve effective time and recorded time separately |
| Correction after reporting cutoff | Earlier knowledge snapshot unchanged |
| Correlation without causal evidence | No causal inference |
| Causal cycle | Reject relationship |
| Forged ledger receipt | No commitment claim; authoritative verification required |
| Same occurrence affects two books | Separate recognition and authorised effects; no implied cross-book atomicity |
| Traversal budget exhausted | Explicit incomplete/error, no partial authoritative conclusion |

## Migration and verification
Legacy JSON amounts that default to zero must be quarantined or explicitly resolved; never silently reinterpret historical entries. Legacy process-local UUID-shaped IDs are not proof of distributed uniqueness. Preserve original identifiers with namespace and provenance, distinguish delivery ID, occurrence ID and posting idempotency key. Wire handles canonical decoding; storage and application coordinate atomic migration and retry. Existing source tests and all new vectors remain unexecuted. Full consumer inventory, package allocation, dependency admission and independent verification pending. Ledger Core documents unchanged.


### Retained source: `common/rust/crates/common/specifications/economic_events/OCCURRENCE-SEMANTICS.md`

# Economic occurrence semantics

Status: proposed normative design; not source verification or approved API. Governing Common ownership and exact numerical specifications apply.

Occurrence identity is scoped and independent of amount or ledger transaction identity. Facts describe resource, quantity, direction and parties with explicit unit and provenance. Effective, observed and recorded times are distinct; none alone proves ledger order. Taxonomy references are versioned and extensible. Causal edges require evidence, reject dangling endpoints and causal cycles; temporal order alone is insufficient. Effect references distinguish proposed, observed and externally verified committed status; only authoritative ledger receipts establish financial commitment. Conflicting observations are preserved. Acceptance: identical amounts with distinct occurrence IDs, late recording, unknown kind, causal cycle and proposed effect incorrectly labelled committed. Accounting owns recognition; Database and ledger-core own durable financial commitment.

## Batch 47 supplemental contract
See `OCCURRENCE-EVIDENCE-CONTRACT.md` for lifecycle, evidence and boundary acceptance cases. Existing semantics remain controlling.


## Batch 108 reconciliation

## Boundary and processing contract
Contracts define obligations; Instruments define financial terms and payoff semantics; Economic Events describe actual occurrences. Application orchestration obtains authoritative identity and evidence, selects immutable revisions as of explicit cutoffs, validates typed facts, and submits recognition candidates to Accounting. Accounting selects policy and prepares instructions; Ledger Core alone commits. Storage enforces durable uniqueness; Security validates authority; Platform Events transports messages. No Common event bus, posting engine, ownership register or persistent lifecycle service. A replay of identical occurrence content is not a second economic event; changed content under same identity is a conflict, not an overwrite. Corrections reference prior occurrence and preserve history. Unknown conditions cannot be treated as false or satisfied. Resource exhaustion yields typed incomplete outcome, never a successful partial posting.


See `common/rust/crates/common/assurance/INSTRUMENT-CONTRACT-OCCURRENCE-CLOSURE.md` for the 21 individual contract dispositions and 5150 arithmetic reference checks. No status promotion.


### Retained source: `common/rust/crates/common/specifications/economic_events/OCCURRENCE-EVIDENCE-CONTRACT.md`

# Occurrence Evidence Contract

Batch 47 — proposed supplemental design; not implementation evidence.

Repository opening inspected at a8b5ac33941a5a008718c45c6771f0d78de503d3; blob 20cd9052b778ea455d540bd00769872ce47399e0. Full source design comparison pending. Governing specification: OCCURRENCE-SEMANTICS.md. Existing OVL/CO/DA/FC registers remain controlling.

Inputs: scoped occurrence ID, typed facts, source evidence, effective/observed/recorded times, optional contract and instrument references. Outputs: validated occurrence envelope, unresolved references and conflict evidence. No accounting decision or commitment receipt is generated.

Repeated identical canonical payload under the same scoped ID is a replay; different payload under that ID is a conflict. Equal amounts under distinct IDs are not duplicates. Corrections reference prior facts and preserve them; causal relations require evidence and reject cycles. Distinguish intended, observed and externally confirmed effects. A ledger receipt may be referenced but only its authoritative verifier can establish commitment. Missing references remain unresolved, not silently dropped. Transport ordering and durable deduplication belong to platform and storage respectively.

Candidate file responsibilities: existing occurrence identity and evidence owners validate envelopes; canonical encoding delegates root; graph checks use explicit budgets. No new event bus, journal or storage engine.

Acceptance: duplicate delivery; conflicting payload; late arrival; correction replay at two knowledge cutoffs; causal cycle; missing evidence; forged commitment assertion rejected by authoritative consumer; resource exhaustion leaves input intact.


## Batch 66 — Temporal and historical qualification

TC-08/11 preserve occurrence, effective and recorded time separately; corrections are new evidence and never rewrite ledger history.


## Handoff and precedence

The retained excerpts above are historical evidence; their dated status statements are not current readiness assertions. Current design uses FC-294–308 and FC-476–478 anchors, existing 126 G3 routes and unchanged admission gates. Provider binding for identifiers, temporal, Units, Classification and cryptography remains open. Consumer migration belongs to consumers and is not an independent Common readiness prerequisite. Original repository design feature confirmation at pinned commit 20489782b237c1f0b01303cb5a7a3be3f03eb7d7 is next; no fresh repository retrieval in B316. All vectors remain unexecuted. No source implementation or PR.


## B317 — Original source confirmation: purpose and boundaries
Source commit 20489782b237c1f0b01303cb5a7a3be3f03eb7d7, blob 20cd9052b778ea455d540bd00769872ce47399e0, characters 1–15000 of 112942. Historical audit commit c46b748b2e433428bcc80b7a6454d3401802418d. Historical absent-directory and twelve-of-fifteen statements are not current inventory. Proposed standalone vimbai_economic_events package remains unapproved.

### Occurrence taxonomy
Preserve acquisition, disposal, exchange, transfer, production, consumption, transformation, recognition, settlement, accrual, revaluation, impairment, distribution, contribution, redistribution, issuance, redemption, destruction, discovery, expiration, conversion, biological growth, environmental change, restructuring, donation, barter and future extensible activities. These are data-driven taxonomy candidates under FC305, not closed enums. Recognition, accrual, impairment and revaluation descriptions reference authoritative determinations; no independent accounting or valuation engine. Occurrences need not involve money, invoice, payment or journal. Zero, one or multiple accounting transactions and different reporting-entity treatments are possible; no mandatory journal link. Preserve physical movements, future obligations and statistical or operational facts without recognition.

### Nineteen original engineering objectives
Universality, extensibility, correctness, monetary integrity, measurement integrity, temporal integrity, historical integrity, traceability, determinism, offline-first, sovereignty, scalability, resilience, interoperability, security, maintainability, portability, safety and privacy. Use existing exact Money, Units, Calendar and identity contracts subject to collective qualification. No mandatory external provider, no hardcoded consumers, no new graph edges. Mobile through distributed environments; billions of events is a scale objective, not verified capacity.

### Historical migration evidence
Original audit describes common/src/ledger.rs replaying party balances from JSON transaction types and caller movement directions, missing/invalid amounts becoming zero and linear party lookup. Typed facts under FC299 must not reproduce these defaults; balance replay and optimisation remain with existing owner. Original ids.rs time/process-local counter UUID-shaped IDs are not proof of distributed uniqueness; FC301 uses shared identity. Existing Money/MoneyError remain authoritative. Ledger Core double-entry, hash-chain and reversal validation remain exclusive. Actuarial results are references, not recalculated. These findings are historical, not a new implementation audit. Preserve legacy source until approved migration.

### Proposed regression obligations (not executed)
1. Nonmonetary barter without invoice or journal remains representable.
2. Physical consumption without payment remains representable.
3. Missing amount differs from invalid and known zero.
4. Same occurrence may reference multiple independently authorized consequences.
5. Different reporting entities may reference different treatments without duplicating occurrence identity.
6. Revaluation evidence cannot invoke valuation or journal mutation.
7. New taxonomy definition does not require consumer registration.
8. Offline creation does not imply remote uniqueness or acceptance without appropriate identity evidence.
9. Identical canonical inputs and pinned context yield identical validation results.
10. Invalid occurrence isolation does not require a new transaction manager.
11. Actuarial result reference does not recalculate the model.
12. Resource exhaustion returns typed failure, not fabricated success.

Source confirmation continues at character 15001. No tests executed, no new canonical contracts or implementation admission.


## B318 — Original feature confirmation: ownership, taxonomy and typed facts

Source: pinned commit `20489782b237c1f0b01303cb5a7a3be3f03eb7d7`, original blob `20cd9052b778ea455d540bd00769872ce47399e0`, characters 15001–30000 of 112942. Sections 5–7 partial. The original directory tree is a feature inventory, not an approved physical layout. Preserve existing FC-294–308; no new graph edges or public signatures admitted.

### Ownership and dependency disposition

Preserve the original thirteen exclusions: monetary arithmetic, currency registry, accounting recognition, journal generation, inventory balances, asset register, contract enforcement, valuation, actuarial calculation, event broker/message queue, database/event sourcing storage, cryptographic signing, ledger hash chain/reversal. External authorities retain statistics, ownership, storage, synchronisation, authorisation and workflow. References to contracts, valuations, market observations and actuarial results are stable, revision-qualified and supplied explicitly; no mandatory service calls or reverse consumer dependencies. Conceptual provider lists do not authorize dependencies. Shared identity, money, units, currency, calendar, classification, jurisdiction, commodities and instrument references require collective qualification.

### Original structural feature inventory and disposition

| Original group | Preserved semantic requirements | Existing contract anchor |
|---|---|---|
| Foundation | Event definition, descriptor, context, envelope, payload, schema, status, capabilities, constraints; distinguish definition from occurrence and representation | FC-305/301/299; generic envelope/wire qualification pending |
| Identity | Event, type, revision, schema, namespace, event reference, external/source IDs, correlation, causation, identity validation; correlation is not occurrence identity or proof of causality | FC-301/303/305 |
| Classification | Category, subcategory, economic nature, classification reference, mapping, version, validation; external Classification remains authoritative | FC-305 |
| Participants | Reference, role, assignment, agent, reporting entity, counterparty, beneficiary, intermediary, anonymous and unknown participant, validation; roles are not permissions; anonymity is not missing identity | FC-299/297 |
| Resources | Reference, type, role, quantity, condition, location, batch, serial, relationship, validation; no inventory ownership or balance administration | FC-299/303 |
| Measurements | Reference, monetary, physical, service, time, environmental, digital, estimated, basis, uncertainty, validation; use shared exact types and supplied measurement evidence | FC-299/297 |
| Consideration | Monetary, nonmonetary, mixed, deferred, contingent, variable, none, validation; agreed consideration versus observed settlement; unknown is not none | FC-299/295 |
| Effects | Resource, quantity, monetary, rights, obligation, ownership, custody, control, condition, location, value, contingent, informational; validate references without executing effects | FC-295 |

### Taxonomy coverage — FC-305

The 29 original families below are extensible data definitions, not mandatory Rust files or closed enum variants. Preserve original subtype coverage and distinguish reported claims from verified occurrences. Each definition requires namespace, revision, typed facts, applicable roles, evidence and effect constraints; no consumer registrations.

| Family | Original subtype inventory |
|---|---|
| Acquisition | Purchase, asset/resource/business acquisition, acquisition in kind, inherited resource |
| Disposal | Sale, asset/resource disposal, abandonment, retirement, disposal in kind |
| Exchange | Monetary, currency, barter, commodity, service, mixed exchange |
| Transfer | Resource, ownership, custody, control, internal, interentity, rights transfer |
| Production | Started, completed, goods/services produced, joint production, byproduct, waste |
| Consumption | Material, energy, service, resource utilisation, household |
| Transformation | Resource transformation, assembly, disassembly, processing, recycling, repair, refurbishment, conversion |
| Services | Requested, commenced, performed, delivered, accepted, completed |
| Obligations | Created, modified, assigned, fulfilled, released, expired, defaulted |
| Rights | Created, acquired, exercised, modified, transferred, waived, expired |
| Settlement | Payment, receipt, partial/full settlement, in kind, offset, refund, reimbursement |
| Accrual | Interest, service, benefit, entitlement, expense incurred |
| Financing | Borrowing, lending, drawdown, principal repayment, interest payment, debt conversion/restructuring/forgiveness |
| Financial instruments | Issued, acquired, transferred, coupon paid, matured, redeemed, converted, option exercised, defaulted, corporate action |
| Capital | Contribution, withdrawal, share issuance/repurchase, restructuring, dividend declared/distributed |
| Measurement changes | Valuation observed, revaluation determined, impairment identified/reassessed, depreciation/amortisation/depletion measurement, estimate revised |
| Employment | Labour performed, remuneration earned/paid, benefit earned/paid, contribution made, entitlement vested |
| Insurance | Coverage commenced, premium incurred/paid, insured event, claim reported/assessed/settled, reinsurance recovery |
| Pensions | Contribution, benefit earned/paid, retirement, obligation remeasured, actuarial estimate reference |
| Public economy | Tax obligation arose, tax collected, public expenditure, grant awarded/received, subsidy, social benefit, public resource transfer, compulsory transfer |
| Redistribution | Donation, gift, inheritance, remittance, charitable distribution, community contribution, mutual support |
| Biological | Growth, production, reproduction, harvest, degradation, loss |
| Natural resources | Discovery, extraction, depletion, restoration, reserve estimate revised |
| Environmental | Emission, carbon removal, water withdrawal/discharge, waste generation/recovery, damage, restoration, credit issued/retired |
| Digital | Resource created/transferred, token issued/redeemed/destroyed, service consumed, right expired |
| Intellectual property | Resource created, licence granted/transferred/expired, royalty earned/paid |
| Organisational | Entity formed/acquired/merged/divided/restructured, control changed, dissolved |
| Losses | Resource destroyed/damaged/lost, spoilage, theft reported, shortage identified, recovery |
| Custom | Extension family confirmed; remaining original file list continues in next source range |

### Semantic acceptance obligations (proposed, not executed)

1. Correlation ID cannot deduplicate distinct occurrences.
2. Causation claim requires evidence and is distinct from correlation.
3. Unknown participant is not anonymous participant.
4. Participant role grants no access permission.
5. Batch and serial references do not create inventory records.
6. Estimated quantity preserves basis and uncertainty.
7. Missing consideration differs from explicitly no consideration.
8. Deferred consideration differs from actual settlement.
9. Ownership transfer does not imply custody transfer.
10. Internal transfer does not imply sale or income.
11. Service request does not establish performance.
12. Dividend declaration differs from distribution.
13. Claim reported differs from assessed or settled.
14. Reported theft is not a verified legal determination.
15. Physical emissions differ from credit issuance or retirement.
16. New custom event definition requires no consumer code registration.
17. Valuation observation does not calculate or authorize recognition.
18. Production byproduct and waste preserve independent quantities and evidence.

Source confirmation cursor: 30001; 30000/112942 characters inspected. Remaining directory structure and semantics pending. No Rust tests executed. Physical package placement, shared provider qualification and freeze approval remain open.

## B319 — Remaining directory inventory and canonical identity
Pinned original blob 20cd9052b778ea455d540bd00769872ce47399e0 at commit 20489782b237c1f0b01303cb5a7a3be3f03eb7d7, characters 30001–45000. Sections 7–10 and beginning of 11. Existing FC-294–308 remain authoritative; original proposed files are feature inventory, not physical admission.

| Group | Preserved requirements | Existing anchor |
|---|---|---|
| Temporal | occurrence, effective, observation, recording, knowledge, settlement, measurement, interval and uncertain time; shared Calendar | FC-308 |
| Relationships | causal, correlation, preceding/subsequent, fulfilment, settlement, transformation, exchange, correction, supersession; correlation is not causation | FC-303 |
| Composition | compound/composite/component, group, sequence, allocation and decomposition; no double counting; generic arithmetic external | FC-303/299 |
| Perspectives | economic, participant, reporting entity, resource, consolidated reference, mapping; no accounting consolidation | FC-299/295 |
| Commitments | planned, scheduled, conditional, expected, contingent, fulfilment reference; not actual occurrence; Contracts owns agreed terms | FC-303/299 |
| Lifecycle | state, transition, observation, confirmation, dispute, cancellation, completion; descriptive evidence only, no workflow | FC-301/297 |
| Corrections | reason, factual, measurement, classification, duplicate resolution, supersession, retraction; immutable originals, no journal reversal | FC-301/303 |
| Evidence | type, relationship, document, observation, contract, measurement, valuation, actuarial, attestation, verification references | FC-297 |
| Provenance | source system/record/reference, origin, transformation/import/revision lineage | FC-297 |
| Registry | type/schema/definition, lookup, version, snapshot, overlay, validation; indexes type, namespace, classification, schema version; international/national/industry/organisation/private generic scopes | FC-305; shared registry qualification pending |
| Semantics | meaning, role/resource/effect/consideration/relationship constraints, compatibility | FC-305/299/295/303 |
| Validation | context/report, structural, identity, participant, resource, measurement, temporal, relationship, evidence, schema, budget | existing functional anchors; generic validation provider pending |
| Historical | event/revision, definition/schema, effective/knowledge history, reconstruction | FC-301/308/305 |
| Interoperability | canonical schema/version, exchange, external mapping, unknown field policy; REA resource/event/agent/duality; Valueflows event/commitment/resource; EPCIS object/transformation/association; SNA/GFS/SEEA; JSON/JSON-LD/CSV/XML | FC-305/299/303; Wire and external adapters |
| Integrity | canonical reference, digest, signature, evidence, validation; no cryptographic engine | FC-297; shared Wire/crypto |
| Privacy | minimum data, private participant, sensitive fields, disclosure projection; enforcement external | FC-297/299 |
| Compatibility | legacy transaction type, event, amount, party, date, schema migration/report; preserve original unresolved data | FC-305/299/301/308; migration external |
| Updates | definition/schema, manifest, validation, snapshot activation, compatibility; activation external and transactional | FC-305 |
| Diagnostics | unknown type, missing participant/resource/measurement, conflicting evidence, inconsistent effect, invalid relationship, duplicate candidate, unsupported schema, ambiguous classification | typed diagnostics across existing anchors |

Custom definition/schema/fields/constraints/validation declarative, bounded, no arbitrary code. Ordinary event types are data-driven; separate source files require distinct semantics and admission. Generic registry, identity, schema, provenance and canonical encoding shared. Logical data families: event definitions (acquisition, disposal, exchange, transfer, production, consumption, transformation, financing, employment, insurance, pensions, public economy, environmental, biological, digital, custom templates), participant/resource roles, effects, relationships, classification mappings, standards references, interoperability mappings, historical definitions, localisation, schemas, snapshots, manifests, licenses. No private event persistence in registry. Documentation covers architecture, contracts, decisions, model/families/semantics, participants/resources/measurement/time/relationships, lifecycle/corrections/provenance/interoperability/governance/privacy/security/performance/migration/verification/file specs. Test inventory includes all semantic groups, conformance, regression, property, fuzz, concurrency, offline, recovery, scale, integration and fixtures. Ten benchmark families: construction, validation, type lookup, schema resolution, canonical encoding, compound validation, relationship validation, historical resolution, streaming and concurrent validation. Physical placement and licensing pending.

Original canonical EconomicEvent fields: identity: EventIdentity; definition: EventDefinitionReference; context: EconomicContext; participants: Vec<ParticipantAssignment>; resources: Vec<ResourceAssignment>; measurements: Vec<EventMeasurement>; consideration: Consideration; effects: Vec<EconomicEffect>; temporal: EventTemporalContext; relationships: Vec<EventRelationship>; evidence: Vec<EvidenceReference>; provenance: EventProvenance. Conceptual model additionally includes lifecycle, integrity and extensible attributes. Context organisation/book/jurisdiction/classification references opaque, no consumer-specific branching. Required fields definition-dependent. Original illustrative trait EconomicEventValidator { fn validate(&self, event: &EconomicEvent, context: &ValidationContext) -> Result<ValidationReport, EconomicEventError>; }. Historical proposal only; no new admitted signature. Validated constructors/private fields; structural validity is not authorization, recognition or posting readiness.

Eight identities: event, type, revision, schema, source event, correlation, causation, external. Stable occurrence independent of amount, date, classification, description or recording location. Shared identity qualification required; historical service_id UUID-shaped counter not proof of global uniqueness. Distinguish exact identity, source-record identity, identical content, suspected and confirmed duplicate; suspected duplicate never automatically merged/deleted. Two identical bread purchases may be separate occurrences. Offline identities require shared namespace and collision policy.

Proposed regression obligations (not executed): (1) uncertain time not exact; (2) settlement time not occurrence time; (3) correlation not causality; (4) compound decomposition preserves identity and avoids double count; (5) perspective does not duplicate occurrence; (6) planned event not actual; (7) disputed evidence not confirmed; (8) retraction preserves original; (9) snapshot pinned across updates; (10) unknown external field explicit; (11) digest not authorization; (12) disclosure projection not full event; (13) legacy missing amount not zero; (14) identical purchases distinct; (15) source ID scoped by authority; (16) valid schema not posting authorization.

Cursor 45001; 45000/112942 inspected. No new graph edges, canonical contracts or implementation admission. No Rust tests executed.


## B320 — Original feature confirmation: REA and occurrence semantics

Source: pinned commit `20489782b237c1f0b01303cb5a7a3be3f03eb7d7`, blob `20cd9052b778ea455d540bd00769872ce47399e0`, characters 45001–60000, sections 11–26 and partial 27. This is design confirmation, not implementation verification. Existing FC contracts govern; no new signatures or dependency edges admitted.

### REA, resources and participation (FC-299, FC-305, FC-297)
REA connects resources, events and agents without requiring journals. Support unilateral transfers, multiple parties, production, environmental and biological change, unknown counterparties. Resource categories: monetary, financial, physical, inventory, natural, biological, intangible, digital, services, contractual, environmental, infrastructure, heritage, collective and future extensible definitions. Authoritative resource references only; no asset, inventory or ownership register. Roles: buyer, seller, provider, receiver, borrower, lender, issuer, investor, employee, employer, beneficiary, contributor, insurer, insured party, trustee, custodian, donor, recipient, taxpayer, government authority, producer, consumer, intermediary. Multiple roles per participant; unknown, anonymous and pseudonymous distinct; no fabricated identity or inference of permission, legal authority or ownership. Cardinality is schema-specific and work-budget bounded, not an arbitrary global business limit.

### Effects and measurements (FC-295, FC-299, FC-297)
Preserve thirteen meanings: quantity increase/decrease, ownership/custody/control change, right created/extinguished, obligation created/discharged, condition/location/value change, informational effect. Effects are not debits or credits. Custody does not imply ownership; ownership does not imply payment. Cash purchase and currency exchange require monetary evidence under their applicable definitions; food donation, barter, birth, mineral discovery, electricity consumption, service performance, emissions, custody transfer and intellectual creation can be represented without monetary measurement where applicable. Distinguish known zero, unknown, unmeasured, estimated, not applicable and invalid. Synthetic gold example: 100 g, 99.9% purity, $10,000 consideration, $10,200 independent valuation, commodity identity, separate ownership and custody references, invoice and assay. No inferred market value or recognised gain. Reuse Money, Units and qualified references to Commodity, Currency and Valuation.

Eight consideration categories: monetary, nonmonetary, mixed, deferred, contingent, variable, none, unknown. These can be compositional dimensions rather than mutually exclusive variants (e.g. mixed and deferred); preserve original denominations, quantities, timing and conditions. No implicit conversion or fabricated settlement. Taxonomy dimensions: economic nature, family, subtype, resource category, participant roles, industry, institutional sector, jurisdiction, monetary, exchange, temporal, contractual, environmental and custom references. Multiple classifications permitted; Classification owns general taxonomies, FC-305 event semantics and mapping references.

### Occurrence families and owner boundaries
Acquisition/disposal across monetary, financial, physical, biological, natural, digital and intangible resources: reference resource, quantity, buyer/seller, consideration, delivery evidence, contract and obligation where applicable. Do not determine asset versus expense, recoverable tax, depreciation, account selection or recognition timing. Barter: 100 kg maize exchanged for equipment repair; preserve both legs without invented monetary consideration; accounting measurement external. Production/transformation: preserve material, labour and energy inputs, finished goods, byproducts and waste outputs and their relationships; no production scheduling, BOM, balances, cost allocation or variance calculation. Services: consultancy, transport, education, healthcare, software, telecom, professional, employment and unpaid community services; distinguish commencement, performance, delivery, acceptance, completion, entitlement and settlement. Performance does not imply revenue recognition.

Rights created, exercised, transferred, expired; obligations created, modified, fulfilled, released, defaulted. Reference exact contractual terms/revisions and evidence; no independent legal enforceability or default determination. Financial instrument occurrences: issuance, acquisition, transfer, coupon payment, dividend declaration/payment, conversion, exercise, maturity, redemption, default, restructuring. Instrument identity/terms external; interest/amortisation and valuation external. Market price publication is a market observation, not automatically an organisation-specific measurement change. Preserve observation, valuation calculation, determined measurement change, accounting recognition and ledger recording separately; no automatic posting from price changes.

Actuarial evidence: pension obligation estimate, insurance reserve estimate, mortality assumption change, expected claims projection, actual-to-expected analysis, benefit projection, longevity projection. Preserve model version, assumption snapshot, calculation reference and uncertainty where applicable. Forecasts and contingent future references do not establish actual occurrence. Public-sector scope begins with tax obligations and collection; remaining section 27 pending next source segment. Examples are generic semantic requirements, not consumer registrations or new graph edges.

### Proposed regression obligations (not executed)
1. Unilateral resource loss without counterparty remains representable.
2. Unknown participant cannot become fabricated identity.
3. Multiple roles do not grant authorization.
4. Custody transfer does not imply ownership.
5. Ownership transfer does not imply payment.
6. Known zero differs from unknown/unmeasured/not applicable.
7. Gold consideration and valuation remain separate.
8. Mixed deferred consideration preserves both dimensions.
9. Multiple denominations cannot be summed without qualified conversion.
10. Barter preserves both resource legs without monetary measurement.
11. Transformation preserves inputs, outputs, byproducts and waste without cost allocation.
12. Service delivery does not establish acceptance or revenue.
13. Obligation default claim requires evidence and does not establish legal determination.
14. Dividend declaration differs from payment.
15. Market price update cannot create a journal.
16. Actuarial projection cannot establish an actual insured occurrence.
17. Historical model and assumption references remain pinned.
18. New resource/event definitions require no consumer registration.

Source confirmation cumulative 60000/112942 characters. All 487 canonical contracts and existing prerequisite routes remain unchanged. Accounting and Ledger Core untouched. No Rust tests executed; collective qualification and freeze remain pending.


## B321 — Original feature confirmation: temporal, lifecycle and evidence semantics
Source pinned commit 20489782b237c1f0b01303cb5a7a3be3f03eb7d7, blob 20cd9052b778ea455d540bd00769872ce47399e0, characters 60001–75000, sections 27–42 and partial 43. Existing canonical contracts govern.

### Occurrence coverage (FC-305, FC-299)
Public economy: tax obligations/collection, expenditure, grants, subsidies, social benefits, sovereign borrowing, infrastructure acquisition, resource transfers, depletion and international assistance. IPSAS, GFS, SNA, SEEA and national framework references only; Standards metadata, Accounting and Statistics treatment external. Environmental measurements: emissions CO2e, water volume, mineral mass/volume, forest area/volume/biomass, waste mass, recovered material, restored area, verified removal, retired credit units. Physical quantities do not imply financial liability or credit issuance. Biological growth, reproduction, harvest, production, degradation, disease losses and consumption; calf birth records date, quantity, resource, location and evidence before valuation; herd/veterinary administration external. Digital creation, licences, royalty entitlement, token issuance/transfer/redemption/destruction and service consumption; no blockchain, wallet, issuer, IP registry or marketplace.

### Time and revision (FC-308, FC-301, FC-303)
Eight dimensions: occurrence, effective, observation, recording, knowledge, settlement, measurement, correction. Calendar authoritative; no recording-date substitution. January 1 contract, January 10 delivery, January 12 recording, January 31 revised measurement, February 15 payment: separate occurrence identities where distinct occurrences, revisions where changed assertions. January event initially $1000, corrected February 5 to $1200: January 31 knowledge view retains $1000; later knowledge view $1200; actual posting external. Storage preserves immutable revisions; Accounting determines restatement/reversal. No overwrite. Eight correction types: factual, quantity, measurement, temporal, classification, duplicate resolution, retraction, supersession. Retraction is not erasure or ledger reversal. Resolve revision conflicts explicitly.

### Lifecycle and commitments (FC-301, FC-305, FC-297)
Independent occurrence, evidence, dispute and revision dimensions; no universal linear state machine. Seven representations: commitment, scheduled, expected, conditional, contingent, observed, confirmed. Forecast/scenario distinct from occurrence. Confirmation requires applicable evidence, not posting authorization. Observed need not originate in a plan. Present contractual obligation distinct from future performance; Contracts authoritative.

### Relationships and perspectives (FC-303, FC-295, FC-299)
Nine relationship categories: causal, correlation, fulfilment, settlement, transformation, exchange, correction, supersession, composition. Validate typed endpoints and semantics with explicit budgets; no workflow execution. Six composition types: compound (one occurrence multiple effects), composite (component occurrences), group, sequence, allocation, decomposition. Stable component identities; aggregation must explicitly avoid double counting parent and children. Allocation references shared exact arithmetic; financial atomicity external. Machinery sale perspectives: seller disposal, buyer acquisition, transport service, financing exposure, potential taxable activity, statistical observation. Distinct private records may reference shared external occurrence without automatic merge or disclosure. No inferred tax or consolidation treatment.

### Evidence and provenance (FC-297)
Evidence sources: invoices, receipts, contracts, bank statements, delivery notes, physical observations, counts, valuation/actuarial reports, sensors, attestations, external records. Seven roles: supports, contradicts, measures, identifies, authorises, confirms, derives. Reference is not authenticity or authorization; verification external. Twelve provenance attributes: source system, namespace, record identity, origin, capture method, original observation, import transformation, mapping version, schema version, revision lineage, verification and integrity references. Distinguish manual, imported, sensor, calculated and externally reported information. Uncertain extraction cannot silently become confirmed fact.

### Registry and definitions (FC-305)
Nine registry elements: international baseline, industry, national, organisational, private, historical definitions, schema versions, semantic constraints, immutable snapshots. Generic scoped definitions only; no instance database or consumer registration. Seventeen definition attributes: permanent type identity, namespace, version, name, description, parent classifications, required/optional participant roles, required resource roles, permitted measurements, consideration constraints, permitted effects, temporal requirements, relationship constraints, evidence requirements, extension fields, validation rules. Approved declarative schemas only; no arbitrary executable extensions. Original JSON example begins here and continues in next source range; not approved wire.

### Proposed regression obligations (not executed)
1. Physical emission without monetary liability. 2. Credit retirement distinct from removal. 3. Calf birth before valuation. 4. Token occurrence without wallet execution. 5. Recording date differs from occurrence. 6. January knowledge view retains original amount. 7. Later correction preserves lineage. 8. Scheduled payment not actual. 9. Pension forecast not paid benefit. 10. Observed event without plan. 11. Disputed evidence independent of occurrence status. 12. Composite and components not double counted. 13. Separate private perspectives do not merge. 14. Retraction does not reverse journal. 15. Contradictory evidence preserved. 16. Evidence reference not authenticity. 17. Uncertain extraction not confirmation. 18. New declarative definition without consumer registration.

Cumulative confirmation 75000/112942. No new canonical contracts, edges or implementation admission. Accounting and Ledger Core unchanged.


## B322 — Original feature confirmation: validation and operational assurance
Pinned commit 20489782b237c1f0b01303cb5a7a3be3f03eb7d7, blob 20cd9052b778ea455d540bd00769872ce47399e0, characters 75001–90000, sections 43–57 and partial 58.

### Representation and precision (FC-299, FC-295)
Original illustrative JSON: 100 kg maize, USD 50.000000, occurrence 2026-12-05T10:00:00Z, recording 10:05:00Z, resource_received effect and supporting document reference. No account, debit, credit or recognition instruction. Not approved wire schema. Preserve denomination, amount, basis and precision; authoritative Money, six decimals only at designated wire boundary. Physical quantities, probabilities, exchange rates and environmental quantities not constrained by that policy. Known zero, missing, unknown, estimated and not applicable distinct; invalid never zero.

### Validation (FC-305, FC-299, FC-301, FC-303, FC-297, FC-308, FC-295)
Eleven categories: structural required fields, identity references, participant roles, resource compatibility, quantity units, consideration constraints, temporal constraints, relationship compatibility, evidence references, declared schema, semantic effects. Five outcomes valid, invalid, incomplete, indeterminate, unsupported. Missing verification not success. Deterministic pinned definitions and supplied evidence, explicit work budgets. No authorization or posting inference.

### Interoperability
Twelve mapping families REA, Valueflows, GS1 EPCIS, GS1 CBV, SNA, GFS, SEEA, ISO 20022, W3C PROV, JSON Schema, JSON-LD, national schemas. Versioned mappings disclose semantic loss and unsupported fields; Standards metadata and Classification authoritative; parsing and transport external. No conformance claim without evidence.

### Continuous processing and isolation
Equipment acquisition USD10000 is a fact; Accounting determines recognition, tax treatment, basis and accounts; ledger validates and records authorized entries; Reporting updates views. Application orchestration coordinates validation, evidence, domain processing, measurement, recognition, posting and reports. Any supported minute/hour/day/month/year without artificial closure; locking/reopening remain applicable. Pending or failed processing never displayed as posted. Five owned capabilities: occurrence, effects, relationships, semantic validation, revision references. Eight excluded: journal generation, double-entry validation, balances, hash chains, reversals, database atomicity, ledger isolation, ledger recovery. No bypass.

### Offline and federation
Seven local capabilities with installed references: create event, validate schema, classify, attach local evidence, record roles, draft custom definitions, resolve historical definitions. External freshness dependent on evidence; synchronization external. Offline creation not remote acceptance. Preserve namespace/source identity; independent organizations may record related occurrences; no central registry, global coordinator or total ordering. Represent conflicts and reconciliation references; actual distributed resolution, replication and durable processing external.

### Idempotency, concurrency and scale
Six cases: identical replay, same identity conflicting content, distinct identities identical amounts, repeat source import, revision lineage, uncertain duplicate candidate. Digest alone not identity. Durable idempotency external. Nine resilience cases: deterministic concurrent validation, pinned snapshot during update, invalid event isolation, unsupported schema explicit, missing reference incomplete/indeterminate, interrupted processing external, controlled resource exhaustion, organization isolation external, historical conflict preserved. Streaming, indexed lookup, lazy decoding, configurable budgets, incremental validation, independent parallelism. No arbitrary business counts; physical and representational limits respected. No transaction manager.

### Security and privacy
Safe Rust forbid unsafe_code. Eleven threats and controls: fabricated events/evidence provenance; identity collision/shared identity; tampering/shared integrity; unauthorized definitions/external security; malicious schemas/restricted declarative validation; exhaustion/budgets; duplicate delivery/identity and external idempotency; cross-organization disclosure/tenancy; malformed quantities/strict validation; historical manipulation/immutable revisions; unsupported extensions/explicit failure or quarantine reference. No duplicate crypto, keys, authentication, RBAC, ABAC or zero-trust enforcement. Minimum data, pseudonymous references, disclosure projections and protected evidence references; redacted/aggregated representation distinct from original. Retention, deletion, encryption and enforcement external.

### Diagnostic semantics
Twelve original Intelligence use cases retained as generic evidence/diagnostic capabilities, not consumer dependencies: unpaid obligations/settlement links, duplicate candidates/identity, incomplete transactions/validation, missing evidence/requirements, resource movement/effects, inconsistent quantities/validation, suspicious sequences/causal and temporal links, economic activity/classification, unfulfilled commitments/relationships, inconsistent revisions/lineage, unexpected losses/definitions, financial movement/external traceability. No competing intelligence engine. OCR section continues in next range.

### Proposed regression obligations (not executed)
1. Known zero distinct from missing. 2. Physical precision not truncated to six decimals. 3. Invalid amount rejected. 4. Missing evidence not verified. 5. Unsupported schema explicit. 6. Mapping loss disclosed. 7. Captured event with failed posting not posted. 8. Period lock remains external. 9. Offline creation not remote acceptance. 10. Stale evidence explicit. 11. Independent namespaces preserve distinct events. 12. Same identity different content conflicts. 13. Digest equality not occurrence identity. 14. Concurrent registry update preserves pinned snapshot. 15. Invalid event isolated. 16. Exhausted budget controlled failure. 17. Malicious executable schema rejected. 18. Redacted projection not authoritative original. 19. Diagnostic candidate not confirmed fraud or duplicate. 20. No consumer registration required.

Cumulative confirmation 90000/112942. No new contracts, edges or implementation admission. Accounting and Ledger Core unchanged.


## B323 — Original migration, invariants and acceptance confirmation

Source: pinned repository 20489782b237c1f0b01303cb5a7a3be3f03eb7d7, blob 20cd9052b778ea455d540bd00769872ce47399e0, characters 90001–105000, sections 58–66 and partial 67. Historical proposals are feature evidence, not new admitted interfaces.

### Migration and extraction
Candidate occurrences may originate from paper books, invoices, receipts, bank statements, contracts, handwritten notes, spreadsheets, photographs or external exports. Preserve source locator, original bytes/reference, extraction uncertainty, mapping version and unresolved fields. Extraction is not confirmation; verification and orchestration remain external. FC297 handles provenance, FC305 definition resolution, FC299 resource facts, FC301 identity, FC308 temporal semantics, FC303 relationships. No OCR engine. The twelve original Book examples (personal, household, community, sole trader, company, government, nonprofit, agriculture, insurance, pensions, international organisations, future books) are migration examples only; no consumer registration, subscription checks or reverse dependencies.

Legacy mappings: transaction type string → versioned event type; party identifier → participant reference; amount → authoritative Money; date → explicitly applicable temporal dimension; description → descriptive metadata; document ID → evidence; original record ID → source identity; adjustment reference → correction relationship. Unknown mapping remains unresolved; retain original record and historical accounting behaviour until externally approved migration. Historical balance replay missing-amount fallback and scalability defects remain with responsible owner; identity generator qualification remains shared. Domain migration targets are not newly audited.

### Typed error meanings
Preserve original 39 diagnostic meanings (names historical, not approved new enum variants): InvalidEventIdentity, InvalidEventDefinition, UnknownEventType, UnknownSchemaVersion, UnsupportedSchema, InvalidNamespace, InvalidParticipant, MissingParticipant, InvalidParticipantRole, InvalidResource, MissingResource, InvalidResourceRole, InvalidQuantity, IncompatibleUnit, InvalidMonetaryAmount, CurrencyMismatch, MissingMeasurement, InvalidConsideration, InvalidEconomicEffect, InconsistentEconomicEffect, InvalidTemporalContext, InvalidEventRelationship, InvalidEventComposition, InvalidLifecycleTransition, InvalidCorrection, RevisionConflict, DuplicateIdentityConflict, MissingEvidence, ConflictingEvidence, InvalidProvenance, InvalidClassification, AmbiguousClassification, InvalidCustomDefinition, UnsupportedExtension, IntegrityReferenceFailure, PrivacyContractViolation, ResourceBudgetExceeded, CompatibilityFailure, HistoricalResolutionFailure. Map to existing EventError and shared diagnostics during collective qualification; typed machine-readable localisable diagnostics, no unknown-type success fallback. Distinguish unsupported from malformed and missing from conflicting.

### Fifteen mandatory invariants
Identity stable; revisions traceable; effects compatible with definition; participant roles explicit; resource references authoritative; no unintended monetary precision loss; compatible quantity units; independent time dimensions; evidence claims distinct from verification; versioned classification; applicable relationship constraints; reproducible historical interpretation; minimum disclosure; approved declarative extensions; no direct ledger mutation. Conservation is definition-specific: assembly can change item count; mass reconciliation requires compatible basis and evidence, not a universal equation. No implied conservation of money across unrelated denominations.

### Original 21 regression obligations (not executed)
1. Missing amount explicit. 2. Known zero preserved. 3. Invalid amount rejected. 4. Two identical legitimate purchases remain distinct. 5. Same identity different content conflicts. 6. Unknown participant preserved. 7. Missing required participant fails validation. 8. Barter without monetary value valid where permitted. 9. Donation in kind without invented payment. 10. Custody transfer does not imply ownership. 11. Scheduled payment not completed. 12. Actuarial forecast not observed occurrence. 13. Correction preserves original revision. 14. Unsupported definition explicit. 15. Invalid measurement unit rejected. 16. Causal cycle rejected where acyclicity required. 17. New registry version preserves historical interpretation. 18. Composite aggregation identifies double-counting risk; aggregation policy external. 19. Event without accounting consequences representable. 20. Post-recording correction cannot mutate ledger. 21. Cross-organisation disclosure enforcement external; projection does not bypass it.

Eleven original verification families: unit, property, regression, conformance, fuzz, integration, concurrency, offline, compatibility, scale, historical reproducibility. Deserialisation is not semantic validation; validation is not recognition; recognition is not durable recording. FC476–478 retain specification/vector/test anchors. No test execution claimed.

### Original implementation sequence disposition
EE01 governance, EE02 transaction inventory, EE03 consumer audit, EE04 boundaries, EE05 identity, EE06 Money/Currency/Units, EE07 Calendar/Classification, EE08 model, EE09 identity, EE10 participants, EE11 resources, EE12 measurements, EE13 consideration, EE14 effects, EE15 temporal, EE16 relationships, EE17 composition, EE18 lifecycle/commitments, EE19 corrections, EE20 acquisition/disposal, EE21 exchange/transfer, EE22 production/consumption, EE23 transformation/services, EE24 rights/obligations, EE25 financing/instruments, EE26 employment/benefits, EE27 insurance/pensions, EE28 public sector, EE29 environmental/biological, EE30 digital/IP, EE31 custom schemas, EE32 registry, EE33 validation, EE34 evidence/provenance, EE35 historical resolution, EE36 interoperability, EE37 compatibility, EE38 domain integration, EE39 Accounting integration, EE40 Intelligence/OCR+, EE41 ledger isolation, EE42 security/privacy, EE43 offline/concurrency, EE44 scale, EE45 independent verification, EE46 acceptance. EE02–03 and EE38–40 are external migration work, not Common freeze prerequisites; EE37 split generic mapping semantics from external migration execution. Remaining phases are design/qualification obligations under existing gates, not new dependency edges. No placeholder successful validators.

### Original acceptance targets (future, not achieved)
Seven 100% targets: approved definition coverage, approved semantic validation coverage, applicable conformance tests, historical schema identification, applicable provenance coverage, declared offline validation support, applicable migration reconciliation (external). Twelve zero targets: silent monetary substitution, fabricated successful validation, unauthorised historical overwrite, duplicate Money engine, duplicate currency registry, duplicate valuation engine, duplicate accounting engine, duplicate ledger implementation, duplicate storage engine, unsafe crate-owned Rust, arbitrary hardcoded business limits, mandatory external event provider. Historical overwrite prevention is a shared/external enforcement obligation, not proof from a pure validator. Denominators must be versioned and scoped; unsupported functionality is explicit, not silently excluded. Final acceptance and remaining file specification headings await source tail confirmation.


## B324 — final original-source confirmation and specialist handoff

Repository Benwellonedge28/Vimbai, pinned commit 20489782b237c1f0b01303cb5a7a3be3f03eb7d7; original path rust/crates/common/economic_events/ECONOMIC-EVENTS-DESIGN.md, blob 20cd9052b778ea455d540bd00769872ce47399e0. Final read offset 105001 through end, total 112942 characters, sections 67–73. Combined B317–B324 source confirmation covers the complete document. Historical statements in sections 69–71 about missing directories, 13/15 design coverage and incomplete audits describe the original drafting context, not current repository status. Original standalone package proposal remains subject to ADR003/R1; no package or dependency admission.

### File specification coverage
The original section 67 contains 23 headings: PURPOSE, STATUS, SCOPE, NON_SCOPE, PUBLIC_CONTRACTS, DEPENDENCIES, INVARIANTS, DATA_MODEL, ECONOMIC_SEMANTICS, VALIDATION, TEMPORAL_SEMANTICS, IDENTITY_SEMANTICS, ERROR_SEMANTICS, SECURITY, PRIVACY, CONCURRENCY, RESOURCE_MANAGEMENT, PROVENANCE, INTEROPERABILITY, COMPATIBILITY, VERIFICATION, ACCEPTANCE_CRITERIA, FREEZE_CRITERIA. Apply these as applicable to FC294–308 and FC476–478 evidence anchors; assembly files do not acquire independent business semantics. Existing individual specifications remain authoritative within the master contract register. Missing or inapplicable headings must be explained, not filled with invented implementations.

### Original 35 acceptance criteria — disposition, not pass results
Independent design/provider qualification (31): 1 repository governance audit; 2 existing source audit; 4 responsibility boundaries; 5 acyclic dependency graph; 6 canonical identity; 7 canonical event model; 8 participants; 9 resources; 10 measurements; 11 consideration; 12 effects; 13 taxonomy; 14 temporal semantics; 15 relationships; 16 compound events; 17 perspectives; 18 commitments; 19 lifecycle; 20 historical correction; 21 evidence/provenance; 22 extensible definitions; 23 registry/schema versioning; 24 interoperability; 25 Money/Units integration; 26 Contracts integration; 27 Actuarial/Valuation integration; 29 Ledger Core isolation; 30 security/privacy contracts; 31 offline/distributed contracts; 33 individual file specifications; 34 independent semantic verification. Items 26–27 qualify reference contracts and shared provider boundaries, not mandatory dependencies. Item 29 qualifies non-duplication and absence of direct ledger mutation, not changes to Ledger Core. External migration/integration (3): 3 consumer dependency audit; 28 Accounting integration; 32 existing implementation migration. Final independent acceptance (1): 35 D4 acceptance. All 35 remain acceptance obligations, not achieved test results. External integration cannot block independent Common design freeze solely because a particular consumer is absent. System D4 remains separately assessed.

### Handoff and precedence
Economic Events answers what happened economically, not what was authorised, recognised, valued, settled or posted. Preserve occurrence evidence, measurement, interpretation and financial recording as separate claims. Future activities use versioned declarative definitions; no hardcoded consumer registration. Preserve original source feature inventory and all previous archive evidence. Existing canonical FC294–308, FC476–478, OVL056/XO56 and shared prerequisites govern; no new signatures or dependency edges. Seven functional contracts and eight assembly contracts remain unchanged. Collective provider qualification, exact type binding, physical packaging, independent review and owner freeze approval remain pending. No Rust tests run; no implementation admission or D4 claim. Specialist consolidation is complete for collective review. Next specialist: Financial Instruments, using existing ZIP evidence first and pinned source only for feature confirmation.
