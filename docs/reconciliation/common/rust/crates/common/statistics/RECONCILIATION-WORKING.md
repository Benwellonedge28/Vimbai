# Statistics — collective reconciliation working specification

Status: initial boundary supplement, not replacement of the original specialist design. Original specialist Markdown bytes and exact filename are not available in the retained local archives. Preserve and merge them before replacement approval.

## Ownership

Reusable probability and statistical primitives. Risk models and specialist calculations.

## Ledger integration

| Contract | Component | Master anchors | Invariants | Owner | Ledger responsibility | Boundary and acceptance |
|---|---|---|---|---|---|---|
| XO-58 | Statistics | OVL-050, OVL-150 | LC-002, LC-019, LC-044 | Own reusable probability and statistical primitives; Risk owns evidenced models. | Bind model output and approximation evidence; no competing statistical implementation. | Invalid scenario weights or missing probability cannot be silently accepted as verified recognition. |

## Acceptance counterexample

Invalid weights and missing observations cannot be silently accepted.

## Collective controlling requirements

- One Common Money representation; arbitrary-precision decimal, exact integers and rationals as appropriate. No floating-point arithmetic in new Common implementations. Approximation requires explicit precision, error bounds and convergence/failure outcomes. No implicit rounding, missing-to-zero conversion or fixed internal monetary scale.
- Historical, current and future currency identities must remain distinct; preserve denomination, validity and provenance. Six-decimal journal interchange remains a separate existing contract pending formal amendment.
- Safe Rust, deterministic offline operation, explicit resource budgets, no arbitrary business caps, no placeholders. No ledger commitment, domain lifecycle, persistence, scheduling or authorization engine in Common.
- ADR-003 and the retained R1 Common dependency restriction control packaging. Specialist directories are proposed semantic components, not approved independent Cargo packages. Prefer root-internal modules until package allocation and dependency rules are explicitly approved. Semantic prerequisites are not Cargo edges.
- Shared primitive algorithms have one owner; specialist model allocation with Calculations requires approval before moving code. Existing interfaces remain until verified consumer migration. Historical evidence is immutable.
- D4 requires executable evidence, not document coverage. No repository rescan or implementation is authorized by this batch.

## Direct master evidence (verbatim retained findings)

### OVL-029 — Forecasting

- Priority: P1 (provisional).
- Evidence: Analytics, Finance and Budgeting design scopes.
- Proposed reconciliation and destination: Statistics models; Budgeting plans; Analytics interpretation; Finance decisions; Treasury cash forecast; Risk stress.
- Design rewrite keys: `analytics`, `finance`, `budgeting`, `treasury`, `risk`, `common/statistics`.
- Future implementation acceptance: One model implementation per methodology; distinct scenario ownership.
- Status: design pending; implementation deferred.


### OVL-038 — Benchmark percentile

- Priority: P1 (provisional).
- Evidence: domains/analytics/src/benchmarking.rs: percentile can exceed 100.
- Proposed reconciliation and destination: Statistics canonical percentile; Analytics interpretation.
- Design rewrite keys: `analytics`, `common/statistics`.
- Future implementation acceptance: Bounded valid percentiles and documented ranking semantics.
- Status: design pending; implementation deferred.


### OVL-050 — Option valuation

- Priority: P1 (provisional).
- Evidence: Treasury FX and Market Risk options: overlapping Black–Scholes; full comparison pending.
- Proposed reconciliation and destination: Valuation pricing; Statistics probability; Market Data observations; Risk exposure.
- Design rewrite keys: `common/valuation`, `common/statistics`, `common/market_data`, `treasury`, `risk`, `calculations/treasury_fx`, `calculations/market_risk`.
- Future implementation acceptance: Canonical pricing and Greeks with verified formulas and units.
- Status: design pending; implementation deferred.


### OVL-051 — Normal distribution

- Priority: P2 (provisional).
- Evidence: common/src/normal.rs already shared.
- Proposed reconciliation and destination: Statistics owns reusable probability primitives; Valuation pricing consumes.
- Design rewrite keys: `common/statistics`, `common/valuation`, `calculations/market_risk`.
- Future implementation acceptance: Preserve intentional reuse; no second production normal CDF.
- Status: design pending; implementation deferred.


### OVL-062 — Tax risk

