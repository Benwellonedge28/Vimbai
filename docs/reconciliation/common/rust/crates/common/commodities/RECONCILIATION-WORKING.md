# Commodities — collective reconciliation working specification

Status: initial boundary supplement, not replacement of the original specialist design. Original specialist Markdown bytes and exact filename are not available in the retained local archives. Preserve and merge them before replacement approval.

## Ownership

Commodity identity, grades and reference specifications. Catalogue commercial products and Inventory holdings.

## Ledger integration

| Contract | Component | Master anchors | Invariants | Owner | Ledger responsibility | Boundary and acceptance |
|---|---|---|---|---|---|---|
| XO-47 | Commodities | OVL-055 | LC-010, LC-016, LC-034 | Own commodity reference identity and grade; Catalogue owns commercial product. | Bind commodity and quantity references where financial policy requires them. | Same product label with different commodity grade cannot silently replace committed evidence. |

## Acceptance counterexample

Different grades sharing a label remain distinct.

## Collective controlling requirements

- One Common Money representation; arbitrary-precision decimal, exact integers and rationals as appropriate. No floating-point arithmetic in new Common implementations. Approximation requires explicit precision, error bounds and convergence/failure outcomes. No implicit rounding, missing-to-zero conversion or fixed internal monetary scale.
- Historical, current and future currency identities must remain distinct; preserve denomination, validity and provenance. Six-decimal journal interchange remains a separate existing contract pending formal amendment.
- Safe Rust, deterministic offline operation, explicit resource budgets, no arbitrary business caps, no placeholders. No ledger commitment, domain lifecycle, persistence, scheduling or authorization engine in Common.
- ADR-003 and the retained R1 Common dependency restriction control packaging. Specialist directories are proposed semantic components, not approved independent Cargo packages. Prefer root-internal modules until package allocation and dependency rules are explicitly approved. Semantic prerequisites are not Cargo edges.
- Shared primitive algorithms have one owner; specialist model allocation with Calculations requires approval before moving code. Existing interfaces remain until verified consumer migration. Historical evidence is immutable.
- D4 requires executable evidence, not document coverage. No repository rescan or implementation is authorized by this batch.

## Direct master evidence (verbatim retained findings)

### OVL-055 — Commodities and units

- Priority: P2 (provisional).
- Evidence: Common and Catalogue design scope.
- Proposed reconciliation and destination: Commodities reference identity; Units quantities; Catalogue commercial products.
- Design rewrite keys: `common/commodities`, `common/units`, `catalogue`, `inventory`, `costing`.
- Future implementation acceptance: Precise quantities and linked product identities.
- Status: design pending; implementation deferred.


### OVL-107 — Reference Data semantics

- Priority: P2 (provisional).
- Evidence: platform/reference-data/REFERENCE-DATA-DESIGN.md introduction.
- Proposed reconciliation and destination: Reference Data dataset acquisition/version/distribution; Common semantic authorities.
- Design rewrite keys: `platform/reference-data`, `common/currency`, `common/units`, `common/commodities`, `common/jurisdiction`, `common/calendar`, `common/standards`, `common/classification`, `common/market_data`, `common/internationalisation`.
- Future implementation acceptance: Preserve appropriate design separation; no competing semantic registry.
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

## Batch 4 — detailed commodities contracts

Ledger boundary: XO-47. Proposed semantic module families relative to this component; not physical source approval.

### CO-01 — `identity/registry/`

**Responsibility:** Stable commodity identity independent of product labels; edition and namespace distinguish aliases from identity.

**Acceptance counterexample:** Same label with different grade or origin must not merge.

**Implementation constraint:** Pure deterministic validation over supplied versioned evidence; typed failure on missing required evidence, explicit resource budgets, no persistence or domain orchestration. Preserve historical representations and test valid, invalid and unavailable-evidence cases.

### CO-02 — `grades/specifications/`

**Responsibility:** Versioned grade attributes, tolerances and measurement methods; Units owns dimensional quantities.

**Acceptance counterexample:** Reject incompatible units and unknown mandatory grade attributes.

