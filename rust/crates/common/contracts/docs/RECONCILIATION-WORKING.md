# Contracts — collective reconciliation working specification

Status: initial boundary supplement, not replacement of the original specialist design. Original specialist Markdown bytes and exact filename are not available in the retained local archives. Preserve and merge them before replacement approval.

## Ownership

Typed agreement terms and revision references. Domain Contracts lifecycle and persistence.

## Ledger integration

| Contract | Component | Master anchors | Invariants | Owner | Ledger responsibility | Boundary and acceptance |
|---|---|---|---|---|---|---|
| XO-57 | Contracts primitives | OVL-033 | LC-019, LC-021, LC-034 | Own typed agreement primitives; domain Contracts owns lifecycle and persistence. | Bind agreement revision and recognised effects; no agreement state machine. | Amendment cannot mutate original commitment; stale protected revision refuses commit. |

## Acceptance counterexample

Amendment cannot mutate historical commitment.

## Collective controlling requirements

- One Common Money representation; arbitrary-precision decimal, exact integers and rationals as appropriate. No floating-point arithmetic in new Common implementations. Approximation requires explicit precision, error bounds and convergence/failure outcomes. No implicit rounding, missing-to-zero conversion or fixed internal monetary scale.
- Historical, current and future currency identities must remain distinct; preserve denomination, validity and provenance. Six-decimal journal interchange remains a separate existing contract pending formal amendment.
- Safe Rust, deterministic offline operation, explicit resource budgets, no arbitrary business caps, no placeholders. No ledger commitment, domain lifecycle, persistence, scheduling or authorization engine in Common.
- ADR-003 and the retained R1 Common dependency restriction control packaging. Specialist directories are proposed semantic components, not approved independent Cargo packages. Prefer root-internal modules until package allocation and dependency rules are explicitly approved. Semantic prerequisites are not Cargo edges.
- Shared primitive algorithms have one owner; specialist model allocation with Calculations requires approval before moving code. Existing interfaces remain until verified consumer migration. Historical evidence is immutable.
- D4 requires executable evidence, not document coverage. No repository rescan or implementation is authorized by this batch.

## Direct master evidence (verbatim retained findings)

### OVL-033 — Common and domain Contracts

- Priority: P1 (provisional).
- Evidence: Design scope overlap.
- Proposed reconciliation and destination: Common typed contract primitives; domain Contracts lifecycle.
- Design rewrite keys: `contracts`, `common/contracts`.
- Future implementation acceptance: No lifecycle persistence in Common.
- Status: design pending; implementation deferred.


## Next qualification

Retrieve original design, reconcile every clause, qualify nested file ownership, dependencies, public types, migration and independent tests. No physical source inventory is approved.


## Batch 2 — cross-component integration controls

- B2-01: Common root owns exact numerical operations and typed errors. Currency, Units and Calendar consume these primitives; no reverse specialist dependency in the root primitive layer. Semantic prerequisites do not approve Cargo edges.
- B2-02: Currency identity and settlement quantum are distinct from Money precision; ledger validates declared currency evidence and journal interchange, Banking approves rates and Accounting determines recognition.
- B2-03: Units supplies dimensional compatibility and conversion evidence; Commodities supplies reference identity, Catalogue commercial products and Inventory stock facts. No implicit conversion of quantity to money.
- B2-04: Calendar supplies versioned dates and day-count fractions; Runtime supplies clocks and scheduling; Accounting owns periods; ledger binds temporal evidence. Financial Mathematics and Actuarial consume declared conventions, never duplicate them.
- B2-05: Market Data owns observation semantics, not approved rates; Valuation consumes versioned currency, quantity and date evidence. No network fetch inside pure calculation.
- B2-06: Internationalisation formats values without changing canonical identity or precision. Jurisdiction and Standards supply versioned reference evidence, not executable accounting policy.
- B2-07: Preserve historical bytes, reject malformed new input, distinguish unknown evidence from zero. All migrations require consumer equivalence and independent verification.
- B2-08: No new ledger amendment identified by these proposed contracts. Existing six-decimal interchange and ADR packaging constraints remain controlling. No source execution or physical module approval.

## Batch 3 — collective reference controls

- B3-01: All four reference components use stable typed identities and immutable edition references. Common root owns generic identifiers, intervals, exact numbers and digest primitives; no duplicate primitive types.
- B3-02: Reference Data acquires, distributes and caches datasets; Common defines their semantic validation. Authenticity and trust decisions remain with authorized external owners. Offline missing or stale evidence is explicit, never fabricated.
- B3-03: Jurisdiction describes authority and adoption evidence; Standards describes framework editions; Taxation, Compliance and Accounting decide applicability and recognition. No statutory defaults or executable policy engine in Common.
- B3-04: Classification maps reference concepts; Accounting owns account classification and chart decisions. A crosswalk is evidence, not an authorization to reclassify committed entries.
- B3-05: Internationalisation is a presentation and explicit input-parsing boundary; canonical serialization and ledger commitment are locale-independent. Currency and Calendar retain semantic authority.
- B3-06: Reference editions may be superseded, never destructively rewritten. Effective time and recorded time remain distinct. Historical lookup requires the originally bound edition or explicit unavailable evidence.
- B3-07: Semantic prerequisites do not approve Cargo dependencies. Root primitives cannot depend on specialist modules; shared reference contracts must not create mutual imports.
- B3-08: All tests below are proposed acceptance obligations, not executed results. No ledger amendment is proposed; XO-48, XO-50, XO-51, XO-59 boundaries must be checked against the retained ledger register. Original specialist documents remain missing; no replacement approval.


