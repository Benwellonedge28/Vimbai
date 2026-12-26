# Actuarial — collective reconciliation working specification

Status: initial boundary supplement, not replacement of the original specialist design. Original specialist Markdown bytes and exact filename are not available in the retained local archives. Preserve and merge them before replacement approval.

## Ownership

Reusable actuarial primitives and assumption contracts. Insurance and Pensions administration; specialist model allocation pending.

## Ledger integration

| Contract | Component | Master anchors | Invariants | Owner | Ledger responsibility | Boundary and acceptance |
|---|---|---|---|---|---|---|
| XO-55 | Actuarial | OVL-058 | LC-002, LC-019, LC-034 | Proposed reusable actuarial primitives; Insurance and Pensions own administration, specialist models require approved allocation. | Bind model version, assumptions and recognised effects; no mortality or reserve engine. | Missing mortality assumption is not zero; changed assumptions require new recognition evidence. |

## Acceptance counterexample

Missing mortality assumption is not zero.

## Collective controlling requirements

- One Common Money representation; arbitrary-precision decimal, exact integers and rationals as appropriate. No floating-point arithmetic in new Common implementations. Approximation requires explicit precision, error bounds and convergence/failure outcomes. No implicit rounding, missing-to-zero conversion or fixed internal monetary scale.
- Historical, current and future currency identities must remain distinct; preserve denomination, validity and provenance. Six-decimal journal interchange remains a separate existing contract pending formal amendment.
- Safe Rust, deterministic offline operation, explicit resource budgets, no arbitrary business caps, no placeholders. No ledger commitment, domain lifecycle, persistence, scheduling or authorization engine in Common.
- ADR-003 and the retained R1 Common dependency restriction control packaging. Specialist directories are proposed semantic components, not approved independent Cargo packages. Prefer root-internal modules until package allocation and dependency rules are explicitly approved. Semantic prerequisites are not Cargo edges.
- Shared primitive algorithms have one owner; specialist model allocation with Calculations requires approval before moving code. Existing interfaces remain until verified consumer migration. Historical evidence is immutable.
- D4 requires executable evidence, not document coverage. No repository rescan or implementation is authorized by this batch.

## Direct master evidence (verbatim retained findings)

### OVL-018 — Pension measurement

- Priority: P0 (provisional).
- Evidence: calculations/equity_payroll/src/pension.rs; calculations/group_accounting/src/pension.rs: parallel requests; zero actual return treated as missing.
- Proposed reconciliation and destination: Canonical pension accounting measurement; Actuarial models; Pensions facts; Accounting recognition.
- Design rewrite keys: `pensions`, `accounting`, `common/actuarial`, `calculations/equity_payroll`, `calculations/group_accounting`.
- Future implementation acceptance: Distinguish zero from absent; exact amounts; equivalent verified calculations.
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

### Proposed nested module responsibilities

| ID | Module family | Contract | Acceptance counterexample | Master anchors |
|---|---|---|---|---|
| B5-ACTUARIAL-01 | `assumptions/editions/` | Versioned mortality, morbidity, lapse, expense and demographic assumptions with population, period and provenance. | Missing assumption fails; zero is valid only where supported. | OVL-018 |
| B5-ACTUARIAL-02 | `life_tables/validation/` | Age and duration indexed probability tables, explicit interpolation and terminal age policy; no fixed universal age limit. | Reject invalid probabilities and uncovered ages; preserve historical table version. | OVL-018 |
| B5-ACTUARIAL-03 | `survival/transitions/` | Survival and competing decrement primitives with explicit conditional probabilities and transition timing. | Survival nonincreasing; mutually exclusive transition mass conserved. | OVL-018 |
| B5-ACTUARIAL-04 | `cash_flows/contingencies/` | Pure probability-weighted contingent cash flows; Financial Math owns discounting and Statistics owns probability algorithms. | Certain survival reduces to ordinary dated cash flow; no duplicate discount engine. | OVL-018 |
| B5-ACTUARIAL-05 | `annuities/life_contingent/` | Reusable life-contingent annuity and benefit factors with timing and joint-life dependence explicit. | Single-payment case equals discounted survival-weighted benefit; independence never assumed silently. | OVL-018 |
| B5-ACTUARIAL-06 | `models/projection/` | Generic cohort and state projection contracts; Insurance/Pensions own member facts, specialist Calculations own approved measurement models. | Population flow reconciles entrants, exits and survivors; no invented member data. | OVL-018 |
| B5-ACTUARIAL-07 | `experience/assumption_changes/` | Pure observed-versus-expected comparisons and versioned assumption change evidence; Statistics owns estimation. | Actual return zero remains zero, not absent; old results reproducible under old assumptions. | OVL-018 |
| B5-ACTUARIAL-08 | `results/assurance/` | Return model version, assumptions, numerical bounds and limitations; no reserve approval or accounting recognition. | Incomplete assumption set cannot be certified; changed assumptions produce new evidence. | OVL-018 |