**Implementation constraint:** Pure deterministic validation over supplied versioned evidence; typed failure on missing required evidence, explicit resource budgets, no persistence or domain orchestration. Preserve historical representations and test valid, invalid and unavailable-evidence cases.

### CO-03 — `quality/evidence/`

**Responsibility:** Represent assay, purity, moisture and sampling evidence with provenance and uncertainty; no certification decision.

**Acceptance counterexample:** Missing assay cannot imply pure material.

**Implementation constraint:** Pure deterministic validation over supplied versioned evidence; typed failure on missing required evidence, explicit resource budgets, no persistence or domain orchestration. Preserve historical representations and test valid, invalid and unavailable-evidence cases.

### CO-04 — `quantity/basis/`

**Responsibility:** Declare gross, net, dry or payable quantity basis; conversion requires explicit evidence and exact arithmetic.

**Acceptance counterexample:** Wet-to-dry conversion without moisture evidence fails.

**Implementation constraint:** Pure deterministic validation over supplied versioned evidence; typed failure on missing required evidence, explicit resource budgets, no persistence or domain orchestration. Preserve historical representations and test valid, invalid and unavailable-evidence cases.

### CO-05 — `delivery/reference/`

**Responsibility:** Describe delivery location, condition and specification references; Logistics owns execution.

**Acceptance counterexample:** Different delivery basis cannot silently substitute in price comparison.

**Implementation constraint:** Pure deterministic validation over supplied versioned evidence; typed failure on missing required evidence, explicit resource budgets, no persistence or domain orchestration. Preserve historical representations and test valid, invalid and unavailable-evidence cases.

### CO-06 — `pricing/reference/`

**Responsibility:** Bind commodity edition, quote unit, currency and delivery basis to Market Data observation references; no price engine.

**Acceptance counterexample:** Price per tonne cannot be treated as price per kilogram.

**Implementation constraint:** Pure deterministic validation over supplied versioned evidence; typed failure on missing required evidence, explicit resource budgets, no persistence or domain orchestration. Preserve historical representations and test valid, invalid and unavailable-evidence cases.

### CO-07 — `history/mapping/`

**Responsibility:** Version aliases, supersession and equivalence mappings without rewriting historical identity.

**Acceptance counterexample:** Retired grade remains resolvable at its original edition.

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

No additional component-specific obligation identified in this tranche; existing ownership and controls remain in force.

Remaining indirect findings: 200. Original specialist designs still unavailable; replacement approval blocked. All acceptance tests are proposed, not executed.


## Collective reconciliation batch 8 — Indirect master findings, tranche 2

80 of 240 indirect findings cumulatively assessed; 40 in this tranche. These are proposed consumer contracts, not source verification or new direct rewrite destinations. Original master evidence and acceptance remain controlling pending approval. No repository rescan or ledger amendment.

### Finding-specific dispositions

#### OVL-046 — Trade boundaries

- Common interfaces: jurisdiction, commodities, contracts.
- Proposed obligation: Supply origin jurisdiction, commodity identity and agreement references.
- External ownership and acceptance: Trade owns customs; test origin differs from dispatch jurisdiction without creating orders.
- Original master acceptance: No duplicate order or shipment authority.


Remaining indirect findings: 160. Original specialist designs still unavailable; replacement approval blocked. All acceptance tests are proposed, not executed.


## Collective reconciliation batch 9 — Indirect master findings, tranche 3

120 of 240 indirect findings cumulatively assessed; 40 in this tranche. These are proposed consumer contracts, not source verification or new direct rewrite destinations. Original master evidence and acceptance remain controlling pending approval. No repository rescan or ledger amendment.

### Finding-specific dispositions