## Batch 4 — collective economic semantics controls

- B4-01: Commodity identity, instrument identity, agreement revision and occurrence identity are distinct typed references. Common root owns generic identity primitives; no duplicate Money or Quantity representation.
- B4-02: Commodities owns grades and reference specifications; Catalogue owns commercial products, Inventory owns stock, Logistics owns delivery execution and Costing owns cost assignment.
- B4-03: Financial Instruments owns typed instrument terms; Contracts owns generic agreement terms. Instrument-specific terms reference agreement revisions without duplicating generic obligations or introducing reciprocal dependencies.
- B4-04: Domain Contracts owns lifecycle and enforceability workflows; Investment owns holdings; Accounting owns classification, recognition and measurement policy. Common structural validation is not a business approval.
- B4-05: Economic Events represents occurrences, not transport messages or journal entries. Platform Events owns delivery; Application orchestrates; ledger-core owns operation equivalence and commitment evidence.
- B4-06: Market Data observations and Valuation results reference immutable terms, grade, currency, quantity and calendar editions. No network acquisition, pricing engine or implicit currency conversion in these four components.
- B4-07: Preserve exact decimals and rational quantities, distinguish unknown from zero, retain historical evidence and explicit uncertainty. Six-decimal journal interchange remains a separate existing boundary.
- B4-08: Proposed module families and semantic prerequisites are not approved Cargo edges or physical files. No ledger amendment is identified by this batch; original specialist recovery, indirect master screening and executable qualification remain pending.

## Batch 4 — detailed contracts contracts

Ledger boundary: XO-57. Proposed semantic module families relative to this component; not physical source approval.

### CT-01 — `identity/revisions/`

**Responsibility:** Typed agreement and revision references, parties and roles; Identity owns verified principals.

**Acceptance counterexample:** A party label cannot prove identity or authority.

**Implementation constraint:** Pure deterministic validation over supplied versioned evidence; typed failure on missing required evidence, explicit resource budgets, no persistence or domain orchestration. Preserve historical representations and test valid, invalid and unavailable-evidence cases.

### CT-02 — `terms/rights/`

**Responsibility:** Represent rights, obligations, conditions and beneficiary references without enforcing legal conclusions.

**Acceptance counterexample:** Unknown condition cannot be treated as satisfied.

**Implementation constraint:** Pure deterministic validation over supplied versioned evidence; typed failure on missing required evidence, explicit resource budgets, no persistence or domain orchestration. Preserve historical representations and test valid, invalid and unavailable-evidence cases.

### CT-03 — `terms/consideration/`

**Responsibility:** Represent monetary and nonmonetary consideration with Common Money and Units; no recognition decision.

**Acceptance counterexample:** Incompatible units cannot be aggregated.

**Implementation constraint:** Pure deterministic validation over supplied versioned evidence; typed failure on missing required evidence, explicit resource budgets, no persistence or domain orchestration. Preserve historical representations and test valid, invalid and unavailable-evidence cases.

### CT-04 — `terms/schedules/`

**Responsibility:** Represent due-date rules and schedule references using Calendar; no scheduler or duplicate cash-flow algorithm.

**Acceptance counterexample:** Missing calendar edition prevents deterministic schedule interpretation.

**Implementation constraint:** Pure deterministic validation over supplied versioned evidence; typed failure on missing required evidence, explicit resource budgets, no persistence or domain orchestration. Preserve historical representations and test valid, invalid and unavailable-evidence cases.

### CT-05 — `terms/contingencies/`

**Responsibility:** Represent options, guarantees, termination and contingent obligations as typed evidence.

**Acceptance counterexample:** Unexercised option cannot imply completed obligation.

**Implementation constraint:** Pure deterministic validation over supplied versioned evidence; typed failure on missing required evidence, explicit resource budgets, no persistence or domain orchestration. Preserve historical representations and test valid, invalid and unavailable-evidence cases.

### CT-06 — `amendments/lineage/`

**Responsibility:** Represent amendment, novation and supersession links; domain Contracts owns approval and lifecycle.

**Acceptance counterexample:** Amendment cannot rewrite prior committed evidence.

**Implementation constraint:** Pure deterministic validation over supplied versioned evidence; typed failure on missing required evidence, explicit resource budgets, no persistence or domain orchestration. Preserve historical representations and test valid, invalid and unavailable-evidence cases.

### CT-07 — `evidence/validation/`

**Responsibility:** Validate structural completeness and typed references, not enforceability, signatures or authorization.

**Acceptance counterexample:** Structurally valid agreement cannot be labelled legally enforceable.

**Implementation constraint:** Pure deterministic validation over supplied versioned evidence; typed failure on missing required evidence, explicit resource budgets, no persistence or domain orchestration. Preserve historical representations and test valid, invalid and unavailable-evidence cases.

