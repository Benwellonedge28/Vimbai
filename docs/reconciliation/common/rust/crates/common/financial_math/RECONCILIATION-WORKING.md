# Financial Math — collective reconciliation working specification

Status: initial boundary supplement, not replacement of the original specialist design. Original specialist Markdown bytes and exact filename are not available in the retained local archives. Preserve and merge them before replacement approval.

## Ownership

Time value, discounting and rate primitives. Calculations specialist application; Finance decisions.

## Ledger integration

| Contract | Component | Master anchors | Invariants | Owner | Ledger responsibility | Boundary and acceptance |
|---|---|---|---|---|---|---|
| XO-54 | Financial mathematics | OVL-058, OVL-150, OVL-151 | LC-002, LC-003, LC-004, LC-018 | Own reusable time-value, discount and rate primitives; specialist calculations own model application. | Consume exact results and explicit quantisation evidence; no parallel interest engine. | Nonterminating division requires explicit precision policy; residual reconciles. |

## Acceptance counterexample

Nonterminating division requires explicit precision; IRR ambiguity retained.

## Collective controlling requirements

- One Common Money representation; arbitrary-precision decimal, exact integers and rationals as appropriate. No floating-point arithmetic in new Common implementations. Approximation requires explicit precision, error bounds and convergence/failure outcomes. No implicit rounding, missing-to-zero conversion or fixed internal monetary scale.
- Historical, current and future currency identities must remain distinct; preserve denomination, validity and provenance. Six-decimal journal interchange remains a separate existing contract pending formal amendment.
- Safe Rust, deterministic offline operation, explicit resource budgets, no arbitrary business caps, no placeholders. No ledger commitment, domain lifecycle, persistence, scheduling or authorization engine in Common.
- ADR-003 and the retained R1 Common dependency restriction control packaging. Specialist directories are proposed semantic components, not approved independent Cargo packages. Prefer root-internal modules until package allocation and dependency rules are explicitly approved. Semantic prerequisites are not Cargo edges.
- Shared primitive algorithms have one owner; specialist model allocation with Calculations requires approval before moving code. Existing interfaces remain until verified consumer migration. Historical evidence is immutable.
- D4 requires executable evidence, not document coverage. No repository rescan or implementation is authorized by this batch.

## Direct master evidence (verbatim retained findings)

### OVL-048 — Time value and DCF

- Priority: P1 (provisional).
- Evidence: calculations/capital_valuation/src/time_value.rs; dcf.rs: float amounts and defaults.
- Proposed reconciliation and destination: Financial Math canonical time value; Valuation methods; Finance decisions.
- Design rewrite keys: `common/financial_math`, `common/valuation`, `finance`, `calculations/capital_valuation`.
- Future implementation acceptance: Exact monetary boundaries, explicit compounding and terminal value assumptions.
- Status: design pending; implementation deferred.


### OVL-049 — IRR

- Priority: P1 (provisional).
- Evidence: calculations/capital_valuation/src/irr.rs; domains/finance/src/internal_rate_return.rs: competing solvers and negative rate scaling.
- Proposed reconciliation and destination: Financial Math canonical solver.
- Design rewrite keys: `common/financial_math`, `finance`, `calculations/capital_valuation`.
- Future implementation acceptance: Multiple roots, no-solution, irregular dates and negative rates correctly represented.
- Status: design pending; implementation deferred.


### OVL-068 — Cash forecast

- Priority: P0 (provisional).
- Evidence: Treasury cash_forecast.rs: ignored monthly/annual recurrence and incomplete runway.
- Proposed reconciliation and destination: Treasury forecast; Calendar recurrence; Financial Math/Statistics.
- Design rewrite keys: `treasury`, `common/calendar`, `common/financial_math`, `common/statistics`.
- Future implementation acceptance: All supported recurrences included; runway reflects net cash flows.
- Status: design pending; implementation deferred.


### OVL-070 — Lease accounting

- Priority: P0 (provisional).
- Evidence: ifrs/src/lease_accounting.rs; lease_management.rs: fixed 70/30 payment split and remaining balance.
- Proposed reconciliation and destination: Contracts terms; Liabilities schedule; Assets ROU; Accounting IFRS measurement.
- Design rewrite keys: `contracts`, `liabilities`, `assets`, `accounting`, `calculations/ifrs`, `common/financial_math`.
- Future implementation acceptance: Actual amortisation and payment reconciliation; no placeholder balances.
- Status: design pending; implementation deferred.


### OVL-116 — Canonical calculation delegation