No additional component-specific obligation identified in this tranche; existing ownership and controls remain in force.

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
| CO-04 | units | commodities financial_instruments valuation | Dimensional algebra and conversion | Commodity quality supplies context; Units owns conversion mathematics; no currency conversion via generic unit factor. | Reject addition of mass and volume without explicit contextual conversion. |
| CO-08 | classification | commodities financial_instruments economic_events standards | Generic scheme and mapping semantics | Specialists own their vocabulary and evidence, not independent crosswalk engines. | Broader mapping cannot be treated as exact equivalence. |
| CO-11 | commodities | units market_data valuation | Commodity identity and quality specifications | Units owns conversions; Market Data owns observed prices; inventory owns holdings. | Grade mismatch prevents treating two quotes as interchangeable. |
| CO-14 | economic_events | contracts financial_instruments commodities | Economic occurrence semantics | No delivery queue, recognition decision or commitment receipt; reference effects only. | Duplicate delivery cannot create a second authoritative occurrence by itself. |
| CO-18 | market_data | currency valuation financial_instruments commodities | Observed quotes and market provenance | Currency owns identity; Banking approves rates; Valuation computes estimates. | Missing rate cannot become one; conflicting quotes retain provenance. |
| CO-20 | root | currency units calendar jurisdiction classification standards internationalisation commodities financial_instruments contracts economic_events financial_math statistics actuarial market_data valuation | Canonical encoding, digest, identifiers and typed errors | Specialists define semantic payloads; root owns generic encoding and digest primitives; ledger owns commitment schema. | Locale change or map insertion order cannot alter canonical bytes; digest alone proves no authorization. |

### Qualification

For each applicable contract, locate existing definitions and consumers before implementation; compare semantics and historical encodings; select one implementation; retain compatibility adapters only when necessary; test the counterexample and consumer equivalence before removing duplicates. Unresolved package placement, original specialist clauses and actual source ownership remain blockers. Six-decimal journal interchange remains unchanged pending formal amendment. No ledger-core, Accounting, Database, Runtime or domain authority is transferred.


## Batch 14 — Semantic duplication and alias disposition register

Each DA entry identifies a potential overlapping responsibility, not a verified existing file or symbol. Destination labels are proposed module families relative to the named owner, not approved physical paths. Preserve all existing contracts, historical bytes and public interfaces until source discovery, equivalence tests and migration approval. Semantic consumption does not authorize Cargo imports; root remains independent of specialists.

| ID | Owner | Consumers | Potential duplicate | Canonical family | Preservation boundary | Acceptance counterexample |
|---|---|---|---|---|---|---|
| DA-12 | units | commodities valuation | Unit conversion tables | conversion/linear | Contextual density and quality evidence remain separate. | Reject mass-to-volume without contextual evidence. |
| DA-13 | units | commodities financial_instruments | Dimensional algebra | dimensions/algebra | Instrument contract multiplier remains instrument term. | Reject incompatible dimensions even with equal numeric value. |
| DA-18 | classification | commodities financial_instruments economic_events | Generic crosswalk logic | mappings/crosswalk | Specialists own vocabulary; mapping is not business classification decision. | Partial mapping cannot become exact. |
| DA-21 | commodities | market_data valuation units | Commodity grade definitions | grades/specifications | Market observations retain grade reference; Units handles conversion. | Different purity grades cannot be substituted silently. |
| DA-25 | economic_events | contracts financial_instruments commodities | Occurrence identity and causal links | relationships/causality | Root supplies IDs; Platform Events owns delivery; ledger owns commitments. | Redelivery cannot establish new occurrence or receipt. |
| DA-33 | market_data | currency valuation financial_instruments commodities | Market quote provenance | observations/identity | Currency owns identity; Banking approves rates; no inferred price. | Conflicting quotes retain both sources. |
| DA-35 | root | currency units calendar jurisdiction classification standards internationalisation commodities financial_instruments contracts economic_events financial_math statistics actuarial market_data valuation | Canonical encoding and digest | encoding/canonical and cryptography/digest | Specialists own schemas; ledger owns commitment schema and history. | Map order and locale do not change canonical bytes. |
| DA-36 | root | currency units calendar jurisdiction classification standards internationalisation commodities financial_instruments contracts economic_events financial_math statistics actuarial market_data valuation | Identifier and error primitives | primitives/identifiers and foundation/errors | Specialists own semantic validation; IDs never prove authority. | Invalid input cannot become default ID or zero. |

### Disposition gates

Record actual definitions, signatures, callers, historical formats and governing ADRs before classifying an overlap as identical, adapter-required, distinct semantics or unresolved. Only identical semantics may share implementation directly. Adapters must preserve errors and historical representation; distinct semantics remain separate. Unknown cases block removal. Test each counterexample, legacy round trips and consumer equivalence before deprecation. No physical alias or deletion is approved by this register. Six-decimal journal interchange remains unchanged; no internal monetary scale cap or floating-point fallback is introduced.