Module families are semantic candidates, not approved files or packages. Public interfaces must expose validated inputs and typed outcomes, not mutable internal state. Migration requires consumer inventory, independent equivalence and explicit versioning; legacy floating-point results cannot be authoritative.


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

#### OVL-016 — Insurance and Pensions

- Common interfaces: actuarial, contracts, common.
- Proposed obligation: Provide versioned contingent assumptions and entitlement references.
- External ownership and acceptance: Insurance/Pensions own entitlement state; test same reference does not duplicate entitlement.
- Original master acceptance: Explicit pension insurance integration without duplicate entitlement records.


Remaining indirect findings: 200. Original specialist designs still unavailable; replacement approval blocked. All acceptance tests are proposed, not executed.


## Collective reconciliation batch 8 — Indirect master findings, tranche 2

80 of 240 indirect findings cumulatively assessed; 40 in this tranche. These are proposed consumer contracts, not source verification or new direct rewrite destinations. Original master evidence and acceptance remain controlling pending approval. No repository rescan or ledger amendment.

### Finding-specific dispositions

No additional component-specific obligation identified in this tranche; existing ownership and controls remain in force.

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
| CO-01 | root | currency units financial_math statistics actuarial valuation | Decimal representation and checked arithmetic | All consume the same decimal/integer/rational primitives; no local decimal wrapper with independent rounding. | Compare exact 0.1 + 0.2 across consumers; reject implicit float conversion. |
| CO-05 | root | units currency financial_math statistics actuarial valuation | Generic numerical approximation | One numerical algorithm family with precision and error evidence; specialist conventions remain local. | Nonterminating division without precision policy fails. |
| CO-06 | calendar | jurisdiction standards contracts financial_math actuarial market_data | Civil dates, intervals and day-count | Other components supply effective dates and convention references, not duplicate date engines. | Leap-day and adjacent half-open intervals preserve exact day counts. |
| CO-12 | contracts | financial_instruments economic_events actuarial | Generic contractual rights, obligations and revisions | Instrument-specific terms extend shared references; domain Contracts owns lifecycle. | Amendment retains original revision and evidence. |
| CO-13 | financial_instruments | contracts market_data valuation actuarial | Instrument-specific terms and identity | Contract primitives reused; no holdings, SPPI decision or pricing engine. | Two instruments with same label but distinct terms remain distinct. |
| CO-15 | financial_math | actuarial valuation | Financial discounting, compounding and solvers | Generic numerical algorithms delegated to root; specialist model decisions remain outside Common. | Multiple IRR roots returned explicitly, not arbitrary first root. |
| CO-16 | statistics | actuarial valuation financial_math | Probability, estimation and uncertainty | Financial conventions remain in Financial Math; model-specific assumptions remain with their owner. | Missing observations cannot become zero; invalid probability rejected. |
| CO-17 | actuarial | valuation financial_instruments | Life-contingent mathematical semantics | Use Statistics for probabilities and Financial Math for discounting; no insurance administration. | Survival probabilities and contingent cash flows reproduce under pinned assumptions. |
| CO-19 | valuation | market_data financial_math statistics actuarial | Reusable valuation methods and result evidence | Consume observations and math; Accounting selects recognition policy; no authoritative posting. | Same pinned inputs and method reproduce result and error evidence. |
| CO-20 | root | currency units calendar jurisdiction classification standards internationalisation commodities financial_instruments contracts economic_events financial_math statistics actuarial market_data valuation | Canonical encoding, digest, identifiers and typed errors | Specialists define semantic payloads; root owns generic encoding and digest primitives; ledger owns commitment schema. | Locale change or map insertion order cannot alter canonical bytes; digest alone proves no authorization. |

### Qualification