- Priority: P1 (provisional).
- Evidence: tax/src/risk.rs; tax_reporting/src/risk.rs: parallel exposure scoring.
- Proposed reconciliation and destination: Taxation exposure; Risk assessment; Statistics probability; Reporting presentation.
- Design rewrite keys: `taxation`, `risk`, `reporting`, `common/statistics`, `calculations/tax`, `calculations/tax_reporting`.
- Future implementation acceptance: One exposure assessment; explicit mitigation and jurisdiction.
- Status: design pending; implementation deferred.


### OVL-067 — Forecast model

- Priority: P1 (provisional).
- Evidence: Budgeting forecasting.rs: fixed alpha, horizon and confidence assumptions.
- Proposed reconciliation and destination: Statistics model and diagnostics; Budgeting scenarios.
- Design rewrite keys: `budgeting`, `common/statistics`.
- Future implementation acceptance: Explicit model parameters and uncertainty; reproducible forecast.
- Status: design pending; implementation deferred.


### OVL-068 — Cash forecast

- Priority: P0 (provisional).
- Evidence: Treasury cash_forecast.rs: ignored monthly/annual recurrence and incomplete runway.
- Proposed reconciliation and destination: Treasury forecast; Calendar recurrence; Financial Math/Statistics.
- Design rewrite keys: `treasury`, `common/calendar`, `common/financial_math`, `common/statistics`.
- Future implementation acceptance: All supported recurrences included; runway reflects net cash flows.
- Status: design pending; implementation deferred.


### OVL-077 — Credit risk and impairment

- Priority: P1 (provisional).
- Evidence: market_risk/src/credit.rs; Receivables doubtful debt; Accounting impairment; full overlap unverified.
- Proposed reconciliation and destination: Risk PD/LGD/EAD; Accounting IFRS 9 measurement; Receivables exposures.
- Design rewrite keys: `risk`, `receivables`, `accounting`, `calculations/market_risk`, `common/statistics`.
- Future implementation acceptance: Versioned scenarios and horizons; distinguish risk from recognised impairment.
- Status: design pending; implementation deferred.


### OVL-150 — Expected credit loss measurement

- Priority: P0 (provisional).
- Evidence: calculations/ifrs/src/instruments.rs opening documents fixed lifetime PD multipliers and maximum across stage figures; extends OVL-041 and OVL-077.
- Proposed reconciliation and destination: Risk owns evidenced credit models; Accounting owns applicable impairment methodology and stage determination; IFRS calculation consumes versioned scenarios, exposure and discount inputs.
- Design rewrite keys: `risk`, `receivables`, `accounting`, `common/statistics`, `common/financial_math`, `calculations/ifrs`.
- Future implementation acceptance: Validate probability bounds, stage-specific horizons, discounted cash shortfalls and scenario weights; distinguish missing from zero; no arbitrary multipliers or maximum across incompatible stages.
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
| B5-STATISTICS-01 | `probability/weights/` | Exact rational or decimal probability weights; distinguish probability from frequency and missing values. | Reject negative weights or sum unequal to one unless explicit normalisation is requested and recorded. | OVL-050,150 |
| B5-STATISTICS-02 | `descriptive/moments/` | Exact weighted sums and rational moments where possible; explicit sample versus population variance. | Constant sample variance zero; insufficient degrees of freedom is failure, not zero. | OVL-038 |
| B5-STATISTICS-03 | `ranking/quantiles/` | Versioned rank, tie and quantile conventions with exact ordering and explicit interpolation. | Percentiles bounded 0–100; permutation invariant under declared tie policy. | OVL-038 |
| B5-STATISTICS-04 | `distributions/continuous/` | Normal and other reusable distribution primitives with decimal certified approximations, explicit tails and support. | CDF monotone, bounded and symmetric for normal; tail error included. | OVL-050,051 |
| B5-STATISTICS-05 | `distributions/discrete/` | Exact finite probability mass and rational combinatorics; bounded tail truncation for infinite support. | Mass sums to one or remaining tail bound is reported. | OVL-150 |
| B5-STATISTICS-06 | `estimation/regression/` | Pure estimation with missing-data policy, rank deficiency detection, units and uncertainty; no business forecast decisions. | Singular design matrix returns diagnostic; no arbitrary coefficient default. | OVL-029,067 |
| B5-STATISTICS-07 | `forecasting/time_series/` | Reusable versioned methods with ordered observations, horizon, seasonality and training cutoff; no future-data leakage. | Holdout evaluation excludes future observations; gaps handled by explicit policy. | OVL-029,067,068 |
| B5-STATISTICS-08 | `sampling/reproducibility/` | Explicit seed, algorithm version and deterministic stream partitioning; no implicit entropy; distinguish simulation from proof. | Same seed and indexed stream produce identical samples across supported platforms. | OVL-077,150 |
| B5-STATISTICS-09 | `uncertainty/intervals/` | Distinguish numerical error, sampling uncertainty and model uncertainty; preserve confidence method and assumptions. | No confidence interval presented as guaranteed numerical enclosure. | OVL-062,077 |
| B5-STATISTICS-10 | `aggregation/scenarios/` | Pure expected value and scenario aggregation; Risk owns scenarios and impairment models. | Zero outcome retained; missing scenario rejected; exact weighted sum conserved. | OVL-150 |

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