## Batch 15 — candidate physical inventory, tranche 1

Paths below are relative to `rust/crates/common/`. Root-internal specialist modules are a proposed placement under ADR-003/R1, not approved independent packages. Existing design-only directories remain unchanged. Entries are planning candidates, not observed files or implementation authorization. Earlier semantic contracts and DA dispositions control; conflicting candidates require later alias qualification. No original specialist document may be replaced by this supplement.

| Candidate path | Origin and responsibility seed |
|---|---|
| `src/commodities/delivery/mod.rs` | Module declaration; no independent semantic implementation. |
| `src/commodities/delivery/reference.rs` | CO-05 — Describe delivery location, condition and specification references; Logistics owns execution. |
| `src/commodities/grades/mod.rs` | Module declaration; no independent semantic implementation. |
| `src/commodities/grades/specifications.rs` | CO-02 — Versioned grade attributes, tolerances and measurement methods; Units owns dimensional quantities. |
| `src/commodities/history/mapping.rs` | CO-07 — Version aliases, supersession and equivalence mappings without rewriting historical identity. |
| `src/commodities/history/mod.rs` | Module declaration; no independent semantic implementation. |
| `src/commodities/identity/mod.rs` | Module declaration; no independent semantic implementation. |
| `src/commodities/identity/registry.rs` | CO-01 — Stable commodity identity independent of product labels; edition and namespace distinguish aliases from identity. |
| `src/commodities/mod.rs` | Module declaration; no independent semantic implementation. |
| `src/commodities/pricing/mod.rs` | Module declaration; no independent semantic implementation. |
| `src/commodities/pricing/reference.rs` | CO-06 — Bind commodity edition, quote unit, currency and delivery basis to Market Data observation references; no price engine. |
| `src/commodities/quality/evidence.rs` | CO-03 — Represent assay, purity, moisture and sampling evidence with provenance and uncertainty; no certification decision. |
| `src/commodities/quality/mod.rs` | Module declaration; no independent semantic implementation. |
| `src/commodities/quantity/basis.rs` | CO-04 — Declare gross, net, dry or payable quantity basis; conversion requires explicit evidence and exact arithmetic. |
| `src/commodities/quantity/mod.rs` | Module declaration; no independent semantic implementation. |
| `test_vectors/commodities/vectors.json` | Portable versioned input/output and typed failure vectors for specialist contracts. |
| `tests/commodities/contracts.rs` | Positive, negative and boundary cases for CO-01, CO-02, CO-03, CO-04, CO-05, CO-06, CO-07. |

All source candidates require specific necessity, visibility, prerequisites and counterexamples before approval. Nested test modules must be wired into the root conformance harness; no empty module or duplicate algorithm is authorized.


## Batch 16 — physical inventory corrections and supporting contracts

This register supersedes candidate paths only, not prior semantic obligations. All paths remain relative to rust/crates/common; no physical files are created or deleted.

| Prior candidate | Canonical candidate | Preservation rule |
|---|---|---|

| New candidate | Required content and acceptance boundary |
|---|---|
| `specifications/commodities/REFERENCE-SEMANTICS.md` | Specify grade, delivery and quantity basis; reject incomparable grades without evidence. |

All new specifications are planned files, not completed standalone specifications. Nested test paths must be explicitly declared by their harness; root conformance and specialist harnesses must not execute the same cases twice. Bench and example candidates require executable assertions and approved dependency configuration.

### Current canonical candidate paths

- `specifications/commodities/REFERENCE-SEMANTICS.md`
- `src/commodities/delivery/mod.rs`
- `src/commodities/delivery/reference.rs`
- `src/commodities/grades/mod.rs`
- `src/commodities/grades/specifications.rs`
- `src/commodities/history/mapping.rs`
- `src/commodities/history/mod.rs`
- `src/commodities/identity/mod.rs`
- `src/commodities/identity/registry.rs`
- `src/commodities/mod.rs`
- `src/commodities/pricing/mod.rs`
- `src/commodities/pricing/reference.rs`
- `src/commodities/quality/evidence.rs`
- `src/commodities/quality/mod.rs`
- `src/commodities/quantity/basis.rs`
- `src/commodities/quantity/mod.rs`
- `test_vectors/commodities/vectors.json`
- `tests/commodities/contracts.rs`