For each applicable contract, locate existing definitions and consumers before implementation; compare semantics and historical encodings; select one implementation; retain compatibility adapters only when necessary; test the counterexample and consumer equivalence before removing duplicates. Unresolved package placement, original specialist clauses and actual source ownership remain blockers. Six-decimal journal interchange remains unchanged pending formal amendment. No ledger-core, Accounting, Database, Runtime or domain authority is transferred.


## Batch 14 — Semantic duplication and alias disposition register

Each DA entry identifies a potential overlapping responsibility, not a verified existing file or symbol. Destination labels are proposed module families relative to the named owner, not approved physical paths. Preserve all existing contracts, historical bytes and public interfaces until source discovery, equivalence tests and migration approval. Semantic consumption does not authorize Cargo imports; root remains independent of specialists.

| ID | Owner | Consumers | Potential duplicate | Canonical family | Preservation boundary | Acceptance counterexample |
|---|---|---|---|---|---|---|
| DA-02 | root | units statistics actuarial | Decimal wrappers | numeric/decimal | Preserve scale-sensitive encodings separately from numeric equality. | Compare 1.00 and 1 numerically without rewriting historical bytes. |
| DA-06 | root | financial_math statistics actuarial valuation | Generic root solvers | numeric/approximation | Financial root selection and statistical estimation remain specialist policy. | Nonconvergence returns typed failure and bounds. |
| DA-07 | root | financial_math statistics actuarial valuation | Transcendental algorithms | numeric/approximation | No float fallback; retain precision and algorithm edition. | Check logarithm domain failure and bounded exp approximation. |
| DA-14 | calendar | financial_math actuarial | Day-count algorithms | day_count/conventions | Financial Math supplies convention selection, not calendar implementation. | Compare leap-year Actual/Actual and 30/360 fixtures. |
| DA-22 | contracts | financial_instruments economic_events actuarial | Generic rights and obligations | terms/rights | Instrument-specific payoffs remain Financial Instruments. | Amendment preserves prior revision. |
| DA-24 | financial_instruments | market_data valuation actuarial | Instrument terms and payoff descriptors | terms/cash_flows | Valuation evaluates payoff; Accounting classifies; no competing instrument identity. | Same ticker with distinct terms remains distinct. |
| DA-26 | financial_math | actuarial valuation | Discounting and compounding | time_value/discounting | Actuarial adds contingencies; Valuation selects method. | Same curve and convention yield same discount factor. |
| DA-28 | financial_math | actuarial valuation | Cash-flow present value | cash_flows/present_value | Cash-flow facts remain with source owner. | Irregular dated flows preserve date basis. |
| DA-29 | statistics | actuarial valuation | Probability distributions | distributions | Actuarial owns life-contingent interpretation. | Reject invalid probability and preserve tail error bound. |
| DA-30 | statistics | valuation actuarial | Sampling and simulation primitives | sampling/reproducibility | Specialists own model and scenario assumptions. | Pinned seed and algorithm reproduce sample sequence. |
| DA-32 | actuarial | valuation financial_instruments | Survival and mortality models | survival/transitions | Insurance and Pensions own business assumptions and decisions. | Survival remains monotone under valid single-decrement assumptions. |
| DA-34 | valuation | financial_math statistics actuarial market_data | Measurement methodology and result evidence | methods/registry | No duplicate math or market registry; Accounting chooses recognition. | Pinned method and inputs reproduce estimate and uncertainty. |
| DA-35 | root | currency units calendar jurisdiction classification standards internationalisation commodities financial_instruments contracts economic_events financial_math statistics actuarial market_data valuation | Canonical encoding and digest | encoding/canonical and cryptography/digest | Specialists own schemas; ledger owns commitment schema and history. | Map order and locale do not change canonical bytes. |
| DA-36 | root | currency units calendar jurisdiction classification standards internationalisation commodities financial_instruments contracts economic_events financial_math statistics actuarial market_data valuation | Identifier and error primitives | primitives/identifiers and foundation/errors | Specialists own semantic validation; IDs never prove authority. | Invalid input cannot become default ID or zero. |

### Disposition gates

Record actual definitions, signatures, callers, historical formats and governing ADRs before classifying an overlap as identical, adapter-required, distinct semantics or unresolved. Only identical semantics may share implementation directly. Adapters must preserve errors and historical representation; distinct semantics remain separate. Unknown cases block removal. Test each counterexample, legacy round trips and consumer equivalence before deprecation. No physical alias or deletion is approved by this register. Six-decimal journal interchange remains unchanged; no internal monetary scale cap or floating-point fallback is introduced.