- Priority: P1 (provisional).
- Evidence: application/src/realtime.rs (complete): NPV delegates to Finance discounting, IRR to Capital Valuation, depreciation to Assets, amortisation to Treasury debt_management. No local arithmetic.
- Proposed reconciliation and destination: Preserve delegation; reconcile OVL-048/049/011 with Financial Math, Valuation, Assets and Liabilities. Application exposes typed units, rate conventions and provenance; pure calculations need no Book data, but access and resource policy still apply at entry.
- Design rewrite keys: `application`, `finance`, `calculations/capital_valuation`, `common/financial_math`, `common/valuation`, `assets`, `liabilities`, `treasury`.
- Future implementation acceptance: All interfaces call canonical calculations; equivalent inputs yield equivalent results; no fabricated or lossy authoritative monetary results.
- Status: design pending; implementation deferred.


### OVL-150 — Expected credit loss measurement

- Priority: P0 (provisional).
- Evidence: calculations/ifrs/src/instruments.rs opening documents fixed lifetime PD multipliers and maximum across stage figures; extends OVL-041 and OVL-077.
- Proposed reconciliation and destination: Risk owns evidenced credit models; Accounting owns applicable impairment methodology and stage determination; IFRS calculation consumes versioned scenarios, exposure and discount inputs.
- Design rewrite keys: `risk`, `receivables`, `accounting`, `common/statistics`, `common/financial_math`, `calculations/ifrs`.
- Future implementation acceptance: Validate probability bounds, stage-specific horizons, discounted cash shortfalls and scenario weights; distinguish missing from zero; no arbitrary multipliers or maximum across incompatible stages.
- Status: design pending; implementation deferred.


### OVL-151 — Financial instrument fair value and interest

- Priority: P0 (provisional).
- Evidence: calculations/ifrs/src/instruments.rs opening documents flat 2% fair value movement and interest applied once without date basis.
- Proposed reconciliation and destination: Valuation owns measurement methods, Market Data observations, Financial Math effective-interest schedules, Accounting classification and recognition; Investment supplies holdings.
- Design rewrite keys: `accounting`, `investment`, `common/valuation`, `common/market_data`, `common/financial_math`, `calculations/ifrs`.
- Future implementation acceptance: No fabricated price changes; use dated valuation evidence and effective-interest schedule with applicable day count; reconcile amortised cost, OCI and profit or loss movements.
- Status: design pending; implementation deferred.


### OVL-187 — Accounting principles versus shared measurement algorithms

- Priority: P1 (provisional).
- Evidence: Accounting design characters 4501–11000 propose principles/measurement/{fair_value,amortised_cost,present_value,recoverable_amount}. Earlier Common valuation and financial math designs allocate reusable algorithms. Directory names alone do not prove duplication.
- Proposed reconciliation and destination: Accounting owns applicability, recognition, measurement basis and evidence; delegate numerical algorithms to Common valuation/financial math or appropriate calculation library; standards registry supplies versioned references.
- Design rewrite keys: `accounting`, `common/valuation`, `common/financial_math`, `common/standards`.
- Future implementation acceptance: One canonical algorithm per method; policy selection and exact numerical conformance tested independently.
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
| B5-FINANCIAL_MATH-01 | `rates/conventions/` | Typed nominal, effective, simple and continuous rates; explicit compounding frequency, day-count and sign domain. | Convert nominal to effective and back within declared enclosure; reject invalid frequency. | OVL-048,151 |
| B5-FINANCIAL_MATH-02 | `time_value/discounting/` | Discount and accumulation factors with dated cash flows, explicit valuation date and Calendar fractions; negative rates permitted within mathematical domain. | Zero rate gives unit factor; reject nonpositive base for unsupported fractional powers. | OVL-048,070 |
| B5-FINANCIAL_MATH-03 | `cash_flows/present_value/` | Pure NPV and future value; preserve currency identity and timing; consume supplied curves, never fetch rates. | Mixed currencies rejected without explicit conversion evidence; empty schedule distinguished from absent. | OVL-048,068 |
| B5-FINANCIAL_MATH-04 | `solvers/irr/` | Root isolation over declared admissible domain; return certified roots, ambiguity, no root or unresolved search; never claim global completeness from finite sampling. | Cash flows -100,230,-132 at equal intervals yield 10% and 20% roots; do not silently select one. | OVL-049 |
| B5-FINANCIAL_MATH-05 | `schedules/amortisation/` | Pure principal/interest schedule arithmetic with explicit payment timing and residual allocation; no loan lifecycle. | Principal reductions sum to original principal less terminal balance; final rounding residual explicit. | OVL-070,151 |
| B5-FINANCIAL_MATH-06 | `curves/interpolation/` | Reusable discount curve interpolation with explicit extrapolation and knot conventions; Market Data owns observations. | Exact knot recovery; reject missing extrapolation policy. | OVL-151 |
| B5-FINANCIAL_MATH-07 | `numerical/transcendentals/` | Delegate generic decimal exp/log/power and interval arithmetic to Common root; finance owns financial domains and conventions only. | Nonterminating or irrational output has enclosure and algorithm version; budget exhaustion is typed failure. | OVL-116,187 |
| B5-FINANCIAL_MATH-08 | `sensitivity/derivatives/` | Pure duration, convexity and sensitivity primitives with defined perturbation and units; specialist valuation owns model application. | Analytic and finite-difference estimates agree within certified tolerance where differentiable. | OVL-151 |
| B5-FINANCIAL_MATH-09 | `results/quantisation/` | Return unquantised result or certified enclosure plus provenance; explicit monetary quantisation only when authorised. | If enclosure crosses a rounding boundary, refine or refuse; no invented exact amount. | OVL-150,187 |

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