## Batch 23 — individual specialist source contracts

### FC-253 — `src/commodities/delivery/mod.rs`

- **Responsibility:** Declare and curate commodities/delivery module
- **Inputs:** Qualified child declarations: src/commodities/delivery/reference.rs
- **Outputs:** Reviewed module namespace
- **Invariant:** No independent algorithms or blanket exports
- **Failure:** Missing or duplicate child declaration
- **Semantic prerequisite:** src/commodities/delivery/reference.rs
- **Acceptance:** Compile checks resolve each child once and reject private imports

### FC-254 — `src/commodities/delivery/reference.rs`

- **Responsibility:** Describe delivery basis
- **Inputs:** Location, period, delivery convention edition
- **Outputs:** Qualified delivery reference
- **Invariant:** No assertion of delivery completion
- **Failure:** Missing location or invalid interval
- **Semantic prerequisite:** Common identifiers and temporal
- **Acceptance:** Different delivery locations remain distinct

### FC-255 — `src/commodities/grades/mod.rs`

- **Responsibility:** Declare and curate commodities/grades module
- **Inputs:** Qualified child declarations: src/commodities/grades/specifications.rs
- **Outputs:** Reviewed module namespace
- **Invariant:** No independent algorithms or blanket exports
- **Failure:** Missing or duplicate child declaration
- **Semantic prerequisite:** src/commodities/grades/specifications.rs
- **Acceptance:** Compile checks resolve each child once and reject private imports

### FC-256 — `src/commodities/grades/specifications.rs`

- **Responsibility:** Define versioned grade requirements
- **Inputs:** Commodity ID, grade edition, measurable predicates
- **Outputs:** Grade specification
- **Invariant:** No inferred grade from price
- **Failure:** Invalid predicate or unit
- **Semantic prerequisite:** identity/registry.rs; Units
- **Acceptance:** Changed grade thresholds retain old edition

### FC-257 — `src/commodities/history/mapping.rs`

- **Responsibility:** Resolve historical commodity aliases
- **Inputs:** Code, namespace, date, edition
- **Outputs:** Identity candidates
- **Invariant:** No silent alias selection
- **Failure:** Ambiguous or absent mapping
- **Semantic prerequisite:** identity/registry.rs
- **Acceptance:** Reused code resolves only with evidence

### FC-258 — `src/commodities/history/mod.rs`

- **Responsibility:** Declare and curate commodities/history module
- **Inputs:** Qualified child declarations: src/commodities/history/mapping.rs
- **Outputs:** Reviewed module namespace
- **Invariant:** No independent algorithms or blanket exports
- **Failure:** Missing or duplicate child declaration
- **Semantic prerequisite:** src/commodities/history/mapping.rs
- **Acceptance:** Compile checks resolve each child once and reject private imports

### FC-259 — `src/commodities/identity/mod.rs`

- **Responsibility:** Declare and curate commodities/identity module
- **Inputs:** Qualified child declarations: src/commodities/identity/registry.rs
- **Outputs:** Reviewed module namespace
- **Invariant:** No independent algorithms or blanket exports
- **Failure:** Missing or duplicate child declaration
- **Semantic prerequisite:** src/commodities/identity/registry.rs
- **Acceptance:** Compile checks resolve each child once and reject private imports

### FC-260 — `src/commodities/identity/registry.rs`

- **Responsibility:** Validate commodity identities
- **Inputs:** Issuer, commodity ID, edition, provenance
- **Outputs:** Immutable registry
- **Invariant:** Names not identity
- **Failure:** Conflicting definition
- **Semantic prerequisite:** Common identifiers
- **Acceptance:** Same name different grades not merged

### FC-261 — `src/commodities/mod.rs`