#### OVL-019 — Compliance risk register

- Common interfaces: statistics, common.
- Proposed obligation: Supply explicit scoring inputs and versioned numerical methodology only.
- External ownership and acceptance: Risk owns register and scoring policy; test missing input is not zero risk.
- Original master acceptance: One risk register and versioned scoring policy.

#### OVL-041 — Doubtful debts

- Common interfaces: statistics, classification, common.
- Proposed obligation: Provide versioned grade references and explicit estimation assumptions.
- External ownership and acceptance: Receivables/Risk/Accounting own allowance policy; test unknown grade is not zero allowance.
- Original master acceptance: Versioned assumptions, explicit grade transitions and reconciled allowance.


Remaining indirect findings: 200. Original specialist designs still unavailable; replacement approval blocked. All acceptance tests are proposed, not executed.


## Collective reconciliation batch 8 — Indirect master findings, tranche 2

80 of 240 indirect findings cumulatively assessed; 40 in this tranche. These are proposed consumer contracts, not source verification or new direct rewrite destinations. Original master evidence and acceptance remain controlling pending approval. No repository rescan or ledger amendment.

### Finding-specific dispositions

#### OVL-045 — Multimodal and Intelligence

- Common interfaces: common, statistics.
- Proposed obligation: Represent extraction provenance and uncertainty separately from observed facts.
- External ownership and acceptance: Multimodal and Intelligence own recognition; reject fabricated confidence and unverified extracted amounts.
- Original master acceptance: Actual recognition and provenance; no fabricated confidence.

#### OVL-047 — Trade finance

- Common interfaces: financial_instruments, contracts, statistics.
- Proposed obligation: Supply versioned instrument terms and risk inputs.
- External ownership and acceptance: Finance and Risk own decisions; test instrument status cannot prove settlement.
- Original master acceptance: Versioned terms and risk methodology; no status-only settlement.

#### OVL-084 — Misplaced ledger analytics

- Common interfaces: common, statistics.
- Proposed obligation: Supply exact arithmetic and statistical primitives only.
- External ownership and acceptance: Analytics owns metrics; test analytical output cannot substitute for ledger validation.
- Original master acceptance: No defective analytical validator used for commitment; correct metrics.

#### OVL-104 — Placeholder OCR

- Common interfaces: common, statistics.
- Proposed obligation: Supply typed parse failures and uncertainty representation.
- External ownership and acceptance: Multimodal owns recognition; test missing confidence cannot default to certainty.
- Original master acceptance: Actual recognition evidence and content validation; no fabricated text or confidence.


Remaining indirect findings: 160. Original specialist designs still unavailable; replacement approval blocked. All acceptance tests are proposed, not executed.


## Collective reconciliation batch 9 — Indirect master findings, tranche 3

120 of 240 indirect findings cumulatively assessed; 40 in this tranche. These are proposed consumer contracts, not source verification or new direct rewrite destinations. Original master evidence and acceptance remain controlling pending approval. No repository rescan or ledger amendment.

### Finding-specific dispositions

#### OVL-152 — Provision recognition evidence

- Common interfaces: contracts, economic_events, financial_math, statistics, common.
- Proposed obligation: Provide obligation references, dated facts, discounting and uncertainty inputs.
- External ownership and acceptance: Accounting owns provision recognition; missing probability or obligation evidence remains indeterminate.
- Original master acceptance: Require present obligation from past event, probable outflow and reliable estimate; missing evidence is indeterminate; distinguish contingencies, discounting and uncertain income tax treatment; exact amounts.


Remaining indirect findings: 120. Original specialist designs still unavailable; replacement approval blocked. All acceptance tests are proposed, not executed.


## Collective reconciliation batch 10 — Indirect master findings, tranche 4

160 of 240 indirect findings cumulatively assessed; 40 in this tranche. These are proposed consumer contracts, not source verification or new direct rewrite destinations. Original master evidence and acceptance remain controlling pending approval. No repository rescan or ledger amendment.