#### OVL-015 — Finance and Treasury

- Common interfaces: financial_math, common.
- Proposed obligation: Provide generic funding mathematics without planning or operational state.
- External ownership and acceptance: Finance and Treasury retain distinct decisions; test scenario result cannot authorize funding.
- Original master acceptance: Distinct planning and operational funding contracts.

#### OVL-031 — Budget profit and loss

- Common interfaces: common, financial_math, calendar.
- Proposed obligation: Represent dated scenarios and exact assumptions separately from observed facts.
- External ownership and acceptance: Budgeting owns forecasts; test scenario cannot be presented as actual.
- Original master acceptance: Actuals and forecasts clearly separated; applicable tax assumptions explicit.

#### OVL-032 — Discounts and pricing

- Common interfaces: common, financial_math.
- Proposed obligation: Provide exact percentage and rounding primitives.
- External ownership and acceptance: Pricing/Invoicing own promotion policy; test discount quantisation preserves explicit residual.
- Original master acceptance: One promotion policy with exact invoice application.


Remaining indirect findings: 200. Original specialist designs still unavailable; replacement approval blocked. All acceptance tests are proposed, not executed.


## Collective reconciliation batch 8 — Indirect master findings, tranche 2

80 of 240 indirect findings cumulatively assessed; 40 in this tranche. These are proposed consumer contracts, not source verification or new direct rewrite destinations. Original master evidence and acceptance remain controlling pending approval. No repository rescan or ledger amendment.

### Finding-specific dispositions

#### OVL-060 — Partnership calculations

- Common interfaces: common, contracts, financial_math.
- Proposed obligation: Supply exact allocation and valuation primitives with agreement revision.
- External ownership and acceptance: Partnerships owns lifecycle; test buyout consideration differs from profit allocation.
- Original master acceptance: Preserve distinct buyout and profit allocation semantics.

#### OVL-064 — Target costing

- Common interfaces: common, financial_math.
- Proposed obligation: Supply exact subtraction and explicit precision for target-cost inputs.
- External ownership and acceptance: Cost Accounting owns target-cost method; test infeasible target is not silently clamped.
- Original master acceptance: Exact amounts and evidence-based feasibility.

#### OVL-073 — Financial ratios

- Common interfaces: financial_math, common.
- Proposed obligation: Supply exact ratio primitives and explicit undefined outcomes.
- External ownership and acceptance: Ratios Statements owns metric definitions; test missing EBIT cannot become zero.
- Original master acceptance: Missing, undefined and estimated values distinguished; no fabricated EBIT or market cap.

#### OVL-075 — Advisory audit

- Common interfaces: financial_math, standards.
- Proposed obligation: Supply ratio primitives and dated standard references.
- External ownership and acceptance: Audit owns materiality; test numerical ratio cannot certify assurance.
- Original master acceptance: Correct ratio semantics and materiality evidence.


Remaining indirect findings: 160. Original specialist designs still unavailable; replacement approval blocked. All acceptance tests are proposed, not executed.


## Collective reconciliation batch 9 — Indirect master findings, tranche 3

120 of 240 indirect findings cumulatively assessed; 40 in this tranche. These are proposed consumer contracts, not source verification or new direct rewrite destinations. Original master evidence and acceptance remain controlling pending approval. No repository rescan or ledger amendment.

### Finding-specific dispositions

#### OVL-115 — Application composition and calculation surface

- Common interfaces: common, financial_math.
- Proposed obligation: Provide exact typed calculation inputs and results.
- External ownership and acceptance: Application owns composition; verify no reverse dependency from primitives.
- Original master acceptance: Existing calculator routes remain compatible; cross-domain commands use explicit authoritative contracts without domain-to-domain imports.

#### OVL-152 — Provision recognition evidence

- Common interfaces: contracts, economic_events, financial_math, statistics, common.
- Proposed obligation: Provide obligation references, dated facts, discounting and uncertainty inputs.
- External ownership and acceptance: Accounting owns provision recognition; missing probability or obligation evidence remains indeterminate.
- Original master acceptance: Require present obligation from past event, probable outflow and reliable estimate; missing evidence is indeterminate; distinguish contingencies, discounting and uncertain income tax treatment; exact amounts.


Remaining indirect findings: 120. Original specialist designs still unavailable; replacement approval blocked. All acceptance tests are proposed, not executed.