**Qualification:** All acceptance obligations are proposed and unexecuted. Original specialist clauses must be recovered before replacement.


## Collective reconciliation — batch 5 mathematical integration

- **MC-25 — Single numerical owner:** Common root owns generic arithmetic and transcendental algorithms; specialists delegate. No competing decimal type.
- **MC-26 — Approximation evidence:** Every approximate result records method/version, input digest, precision, enclosure or justified error estimate, and convergence status. Estimates are not certified bounds.
- **MC-27 — Resource and failure:** Caller supplies resource budget; deterministic work accounting; exhausted budget returns incomplete outcome, never success or zero.
- **MC-28 — Monetary boundary:** Quantise only under explicit policy; preserve currency and residual; existing six-decimal journal interchange remains until approved amendment.
- **MC-29 — Model ownership:** Common owns reusable primitives; Calculations owns approved specialist measurement; domains own facts and decisions; Accounting recognition; ledger-core commitment.
- **MC-30 — Historical reproducibility:** Pin data, assumptions, calendar, method and precision versions; no implicit current time or network; historical evidence remains immutable.
- **MC-31 — Independent tests:** Use exact rational reference cases, independently derived bounds, metamorphic properties and adversarial cases; no float oracle for authoritative results.
- **MC-32 — Dependency qualification:** Semantic order root → Calendar/Statistics/Financial Math → Actuarial; no Cargo edges approved; R1 and ADR-003 remain controlling.

All contracts are proposed design obligations, not executable evidence. Original specialist designs remain unavailable; recover and reconcile before replacement. Remaining 240 indirect master findings are not qualified by this batch.

Consumer boundary: use versioned mathematical results only where applicable; do not implement competing algorithms or infer business authority from a mathematical result. No new dependency is implied.


## Collective reconciliation batch 6 — Market and valuation foundations

### Collective integration controls

- **MC-33 — Observation versus approval:** Market Data records evidence; Banking approves posting rates; Currency converts. Reject market quote substituted for approval.
- **MC-34 — Historical knowledge:** Separate effective and knowledge times; pin editions. Replay must exclude later revisions.
- **MC-35 — Single mathematical engine:** Valuation delegates generic numerical, probability and discount algorithms; no duplicate production pricing model pending ownership approval.
- **MC-36 — Measurement versus recognition:** Valuation returns evidence, Accounting selects recognition and ledger-core validates committed effects. No direct journal writer.
- **MC-37 — Precision and uncertainty:** No floats; distinguish numerical enclosure from model uncertainty; explicit quantisation with refusal on unresolved rounding.
- **MC-38 — Offline evidence:** Pure selection and measurement consume supplied snapshots; Integrations and Reference Data own transport; missing evidence is typed failure.
- **MC-39 — Resource and determinism:** Explicit budgets and stable ordering; exhaustion cannot produce certified result; no hardcoded business capacity.
- **MC-40 — Qualification:** Independent vectors, historical replay and consumer migration required; no implied Cargo package approval or D4 claim.

All module paths below are semantic candidates, not verified physical files. Original specialist designs remain missing; 240 indirect master findings remain pending. No repository rescan, code changes or ledger amendments. XO-52 and XO-53 remain controlling ledger interfaces.

Consumer boundary: preserve supplied observation and valuation evidence references when applicable; do not introduce market ingestion, valuation arithmetic or posting authority into this component. Existing component ownership remains unchanged.


## Collective reconciliation batch 7 — Indirect master findings, tranche 1

40 of 240 indirect findings individually assessed. These are proposed consumer contracts, not source verification or new direct rewrite destinations. Original master evidence and acceptance remain controlling pending approval. No repository rescan or ledger amendment.

### Finding-specific dispositions

#### OVL-004 — Procurement and Purchases

- Common interfaces: contracts, economic_events, common.
- Proposed obligation: Supply agreement revision and fulfilment occurrence references with stable identifiers.
- External ownership and acceptance: Procurement/Purchases/Contracts/Payables/Inventory retain lifecycles; test distinct order and receipt identities.
- Original master acceptance: One order lifecycle and explicit fulfilment contracts.

#### OVL-008 — Equity and Ownership

- Common interfaces: financial_instruments, contracts, common.
- Proposed obligation: Represent instrument terms and legal-interest references separately.
- External ownership and acceptance: Ownership and Equity own registers; test issuance ID differs from ownership ID.
- Original master acceptance: One ownership register and linked issuance facts.

#### OVL-009 — Partnerships and Ownership

- Common interfaces: contracts, common.
- Proposed obligation: Represent agreement revision and exact capital allocation inputs.
- External ownership and acceptance: Partnerships/Ownership/Accounting own lifecycle and balances; test amendment preserves prior terms.
- Original master acceptance: No competing legal ownership or recognised capital balances.

#### OVL-011 — Treasury debt

- Common interfaces: financial_instruments, contracts, common.
- Proposed obligation: Supply debt terms and exact obligation references.
- External ownership and acceptance: Treasury consumes authoritative obligations; test principal terms do not substitute for outstanding balance.
- Original master acceptance: Debt balances reconcile to authoritative obligations.

#### OVL-013 — Debentures