### Finding-specific dispositions

#### OVL-194 — Prohibited industry profiles and measure threshold nudges

- Common interfaces: common, statistics.
- Proposed obligation: Provide descriptive mathematics without industry thresholds or nudges.
- External ownership and acceptance: Books owns measures; operational alerts remain separate from financial advice.
- Original master acceptance: No industry-selected measure dashboard or financial measure threshold notification; operational alerts separately justified.

#### OVL-203 — Book-owned measure definitions and source vocabulary

- Common interfaces: common, statistics, calendar.
- Proposed obligation: Provide exact ratios, aggregation and explicit intervals.
- External ownership and acceptance: Books owns measure definitions; undefined denominator must not become zero.
- Original master acceptance: Editable measures use canonical sources, explicit windows and visible errors; no hidden hardcoded industry branch or silent zero.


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
| CO-16 | statistics | actuarial valuation financial_math | Probability, estimation and uncertainty | Financial conventions remain in Financial Math; model-specific assumptions remain with their owner. | Missing observations cannot become zero; invalid probability rejected. |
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
| DA-08 | root | statistics financial_math valuation | Generic exact sums | accumulation | Statistics owns estimators, not competing exact sum. | Permutation preserves exact sum. |
| DA-29 | statistics | actuarial valuation | Probability distributions | distributions | Actuarial owns life-contingent interpretation. | Reject invalid probability and preserve tail error bound. |
| DA-30 | statistics | valuation actuarial | Sampling and simulation primitives | sampling/reproducibility | Specialists own model and scenario assumptions. | Pinned seed and algorithm reproduce sample sequence. |
| DA-31 | statistics | valuation financial_math | Statistical uncertainty | uncertainty/intervals | Numerical error remains root; valuation model uncertainty remains valuation. | Confidence interval cannot be presented as rounding error. |
| DA-34 | valuation | financial_math statistics actuarial market_data | Measurement methodology and result evidence | methods/registry | No duplicate math or market registry; Accounting chooses recognition. | Pinned method and inputs reproduce estimate and uncertainty. |
| DA-35 | root | currency units calendar jurisdiction classification standards internationalisation commodities financial_instruments contracts economic_events financial_math statistics actuarial market_data valuation | Canonical encoding and digest | encoding/canonical and cryptography/digest | Specialists own schemas; ledger owns commitment schema and history. | Map order and locale do not change canonical bytes. |
| DA-36 | root | currency units calendar jurisdiction classification standards internationalisation commodities financial_instruments contracts economic_events financial_math statistics actuarial market_data valuation | Identifier and error primitives | primitives/identifiers and foundation/errors | Specialists own semantic validation; IDs never prove authority. | Invalid input cannot become default ID or zero. |

### Disposition gates

Record actual definitions, signatures, callers, historical formats and governing ADRs before classifying an overlap as identical, adapter-required, distinct semantics or unresolved. Only identical semantics may share implementation directly. Adapters must preserve errors and historical representation; distinct semantics remain separate. Unknown cases block removal. Test each counterexample, legacy round trips and consumer equivalence before deprecation. No physical alias or deletion is approved by this register. Six-decimal journal interchange remains unchanged; no internal monetary scale cap or floating-point fallback is introduced.


## Batch 15 — candidate physical inventory, tranche 1

Paths below are relative to `rust/crates/common/`. Root-internal specialist modules are a proposed placement under ADR-003/R1, not approved independent packages. Existing design-only directories remain unchanged. Entries are planning candidates, not observed files or implementation authorization. Earlier semantic contracts and DA dispositions control; conflicting candidates require later alias qualification. No original specialist document may be replaced by this supplement.