## Collective reconciliation batch 10 — Indirect master findings, tranche 4

160 of 240 indirect findings cumulatively assessed; 40 in this tranche. These are proposed consumer contracts, not source verification or new direct rewrite destinations. Original master evidence and acceptance remain controlling pending approval. No repository rescan or ledger amendment.

### Finding-specific dispositions

#### OVL-173 — Wire and API calculation delegation

- Common interfaces: common, financial_math.
- Proposed obligation: Provide deterministic typed numerical results and errors.
- External ownership and acceptance: Application owns delegation; compare native and HTTP exact results without duplicate formulas.
- Original master acceptance: Compare native and HTTP results, errors, policy versions and authorisation; no competing financial recognition path.


Remaining indirect findings: 80. Original specialist designs still unavailable; replacement approval blocked. All acceptance tests are proposed, not executed.


## Collective reconciliation batch 11 — Indirect master findings, tranche 5

200 of 240 indirect findings cumulatively assessed; 40 in this tranche. These are proposed consumer contracts, not source verification or new direct rewrite destinations. Original master evidence and acceptance remain controlling pending approval. No repository rescan or ledger amendment.

### Finding-specific dispositions

#### OVL-240 — Prepayment release policy versus persistence

- Common interfaces: common, calendar, financial_math.
- Proposed obligation: Provide exact schedule fractions and explicit quantisation.
- External ownership and acceptance: Accounting owns release policy; Database owns atomic uniqueness and stale policy refusal.
- Original master acceptance: Exact scheduled release, duplicate refusal, changed policy and concurrent release parity across both backends.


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
| CO-02 | root | currency valuation financial_math | Money representation and allocation | Currency supplies identity and denomination evidence; valuation supplies measurements; neither defines a second Money. | Allocate 1 across three recipients with explicit residual; sum equals 1. |
| CO-05 | root | units currency financial_math statistics actuarial valuation | Generic numerical approximation | One numerical algorithm family with precision and error evidence; specialist conventions remain local. | Nonterminating division without precision policy fails. |
| CO-06 | calendar | jurisdiction standards contracts financial_math actuarial market_data | Civil dates, intervals and day-count | Other components supply effective dates and convention references, not duplicate date engines. | Leap-day and adjacent half-open intervals preserve exact day counts. |
| CO-15 | financial_math | actuarial valuation | Financial discounting, compounding and solvers | Generic numerical algorithms delegated to root; specialist model decisions remain outside Common. | Multiple IRR roots returned explicitly, not arbitrary first root. |
| CO-16 | statistics | actuarial valuation financial_math | Probability, estimation and uncertainty | Financial conventions remain in Financial Math; model-specific assumptions remain with their owner. | Missing observations cannot become zero; invalid probability rejected. |
| CO-19 | valuation | market_data financial_math statistics actuarial | Reusable valuation methods and result evidence | Consume observations and math; Accounting selects recognition policy; no authoritative posting. | Same pinned inputs and method reproduce result and error evidence. |
| CO-20 | root | currency units calendar jurisdiction classification standards internationalisation commodities financial_instruments contracts economic_events financial_math statistics actuarial market_data valuation | Canonical encoding, digest, identifiers and typed errors | Specialists define semantic payloads; root owns generic encoding and digest primitives; ledger owns commitment schema. | Locale change or map insertion order cannot alter canonical bytes; digest alone proves no authorization. |

### Qualification

For each applicable contract, locate existing definitions and consumers before implementation; compare semantics and historical encodings; select one implementation; retain compatibility adapters only when necessary; test the counterexample and consumer equivalence before removing duplicates. Unresolved package placement, original specialist clauses and actual source ownership remain blockers. Six-decimal journal interchange remains unchanged pending formal amendment. No ledger-core, Accounting, Database, Runtime or domain authority is transferred.


## Batch 14 — Semantic duplication and alias disposition register

Each DA entry identifies a potential overlapping responsibility, not a verified existing file or symbol. Destination labels are proposed module families relative to the named owner, not approved physical paths. Preserve all existing contracts, historical bytes and public interfaces until source discovery, equivalence tests and migration approval. Semantic consumption does not authorize Cargo imports; root remains independent of specialists.