- Common interfaces: financial_instruments, contracts.
- Proposed obligation: Represent debenture terms without a debt register.
- External ownership and acceptance: Verify source before migration; test instrument definition does not imply issuance.
- Original master acceptance: Verify source before migration; no duplicate debt register.

#### OVL-016 — Insurance and Pensions

- Common interfaces: actuarial, contracts, common.
- Proposed obligation: Provide versioned contingent assumptions and entitlement references.
- External ownership and acceptance: Insurance/Pensions own entitlement state; test same reference does not duplicate entitlement.
- Original master acceptance: Explicit pension insurance integration without duplicate entitlement records.

#### OVL-017 — Finance insurance claims

- Common interfaces: contracts, common.
- Proposed obligation: Represent settlement terms and evidence without claim state.
- External ownership and acceptance: Insurance owns claims; test missing settlement terms cannot become verified.
- Original master acceptance: No competing claim register or unverified settlement terms.

#### OVL-023 — Fund accounting

- Common interfaces: contracts, classification, common.
- Proposed obligation: Represent restrictions and fund classification references.
- External ownership and acceptance: Accounting owns recognized balances; test restriction revision does not rewrite history.
- Original master acceptance: One recognised fund balance; migrate restrictions and historical transactions.

#### OVL-042 — Billing and entitlements

- Common interfaces: contracts, common.
- Proposed obligation: Provide typed agreement terms and exact price primitives.
- External ownership and acceptance: Billing/Monetization own distinct subscriptions; test customer contract cannot confer platform entitlement.
- Original master acceptance: Separate customer subscriptions from platform subscriptions; actual plan terms used.


Remaining indirect findings: 200. Original specialist designs still unavailable; replacement approval blocked. All acceptance tests are proposed, not executed.


## Collective reconciliation batch 8 — Indirect master findings, tranche 2

80 of 240 indirect findings cumulatively assessed; 40 in this tranche. These are proposed consumer contracts, not source verification or new direct rewrite destinations. Original master evidence and acceptance remain controlling pending approval. No repository rescan or ledger amendment.

### Finding-specific dispositions

#### OVL-046 — Trade boundaries

- Common interfaces: jurisdiction, commodities, contracts.
- Proposed obligation: Supply origin jurisdiction, commodity identity and agreement references.
- External ownership and acceptance: Trade owns customs; test origin differs from dispatch jurisdiction without creating orders.
- Original master acceptance: No duplicate order or shipment authority.

#### OVL-047 — Trade finance

- Common interfaces: financial_instruments, contracts, statistics.
- Proposed obligation: Supply versioned instrument terms and risk inputs.
- External ownership and acceptance: Finance and Risk own decisions; test instrument status cannot prove settlement.
- Original master acceptance: Versioned terms and risk methodology; no status-only settlement.

#### OVL-060 — Partnership calculations

- Common interfaces: common, contracts, financial_math.
- Proposed obligation: Supply exact allocation and valuation primitives with agreement revision.
- External ownership and acceptance: Partnerships owns lifecycle; test buyout consideration differs from profit allocation.
- Original master acceptance: Preserve distinct buyout and profit allocation semantics.


Remaining indirect findings: 160. Original specialist designs still unavailable; replacement approval blocked. All acceptance tests are proposed, not executed.


## Collective reconciliation batch 9 — Indirect master findings, tranche 3

120 of 240 indirect findings cumulatively assessed; 40 in this tranche. These are proposed consumer contracts, not source verification or new direct rewrite destinations. Original master evidence and acceptance remain controlling pending approval. No repository rescan or ledger amendment.

### Finding-specific dispositions

#### OVL-152 — Provision recognition evidence

- Common interfaces: contracts, economic_events, financial_math, statistics, common.
- Proposed obligation: Provide obligation references, dated facts, discounting and uncertainty inputs.
- External ownership and acceptance: Accounting owns provision recognition; missing probability or obligation evidence remains indeterminate.
- Original master acceptance: Require present obligation from past event, probable outflow and reliable estimate; missing evidence is indeterminate; distinguish contingencies, discounting and uncertain income tax treatment; exact amounts.

#### OVL-153 — Revenue recognition evidence and allocation

- Common interfaces: contracts, common, calendar.
- Proposed obligation: Provide agreement revisions, exact allocation and independent date values.
- External ownership and acceptance: Accounting owns revenue recognition; test residual conservation and zero denominator refusal.
- Original master acceptance: Preserve exact allocation; validate progress and denominators; reconcile residual allocation and cumulative versus incremental recognition; verify contract modifications, satisfaction evidence and independent billing dates before posting.


Remaining indirect findings: 120. Original specialist designs still unavailable; replacement approval blocked. All acceptance tests are proposed, not executed.


## Collective reconciliation batch 10 — Indirect master findings, tranche 4

160 of 240 indirect findings cumulatively assessed; 40 in this tranche. These are proposed consumer contracts, not source verification or new direct rewrite destinations. Original master evidence and acceptance remain controlling pending approval. No repository rescan or ledger amendment.

### Finding-specific dispositions

No additional component-specific obligation identified in this tranche; existing ownership and controls remain in force.

Remaining indirect findings: 80. Original specialist designs still unavailable; replacement approval blocked. All acceptance tests are proposed, not executed.