## Batch 15 — candidate physical inventory, tranche 1

Paths below are relative to `rust/crates/common/`. Root-internal specialist modules are a proposed placement under ADR-003/R1, not approved independent packages. Existing design-only directories remain unchanged. Entries are planning candidates, not observed files or implementation authorization. Earlier semantic contracts and DA dispositions control; conflicting candidates require later alias qualification. No original specialist document may be replaced by this supplement.

| Candidate path | Origin and responsibility seed |
|---|---|
| `src/actuarial/annuities/life_contingent.rs` | B5-ACTUARIAL-05 — Reusable life-contingent annuity and benefit factors with timing and joint-life dependence explicit. |
| `src/actuarial/annuities/mod.rs` | Module declaration; no independent semantic implementation. |
| `src/actuarial/assumptions/editions.rs` | B5-ACTUARIAL-01 — Versioned mortality, morbidity, lapse, expense and demographic assumptions with population, period and provenance. |
| `src/actuarial/assumptions/mod.rs` | Module declaration; no independent semantic implementation. |
| `src/actuarial/cash_flows/contingencies.rs` | B5-ACTUARIAL-04 — Pure probability-weighted contingent cash flows; Financial Math owns discounting and Statistics owns probability algorithms. |
| `src/actuarial/cash_flows/mod.rs` | Module declaration; no independent semantic implementation. |
| `src/actuarial/experience/assumption_changes.rs` | B5-ACTUARIAL-07 — Pure observed-versus-expected comparisons and versioned assumption change evidence; Statistics owns estimation. |
| `src/actuarial/experience/mod.rs` | Module declaration; no independent semantic implementation. |
| `src/actuarial/life_tables/mod.rs` | Module declaration; no independent semantic implementation. |
| `src/actuarial/life_tables/validation.rs` | B5-ACTUARIAL-02 — Age and duration indexed probability tables, explicit interpolation and terminal age policy; no fixed universal age limit. |
| `src/actuarial/mod.rs` | Module declaration; no independent semantic implementation. |
| `src/actuarial/models/mod.rs` | Module declaration; no independent semantic implementation. |
| `src/actuarial/models/projection.rs` | B5-ACTUARIAL-06 — Generic cohort and state projection contracts; Insurance/Pensions own member facts, specialist Calculations own approved measurement models. |
| `src/actuarial/results/assurance.rs` | B5-ACTUARIAL-08 — Return model version, assumptions, numerical bounds and limitations; no reserve approval or accounting recognition. |
| `src/actuarial/results/mod.rs` | Module declaration; no independent semantic implementation. |
| `src/actuarial/survival/mod.rs` | Module declaration; no independent semantic implementation. |
| `src/actuarial/survival/transitions.rs` | B5-ACTUARIAL-03 — Survival and competing decrement primitives with explicit conditional probabilities and transition timing. |
| `test_vectors/actuarial/vectors.json` | Portable versioned input/output and typed failure vectors for specialist contracts. |
| `tests/actuarial/contracts.rs` | Positive, negative and boundary cases for B5-ACTUARIAL-01, B5-ACTUARIAL-02, B5-ACTUARIAL-03, B5-ACTUARIAL-04, B5-ACTUARIAL-05, B5-ACTUARIAL-06, B5-ACTUARIAL-07, B5-ACTUARIAL-08. |

All source candidates require specific necessity, visibility, prerequisites and counterexamples before approval. Nested test modules must be wired into the root conformance harness; no empty module or duplicate algorithm is authorized.


## Batch 16 — physical inventory corrections and supporting contracts

This register supersedes candidate paths only, not prior semantic obligations. All paths remain relative to rust/crates/common; no physical files are created or deleted.

| Prior candidate | Canonical candidate | Preservation rule |
|---|---|---|

| New candidate | Required content and acceptance boundary |
|---|---|
| `specifications/actuarial/LIFE-CONTINGENT-MODELS.md` | Specify survival transitions, mortality assumptions and contingent cash flows; reject invalid probabilities. |

All new specifications are planned files, not completed standalone specifications. Nested test paths must be explicitly declared by their harness; root conformance and specialist harnesses must not execute the same cases twice. Bench and example candidates require executable assertions and approved dependency configuration.