| ID | Owner | Consumers | Potential duplicate | Canonical family | Preservation boundary | Acceptance counterexample |
|---|---|---|---|---|---|---|
| DA-01 | root | currency valuation financial_math | Money wrappers | monetary/representation | Preserve currency binding and exact amount; adapters cannot round. | Round-trip historical large and fractional amounts. |
| DA-03 | root | units calendar financial_math | Fraction implementations | numeric/fractions | Preserve exact numerator and denominator; reject zero denominator. | One third multiplied by three equals one exactly. |
| DA-04 | root | currency valuation financial_math | Rounding engines | numeric/rounding | Specialists select policy; root executes it. | Test positive and negative ties under each declared mode. |
| DA-06 | root | financial_math statistics actuarial valuation | Generic root solvers | numeric/approximation | Financial root selection and statistical estimation remain specialist policy. | Nonconvergence returns typed failure and bounds. |
| DA-07 | root | financial_math statistics actuarial valuation | Transcendental algorithms | numeric/approximation | No float fallback; retain precision and algorithm edition. | Check logarithm domain failure and bounded exp approximation. |
| DA-08 | root | statistics financial_math valuation | Generic exact sums | accumulation | Statistics owns estimators, not competing exact sum. | Permutation preserves exact sum. |
| DA-14 | calendar | financial_math actuarial | Day-count algorithms | day_count/conventions | Financial Math supplies convention selection, not calendar implementation. | Compare leap-year Actual/Actual and 30/360 fixtures. |
| DA-26 | financial_math | actuarial valuation | Discounting and compounding | time_value/discounting | Actuarial adds contingencies; Valuation selects method. | Same curve and convention yield same discount factor. |
| DA-27 | financial_math | valuation market_data | Curve interpolation | curves/interpolation | Market Data owns observed nodes, not interpolation authority. | Extrapolation without declared policy fails. |
| DA-28 | financial_math | actuarial valuation | Cash-flow present value | cash_flows/present_value | Cash-flow facts remain with source owner. | Irregular dated flows preserve date basis. |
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
| `src/financial_math/cash_flows/mod.rs` | Module declaration; no independent semantic implementation. |
| `src/financial_math/cash_flows/present_value.rs` | B5-FINANCIAL_MATH-03 — Pure NPV and future value; preserve currency identity and timing; consume supplied curves, never fetch rates. |
| `src/financial_math/curves/interpolation.rs` | B5-FINANCIAL_MATH-06 — Reusable discount curve interpolation with explicit extrapolation and knot conventions; Market Data owns observations. |
| `src/financial_math/curves/mod.rs` | Module declaration; no independent semantic implementation. |
| `src/financial_math/mod.rs` | Module declaration; no independent semantic implementation. |
| `src/financial_math/numerical/mod.rs` | Module declaration; no independent semantic implementation. |
| `src/financial_math/numerical/transcendentals.rs` | B5-FINANCIAL_MATH-07 — Delegate generic decimal exp/log/power and interval arithmetic to Common root; finance owns financial domains and conventions only. |
| `src/financial_math/rates/conventions.rs` | B5-FINANCIAL_MATH-01 — Typed nominal, effective, simple and continuous rates; explicit compounding frequency, day-count and sign domain. |
| `src/financial_math/rates/mod.rs` | Module declaration; no independent semantic implementation. |
| `src/financial_math/results/mod.rs` | Module declaration; no independent semantic implementation. |
| `src/financial_math/results/quantisation.rs` | B5-FINANCIAL_MATH-09 — Return unquantised result or certified enclosure plus provenance; explicit monetary quantisation only when authorised. |
| `src/financial_math/schedules/amortisation.rs` | B5-FINANCIAL_MATH-05 — Pure principal/interest schedule arithmetic with explicit payment timing and residual allocation; no loan lifecycle. |
| `src/financial_math/schedules/mod.rs` | Module declaration; no independent semantic implementation. |
| `src/financial_math/sensitivity/derivatives.rs` | B5-FINANCIAL_MATH-08 — Pure duration, convexity and sensitivity primitives with defined perturbation and units; specialist valuation owns model application. |
| `src/financial_math/sensitivity/mod.rs` | Module declaration; no independent semantic implementation. |
| `src/financial_math/solvers/irr.rs` | B5-FINANCIAL_MATH-04 — Root isolation over declared admissible domain; return certified roots, ambiguity, no root or unresolved search; never claim global completeness from finite sampling. |
| `src/financial_math/solvers/mod.rs` | Module declaration; no independent semantic implementation. |
| `src/financial_math/time_value/discounting.rs` | B5-FINANCIAL_MATH-02 — Discount and accumulation factors with dated cash flows, explicit valuation date and Calendar fractions; negative rates permitted within mathematical domain. |
| `src/financial_math/time_value/mod.rs` | Module declaration; no independent semantic implementation. |
| `test_vectors/financial_math/vectors.json` | Portable versioned input/output and typed failure vectors for specialist contracts. |
| `tests/financial_math/contracts.rs` | Positive, negative and boundary cases for B5-FINANCIAL_MATH-01, B5-FINANCIAL_MATH-02, B5-FINANCIAL_MATH-03, B5-FINANCIAL_MATH-04, B5-FINANCIAL_MATH-05, B5-FINANCIAL_MATH-06, B5-FINANCIAL_MATH-07, B5-FINANCIAL_MATH-08, B5-FINANCIAL_MATH-09. |

All source candidates require specific necessity, visibility, prerequisites and counterexamples before approval. Nested test modules must be wired into the root conformance harness; no empty module or duplicate algorithm is authorized.