## Collective reconciliation batch 11 — Indirect master findings, tranche 5

200 of 240 indirect findings cumulatively assessed; 40 in this tranche. These are proposed consumer contracts, not source verification or new direct rewrite destinations. Original master evidence and acceptance remain controlling pending approval. No repository rescan or ledger amendment.

### Finding-specific dispositions

No additional component-specific obligation identified in this tranche; existing ownership and controls remain in force.

Remaining indirect findings: 40. Original specialist designs still unavailable; replacement approval blocked. All acceptance tests are proposed, not executed.


## Collective reconciliation batch 12 — Indirect master findings, tranche 6

240 of 240 indirect findings cumulatively assessed; 40 in this tranche. These are proposed consumer contracts, not source verification or new direct rewrite destinations. Original master evidence and acceptance remain controlling pending approval. No repository rescan or ledger amendment.

### Finding-specific dispositions

No additional component-specific obligation identified in this tranche; existing ownership and controls remain in force.

Remaining indirect findings: 0. Original specialist designs still unavailable; replacement approval blocked. All acceptance tests are proposed, not executed.


## Batch 13 — Collective ownership and duplication elimination

Proposed controlling allocation for the retained working designs, not a source-level duplication audit. Consumer names denote semantic use, not Cargo dependencies. Root must not import specialist packages under R1; opaque references or caller-supplied evidence avoid reverse dependencies. Existing APIs and historical requirements remain until migration is verified. No original specialist design is replaced.

| Contract | Authority | Consumers | Responsibility | Nonduplication boundary | Required counterexample |
|---|---|---|---|---|---|
| CO-06 | calendar | jurisdiction standards contracts financial_math actuarial market_data | Civil dates, intervals and day-count | Other components supply effective dates and convention references, not duplicate date engines. | Leap-day and adjacent half-open intervals preserve exact day counts. |
| CO-07 | jurisdiction | standards classification contracts | Legal authority and territorial identity | Standards owns adoption evidence; domain policy decides applicability. | Overlapping authorities cannot be resolved by arbitrary first match. |
| CO-12 | contracts | financial_instruments economic_events actuarial | Generic contractual rights, obligations and revisions | Instrument-specific terms extend shared references; domain Contracts owns lifecycle. | Amendment retains original revision and evidence. |
| CO-13 | financial_instruments | contracts market_data valuation actuarial | Instrument-specific terms and identity | Contract primitives reused; no holdings, SPPI decision or pricing engine. | Two instruments with same label but distinct terms remain distinct. |
| CO-14 | economic_events | contracts financial_instruments commodities | Economic occurrence semantics | No delivery queue, recognition decision or commitment receipt; reference effects only. | Duplicate delivery cannot create a second authoritative occurrence by itself. |
| CO-20 | root | currency units calendar jurisdiction classification standards internationalisation commodities financial_instruments contracts economic_events financial_math statistics actuarial market_data valuation | Canonical encoding, digest, identifiers and typed errors | Specialists define semantic payloads; root owns generic encoding and digest primitives; ledger owns commitment schema. | Locale change or map insertion order cannot alter canonical bytes; digest alone proves no authorization. |

### Qualification

For each applicable contract, locate existing definitions and consumers before implementation; compare semantics and historical encodings; select one implementation; retain compatibility adapters only when necessary; test the counterexample and consumer equivalence before removing duplicates. Unresolved package placement, original specialist clauses and actual source ownership remain blockers. Six-decimal journal interchange remains unchanged pending formal amendment. No ledger-core, Accounting, Database, Runtime or domain authority is transferred.


## Batch 14 — Semantic duplication and alias disposition register

Each DA entry identifies a potential overlapping responsibility, not a verified existing file or symbol. Destination labels are proposed module families relative to the named owner, not approved physical paths. Preserve all existing contracts, historical bytes and public interfaces until source discovery, equivalence tests and migration approval. Semantic consumption does not authorize Cargo imports; root remains independent of specialists.

| ID | Owner | Consumers | Potential duplicate | Canonical family | Preservation boundary | Acceptance counterexample |
|---|---|---|---|---|---|---|
| DA-15 | calendar | jurisdiction standards contracts market_data | Date interval predicates | intervals/boundaries | Each specialist owns meaning of effective interval. | Adjacent half-open intervals never overlap. |
| DA-17 | jurisdiction | standards contracts classification | Territorial identity | identity/authority | Adoption and contractual governing law remain distinct evidence. | Historical successor does not overwrite predecessor identity. |
| DA-22 | contracts | financial_instruments economic_events actuarial | Generic rights and obligations | terms/rights | Instrument-specific payoffs remain Financial Instruments. | Amendment preserves prior revision. |
| DA-23 | contracts | financial_instruments economic_events | Agreement revision lineage | amendments/lineage | No lifecycle approval or persistence in Common. | Novation links but does not overwrite original. |
| DA-25 | economic_events | contracts financial_instruments commodities | Occurrence identity and causal links | relationships/causality | Root supplies IDs; Platform Events owns delivery; ledger owns commitments. | Redelivery cannot establish new occurrence or receipt. |
| DA-35 | root | currency units calendar jurisdiction classification standards internationalisation commodities financial_instruments contracts economic_events financial_math statistics actuarial market_data valuation | Canonical encoding and digest | encoding/canonical and cryptography/digest | Specialists own schemas; ledger owns commitment schema and history. | Map order and locale do not change canonical bytes. |
| DA-36 | root | currency units calendar jurisdiction classification standards internationalisation commodities financial_instruments contracts economic_events financial_math statistics actuarial market_data valuation | Identifier and error primitives | primitives/identifiers and foundation/errors | Specialists own semantic validation; IDs never prove authority. | Invalid input cannot become default ID or zero. |