### Current canonical candidate paths

- `specifications/actuarial/LIFE-CONTINGENT-MODELS.md`
- `src/actuarial/annuities/life_contingent.rs`
- `src/actuarial/annuities/mod.rs`
- `src/actuarial/assumptions/editions.rs`
- `src/actuarial/assumptions/mod.rs`
- `src/actuarial/cash_flows/contingencies.rs`
- `src/actuarial/cash_flows/mod.rs`
- `src/actuarial/experience/assumption_changes.rs`
- `src/actuarial/experience/mod.rs`
- `src/actuarial/life_tables/mod.rs`
- `src/actuarial/life_tables/validation.rs`
- `src/actuarial/mod.rs`
- `src/actuarial/models/mod.rs`
- `src/actuarial/models/projection.rs`
- `src/actuarial/results/assurance.rs`
- `src/actuarial/results/mod.rs`
- `src/actuarial/survival/mod.rs`
- `src/actuarial/survival/transitions.rs`
- `test_vectors/actuarial/vectors.json`
- `tests/actuarial/contracts.rs`


## Batch 24 — individual specialist source contracts

### FC-346 — `src/actuarial/annuities/life_contingent.rs`

- **Responsibility:** Calculate life-contingent annuity value
- **Inputs:** Payment schedule, survival probabilities, discount factors
- **Outputs:** Exact or bounded expected present value
- **Invariant:** Payment timing explicit
- **Failure:** Missing mortality or discount evidence
- **Semantic prerequisite:** survival/transitions.rs; Financial Mathematics
- **Acceptance:** Certain survival reduces to ordinary annuity

### FC-347 — `src/actuarial/annuities/mod.rs`

- **Responsibility:** Declare and curate actuarial/annuities module
- **Inputs:** Qualified child declarations: src/actuarial/annuities/life_contingent.rs
- **Outputs:** Reviewed module namespace
- **Invariant:** No independent algorithms or blanket exports
- **Failure:** Missing or duplicate child declaration
- **Semantic prerequisite:** src/actuarial/annuities/life_contingent.rs
- **Acceptance:** Compile checks resolve each child once and reject private imports

### FC-348 — `src/actuarial/assumptions/editions.rs`

- **Responsibility:** Bind immutable actuarial assumption sets
- **Inputs:** Table editions, improvement model, effective and recorded dates
- **Outputs:** Qualified assumption snapshot
- **Invariant:** No retrospective overwrite
- **Failure:** Missing edition or contradictory validity
- **Semantic prerequisite:** Common versions; Calendar
- **Acceptance:** Revised mortality retains earlier valuation basis

### FC-349 — `src/actuarial/assumptions/mod.rs`

- **Responsibility:** Declare and curate actuarial/assumptions module
- **Inputs:** Qualified child declarations: src/actuarial/assumptions/editions.rs
- **Outputs:** Reviewed module namespace
- **Invariant:** No independent algorithms or blanket exports
- **Failure:** Missing or duplicate child declaration
- **Semantic prerequisite:** src/actuarial/assumptions/editions.rs
- **Acceptance:** Compile checks resolve each child once and reject private imports

### FC-350 — `src/actuarial/cash_flows/contingencies.rs`

- **Responsibility:** Evaluate contingent expected cash flows
- **Inputs:** Benefit terms, transition probabilities, timing
- **Outputs:** Expected cash-flow candidates
- **Invariant:** Expectation not actual payment
- **Failure:** Unknown trigger or incompatible currency
- **Semantic prerequisite:** survival/transitions.rs; Contracts; Common Money
- **Acceptance:** Zero event probability gives zero expected benefit

### FC-351 — `src/actuarial/cash_flows/mod.rs`

- **Responsibility:** Declare and curate actuarial/cash_flows module
- **Inputs:** Qualified child declarations: src/actuarial/cash_flows/contingencies.rs
- **Outputs:** Reviewed module namespace
- **Invariant:** No independent algorithms or blanket exports
- **Failure:** Missing or duplicate child declaration
- **Semantic prerequisite:** src/actuarial/cash_flows/contingencies.rs
- **Acceptance:** Compile checks resolve each child once and reject private imports

### FC-352 — `src/actuarial/experience/assumption_changes.rs`