## Batch 16 — physical inventory corrections and supporting contracts

This register supersedes candidate paths only, not prior semantic obligations. All paths remain relative to rust/crates/common; no physical files are created or deleted.

| Prior candidate | Canonical candidate | Preservation rule |
|---|---|---|
| `src/financial_math/numerical/transcendentals.rs` | `src/numeric/approximation/transcendental.rs` | Generic algorithm owned by root; financial convention callers remain in financial_math; preserve explicit precision and error evidence. |

Retire the empty candidate `src/financial_math/numerical/mod.rs` with its sole generic child; financial convention responsibilities remain in rates, curves and solvers.

| New candidate | Required content and acceptance boundary |
|---|---|
| `specifications/financial_math/FINANCIAL-MODELS.md` | Specify discounting, compounding, IRR multiple roots and explicit curve conventions. |

All new specifications are planned files, not completed standalone specifications. Nested test paths must be explicitly declared by their harness; root conformance and specialist harnesses must not execute the same cases twice. Bench and example candidates require executable assertions and approved dependency configuration.

### Current canonical candidate paths

- `specifications/financial_math/FINANCIAL-MODELS.md`
- `src/financial_math/cash_flows/mod.rs`
- `src/financial_math/cash_flows/present_value.rs`
- `src/financial_math/curves/interpolation.rs`
- `src/financial_math/curves/mod.rs`
- `src/financial_math/mod.rs`
- `src/financial_math/rates/conventions.rs`
- `src/financial_math/rates/mod.rs`
- `src/financial_math/results/mod.rs`
- `src/financial_math/results/quantisation.rs`
- `src/financial_math/schedules/amortisation.rs`
- `src/financial_math/schedules/mod.rs`
- `src/financial_math/sensitivity/derivatives.rs`
- `src/financial_math/sensitivity/mod.rs`
- `src/financial_math/solvers/irr.rs`
- `src/financial_math/solvers/mod.rs`
- `src/financial_math/time_value/discounting.rs`
- `src/financial_math/time_value/mod.rs`
- `test_vectors/financial_math/vectors.json`
- `tests/financial_math/contracts.rs`


## Batch 24 — individual specialist source contracts

### FC-309 — `src/financial_math/cash_flows/mod.rs`

- **Responsibility:** Declare and curate financial_math/cash_flows module
- **Inputs:** Qualified child declarations: src/financial_math/cash_flows/present_value.rs
- **Outputs:** Reviewed module namespace
- **Invariant:** No independent algorithms or blanket exports
- **Failure:** Missing or duplicate child declaration
- **Semantic prerequisite:** src/financial_math/cash_flows/present_value.rs
- **Acceptance:** Compile checks resolve each child once and reject private imports

### FC-310 — `src/financial_math/cash_flows/present_value.rs`

- **Responsibility:** Calculate dated cash-flow present value
- **Inputs:** Cash flows, valuation date, discount factors, currency
- **Outputs:** Exact or bounded present value
- **Invariant:** No summing incompatible currencies
- **Failure:** Missing factor or incompatible currency
- **Semantic prerequisite:** Calendar; Common Money; time_value/discounting.rs
- **Acceptance:** 100 discounted by 4/5 equals 80

### FC-311 — `src/financial_math/curves/interpolation.rs`

- **Responsibility:** Apply financial curve conventions
- **Inputs:** Ordered knots, query maturity, interpolation convention
- **Outputs:** Qualified factor and error bound
- **Invariant:** No implicit extrapolation
- **Failure:** Duplicate knots or unsupported extrapolation
- **Semantic prerequisite:** Common numeric interpolation; rates/conventions.rs
- **Acceptance:** Exact knot query returns original value

### FC-312 — `src/financial_math/curves/mod.rs`

- **Responsibility:** Declare and curate financial_math/curves module
- **Inputs:** Qualified child declarations: src/financial_math/curves/interpolation.rs
- **Outputs:** Reviewed module namespace
- **Invariant:** No independent algorithms or blanket exports
- **Failure:** Missing or duplicate child declaration
- **Semantic prerequisite:** src/financial_math/curves/interpolation.rs
- **Acceptance:** Compile checks resolve each child once and reject private imports

### FC-313 — `src/financial_math/mod.rs`

- **Responsibility:** Declare and curate financial_math module
- **Inputs:** Qualified child declarations: src/financial_math/cash_flows/mod.rs, src/financial_math/curves/mod.rs, src/financial_math/rates/mod.rs, src/financial_math/results/mod.rs, src/financial_math/schedules/mod.rs, src/financial_math/sensitivity/mod.rs, src/financial_math/solvers/mod.rs, src/financial_math/time_value/mod.rs
- **Outputs:** Reviewed module namespace
- **Invariant:** No independent algorithms or blanket exports
- **Failure:** Missing or duplicate child declaration
- **Semantic prerequisite:** src/financial_math/cash_flows/mod.rs; src/financial_math/curves/mod.rs; src/financial_math/rates/mod.rs; src/financial_math/results/mod.rs; src/financial_math/schedules/mod.rs; src/financial_math/sensitivity/mod.rs; src/financial_math/solvers/mod.rs; src/financial_math/time_value/mod.rs
- **Acceptance:** Compile checks resolve each child once and reject private imports