### Disposition gates

Record actual definitions, signatures, callers, historical formats and governing ADRs before classifying an overlap as identical, adapter-required, distinct semantics or unresolved. Only identical semantics may share implementation directly. Adapters must preserve errors and historical representation; distinct semantics remain separate. Unknown cases block removal. Test each counterexample, legacy round trips and consumer equivalence before deprecation. No physical alias or deletion is approved by this register. Six-decimal journal interchange remains unchanged; no internal monetary scale cap or floating-point fallback is introduced.


## Batch 15 — candidate physical inventory, tranche 1

Paths below are relative to `rust/crates/common/`. Root-internal specialist modules are a proposed placement under ADR-003/R1, not approved independent packages. Existing design-only directories remain unchanged. Entries are planning candidates, not observed files or implementation authorization. Earlier semantic contracts and DA dispositions control; conflicting candidates require later alias qualification. No original specialist document may be replaced by this supplement.

| Candidate path | Origin and responsibility seed |
|---|---|
| `src/contracts/amendments/lineage.rs` | CT-06 — Represent amendment, novation and supersession links; domain Contracts owns approval and lifecycle. |
| `src/contracts/amendments/mod.rs` | Module declaration; no independent semantic implementation. |
| `src/contracts/evidence/mod.rs` | Module declaration; no independent semantic implementation. |
| `src/contracts/evidence/validation.rs` | CT-07 — Validate structural completeness and typed references, not enforceability, signatures or authorization. |
| `src/contracts/identity/mod.rs` | Module declaration; no independent semantic implementation. |
| `src/contracts/identity/revisions.rs` | CT-01 — Typed agreement and revision references, parties and roles; Identity owns verified principals. |
| `src/contracts/mod.rs` | Module declaration; no independent semantic implementation. |
| `src/contracts/terms/consideration.rs` | CT-03 — Represent monetary and nonmonetary consideration with Common Money and Units; no recognition decision. |
| `src/contracts/terms/contingencies.rs` | CT-05 — Represent options, guarantees, termination and contingent obligations as typed evidence. |
| `src/contracts/terms/mod.rs` | Module declaration; no independent semantic implementation. |
| `src/contracts/terms/rights.rs` | CT-02 — Represent rights, obligations, conditions and beneficiary references without enforcing legal conclusions. |
| `src/contracts/terms/schedules.rs` | CT-04 — Represent due-date rules and schedule references using Calendar; no scheduler or duplicate cash-flow algorithm. |
| `test_vectors/contracts/vectors.json` | Portable versioned input/output and typed failure vectors for specialist contracts. |
| `tests/contracts/contracts.rs` | Positive, negative and boundary cases for CT-01, CT-02, CT-03, CT-04, CT-05, CT-06, CT-07. |

All source candidates require specific necessity, visibility, prerequisites and counterexamples before approval. Nested test modules must be wired into the root conformance harness; no empty module or duplicate algorithm is authorized.


## Batch 16 — physical inventory corrections and supporting contracts

This register supersedes candidate paths only, not prior semantic obligations. All paths remain relative to rust/crates/common; no physical files are created or deleted.

| Prior candidate | Canonical candidate | Preservation rule |
|---|---|---|

| New candidate | Required content and acceptance boundary |
|---|---|
| `specifications/contracts/TERM-SEMANTICS.md` | Specify rights, obligations, contingencies and immutable revisions; no enforcement engine. |

All new specifications are planned files, not completed standalone specifications. Nested test paths must be explicitly declared by their harness; root conformance and specialist harnesses must not execute the same cases twice. Bench and example candidates require executable assertions and approved dependency configuration.

### Current canonical candidate paths

- `specifications/contracts/TERM-SEMANTICS.md`
- `src/contracts/amendments/lineage.rs`
- `src/contracts/amendments/mod.rs`
- `src/contracts/evidence/mod.rs`
- `src/contracts/evidence/validation.rs`
- `src/contracts/identity/mod.rs`
- `src/contracts/identity/revisions.rs`
- `src/contracts/mod.rs`
- `src/contracts/terms/consideration.rs`
- `src/contracts/terms/contingencies.rs`
- `src/contracts/terms/mod.rs`
- `src/contracts/terms/rights.rs`
- `src/contracts/terms/schedules.rs`
- `test_vectors/contracts/vectors.json`
- `tests/contracts/contracts.rs`


## Batch 23 — individual specialist source contracts

### FC-268 — `src/contracts/amendments/lineage.rs`