- **Responsibility:** Declare and curate commodities module
- **Inputs:** Qualified child declarations: src/commodities/delivery/mod.rs, src/commodities/grades/mod.rs, src/commodities/history/mod.rs, src/commodities/identity/mod.rs, src/commodities/pricing/mod.rs, src/commodities/quality/mod.rs, src/commodities/quantity/mod.rs
- **Outputs:** Reviewed module namespace
- **Invariant:** No independent algorithms or blanket exports
- **Failure:** Missing or duplicate child declaration
- **Semantic prerequisite:** src/commodities/delivery/mod.rs; src/commodities/grades/mod.rs; src/commodities/history/mod.rs; src/commodities/identity/mod.rs; src/commodities/pricing/mod.rs; src/commodities/quality/mod.rs; src/commodities/quantity/mod.rs
- **Acceptance:** Compile checks resolve each child once and reject private imports

### FC-262 — `src/commodities/pricing/mod.rs`

- **Responsibility:** Declare and curate commodities/pricing module
- **Inputs:** Qualified child declarations: src/commodities/pricing/reference.rs
- **Outputs:** Reviewed module namespace
- **Invariant:** No independent algorithms or blanket exports
- **Failure:** Missing or duplicate child declaration
- **Semantic prerequisite:** src/commodities/pricing/reference.rs
- **Acceptance:** Compile checks resolve each child once and reject private imports

### FC-263 — `src/commodities/pricing/reference.rs`

- **Responsibility:** Describe quotation basis
- **Inputs:** Commodity grade, delivery, currency, quantity unit
- **Outputs:** Qualified quote reference
- **Invariant:** No market observation fabrication
- **Failure:** Missing basis or incompatible unit
- **Semantic prerequisite:** grades/specifications.rs; delivery/reference.rs; quantity/basis.rs
- **Acceptance:** Price per tonne not price per kilogram

### FC-264 — `src/commodities/quality/evidence.rs`

- **Responsibility:** Bind measured quality to grade
- **Inputs:** Measurement, method, uncertainty, grade edition
- **Outputs:** Evidence with predicate outcomes
- **Invariant:** Unknown measurement not pass
- **Failure:** Incompatible units or missing evidence
- **Semantic prerequisite:** grades/specifications.rs; Units
- **Acceptance:** Missing moisture measurement remains unresolved

### FC-265 — `src/commodities/quality/mod.rs`

- **Responsibility:** Declare and curate commodities/quality module
- **Inputs:** Qualified child declarations: src/commodities/quality/evidence.rs
- **Outputs:** Reviewed module namespace
- **Invariant:** No independent algorithms or blanket exports
- **Failure:** Missing or duplicate child declaration
- **Semantic prerequisite:** src/commodities/quality/evidence.rs
- **Acceptance:** Compile checks resolve each child once and reject private imports

### FC-266 — `src/commodities/quantity/basis.rs`

- **Responsibility:** Represent gross net and dry quantity basis
- **Inputs:** Quantity, unit, basis, contextual evidence
- **Outputs:** Qualified quantity
- **Invariant:** No implicit moisture or density assumption
- **Failure:** Missing conversion evidence
- **Semantic prerequisite:** Units; Common numeric
- **Acceptance:** Wet mass cannot silently become dry mass

### FC-267 — `src/commodities/quantity/mod.rs`

- **Responsibility:** Declare and curate commodities/quantity module
- **Inputs:** Qualified child declarations: src/commodities/quantity/basis.rs
- **Outputs:** Reviewed module namespace
- **Invariant:** No independent algorithms or blanket exports
- **Failure:** Missing or duplicate child declaration
- **Semantic prerequisite:** src/commodities/quantity/basis.rs
- **Acceptance:** Compile checks resolve each child once and reject private imports


## Batch 26 — Supporting file contracts

### FC-449 — `specifications/commodities/REFERENCE-SEMANTICS.md`

- **Responsibility:** Maintain normative design for REFERENCE-SEMANTICS.md
- **Inputs:** Controlling Common contracts, retained historical requirements and reviewed amendments
- **Outputs:** Versioned specification with ownership and acceptance boundaries
- **Invariant:** No silent loss of earlier requirements; no implementation claim
- **Failure:** Unresolved conflict or missing original evidence blocks replacement
- **Semantic prerequisite:** Common ownership register; applicable FC contracts
- **Acceptance:** Document exists in archive; SHA-256 verified; normative changes traceable; wet-to-dry conversion without moisture evidence rejects