### FC-314 — `src/financial_math/rates/conventions.rs`

- **Responsibility:** Represent rate quotation conventions
- **Inputs:** Rate, compounding basis, day-count edition
- **Outputs:** Qualified rate convention
- **Invariant:** Nominal and effective rates distinct
- **Failure:** Missing basis or invalid domain
- **Semantic prerequisite:** Calendar; Common numeric
- **Acceptance:** Zero rate converts exactly to zero

### FC-315 — `src/financial_math/rates/mod.rs`

- **Responsibility:** Declare and curate financial_math/rates module
- **Inputs:** Qualified child declarations: src/financial_math/rates/conventions.rs
- **Outputs:** Reviewed module namespace
- **Invariant:** No independent algorithms or blanket exports
- **Failure:** Missing or duplicate child declaration
- **Semantic prerequisite:** src/financial_math/rates/conventions.rs
- **Acceptance:** Compile checks resolve each child once and reject private imports

### FC-316 — `src/financial_math/results/mod.rs`

- **Responsibility:** Declare and curate financial_math/results module
- **Inputs:** Qualified child declarations: src/financial_math/results/quantisation.rs
- **Outputs:** Reviewed module namespace
- **Invariant:** No independent algorithms or blanket exports
- **Failure:** Missing or duplicate child declaration
- **Semantic prerequisite:** src/financial_math/results/quantisation.rs
- **Acceptance:** Compile checks resolve each child once and reject private imports

### FC-317 — `src/financial_math/results/quantisation.rs`

- **Responsibility:** Apply authorized financial result quantization
- **Inputs:** Exact or bounded result, target quantum, rounding rule
- **Outputs:** Quantized value and residual evidence
- **Invariant:** No implicit rounding
- **Failure:** Unresolved rounding interval
- **Semantic prerequisite:** Common rounding and monetary conversion
- **Acceptance:** Half-even tie resolves only with sufficient evidence

### FC-318 — `src/financial_math/schedules/amortisation.rs`

- **Responsibility:** Calculate contractual amortisation schedule
- **Inputs:** Principal, rate, dates, payment rule
- **Outputs:** Schedule with principal and interest components
- **Invariant:** Principal conservation and explicit residual
- **Failure:** Invalid schedule or nonconvergence
- **Semantic prerequisite:** Calendar; Common Money; rates/conventions.rs
- **Acceptance:** Zero-interest equal principal schedule conserves principal

### FC-319 — `src/financial_math/schedules/mod.rs`

- **Responsibility:** Declare and curate financial_math/schedules module
- **Inputs:** Qualified child declarations: src/financial_math/schedules/amortisation.rs
- **Outputs:** Reviewed module namespace
- **Invariant:** No independent algorithms or blanket exports
- **Failure:** Missing or duplicate child declaration
- **Semantic prerequisite:** src/financial_math/schedules/amortisation.rs
- **Acceptance:** Compile checks resolve each child once and reject private imports

### FC-320 — `src/financial_math/sensitivity/derivatives.rs`

- **Responsibility:** Calculate financial sensitivity
- **Inputs:** Qualified model, parameter, differentiation convention
- **Outputs:** Derivative or bounded estimate
- **Invariant:** Units and perturbation recorded
- **Failure:** Discontinuity or unbounded error
- **Semantic prerequisite:** Common numerical approximation
- **Acceptance:** Linear payoff slope exact away from kink

### FC-321 — `src/financial_math/sensitivity/mod.rs`

- **Responsibility:** Declare and curate financial_math/sensitivity module
- **Inputs:** Qualified child declarations: src/financial_math/sensitivity/derivatives.rs
- **Outputs:** Reviewed module namespace
- **Invariant:** No independent algorithms or blanket exports
- **Failure:** Missing or duplicate child declaration
- **Semantic prerequisite:** src/financial_math/sensitivity/derivatives.rs
- **Acceptance:** Compile checks resolve each child once and reject private imports

### FC-322 — `src/financial_math/solvers/irr.rs`

- **Responsibility:** Solve cash-flow yield equation
- **Inputs:** Dated signed flows, search domain, precision budget
- **Outputs:** Root candidates and convergence evidence
- **Invariant:** No assumption of unique root
- **Failure:** No root, multiple roots or exhausted search
- **Semantic prerequisite:** Common solvers; cash_flows/present_value.rs
- **Acceptance:** Flows -100,230,-132 have roots 10% and 20% for equal periods