- **Responsibility:** Compare experience and assumption revisions
- **Inputs:** Observed exposures, events, old and new assumptions
- **Outputs:** Experience diagnostics and attribution
- **Invariant:** No automatic assumption adoption
- **Failure:** Missing exposure or incomparable basis
- **Semantic prerequisite:** Statistics; assumptions/editions.rs
- **Acceptance:** Zero exposure yields undefined rate not zero

### FC-353 — `src/actuarial/experience/mod.rs`

- **Responsibility:** Declare and curate actuarial/experience module
- **Inputs:** Qualified child declarations: src/actuarial/experience/assumption_changes.rs
- **Outputs:** Reviewed module namespace
- **Invariant:** No independent algorithms or blanket exports
- **Failure:** Missing or duplicate child declaration
- **Semantic prerequisite:** src/actuarial/experience/assumption_changes.rs
- **Acceptance:** Compile checks resolve each child once and reject private imports

### FC-354 — `src/actuarial/life_tables/mod.rs`

- **Responsibility:** Declare and curate actuarial/life_tables module
- **Inputs:** Qualified child declarations: src/actuarial/life_tables/validation.rs
- **Outputs:** Reviewed module namespace
- **Invariant:** No independent algorithms or blanket exports
- **Failure:** Missing or duplicate child declaration
- **Semantic prerequisite:** src/actuarial/life_tables/validation.rs
- **Acceptance:** Compile checks resolve each child once and reject private imports

### FC-355 — `src/actuarial/life_tables/validation.rs`

- **Responsibility:** Validate mortality and survival tables
- **Inputs:** Age basis, qx, lx, table edition
- **Outputs:** Qualified life table
- **Invariant:** Probabilities bounded and survival nonincreasing
- **Failure:** Inconsistent table or missing required age
- **Semantic prerequisite:** Statistics weights; assumptions/editions.rs
- **Acceptance:** qx greater than one rejected

### FC-356 — `src/actuarial/mod.rs`

- **Responsibility:** Declare and curate actuarial module
- **Inputs:** Qualified child declarations: src/actuarial/annuities/mod.rs, src/actuarial/assumptions/mod.rs, src/actuarial/cash_flows/mod.rs, src/actuarial/experience/mod.rs, src/actuarial/life_tables/mod.rs, src/actuarial/models/mod.rs, src/actuarial/results/mod.rs, src/actuarial/survival/mod.rs
- **Outputs:** Reviewed module namespace
- **Invariant:** No independent algorithms or blanket exports
- **Failure:** Missing or duplicate child declaration
- **Semantic prerequisite:** src/actuarial/annuities/mod.rs; src/actuarial/assumptions/mod.rs; src/actuarial/cash_flows/mod.rs; src/actuarial/experience/mod.rs; src/actuarial/life_tables/mod.rs; src/actuarial/models/mod.rs; src/actuarial/results/mod.rs; src/actuarial/survival/mod.rs
- **Acceptance:** Compile checks resolve each child once and reject private imports

### FC-357 — `src/actuarial/models/mod.rs`

- **Responsibility:** Declare and curate actuarial/models module
- **Inputs:** Qualified child declarations: src/actuarial/models/projection.rs
- **Outputs:** Reviewed module namespace
- **Invariant:** No independent algorithms or blanket exports
- **Failure:** Missing or duplicate child declaration
- **Semantic prerequisite:** src/actuarial/models/projection.rs
- **Acceptance:** Compile checks resolve each child once and reject private imports

### FC-358 — `src/actuarial/models/projection.rs`

- **Responsibility:** Project multi-state actuarial model
- **Inputs:** Initial state, transition assumptions, horizon, scenario
- **Outputs:** State probabilities and expected flows
- **Invariant:** Probability mass conserved
- **Failure:** Invalid transition or resource exhaustion
- **Semantic prerequisite:** survival/transitions.rs; cash_flows/contingencies.rs
- **Acceptance:** Absorbing death state cannot return to alive

### FC-359 — `src/actuarial/results/assurance.rs`

- **Responsibility:** Bind actuarial results to reproducibility evidence
- **Inputs:** Model edition, assumptions, inputs, numerical bounds
- **Outputs:** Qualified result evidence
- **Invariant:** No regulatory certification claim
- **Failure:** Missing provenance or unresolved precision
- **Semantic prerequisite:** assumptions/editions.rs; models/projection.rs
- **Acceptance:** Changed assumption edition changes result evidence