| Candidate path | Origin and responsibility seed |
|---|---|
| `src/statistics/aggregation/mod.rs` | Module declaration; no independent semantic implementation. |
| `src/statistics/aggregation/scenarios.rs` | B5-STATISTICS-10 — Pure expected value and scenario aggregation; Risk owns scenarios and impairment models. |
| `src/statistics/descriptive/mod.rs` | Module declaration; no independent semantic implementation. |
| `src/statistics/descriptive/moments.rs` | B5-STATISTICS-02 — Exact weighted sums and rational moments where possible; explicit sample versus population variance. |
| `src/statistics/distributions/continuous.rs` | B5-STATISTICS-04 — Normal and other reusable distribution primitives with decimal certified approximations, explicit tails and support. |
| `src/statistics/distributions/discrete.rs` | B5-STATISTICS-05 — Exact finite probability mass and rational combinatorics; bounded tail truncation for infinite support. |
| `src/statistics/distributions/mod.rs` | Module declaration; no independent semantic implementation. |
| `src/statistics/estimation/mod.rs` | Module declaration; no independent semantic implementation. |
| `src/statistics/estimation/regression.rs` | B5-STATISTICS-06 — Pure estimation with missing-data policy, rank deficiency detection, units and uncertainty; no business forecast decisions. |
| `src/statistics/forecasting/mod.rs` | Module declaration; no independent semantic implementation. |
| `src/statistics/forecasting/time_series.rs` | B5-STATISTICS-07 — Reusable versioned methods with ordered observations, horizon, seasonality and training cutoff; no future-data leakage. |
| `src/statistics/mod.rs` | Module declaration; no independent semantic implementation. |
| `src/statistics/probability/mod.rs` | Module declaration; no independent semantic implementation. |
| `src/statistics/probability/weights.rs` | B5-STATISTICS-01 — Exact rational or decimal probability weights; distinguish probability from frequency and missing values. |
| `src/statistics/ranking/mod.rs` | Module declaration; no independent semantic implementation. |
| `src/statistics/ranking/quantiles.rs` | B5-STATISTICS-03 — Versioned rank, tie and quantile conventions with exact ordering and explicit interpolation. |
| `src/statistics/sampling/mod.rs` | Module declaration; no independent semantic implementation. |
| `src/statistics/sampling/reproducibility.rs` | B5-STATISTICS-08 — Explicit seed, algorithm version and deterministic stream partitioning; no implicit entropy; distinguish simulation from proof. |
| `src/statistics/uncertainty/intervals.rs` | B5-STATISTICS-09 — Distinguish numerical error, sampling uncertainty and model uncertainty; preserve confidence method and assumptions. |
| `src/statistics/uncertainty/mod.rs` | Module declaration; no independent semantic implementation. |
| `test_vectors/statistics/vectors.json` | Portable versioned input/output and typed failure vectors for specialist contracts. |
| `tests/statistics/contracts.rs` | Positive, negative and boundary cases for B5-STATISTICS-01, B5-STATISTICS-02, B5-STATISTICS-03, B5-STATISTICS-04, B5-STATISTICS-05, B5-STATISTICS-06, B5-STATISTICS-07, B5-STATISTICS-08, B5-STATISTICS-09, B5-STATISTICS-10. |

All source candidates require specific necessity, visibility, prerequisites and counterexamples before approval. Nested test modules must be wired into the root conformance harness; no empty module or duplicate algorithm is authorized.


## Batch 16 — physical inventory corrections and supporting contracts

This register supersedes candidate paths only, not prior semantic obligations. All paths remain relative to rust/crates/common; no physical files are created or deleted.

| Prior candidate | Canonical candidate | Preservation rule |
|---|---|---|

| New candidate | Required content and acceptance boundary |
|---|---|
| `specifications/statistics/STATISTICAL-MODELS.md` | Specify probability normalisation, estimator assumptions and reproducible sampling with decimal outputs. |

All new specifications are planned files, not completed standalone specifications. Nested test paths must be explicitly declared by their harness; root conformance and specialist harnesses must not execute the same cases twice. Bench and example candidates require executable assertions and approved dependency configuration.

### Current canonical candidate paths

- `specifications/statistics/STATISTICAL-MODELS.md`
- `src/statistics/aggregation/mod.rs`
- `src/statistics/aggregation/scenarios.rs`
- `src/statistics/descriptive/mod.rs`
- `src/statistics/descriptive/moments.rs`
- `src/statistics/distributions/continuous.rs`
- `src/statistics/distributions/discrete.rs`
- `src/statistics/distributions/mod.rs`
- `src/statistics/estimation/mod.rs`
- `src/statistics/estimation/regression.rs`
- `src/statistics/forecasting/mod.rs`
- `src/statistics/forecasting/time_series.rs`
- `src/statistics/mod.rs`
- `src/statistics/probability/mod.rs`
- `src/statistics/probability/weights.rs`
- `src/statistics/ranking/mod.rs`
- `src/statistics/ranking/quantiles.rs`
- `src/statistics/sampling/mod.rs`
- `src/statistics/sampling/reproducibility.rs`
- `src/statistics/uncertainty/intervals.rs`
- `src/statistics/uncertainty/mod.rs`
- `test_vectors/statistics/vectors.json`
- `tests/statistics/contracts.rs`


## Batch 24 — individual specialist source contracts

### FC-326 — `src/statistics/aggregation/mod.rs`