### FC-323 — `src/financial_math/solvers/mod.rs`

- **Responsibility:** Declare and curate financial_math/solvers module
- **Inputs:** Qualified child declarations: src/financial_math/solvers/irr.rs
- **Outputs:** Reviewed module namespace
- **Invariant:** No independent algorithms or blanket exports
- **Failure:** Missing or duplicate child declaration
- **Semantic prerequisite:** src/financial_math/solvers/irr.rs
- **Acceptance:** Compile checks resolve each child once and reject private imports

### FC-324 — `src/financial_math/time_value/discounting.rs`

- **Responsibility:** Compute discount and accumulation factors
- **Inputs:** Rate convention, exact time fraction, precision context
- **Outputs:** Exact rational or certified factor
- **Invariant:** Positive admissible factor; no float fallback
- **Failure:** Invalid rate domain or exhausted precision
- **Semantic prerequisite:** rates/conventions.rs; Common transcendental algorithms
- **Acceptance:** Zero rate yields factor one

### FC-325 — `src/financial_math/time_value/mod.rs`

- **Responsibility:** Declare and curate financial_math/time_value module
- **Inputs:** Qualified child declarations: src/financial_math/time_value/discounting.rs
- **Outputs:** Reviewed module namespace
- **Invariant:** No independent algorithms or blanket exports
- **Failure:** Missing or duplicate child declaration
- **Semantic prerequisite:** src/financial_math/time_value/discounting.rs
- **Acceptance:** Compile checks resolve each child once and reject private imports


## Batch 26 — Supporting file contracts

### FC-470 — `specifications/financial_math/FINANCIAL-MODELS.md`

- **Responsibility:** Maintain normative design for FINANCIAL-MODELS.md
- **Inputs:** Controlling Common contracts, retained historical requirements and reviewed amendments
- **Outputs:** Versioned specification with Model contract; Time value and curves; Schedules and solvers; Qualification
- **Invariant:** No silent loss of earlier requirements; no implementation claim
- **Failure:** Unresolved conflict or missing original evidence blocks replacement
- **Semantic prerequisite:** Common ownership register; applicable FC contracts
- **Acceptance:** Document exists in archive; SHA-256 verified; normative changes traceable; zero rate factor equals 1; multiple IRR roots not silently collapsed

### FC-471 — `test_vectors/financial_math/vectors.json`

- **Responsibility:** Portable independent oracle dataset for financial_math
- **Inputs:** Pinned convention edition, exact inputs and independent expected outcomes
- **Outputs:** Versioned JSON cases with stable IDs and typed expected results
- **Invariant:** No float values for numerical quantities; no self-generated oracle
- **Failure:** Unknown edition, missing expected outcome or digest mismatch
- **Semantic prerequisite:** conformance/PORTABLE-CONFORMANCE.md; test_vectors/manifest.json
- **Acceptance:** zero rate factor equals 1; multiple IRR roots not silently collapsed

### FC-472 — `tests/financial_math/contracts.rs`

- **Responsibility:** Execute financial_math positive, negative and boundary contracts
- **Inputs:** Pinned vectors and public qualified interfaces
- **Outputs:** Per-case assertions and explicit failure evidence
- **Invariant:** No skipped required case or duplicate registration
- **Failure:** Mismatch, missing case or unsupported required capability
- **Semantic prerequisite:** conformance/PORTABLE-CONFORMANCE.md; tests/specialists.rs
- **Acceptance:** zero rate factor equals 1; multiple IRR roots not silently collapsed


## Batch 27 — Initial requirement traceability

See `assurance/REQUIREMENT-TRACEABILITY.md` in the Common archive root. Component `financial_math` has 20 candidate file contracts in the reverse index. Links are review scopes, not proof of individual requirement satisfaction. Original acceptance and ownership remain controlling.


## Batch 38 — Source reconciliation

Batch 38: SRC-001–006 require exact allocation and explicit checked numerical context; see ../assurance/SOURCE-RECONCILIATION.md.

## Batch 39 source obligations

- SRC-019: Statistics owns distributions; financial_math owns pricing; explicit model assumptions, domain errors, tolerance and resource budget; wire owns payload_text. Acceptance: Zero expiry intrinsic value, zero volatility limit, negative inputs rejected, tail oracle, put-call parity and tolerance failure.
See `../assurance/SOURCE-RECONCILIATION.md` for evidence.


## Batch 90 — Financial Mathematics
Fresh original design opening reviewed at pinned commit a8b5ac33941a5a008718c45c6771f0d78de503d3. See `common/rust/crates/common/assurance/FINANCIAL-MATHEMATICS-ORIGINAL-CLOSURE-REVIEW.md` for ownership, numerical failure semantics, migration and FMQ-01–12 proposed acceptance vectors. 14 of 16 initial specialist reviews completed; no D4 promotion, new FCs or dependency edges. Individual prerequisite qualification and executable tests pending.