### FC-450 — `test_vectors/commodities/vectors.json`

- **Responsibility:** Portable independent oracle dataset for commodities
- **Inputs:** Pinned convention edition, exact inputs and independent expected outcomes
- **Outputs:** Versioned JSON cases with stable IDs and typed expected results
- **Invariant:** No float values for numerical quantities; no self-generated oracle
- **Failure:** Unknown edition, missing expected outcome or digest mismatch
- **Semantic prerequisite:** conformance/PORTABLE-CONFORMANCE.md; test_vectors/manifest.json
- **Acceptance:** wet-to-dry conversion without moisture evidence rejects

### FC-451 — `tests/commodities/contracts.rs`

- **Responsibility:** Execute commodities positive, negative and boundary contracts
- **Inputs:** Pinned vectors and public qualified interfaces
- **Outputs:** Per-case assertions and explicit failure evidence
- **Invariant:** No skipped required case or duplicate registration
- **Failure:** Mismatch, missing case or unsupported required capability
- **Semantic prerequisite:** conformance/PORTABLE-CONFORMANCE.md; tests/specialists.rs
- **Acceptance:** wet-to-dry conversion without moisture evidence rejects


## Batch 27 — Initial requirement traceability

See `assurance/REQUIREMENT-TRACEABILITY.md` in the Common archive root. Component `commodities` has 18 candidate file contracts in the reverse index. Links are review scopes, not proof of individual requirement satisfaction. Original acceptance and ownership remain controlling.


## Batch 28 — Semantic traceability supplement

Component-qualified identifiers disambiguate earlier local contract IDs from collective ownership IDs. Exact candidate path matches are proposed implementation anchors, not evidence of source equivalence. Original requirements and counterexamples remain controlling.

| Contract | Candidate path | FC | Original responsibility | Acceptance obligation |
|---|---|---|---|---|
| commodities:CO-01 | `src/commodities/identity/registry.rs` | FC-260 | Stable commodity identity independent of product labels; edition and namespace distinguish aliases from identity. | Same label with different grade or origin must not merge. |
| commodities:CO-02 | `src/commodities/grades/specifications.rs` | FC-256 | Versioned grade attributes, tolerances and measurement methods; Units owns dimensional quantities. | Reject incompatible units and unknown mandatory grade attributes. |
| commodities:CO-03 | `src/commodities/quality/evidence.rs` | FC-264 | Represent assay, purity, moisture and sampling evidence with provenance and uncertainty; no certification decision. | Missing assay cannot imply pure material. |
| commodities:CO-04 | `src/commodities/quantity/basis.rs` | FC-266 | Declare gross, net, dry or payable quantity basis; conversion requires explicit evidence and exact arithmetic. | Wet-to-dry conversion without moisture evidence fails. |
| commodities:CO-05 | `src/commodities/delivery/reference.rs` | FC-254 | Describe delivery location, condition and specification references; Logistics owns execution. | Different delivery basis cannot silently substitute in price comparison. |
| commodities:CO-06 | `src/commodities/pricing/reference.rs` | FC-263 | Bind commodity edition, quote unit, currency and delivery basis to Market Data observation references; no price engine. | Price per tonne cannot be treated as price per kilogram. |
| commodities:CO-07 | `src/commodities/history/mapping.rs` | FC-257 | Version aliases, supersession and equivalence mappings without rewriting historical identity. | Retired grade remains resolvable at its original edition. |

## Batch 83 — Commodities closure review

OVL-055 and OVL-107 reassessed; XO-47 retained. Commodity grade, quantity basis, quote basis and historical evidence are distinct from operational inventory and ledger commitment. See `assurance/COMMODITIES-ORIGINAL-CLOSURE-REVIEW.md` under Common for source evidence, acceptance vectors and unresolved gates. Initial specialist review 7/16; no formal closure or new dependencies.

## Batch 114 — Commodities and contextual measurement interface closure