- **Responsibility:** Declare and curate statistics/aggregation module
- **Inputs:** Qualified child declarations: src/statistics/aggregation/scenarios.rs
- **Outputs:** Reviewed module namespace
- **Invariant:** No independent algorithms or blanket exports
- **Failure:** Missing or duplicate child declaration
- **Semantic prerequisite:** src/statistics/aggregation/scenarios.rs
- **Acceptance:** Compile checks resolve each child once and reject private imports

### FC-327 — `src/statistics/aggregation/scenarios.rs`

- **Responsibility:** Aggregate weighted scenario outcomes
- **Inputs:** Outcomes, weights, units, scenario IDs
- **Outputs:** Expectation and provenance
- **Invariant:** No incompatible units or silent normalization
- **Failure:** Invalid weights or missing outcome
- **Semantic prerequisite:** probability/weights.rs; Common accumulation
- **Acceptance:** Equal weights on 2 and 4 yield 3

### FC-328 — `src/statistics/descriptive/mod.rs`

- **Responsibility:** Declare and curate statistics/descriptive module
- **Inputs:** Qualified child declarations: src/statistics/descriptive/moments.rs
- **Outputs:** Reviewed module namespace
- **Invariant:** No independent algorithms or blanket exports
- **Failure:** Missing or duplicate child declaration
- **Semantic prerequisite:** src/statistics/descriptive/moments.rs
- **Acceptance:** Compile checks resolve each child once and reject private imports

### FC-329 — `src/statistics/descriptive/moments.rs`

- **Responsibility:** Compute descriptive moments
- **Inputs:** Observations, weights, population or sample convention
- **Outputs:** Mean and variance with exactness evidence
- **Invariant:** Sample and population denominators distinct
- **Failure:** Empty sample or undefined degrees of freedom
- **Semantic prerequisite:** Common rational and accumulation
- **Acceptance:** Population variance of 1 and 3 equals 1

### FC-330 — `src/statistics/distributions/continuous.rs`

- **Responsibility:** Evaluate continuous distribution functions
- **Inputs:** Distribution edition, parameters, argument, precision
- **Outputs:** Bounded density or probability
- **Invariant:** CDF monotone within certified bounds
- **Failure:** Invalid parameters or insufficient precision
- **Semantic prerequisite:** Common approximation; probability/weights.rs
- **Acceptance:** CDF bounds remain within zero and one

### FC-331 — `src/statistics/distributions/discrete.rs`

- **Responsibility:** Evaluate discrete probability masses
- **Inputs:** Support, parameters, outcome
- **Outputs:** Exact or bounded mass
- **Invariant:** Mass nonnegative and normalized
- **Failure:** Invalid support or parameters
- **Semantic prerequisite:** probability/weights.rs; Common rational
- **Acceptance:** Fair two-outcome mass is 1/2 each

### FC-332 — `src/statistics/distributions/mod.rs`

- **Responsibility:** Declare and curate statistics/distributions module
- **Inputs:** Qualified child declarations: src/statistics/distributions/continuous.rs, src/statistics/distributions/discrete.rs
- **Outputs:** Reviewed module namespace
- **Invariant:** No independent algorithms or blanket exports
- **Failure:** Missing or duplicate child declaration
- **Semantic prerequisite:** src/statistics/distributions/continuous.rs; src/statistics/distributions/discrete.rs
- **Acceptance:** Compile checks resolve each child once and reject private imports

### FC-333 — `src/statistics/estimation/mod.rs`

- **Responsibility:** Declare and curate statistics/estimation module
- **Inputs:** Qualified child declarations: src/statistics/estimation/regression.rs
- **Outputs:** Reviewed module namespace
- **Invariant:** No independent algorithms or blanket exports
- **Failure:** Missing or duplicate child declaration
- **Semantic prerequisite:** src/statistics/estimation/regression.rs
- **Acceptance:** Compile checks resolve each child once and reject private imports

### FC-334 — `src/statistics/estimation/regression.rs`

- **Responsibility:** Fit qualified regression model
- **Inputs:** Design matrix, response, weights, method
- **Outputs:** Coefficients and diagnostics
- **Invariant:** No silent rank deficiency
- **Failure:** Singular design or convergence failure
- **Semantic prerequisite:** Common solvers; descriptive/moments.rs
- **Acceptance:** Constant predictor with intercept reports rank deficiency

### FC-335 — `src/statistics/forecasting/mod.rs`