### FC-360 — `src/actuarial/results/mod.rs`

- **Responsibility:** Declare and curate actuarial/results module
- **Inputs:** Qualified child declarations: src/actuarial/results/assurance.rs
- **Outputs:** Reviewed module namespace
- **Invariant:** No independent algorithms or blanket exports
- **Failure:** Missing or duplicate child declaration
- **Semantic prerequisite:** src/actuarial/results/assurance.rs
- **Acceptance:** Compile checks resolve each child once and reject private imports

### FC-361 — `src/actuarial/survival/mod.rs`

- **Responsibility:** Declare and curate actuarial/survival module
- **Inputs:** Qualified child declarations: src/actuarial/survival/transitions.rs
- **Outputs:** Reviewed module namespace
- **Invariant:** No independent algorithms or blanket exports
- **Failure:** Missing or duplicate child declaration
- **Semantic prerequisite:** src/actuarial/survival/transitions.rs
- **Acceptance:** Compile checks resolve each child once and reject private imports

### FC-362 — `src/actuarial/survival/transitions.rs`

- **Responsibility:** Compute survival and state transitions
- **Inputs:** Qualified table, interval, transition convention
- **Outputs:** Survival or transition probabilities
- **Invariant:** No negative mass or implicit interpolation
- **Failure:** Unsupported age or invalid transition
- **Semantic prerequisite:** life_tables/validation.rs; Calendar
- **Acceptance:** Survival over two periods equals product of conditional survivals


## Batch 26 — Supporting file contracts

### FC-473 — `specifications/actuarial/LIFE-CONTINGENT-MODELS.md`

- **Responsibility:** Maintain normative design for LIFE-CONTINGENT-MODELS.md
- **Inputs:** Controlling Common contracts, retained historical requirements and reviewed amendments
- **Outputs:** Versioned specification with Assumption evidence; Survival and multi-state projection; Expected benefits and annuities; Qualification and assurance
- **Invariant:** No silent loss of earlier requirements; no implementation claim
- **Failure:** Unresolved conflict or missing original evidence blocks replacement
- **Semantic prerequisite:** Common ownership register; applicable FC contracts
- **Acceptance:** Document exists in archive; SHA-256 verified; normative changes traceable; certain survival reduces to ordinary annuity; invalid probability rejects

### FC-474 — `test_vectors/actuarial/vectors.json`

- **Responsibility:** Portable independent oracle dataset for actuarial
- **Inputs:** Pinned convention edition, exact inputs and independent expected outcomes
- **Outputs:** Versioned JSON cases with stable IDs and typed expected results
- **Invariant:** No float values for numerical quantities; no self-generated oracle
- **Failure:** Unknown edition, missing expected outcome or digest mismatch
- **Semantic prerequisite:** conformance/PORTABLE-CONFORMANCE.md; test_vectors/manifest.json
- **Acceptance:** certain survival reduces to ordinary annuity; invalid probability rejects

### FC-475 — `tests/actuarial/contracts.rs`

- **Responsibility:** Execute actuarial positive, negative and boundary contracts
- **Inputs:** Pinned vectors and public qualified interfaces
- **Outputs:** Per-case assertions and explicit failure evidence
- **Invariant:** No skipped required case or duplicate registration
- **Failure:** Mismatch, missing case or unsupported required capability
- **Semantic prerequisite:** conformance/PORTABLE-CONFORMANCE.md; tests/specialists.rs
- **Acceptance:** certain survival reduces to ordinary annuity; invalid probability rejects


## Batch 27 — Initial requirement traceability

See `assurance/REQUIREMENT-TRACEABILITY.md` in the Common archive root. Component `actuarial` has 20 candidate file contracts in the reverse index. Links are review scopes, not proof of individual requirement satisfaction. Original acceptance and ownership remain controlling.


## Batch 92 — Actuarial
Fresh original design opening reviewed at pinned commit a8b5ac33941a5a008718c45c6771f0d78de503d3. See `common/rust/crates/common/assurance/ACTUARIAL-ORIGINAL-CLOSURE-REVIEW.md` for ownership, numerical failure semantics, migration and AQ-01–12 proposed acceptance vectors. 16 of 16 initial specialist reviews completed; no D4 promotion, new FCs or dependency edges. Individual prerequisite qualification and executable tests pending.