Fresh evidence: `rust/crates/common/commodities/COMMODITIES-DESIGN.md`, blob `bac9922ef3e7a2ba951c4ace305a9728e8c6d32f`, pinned commit `a8b5ac33941a5a008718c45c6771f0d78de503d3`, opening 16,000 characters. Original design reports historical inventory Purchase/Sale f64 quantities and prices without independent commodity, grade or unit fields, at historical commit `f54657152668fa897240979147a642a45b78ade8`. No fresh inventory implementation inspection. Preserve inventory ownership and use typed references.

| ID | Registered path | Proposed acceptance contract |
|---|---|---|
| FC-253 | `src/commodities/delivery/mod.rs` | Expose delivery reference types only; no logistics execution. |
| FC-254 | `src/commodities/delivery/reference.rs` | Bind location, delivery window, specification and terms revision; distinguish location from jurisdiction. |
| FC-255 | `src/commodities/grades/mod.rs` | Expose grade and specification references without fixed grade enumeration. |
| FC-256 | `src/commodities/grades/specifications.rs` | Validate typed property constraints, measurement basis and inclusive/exclusive boundaries; missing required property is unknown. |
| FC-257 | `src/commodities/history/mapping.rs` | Map historical specifications directionally with evidence; never infer equivalence from labels. |
| FC-258 | `src/commodities/history/mod.rs` | Expose immutable revision and mapping contracts. |
| FC-259 | `src/commodities/identity/mod.rs` | Expose namespaced commodity identity independent of grade, lot and instrument. |
| FC-260 | `src/commodities/identity/registry.rs` | Validate registry identity collisions and immutable revisions; no storage ownership. |
| FC-261 | `src/commodities/mod.rs` | Facade exposes reference semantics, not holdings, prices or valuation. |
| FC-262 | `src/commodities/pricing/mod.rs` | Expose quotation compatibility contracts, not market acquisition. |
| FC-263 | `src/commodities/pricing/reference.rs` | Bind quote reference to grade, delivery basis, currency and denominator unit; reject incompatible references. |
| FC-264 | `src/commodities/quality/evidence.rs` | Bind assay evidence to lot, sample, method, uncertainty and recorded cutoff; distinguish missing from failed quality. |
| FC-265 | `src/commodities/quality/mod.rs` | Expose quality evidence and assessment types; no laboratory execution. |
| FC-266 | `src/commodities/quantity/basis.rs` | Define wet/dry and purity bases with typed contextual evidence; delegate arithmetic to Units/numerical foundation. |
| FC-267 | `src/commodities/quantity/mod.rs` | Expose quantity basis contracts without duplicating Units conversions. |

### Contextual measurement contract

Commodity identity is distinct from lot identity, grade, specification revision, quantity, quote and valuation. For wet-basis moisture fraction w in [0,1], dry mass = wet mass × (1-w). Inverse requires w < 1; dry-basis moisture is a different ratio and must not be substituted. Purity requires a specified denominator and assay method. For 1000 kg wet at 12% wet-basis moisture, dry mass is 880 kg; at 10% target moisture, equivalent wet mass is 880/0.9 kg assuming unchanged dry matter. This is a measurement equivalence, not an inventory movement or commercial settlement. No assumed density, moisture, purity or grade. Preserve uncertainty, sample representativeness, time and source; uncertain grade boundary returns indeterminate. Quote compatibility requires commodity/specification, unit, currency, delivery basis, location and time; conversion requires qualified evidence. Classification owns generic taxonomy; Units owns quantity arithmetic; Market Data owns observations; Valuation owns measurement models; Inventory owns holdings; Accounting owns recognition; Ledger Core commits records. No new dependency edges.

### Verification and pending acceptance

Executed 2,020 exact Fraction reference cases: 101 nonnegative integer wet masses (0–100), 20 moisture fractions (0–95% in steps of 5%). Each verifies conservation and inverse recovery. All passed; not Rust tests, assay validation or commercial equivalence verification. Pending acceptance: reject invalid fractions, inverse at 100%, missing basis, incompatible dimensions, conflicting grades, uncertain boundary, stale assay, missing historical specification, unsupported quote basis, unauthorized update, resource exhaustion. Preserve all 187 incomplete prerequisite statuses. FC-449–451 remain registered specification/vector/test anchors, not executed production tests.