- **Responsibility:** Declare and curate statistics/forecasting module
- **Inputs:** Qualified child declarations: src/statistics/forecasting/time_series.rs
- **Outputs:** Reviewed module namespace
- **Invariant:** No independent algorithms or blanket exports
- **Failure:** Missing or duplicate child declaration
- **Semantic prerequisite:** src/statistics/forecasting/time_series.rs
- **Acceptance:** Compile checks resolve each child once and reject private imports

### FC-336 — `src/statistics/forecasting/time_series.rs`

- **Responsibility:** Evaluate versioned time-series model
- **Inputs:** Ordered observations, model edition, horizon
- **Outputs:** Forecast and uncertainty evidence
- **Invariant:** No future observation leakage
- **Failure:** Missing time policy or invalid model
- **Semantic prerequisite:** estimation/regression.rs; uncertainty/intervals.rs; Calendar
- **Acceptance:** Training cutoff excludes later observations

### FC-337 — `src/statistics/mod.rs`

- **Responsibility:** Declare and curate statistics module
- **Inputs:** Qualified child declarations: src/statistics/aggregation/mod.rs, src/statistics/descriptive/mod.rs, src/statistics/distributions/mod.rs, src/statistics/estimation/mod.rs, src/statistics/forecasting/mod.rs, src/statistics/probability/mod.rs, src/statistics/ranking/mod.rs, src/statistics/sampling/mod.rs, src/statistics/uncertainty/mod.rs
- **Outputs:** Reviewed module namespace
- **Invariant:** No independent algorithms or blanket exports
- **Failure:** Missing or duplicate child declaration
- **Semantic prerequisite:** src/statistics/aggregation/mod.rs; src/statistics/descriptive/mod.rs; src/statistics/distributions/mod.rs; src/statistics/estimation/mod.rs; src/statistics/forecasting/mod.rs; src/statistics/probability/mod.rs; src/statistics/ranking/mod.rs; src/statistics/sampling/mod.rs; src/statistics/uncertainty/mod.rs
- **Acceptance:** Compile checks resolve each child once and reject private imports

### FC-338 — `src/statistics/probability/mod.rs`

- **Responsibility:** Declare and curate statistics/probability module
- **Inputs:** Qualified child declarations: src/statistics/probability/weights.rs
- **Outputs:** Reviewed module namespace
- **Invariant:** No independent algorithms or blanket exports
- **Failure:** Missing or duplicate child declaration
- **Semantic prerequisite:** src/statistics/probability/weights.rs
- **Acceptance:** Compile checks resolve each child once and reject private imports

### FC-339 — `src/statistics/probability/weights.rs`

- **Responsibility:** Validate probability weights
- **Inputs:** Exact or bounded weights, normalization policy
- **Outputs:** Qualified distribution weights
- **Invariant:** Nonnegative and total one unless explicit normalization
- **Failure:** Negative or zero total
- **Semantic prerequisite:** Common rational arithmetic
- **Acceptance:** Weights 1/3 and 2/3 sum exactly to one

### FC-340 — `src/statistics/ranking/mod.rs`

- **Responsibility:** Declare and curate statistics/ranking module
- **Inputs:** Qualified child declarations: src/statistics/ranking/quantiles.rs
- **Outputs:** Reviewed module namespace
- **Invariant:** No independent algorithms or blanket exports
- **Failure:** Missing or duplicate child declaration
- **Semantic prerequisite:** src/statistics/ranking/quantiles.rs
- **Acceptance:** Compile checks resolve each child once and reject private imports

### FC-341 — `src/statistics/ranking/quantiles.rs`

- **Responsibility:** Compute convention-specific quantiles
- **Inputs:** Ordered sample, probability, interpolation edition
- **Outputs:** Quantile with convention evidence
- **Invariant:** No hidden interpolation choice
- **Failure:** Empty sample or invalid probability
- **Semantic prerequisite:** Common comparison and interpolation
- **Acceptance:** Median of 1 and 3 under midpoint convention is 2

### FC-342 — `src/statistics/sampling/mod.rs`

- **Responsibility:** Declare and curate statistics/sampling module
- **Inputs:** Qualified child declarations: src/statistics/sampling/reproducibility.rs
- **Outputs:** Reviewed module namespace
- **Invariant:** No independent algorithms or blanket exports
- **Failure:** Missing or duplicate child declaration
- **Semantic prerequisite:** src/statistics/sampling/reproducibility.rs
- **Acceptance:** Compile checks resolve each child once and reject private imports

### FC-343 — `src/statistics/sampling/reproducibility.rs`