- **Responsibility:** Validate amendment lineage
- **Inputs:** Prior revision, successor, effective date, scope
- **Outputs:** Revision graph
- **Invariant:** No destructive rewrite
- **Failure:** Cycle or conflicting successor
- **Semantic prerequisite:** identity/revisions.rs
- **Acceptance:** Backdated amendment preserves earlier knowledge

### FC-269 — `src/contracts/amendments/mod.rs`

- **Responsibility:** Declare and curate contracts/amendments module
- **Inputs:** Qualified child declarations: src/contracts/amendments/lineage.rs
- **Outputs:** Reviewed module namespace
- **Invariant:** No independent algorithms or blanket exports
- **Failure:** Missing or duplicate child declaration
- **Semantic prerequisite:** src/contracts/amendments/lineage.rs
- **Acceptance:** Compile checks resolve each child once and reject private imports

### FC-270 — `src/contracts/evidence/mod.rs`

- **Responsibility:** Declare and curate contracts/evidence module
- **Inputs:** Qualified child declarations: src/contracts/evidence/validation.rs
- **Outputs:** Reviewed module namespace
- **Invariant:** No independent algorithms or blanket exports
- **Failure:** Missing or duplicate child declaration
- **Semantic prerequisite:** src/contracts/evidence/validation.rs
- **Acceptance:** Compile checks resolve each child once and reject private imports

### FC-271 — `src/contracts/evidence/validation.rs`

- **Responsibility:** Validate contract evidence references
- **Inputs:** Revision, source digest, provenance, completeness
- **Outputs:** Evidence status
- **Invariant:** Digest not proof of enforceability
- **Failure:** Missing source or mismatch
- **Semantic prerequisite:** identity/revisions.rs; Common cryptography
- **Acceptance:** Matching digest alone cannot establish consent

### FC-272 — `src/contracts/identity/mod.rs`

- **Responsibility:** Declare and curate contracts/identity module
- **Inputs:** Qualified child declarations: src/contracts/identity/revisions.rs
- **Outputs:** Reviewed module namespace
- **Invariant:** No independent algorithms or blanket exports
- **Failure:** Missing or duplicate child declaration
- **Semantic prerequisite:** src/contracts/identity/revisions.rs
- **Acceptance:** Compile checks resolve each child once and reject private imports

### FC-273 — `src/contracts/identity/revisions.rs`

- **Responsibility:** Identify contract and immutable revisions
- **Inputs:** Namespace, contract ID, revision, dates
- **Outputs:** Qualified revision reference
- **Invariant:** Revision distinct from identity
- **Failure:** Conflicting revision binding
- **Semantic prerequisite:** Common identifiers and versions
- **Acceptance:** Same contract retains multiple revisions

### FC-274 — `src/contracts/mod.rs`

- **Responsibility:** Declare and curate contracts module
- **Inputs:** Qualified child declarations: src/contracts/amendments/mod.rs, src/contracts/evidence/mod.rs, src/contracts/identity/mod.rs, src/contracts/terms/mod.rs
- **Outputs:** Reviewed module namespace
- **Invariant:** No independent algorithms or blanket exports
- **Failure:** Missing or duplicate child declaration
- **Semantic prerequisite:** src/contracts/amendments/mod.rs; src/contracts/evidence/mod.rs; src/contracts/identity/mod.rs; src/contracts/terms/mod.rs
- **Acceptance:** Compile checks resolve each child once and reject private imports

### FC-275 — `src/contracts/terms/consideration.rs`

- **Responsibility:** Describe promised consideration
- **Inputs:** Party reference, amount or quantity, currency or unit
- **Outputs:** Typed consideration term
- **Invariant:** Promise not settlement
- **Failure:** Missing unit or party
- **Semantic prerequisite:** Common Money; Units
- **Acceptance:** Noncash consideration remains noncash

### FC-276 — `src/contracts/terms/contingencies.rs`

- **Responsibility:** Describe conditional terms
- **Inputs:** Predicate reference, triggering evidence, alternative terms
- **Outputs:** Conditional term with unresolved state
- **Invariant:** Unknown condition not false
- **Failure:** Invalid predicate or missing branch
- **Semantic prerequisite:** identity/revisions.rs
- **Acceptance:** Unknown trigger cannot activate payment

### FC-277 — `src/contracts/terms/mod.rs`

- **Responsibility:** Declare and curate contracts/terms module
- **Inputs:** Qualified child declarations: src/contracts/terms/consideration.rs, src/contracts/terms/contingencies.rs, src/contracts/terms/rights.rs, src/contracts/terms/schedules.rs
- **Outputs:** Reviewed module namespace
- **Invariant:** No independent algorithms or blanket exports
- **Failure:** Missing or duplicate child declaration
- **Semantic prerequisite:** src/contracts/terms/consideration.rs; src/contracts/terms/contingencies.rs; src/contracts/terms/rights.rs; src/contracts/terms/schedules.rs
- **Acceptance:** Compile checks resolve each child once and reject private imports

### FC-278 — `src/contracts/terms/rights.rs`

- **Responsibility:** Describe rights and obligations
- **Inputs:** Parties, resource, direction, scope, validity
- **Outputs:** Typed term references
- **Invariant:** No legal enforcement decision
- **Failure:** Missing party or invalid scope
- **Semantic prerequisite:** identity/revisions.rs
- **Acceptance:** Right and obligation retain distinct directions