- **Responsibility:** Specify reproducible sampling stream
- **Inputs:** Algorithm edition, seed, stream ID, draw index
- **Outputs:** Deterministic sample evidence
- **Invariant:** No use as security randomness
- **Failure:** Unsupported edition or exhausted stream
- **Semantic prerequisite:** Common integers; distributions
- **Acceptance:** Same seed and stream reproduce draws independent of partition

### FC-344 — `src/statistics/uncertainty/intervals.rs`

- **Responsibility:** Construct qualified uncertainty intervals
- **Inputs:** Estimate, method, coverage, assumptions
- **Outputs:** Interval and interpretation
- **Invariant:** Confidence not prediction or numerical error
- **Failure:** Invalid coverage or missing assumptions
- **Semantic prerequisite:** distributions; Common approximation
- **Acceptance:** Coverage outside zero to one rejected

### FC-345 — `src/statistics/uncertainty/mod.rs`

- **Responsibility:** Declare and curate statistics/uncertainty module
- **Inputs:** Qualified child declarations: src/statistics/uncertainty/intervals.rs
- **Outputs:** Reviewed module namespace
- **Invariant:** No independent algorithms or blanket exports
- **Failure:** Missing or duplicate child declaration
- **Semantic prerequisite:** src/statistics/uncertainty/intervals.rs
- **Acceptance:** Compile checks resolve each child once and reject private imports


## Batch 26 — Supporting file contracts

### FC-482 — `specifications/statistics/STATISTICAL-MODELS.md`

- **Responsibility:** Maintain normative design for STATISTICAL-MODELS.md
- **Inputs:** Controlling Common contracts, retained historical requirements and reviewed amendments
- **Outputs:** Versioned specification with Observation and probability contract; Estimation and uncertainty; Reproducible sampling; Qualification
- **Invariant:** No silent loss of earlier requirements; no implementation claim
- **Failure:** Unresolved conflict or missing original evidence blocks replacement
- **Semantic prerequisite:** Common ownership register; applicable FC contracts
- **Acceptance:** Document exists in archive; SHA-256 verified; normative changes traceable; population variance of 1 and 3 equals 1; empty sample rejects

### FC-483 — `test_vectors/statistics/vectors.json`

- **Responsibility:** Portable independent oracle dataset for statistics
- **Inputs:** Pinned convention edition, exact inputs and independent expected outcomes
- **Outputs:** Versioned JSON cases with stable IDs and typed expected results
- **Invariant:** No float values for numerical quantities; no self-generated oracle
- **Failure:** Unknown edition, missing expected outcome or digest mismatch
- **Semantic prerequisite:** conformance/PORTABLE-CONFORMANCE.md; test_vectors/manifest.json
- **Acceptance:** population variance of 1 and 3 equals 1; empty sample rejects

### FC-484 — `tests/statistics/contracts.rs`

- **Responsibility:** Execute statistics positive, negative and boundary contracts
- **Inputs:** Pinned vectors and public qualified interfaces
- **Outputs:** Per-case assertions and explicit failure evidence
- **Invariant:** No skipped required case or duplicate registration
- **Failure:** Mismatch, missing case or unsupported required capability
- **Semantic prerequisite:** conformance/PORTABLE-CONFORMANCE.md; tests/specialists.rs
- **Acceptance:** population variance of 1 and 3 equals 1; empty sample rejects


## Batch 27 — Initial requirement traceability

See `assurance/REQUIREMENT-TRACEABILITY.md` in the Common archive root. Component `statistics` has 23 candidate file contracts in the reverse index. Links are review scopes, not proof of individual requirement satisfaction. Original acceptance and ownership remain controlling.

## Batch 39 source obligations

- SRC-019: Statistics owns distributions; financial_math owns pricing; explicit model assumptions, domain errors, tolerance and resource budget; wire owns payload_text. Acceptance: Zero expiry intrinsic value, zero volatility limit, negative inputs rejected, tail oracle, put-call parity and tolerance failure.
See `../assurance/SOURCE-RECONCILIATION.md` for evidence.


## Batch 91 — Statistics
Fresh original design opening reviewed at pinned commit a8b5ac33941a5a008718c45c6771f0d78de503d3. See `common/rust/crates/common/assurance/STATISTICS-ORIGINAL-CLOSURE-REVIEW.md` for ownership, numerical failure semantics, migration and STQ-01–12 proposed acceptance vectors. 15 of 16 initial specialist reviews completed; no D4 promotion, new FCs or dependency edges. Individual prerequisite qualification and executable tests pending.