### FC-279 — `src/contracts/terms/schedules.rs`

- **Responsibility:** Describe contractual schedule
- **Inputs:** Dates, recurrence, calendar edition, term reference
- **Outputs:** Schedule occurrences
- **Invariant:** No posting or automatic settlement
- **Failure:** Invalid recurrence or resource exhaustion
- **Semantic prerequisite:** Calendar; identity/revisions.rs
- **Acceptance:** Holiday adjustment uses pinned calendar


## Batch 26 — Supporting file contracts

### FC-479 — `specifications/contracts/TERM-SEMANTICS.md`

- **Responsibility:** Maintain normative design for TERM-SEMANTICS.md
- **Inputs:** Controlling Common contracts, retained historical requirements and reviewed amendments
- **Outputs:** Versioned specification with ownership and acceptance boundaries
- **Invariant:** No silent loss of earlier requirements; no implementation claim
- **Failure:** Unresolved conflict or missing original evidence blocks replacement
- **Semantic prerequisite:** Common ownership register; applicable FC contracts
- **Acceptance:** Document exists in archive; SHA-256 verified; normative changes traceable; unknown condition does not activate obligation; original revision retained

### FC-480 — `test_vectors/contracts/vectors.json`

- **Responsibility:** Portable independent oracle dataset for contracts
- **Inputs:** Pinned convention edition, exact inputs and independent expected outcomes
- **Outputs:** Versioned JSON cases with stable IDs and typed expected results
- **Invariant:** No float values for numerical quantities; no self-generated oracle
- **Failure:** Unknown edition, missing expected outcome or digest mismatch
- **Semantic prerequisite:** conformance/PORTABLE-CONFORMANCE.md; test_vectors/manifest.json
- **Acceptance:** unknown condition does not activate obligation; original revision retained

### FC-481 — `tests/contracts/contracts.rs`

- **Responsibility:** Execute contracts positive, negative and boundary contracts
- **Inputs:** Pinned vectors and public qualified interfaces
- **Outputs:** Per-case assertions and explicit failure evidence
- **Invariant:** No skipped required case or duplicate registration
- **Failure:** Mismatch, missing case or unsupported required capability
- **Semantic prerequisite:** conformance/PORTABLE-CONFORMANCE.md; tests/specialists.rs
- **Acceptance:** unknown condition does not activate obligation; original revision retained


## Batch 27 — Initial requirement traceability

See `assurance/REQUIREMENT-TRACEABILITY.md` in the Common archive root. Component `contracts` has 15 candidate file contracts in the reverse index. Links are review scopes, not proof of individual requirement satisfaction. Original acceptance and ownership remain controlling.


## Batch 28 — Semantic traceability supplement

Component-qualified identifiers disambiguate earlier local contract IDs from collective ownership IDs. Exact candidate path matches are proposed implementation anchors, not evidence of source equivalence. Original requirements and counterexamples remain controlling.

| Contract | Candidate path | FC | Original responsibility | Acceptance obligation |
|---|---|---|---|---|
| contracts:CT-01 | `src/contracts/identity/revisions.rs` | FC-273 | Typed agreement and revision references, parties and roles; Identity owns verified principals. | A party label cannot prove identity or authority. |
| contracts:CT-02 | `src/contracts/terms/rights.rs` | FC-278 | Represent rights, obligations, conditions and beneficiary references without enforcing legal conclusions. | Unknown condition cannot be treated as satisfied. |
| contracts:CT-03 | `src/contracts/terms/consideration.rs` | FC-275 | Represent monetary and nonmonetary consideration with Common Money and Units; no recognition decision. | Incompatible units cannot be aggregated. |
| contracts:CT-04 | `src/contracts/terms/schedules.rs` | FC-279 | Represent due-date rules and schedule references using Calendar; no scheduler or duplicate cash-flow algorithm. | Missing calendar edition prevents deterministic schedule interpretation. |
| contracts:CT-05 | `src/contracts/terms/contingencies.rs` | FC-276 | Represent options, guarantees, termination and contingent obligations as typed evidence. | Unexercised option cannot imply completed obligation. |
| contracts:CT-06 | `src/contracts/amendments/lineage.rs` | FC-268 | Represent amendment, novation and supersession links; domain Contracts owns approval and lifecycle. | Amendment cannot rewrite prior committed evidence. |
| contracts:CT-07 | `src/contracts/evidence/validation.rs` | FC-271 | Validate structural completeness and typed references, not enforceability, signatures or authorization. | Structurally valid agreement cannot be labelled legally enforceable. |

## Batch 86 — Contracts original closure review

Fresh original design opening reviewed at pinned commit; blob 295e61934bf3f6b7f895f89fda4acac56a06d970. OVL-033 / XO-57 remain open. Common owns pure typed terms and revision evaluation; domain owns lifecycle and persistence. Economic Events supplies occurrence evidence, Accounting recognition, Ledger Core existing evidence binding. Twelve proposed acceptance vectors and migration gates are recorded in common/rust/crates/common/assurance/CONTRACTS-ORIGINAL-CLOSURE-REVIEW.md. No new FC or edges, no executable qualification. Initial specialist reviews 10/16; next Economic Events.
