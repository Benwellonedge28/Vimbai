# Valuation — collective reconciliation working specification

Status: initial boundary supplement, not replacement of the original specialist design. Original specialist Markdown bytes and exact filename are not available in the retained local archives. Preserve and merge them before replacement approval.

## Ownership

Reusable valuation contracts and approved generic methods. Calculations specialist models; Accounting recognition.

## Ledger integration

| Contract | Component | Master anchors | Invariants | Owner | Ledger responsibility | Boundary and acceptance |
|---|---|---|---|---|---|---|
| XO-53 | Valuation | OVL-050, OVL-151 | LC-003, LC-004, LC-019 | Own reusable valuation method contracts; Calculations implements specialist models subject to approved ownership. | Validate exact recognised effects and declared precision evidence; no pricing algorithm. | Missing price cannot become zero or fabricated gain; valuation approximation explicitly disclosed. |

## Acceptance counterexample

Missing quote is not zero; approximation must be explicit.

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


### OVL-080 — Net realisable value

- Priority: P1 (provisional).
- Evidence: performance_measures/src/realizable.rs: invalid parse becomes zero, float output.
- Proposed reconciliation and destination: Valuation arithmetic; Costing costs; Accounting write-down policy.
- Design rewrite keys: `common/valuation`, `costing`, `accounting`, `inventory`, `calculations/performance_measures`.
- Future implementation acceptance: Reject malformed amounts; exact output and documented measurement.
- Status: design pending; implementation deferred.


### OVL-116 — Canonical calculation delegation

- Priority: P1 (provisional).
- Evidence: application/src/realtime.rs (complete): NPV delegates to Finance discounting, IRR to Capital Valuation, depreciation to Assets, amortisation to Treasury debt_management. No local arithmetic.
- Proposed reconciliation and destination: Preserve delegation; reconcile OVL-048/049/011 with Financial Math, Valuation, Assets and Liabilities. Application exposes typed units, rate conventions and provenance; pure calculations need no Book data, but access and resource policy still apply at entry.
- Design rewrite keys: `application`, `finance`, `calculations/capital_valuation`, `common/financial_math`, `common/valuation`, `assets`, `liabilities`, `treasury`.
- Future implementation acceptance: All interfaces call canonical calculations; equivalent inputs yield equivalent results; no fabricated or lossy authoritative monetary results.
- Status: design pending; implementation deferred.


### OVL-148 — Goodwill and CGU impairment

- Priority: P1 (provisional).
- Evidence: calculations/group_accounting/src/impairment.rs (complete): f64 amounts, recoverable inputs default zero, unknown method defaults HigherOf, goodwill-first aggregate allocation without asset-level floors.
- Proposed reconciliation and destination: Accounting owns IAS 36 recognition and CGU policy; Assets supplies carrying amounts; Valuation supplies evidenced fair value less disposal costs and value in use; Group Accounting owns consolidation-specific goodwill allocation.
- Design rewrite keys: `accounting`, `assets`, `common/valuation`, `calculations/group_accounting`.
- Future implementation acceptance: Reject missing valuation evidence and invalid carrying amounts; allocate losses subject to asset floors, distinguish permitted reversals from prohibited goodwill reversals, reconcile exact totals.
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

### valuation — proposed module responsibilities

- **B6-VALUATION-01**: `methods/registry/` — Versioned method identifiers, applicability, required inputs and model ownership; no dynamic unreviewed formula execution. Acceptance: Unknown method fails rather than defaulting to a preferred method. Master anchors: OVL-187, OVL-151.
- **B6-VALUATION-02**: `inputs/evidence/` — Bind measurement subject, date, currency, unit, observations, assumptions and source editions. Acceptance: Missing price cannot become zero; incompatible units rejected. Master anchors: OVL-080, OVL-151.
- **B6-VALUATION-03**: `approaches/market/` — Generic comparable-price and adjustment contracts; preserve source and adjustment evidence, no universal comparability assumptions. Acceptance: Unadjusted identical quote reproduces price; absent comparability evidence remains unqualified. Master anchors: OVL-050, OVL-151.
- **B6-VALUATION-04**: `approaches/income/` — Delegate discounting and cash-flow arithmetic to Financial Math; specify terminal value, timing and scenario assumptions. Acceptance: Zero terminal value is explicit; missing terminal assumption fails; no duplicate NPV. Master anchors: OVL-048, OVL-116.
- **B6-VALUATION-05**: `approaches/cost/` — Generic replacement-cost and disposal-cost arithmetic with supplied evidence; Costing and Assets own business inputs. Acceptance: Reject missing cost; distinguish gross and net amounts; no invented depreciation. Master anchors: OVL-080, OVL-148.
- **B6-VALUATION-06**: `pricing/options/` — Canonical reusable pricing interface with model assumptions and Greeks units; Statistics owns distributions and Financial Math owns discounting; specialist model relocation requires approval. Acceptance: At expiry use contractual payoff; reject unsupported model domain; benchmark against independent decimal reference. Master anchors: OVL-050, OVL-051.
- **B6-VALUATION-07**: `measurement/hierarchy/` — Represent observable and unobservable input evidence and measurement hierarchy; Accounting owns applicable standards classification and recognition. Acceptance: An unobservable significant input cannot be hidden by an observable quote; no automatic compliance claim. Master anchors: OVL-151, OVL-187.
- **B6-VALUATION-08**: `measurement/recoverable/` — Generic evidenced value-in-use and fair-value-less-disposal-cost results; Accounting owns impairment decisions and Group Accounting allocation. Acceptance: Missing alternative is not zero; no goodwill allocation in Common. Master anchors: OVL-148, OVL-080.
- **B6-VALUATION-09**: `uncertainty/sensitivity/` — Separate numerical enclosure, market uncertainty and model sensitivity; delegate generic statistics and derivative algorithms. Acceptance: Sensitivity has units and perturbation basis; confidence interval is not numerical proof. Master anchors: OVL-050, OVL-151.
- **B6-VALUATION-10**: `results/quantisation/` — Return currency-tagged estimate, numerical bounds, method and evidence references; explicit quantisation only under supplied policy. Acceptance: Refine or refuse when enclosure crosses rounding boundary; no silent six-place rounding. Master anchors: OVL-187, OVL-048.
- **B6-VALUATION-11**: `history/reproduction/` — Pin all inputs, method and algorithm versions, precision and reference editions; preserve old results and issue new revisions. Acceptance: Reproduce pinned result offline; missing historical algorithm or evidence yields unverified status. Master anchors: OVL-151, OVL-187.


## Collective reconciliation batch 7 — Indirect master findings, tranche 1

40 of 240 indirect findings individually assessed. These are proposed consumer contracts, not source verification or new direct rewrite destinations. Original master evidence and acceptance remain controlling pending approval. No repository rescan or ledger amendment.

### Finding-specific dispositions

#### OVL-006 — Assets inventory

- Common interfaces: units, valuation, common.
- Proposed obligation: Supply exact quantity and measurement inputs, not stock balances.
- External ownership and acceptance: Inventory owns stock; test asset reference cannot create a competing quantity register.
- Original master acceptance: Asset register no longer maintains competing stock balances.

#### OVL-007 — Inventory valuation

- Common interfaces: units, valuation, standards, common.
- Proposed obligation: Supply exact quantities and amounts and versioned measurement evidence.
- External ownership and acceptance: Inventory/Costing/Accounting own layers and policy; test fractional quantity conservation and reject unsupported method.
- Original master acceptance: Exact quantities and amounts; framework-specific methods; reject invalid stock movements.

#### OVL-028 — NPO statements and assets

- Common interfaces: common, valuation.
- Proposed obligation: Provide exact measurement results and provenance, not statements or balances.
- External ownership and acceptance: Accounting/Assets own facts; test absent measurement cannot become zero balance.
- Original master acceptance: Statements derive from recognised facts and reconcile; no fabricated balances.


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
| CO-02 | root | currency valuation financial_math | Money representation and allocation | Currency supplies identity and denomination evidence; valuation supplies measurements; neither defines a second Money. | Allocate 1 across three recipients with explicit residual; sum equals 1. |
| CO-03 | currency | root market_data valuation internationalisation | Currency identity and denomination | Root holds opaque identity references without importing specialist registry; display symbols are not identity. | Reused code across two historical editions must not compare equal by code alone. |
| CO-04 | units | commodities financial_instruments valuation | Dimensional algebra and conversion | Commodity quality supplies context; Units owns conversion mathematics; no currency conversion via generic unit factor. | Reject addition of mass and volume without explicit contextual conversion. |
| CO-05 | root | units currency financial_math statistics actuarial valuation | Generic numerical approximation | One numerical algorithm family with precision and error evidence; specialist conventions remain local. | Nonterminating division without precision policy fails. |
| CO-09 | standards | jurisdiction valuation financial_instruments | Standards editions and provision references | No recognition policy or legal applicability engine; preserve edition and adoption references. | Withdrawn edition remains resolvable for historical evidence. |
| CO-11 | commodities | units market_data valuation | Commodity identity and quality specifications | Units owns conversions; Market Data owns observed prices; inventory owns holdings. | Grade mismatch prevents treating two quotes as interchangeable. |
| CO-13 | financial_instruments | contracts market_data valuation actuarial | Instrument-specific terms and identity | Contract primitives reused; no holdings, SPPI decision or pricing engine. | Two instruments with same label but distinct terms remain distinct. |
| CO-15 | financial_math | actuarial valuation | Financial discounting, compounding and solvers | Generic numerical algorithms delegated to root; specialist model decisions remain outside Common. | Multiple IRR roots returned explicitly, not arbitrary first root. |
| CO-16 | statistics | actuarial valuation financial_math | Probability, estimation and uncertainty | Financial conventions remain in Financial Math; model-specific assumptions remain with their owner. | Missing observations cannot become zero; invalid probability rejected. |
| CO-17 | actuarial | valuation financial_instruments | Life-contingent mathematical semantics | Use Statistics for probabilities and Financial Math for discounting; no insurance administration. | Survival probabilities and contingent cash flows reproduce under pinned assumptions. |
| CO-18 | market_data | currency valuation financial_instruments commodities | Observed quotes and market provenance | Currency owns identity; Banking approves rates; Valuation computes estimates. | Missing rate cannot become one; conflicting quotes retain provenance. |
| CO-19 | valuation | market_data financial_math statistics actuarial | Reusable valuation methods and result evidence | Consume observations and math; Accounting selects recognition policy; no authoritative posting. | Same pinned inputs and method reproduce result and error evidence. |
| CO-20 | root | currency units calendar jurisdiction classification standards internationalisation commodities financial_instruments contracts economic_events financial_math statistics actuarial market_data valuation | Canonical encoding, digest, identifiers and typed errors | Specialists define semantic payloads; root owns generic encoding and digest primitives; ledger owns commitment schema. | Locale change or map insertion order cannot alter canonical bytes; digest alone proves no authorization. |

### Qualification

For each applicable contract, locate existing definitions and consumers before implementation; compare semantics and historical encodings; select one implementation; retain compatibility adapters only when necessary; test the counterexample and consumer equivalence before removing duplicates. Unresolved package placement, original specialist clauses and actual source ownership remain blockers. Six-decimal journal interchange remains unchanged pending formal amendment. No ledger-core, Accounting, Database, Runtime or domain authority is transferred.


## Batch 14 — Semantic duplication and alias disposition register

Each DA entry identifies a potential overlapping responsibility, not a verified existing file or symbol. Destination labels are proposed module families relative to the named owner, not approved physical paths. Preserve all existing contracts, historical bytes and public interfaces until source discovery, equivalence tests and migration approval. Semantic consumption does not authorize Cargo imports; root remains independent of specialists.

| ID | Owner | Consumers | Potential duplicate | Canonical family | Preservation boundary | Acceptance counterexample |
|---|---|---|---|---|---|---|
| DA-01 | root | currency valuation financial_math | Money wrappers | monetary/representation | Preserve currency binding and exact amount; adapters cannot round. | Round-trip historical large and fractional amounts. |
| DA-04 | root | currency valuation financial_math | Rounding engines | numeric/rounding | Specialists select policy; root executes it. | Test positive and negative ties under each declared mode. |
| DA-05 | root | currency units valuation | Residual allocation algorithms | monetary/allocation | Money allocation uses exact totals; Units retains quantity-specific semantics using generic arithmetic. | Allocate negative and positive totals with stable tie ordering. |
| DA-06 | root | financial_math statistics actuarial valuation | Generic root solvers | numeric/approximation | Financial root selection and statistical estimation remain specialist policy. | Nonconvergence returns typed failure and bounds. |
| DA-07 | root | financial_math statistics actuarial valuation | Transcendental algorithms | numeric/approximation | No float fallback; retain precision and algorithm edition. | Check logarithm domain failure and bounded exp approximation. |
| DA-08 | root | statistics financial_math valuation | Generic exact sums | accumulation | Statistics owns estimators, not competing exact sum. | Permutation preserves exact sum. |
| DA-09 | currency | market_data internationalisation valuation | Currency code registries | identity/registry | Codes and symbols are aliases, not stable identity. | Reused historical code resolves only with edition/context. |
| DA-10 | currency | market_data valuation | Exchange pair orientation | conversion/rates | Market Data retains observation provenance; Banking approval remains external. | Reciprocal rate requires explicit precision and direction. |
| DA-12 | units | commodities valuation | Unit conversion tables | conversion/linear | Contextual density and quality evidence remain separate. | Reject mass-to-volume without contextual evidence. |
| DA-19 | standards | jurisdiction valuation financial_instruments | Standards edition lookup | editions/validity | Jurisdiction supplies legal context; Accounting selects applicable policy. | Withdrawn edition remains available historically. |
| DA-21 | commodities | market_data valuation units | Commodity grade definitions | grades/specifications | Market observations retain grade reference; Units handles conversion. | Different purity grades cannot be substituted silently. |
| DA-24 | financial_instruments | market_data valuation actuarial | Instrument terms and payoff descriptors | terms/cash_flows | Valuation evaluates payoff; Accounting classifies; no competing instrument identity. | Same ticker with distinct terms remains distinct. |
| DA-26 | financial_math | actuarial valuation | Discounting and compounding | time_value/discounting | Actuarial adds contingencies; Valuation selects method. | Same curve and convention yield same discount factor. |
| DA-27 | financial_math | valuation market_data | Curve interpolation | curves/interpolation | Market Data owns observed nodes, not interpolation authority. | Extrapolation without declared policy fails. |
| DA-28 | financial_math | actuarial valuation | Cash-flow present value | cash_flows/present_value | Cash-flow facts remain with source owner. | Irregular dated flows preserve date basis. |
| DA-29 | statistics | actuarial valuation | Probability distributions | distributions | Actuarial owns life-contingent interpretation. | Reject invalid probability and preserve tail error bound. |
| DA-30 | statistics | valuation actuarial | Sampling and simulation primitives | sampling/reproducibility | Specialists own model and scenario assumptions. | Pinned seed and algorithm reproduce sample sequence. |
| DA-31 | statistics | valuation financial_math | Statistical uncertainty | uncertainty/intervals | Numerical error remains root; valuation model uncertainty remains valuation. | Confidence interval cannot be presented as rounding error. |
| DA-32 | actuarial | valuation financial_instruments | Survival and mortality models | survival/transitions | Insurance and Pensions own business assumptions and decisions. | Survival remains monotone under valid single-decrement assumptions. |
| DA-33 | market_data | currency valuation financial_instruments commodities | Market quote provenance | observations/identity | Currency owns identity; Banking approves rates; no inferred price. | Conflicting quotes retain both sources. |
| DA-34 | valuation | financial_math statistics actuarial market_data | Measurement methodology and result evidence | methods/registry | No duplicate math or market registry; Accounting chooses recognition. | Pinned method and inputs reproduce estimate and uncertainty. |
| DA-35 | root | currency units calendar jurisdiction classification standards internationalisation commodities financial_instruments contracts economic_events financial_math statistics actuarial market_data valuation | Canonical encoding and digest | encoding/canonical and cryptography/digest | Specialists own schemas; ledger owns commitment schema and history. | Map order and locale do not change canonical bytes. |
| DA-36 | root | currency units calendar jurisdiction classification standards internationalisation commodities financial_instruments contracts economic_events financial_math statistics actuarial market_data valuation | Identifier and error primitives | primitives/identifiers and foundation/errors | Specialists own semantic validation; IDs never prove authority. | Invalid input cannot become default ID or zero. |

### Disposition gates

Record actual definitions, signatures, callers, historical formats and governing ADRs before classifying an overlap as identical, adapter-required, distinct semantics or unresolved. Only identical semantics may share implementation directly. Adapters must preserve errors and historical representation; distinct semantics remain separate. Unknown cases block removal. Test each counterexample, legacy round trips and consumer equivalence before deprecation. No physical alias or deletion is approved by this register. Six-decimal journal interchange remains unchanged; no internal monetary scale cap or floating-point fallback is introduced.


## Batch 15 — candidate physical inventory, tranche 1

Paths below are relative to `rust/crates/common/`. Root-internal specialist modules are a proposed placement under ADR-003/R1, not approved independent packages. Existing design-only directories remain unchanged. Entries are planning candidates, not observed files or implementation authorization. Earlier semantic contracts and DA dispositions control; conflicting candidates require later alias qualification. No original specialist document may be replaced by this supplement.

| Candidate path | Origin and responsibility seed |
|---|---|
| `src/valuation/approaches/cost.rs` | B6-VALUATION-05 — Generic replacement-cost and disposal-cost arithmetic with supplied evidence; Costing and Assets own business inputs. |
| `src/valuation/approaches/income.rs` | B6-VALUATION-04 — Delegate discounting and cash-flow arithmetic to Financial Math; specify terminal value, timing and scenario assumptions. |
| `src/valuation/approaches/market.rs` | B6-VALUATION-03 — Generic comparable-price and adjustment contracts; preserve source and adjustment evidence, no universal comparability assumptions. |
| `src/valuation/approaches/mod.rs` | Module declaration; no independent semantic implementation. |
| `src/valuation/history/mod.rs` | Module declaration; no independent semantic implementation. |
| `src/valuation/history/reproduction.rs` | B6-VALUATION-11 — Pin all inputs, method and algorithm versions, precision and reference editions; preserve old results and issue new revisions. |
| `src/valuation/inputs/evidence.rs` | B6-VALUATION-02 — Bind measurement subject, date, currency, unit, observations, assumptions and source editions. |
| `src/valuation/inputs/mod.rs` | Module declaration; no independent semantic implementation. |
| `src/valuation/measurement/hierarchy.rs` | B6-VALUATION-07 — Represent observable and unobservable input evidence and measurement hierarchy; Accounting owns applicable standards classification and recognition. |
| `src/valuation/measurement/mod.rs` | Module declaration; no independent semantic implementation. |
| `src/valuation/measurement/recoverable.rs` | B6-VALUATION-08 — Generic evidenced value-in-use and fair-value-less-disposal-cost results; Accounting owns impairment decisions and Group Accounting allocation. |
| `src/valuation/methods/mod.rs` | Module declaration; no independent semantic implementation. |
| `src/valuation/methods/registry.rs` | B6-VALUATION-01 — Versioned method identifiers, applicability, required inputs and model ownership; no dynamic unreviewed formula execution. |
| `src/valuation/mod.rs` | Module declaration; no independent semantic implementation. |
| `src/valuation/pricing/mod.rs` | Module declaration; no independent semantic implementation. |
| `src/valuation/pricing/options.rs` | B6-VALUATION-06 — Canonical reusable pricing interface with model assumptions and Greeks units; Statistics owns distributions and Financial Math owns discounting; specialist model relocation requires approval. |
| `src/valuation/results/mod.rs` | Module declaration; no independent semantic implementation. |
| `src/valuation/results/quantisation.rs` | B6-VALUATION-10 — Return currency-tagged estimate, numerical bounds, method and evidence references; explicit quantisation only under supplied policy. |
| `src/valuation/uncertainty/mod.rs` | Module declaration; no independent semantic implementation. |
| `src/valuation/uncertainty/sensitivity.rs` | B6-VALUATION-09 — Separate numerical enclosure, market uncertainty and model sensitivity; delegate generic statistics and derivative algorithms. |
| `test_vectors/valuation/vectors.json` | Portable versioned input/output and typed failure vectors for specialist contracts. |
| `tests/valuation/contracts.rs` | Positive, negative and boundary cases for B6-VALUATION-01, B6-VALUATION-02, B6-VALUATION-03, B6-VALUATION-04, B6-VALUATION-05, B6-VALUATION-06, B6-VALUATION-07, B6-VALUATION-08, B6-VALUATION-09, B6-VALUATION-10, B6-VALUATION-11. |

All source candidates require specific necessity, visibility, prerequisites and counterexamples before approval. Nested test modules must be wired into the root conformance harness; no empty module or duplicate algorithm is authorized.


## Batch 16 — physical inventory corrections and supporting contracts

This register supersedes candidate paths only, not prior semantic obligations. All paths remain relative to rust/crates/common; no physical files are created or deleted.

| Prior candidate | Canonical candidate | Preservation rule |
|---|---|---|

| New candidate | Required content and acceptance boundary |
|---|---|
| `specifications/valuation/MEASUREMENT-MODELS.md` | Specify method inputs, assumptions, sensitivity and reproduction without recognition or posting. |

All new specifications are planned files, not completed standalone specifications. Nested test paths must be explicitly declared by their harness; root conformance and specialist harnesses must not execute the same cases twice. Bench and example candidates require executable assertions and approved dependency configuration.

### Current canonical candidate paths

- `specifications/valuation/MEASUREMENT-MODELS.md`
- `src/valuation/approaches/cost.rs`
- `src/valuation/approaches/income.rs`
- `src/valuation/approaches/market.rs`
- `src/valuation/approaches/mod.rs`
- `src/valuation/history/mod.rs`
- `src/valuation/history/reproduction.rs`
- `src/valuation/inputs/evidence.rs`
- `src/valuation/inputs/mod.rs`
- `src/valuation/measurement/hierarchy.rs`
- `src/valuation/measurement/mod.rs`
- `src/valuation/measurement/recoverable.rs`
- `src/valuation/methods/mod.rs`
- `src/valuation/methods/registry.rs`
- `src/valuation/mod.rs`
- `src/valuation/pricing/mod.rs`
- `src/valuation/pricing/options.rs`
- `src/valuation/results/mod.rs`
- `src/valuation/results/quantisation.rs`
- `src/valuation/uncertainty/mod.rs`
- `src/valuation/uncertainty/sensitivity.rs`
- `test_vectors/valuation/vectors.json`
- `tests/valuation/contracts.rs`


## Batch 25 — individual specialist source contracts

### FC-381 — `src/valuation/approaches/cost.rs`

- **Responsibility:** Evaluate supplied cost approach model
- **Inputs:** Replacement cost, deterioration evidence, units, currency
- **Outputs:** Qualified measurement and assumptions
- **Invariant:** No implicit depreciation or accounting posting
- **Failure:** Missing adjustment evidence
- **Semantic prerequisite:** Common Money; Units; inputs/evidence.rs
- **Acceptance:** Cost 100 less qualified adjustment 20 equals 80

### FC-382 — `src/valuation/approaches/income.rs`

- **Responsibility:** Evaluate income approach using shared financial mathematics
- **Inputs:** Forecast cash flows, discount basis, terminal assumptions
- **Outputs:** Present value with uncertainty evidence
- **Invariant:** No duplicate discount engine
- **Failure:** Missing factor or incompatible currency
- **Semantic prerequisite:** Financial Mathematics; inputs/evidence.rs
- **Acceptance:** 100 at factor 4/5 yields 80

### FC-383 — `src/valuation/approaches/market.rs`

- **Responsibility:** Evaluate comparable market approach
- **Inputs:** Qualified comparables, adjustment model, measurement basis
- **Outputs:** Measurement and comparable references
- **Invariant:** No invented comparable or automatic midpoint
- **Failure:** Missing comparable or adjustment evidence
- **Semantic prerequisite:** Market Data; inputs/evidence.rs
- **Acceptance:** Unqualified comparable excluded with reason

### FC-384 — `src/valuation/approaches/mod.rs`

- **Responsibility:** Declare and curate valuation/approaches module
- **Inputs:** Qualified child declarations: src/valuation/approaches/cost.rs, src/valuation/approaches/income.rs, src/valuation/approaches/market.rs
- **Outputs:** Reviewed module namespace
- **Invariant:** No independent algorithms or blanket exports
- **Failure:** Missing or duplicate child declaration
- **Semantic prerequisite:** src/valuation/approaches/cost.rs; src/valuation/approaches/income.rs; src/valuation/approaches/market.rs
- **Acceptance:** Compile checks resolve each child once and reject private imports

### FC-385 — `src/valuation/history/mod.rs`

- **Responsibility:** Declare and curate valuation/history module
- **Inputs:** Qualified child declarations: src/valuation/history/reproduction.rs
- **Outputs:** Reviewed module namespace
- **Invariant:** No independent algorithms or blanket exports
- **Failure:** Missing or duplicate child declaration
- **Semantic prerequisite:** src/valuation/history/reproduction.rs
- **Acceptance:** Compile checks resolve each child once and reject private imports

### FC-386 — `src/valuation/history/reproduction.rs`

- **Responsibility:** Reproduce historical measurement from pinned evidence
- **Inputs:** Model edition, input snapshot, precision and policy
- **Outputs:** Reproduced result or explicit mismatch
- **Invariant:** No substitution of latest observation
- **Failure:** Unavailable edition or digest mismatch
- **Semantic prerequisite:** methods/registry.rs; inputs/evidence.rs; Common encoding
- **Acceptance:** Later quote cannot change pinned historical result

### FC-387 — `src/valuation/inputs/evidence.rs`

- **Responsibility:** Bind measurement inputs and assumptions
- **Inputs:** Observation references, currency, units, dates, model assumptions
- **Outputs:** Qualified input snapshot
- **Invariant:** Missing distinct from zero; no future leakage
- **Failure:** Missing required evidence or incompatible basis
- **Semantic prerequisite:** Market Data; Currency; Units; Calendar
- **Acceptance:** Missing discount rate fails rather than zero

### FC-388 — `src/valuation/inputs/mod.rs`

- **Responsibility:** Declare and curate valuation/inputs module
- **Inputs:** Qualified child declarations: src/valuation/inputs/evidence.rs
- **Outputs:** Reviewed module namespace
- **Invariant:** No independent algorithms or blanket exports
- **Failure:** Missing or duplicate child declaration
- **Semantic prerequisite:** src/valuation/inputs/evidence.rs
- **Acceptance:** Compile checks resolve each child once and reject private imports

### FC-389 — `src/valuation/measurement/hierarchy.rs`

- **Responsibility:** Classify input observability under supplied measurement policy
- **Inputs:** Input evidence, hierarchy edition, significance rule
- **Outputs:** Classification and rationale
- **Invariant:** No universal hierarchy across standards
- **Failure:** Missing policy or unresolved significance
- **Semantic prerequisite:** Standards; inputs/evidence.rs
- **Acceptance:** Significant unobservable input cannot be labelled observable solely by other inputs

### FC-390 — `src/valuation/measurement/mod.rs`

- **Responsibility:** Declare and curate valuation/measurement module
- **Inputs:** Qualified child declarations: src/valuation/measurement/hierarchy.rs, src/valuation/measurement/recoverable.rs
- **Outputs:** Reviewed module namespace
- **Invariant:** No independent algorithms or blanket exports
- **Failure:** Missing or duplicate child declaration
- **Semantic prerequisite:** src/valuation/measurement/hierarchy.rs; src/valuation/measurement/recoverable.rs
- **Acceptance:** Compile checks resolve each child once and reject private imports

### FC-391 — `src/valuation/measurement/recoverable.rs`

- **Responsibility:** Compare qualified recoverable amount candidates under supplied policy
- **Inputs:** Value in use, fair value less disposal costs, policy edition
- **Outputs:** Selected amount and basis
- **Invariant:** No accounting impairment decision
- **Failure:** Incompatible currency or missing required measure
- **Semantic prerequisite:** approaches/income.rs; approaches/market.rs; Standards
- **Acceptance:** Under max rule 80 and 90 select 90

### FC-392 — `src/valuation/methods/mod.rs`

- **Responsibility:** Declare and curate valuation/methods module
- **Inputs:** Qualified child declarations: src/valuation/methods/registry.rs
- **Outputs:** Reviewed module namespace
- **Invariant:** No independent algorithms or blanket exports
- **Failure:** Missing or duplicate child declaration
- **Semantic prerequisite:** src/valuation/methods/registry.rs
- **Acceptance:** Compile checks resolve each child once and reject private imports

### FC-393 — `src/valuation/methods/registry.rs`

- **Responsibility:** Resolve versioned measurement method definitions
- **Inputs:** Method ID, edition, applicability evidence
- **Outputs:** Qualified method descriptor
- **Invariant:** No automatic substitution of method
- **Failure:** Unknown edition or incompatible scope
- **Semantic prerequisite:** Common identifiers and versions; Standards
- **Acceptance:** Unknown method fails explicitly

### FC-394 — `src/valuation/mod.rs`

- **Responsibility:** Declare and curate valuation module
- **Inputs:** Qualified child declarations: src/valuation/approaches/mod.rs, src/valuation/history/mod.rs, src/valuation/inputs/mod.rs, src/valuation/measurement/mod.rs, src/valuation/methods/mod.rs, src/valuation/pricing/mod.rs, src/valuation/results/mod.rs, src/valuation/uncertainty/mod.rs
- **Outputs:** Reviewed module namespace
- **Invariant:** No independent algorithms or blanket exports
- **Failure:** Missing or duplicate child declaration
- **Semantic prerequisite:** src/valuation/approaches/mod.rs; src/valuation/history/mod.rs; src/valuation/inputs/mod.rs; src/valuation/measurement/mod.rs; src/valuation/methods/mod.rs; src/valuation/pricing/mod.rs; src/valuation/results/mod.rs; src/valuation/uncertainty/mod.rs
- **Acceptance:** Compile checks resolve each child once and reject private imports

### FC-395 — `src/valuation/pricing/mod.rs`

- **Responsibility:** Declare and curate valuation/pricing module
- **Inputs:** Qualified child declarations: src/valuation/pricing/options.rs
- **Outputs:** Reviewed module namespace
- **Invariant:** No independent algorithms or blanket exports
- **Failure:** Missing or duplicate child declaration
- **Semantic prerequisite:** src/valuation/pricing/options.rs
- **Acceptance:** Compile checks resolve each child once and reject private imports

### FC-396 — `src/valuation/pricing/options.rs`

- **Responsibility:** Evaluate qualified option pricing model
- **Inputs:** Instrument terms, market inputs, model edition, precision
- **Outputs:** Price or certified bounds
- **Invariant:** Payoff distinct from model price
- **Failure:** Invalid model domain or missing volatility
- **Semantic prerequisite:** Financial Instruments; Financial Mathematics; Statistics; inputs/evidence.rs
- **Acceptance:** At expiry call payoff equals max(spot-strike,0)

### FC-397 — `src/valuation/results/mod.rs`

- **Responsibility:** Declare and curate valuation/results module
- **Inputs:** Qualified child declarations: src/valuation/results/quantisation.rs
- **Outputs:** Reviewed module namespace
- **Invariant:** No independent algorithms or blanket exports
- **Failure:** Missing or duplicate child declaration
- **Semantic prerequisite:** src/valuation/results/quantisation.rs
- **Acceptance:** Compile checks resolve each child once and reject private imports

### FC-398 — `src/valuation/results/quantisation.rs`

- **Responsibility:** Apply explicit result quantisation through shared arithmetic
- **Inputs:** Measurement interval, quantum, rounding rule
- **Outputs:** Rounded result and residual or unresolved
- **Invariant:** No hidden rounding
- **Failure:** Bounds span different rounded values
- **Semantic prerequisite:** Common monetary and rounding
- **Acceptance:** Interval straddling rounding boundary remains unresolved

### FC-399 — `src/valuation/uncertainty/mod.rs`

- **Responsibility:** Declare and curate valuation/uncertainty module
- **Inputs:** Qualified child declarations: src/valuation/uncertainty/sensitivity.rs
- **Outputs:** Reviewed module namespace
- **Invariant:** No independent algorithms or blanket exports
- **Failure:** Missing or duplicate child declaration
- **Semantic prerequisite:** src/valuation/uncertainty/sensitivity.rs
- **Acceptance:** Compile checks resolve each child once and reject private imports

### FC-400 — `src/valuation/uncertainty/sensitivity.rs`

- **Responsibility:** Evaluate measurement sensitivity under named perturbations
- **Inputs:** Model, base inputs, parameter changes, uncertainty method
- **Outputs:** Scenario results and sensitivity evidence
- **Invariant:** Numerical error distinct from model uncertainty
- **Failure:** Invalid perturbation or nonconvergence
- **Semantic prerequisite:** Financial Mathematics; Statistics; methods/registry.rs
- **Acceptance:** Linear model slope reproduces exact coefficient


## Batch 26 — Supporting file contracts

### FC-467 — `specifications/valuation/MEASUREMENT-MODELS.md`

- **Responsibility:** Maintain normative design for MEASUREMENT-MODELS.md
- **Inputs:** Controlling Common contracts, retained historical requirements and reviewed amendments
- **Outputs:** Versioned specification with Measurement contract; Approaches; Measurement policy and uncertainty; Acceptance and failure
- **Invariant:** No silent loss of earlier requirements; no implementation claim
- **Failure:** Unresolved conflict or missing original evidence blocks replacement
- **Semantic prerequisite:** Common ownership register; applicable FC contracts
- **Acceptance:** Document exists in archive; SHA-256 verified; normative changes traceable; 100 times discount factor 4/5 equals 80; ambiguous rounding interval unresolved

### FC-468 — `test_vectors/valuation/vectors.json`

- **Responsibility:** Portable independent oracle dataset for valuation
- **Inputs:** Pinned convention edition, exact inputs and independent expected outcomes
- **Outputs:** Versioned JSON cases with stable IDs and typed expected results
- **Invariant:** No float values for numerical quantities; no self-generated oracle
- **Failure:** Unknown edition, missing expected outcome or digest mismatch
- **Semantic prerequisite:** conformance/PORTABLE-CONFORMANCE.md; test_vectors/manifest.json
- **Acceptance:** 100 times discount factor 4/5 equals 80; ambiguous rounding interval unresolved

### FC-469 — `tests/valuation/contracts.rs`

- **Responsibility:** Execute valuation positive, negative and boundary contracts
- **Inputs:** Pinned vectors and public qualified interfaces
- **Outputs:** Per-case assertions and explicit failure evidence
- **Invariant:** No skipped required case or duplicate registration
- **Failure:** Mismatch, missing case or unsupported required capability
- **Semantic prerequisite:** conformance/PORTABLE-CONFORMANCE.md; tests/specialists.rs
- **Acceptance:** 100 times discount factor 4/5 equals 80; ambiguous rounding interval unresolved


## Batch 27 — Initial requirement traceability

See `assurance/REQUIREMENT-TRACEABILITY.md` in the Common archive root. Component `valuation` has 23 candidate file contracts in the reverse index. Links are review scopes, not proof of individual requirement satisfaction. Original acceptance and ownership remain controlling.


## Batch 28 — Semantic traceability supplement

Component-qualified identifiers disambiguate earlier local contract IDs from collective ownership IDs. Exact candidate path matches are proposed implementation anchors, not evidence of source equivalence. Original requirements and counterexamples remain controlling.

| Contract | Candidate path | FC | Original responsibility | Acceptance obligation |
|---|---|---|---|---|
| valuation:B6-VALUATION-05 | `src/valuation/approaches/cost.rs` | FC-381 | Generic replacement-cost and disposal-cost arithmetic with supplied evidence; Costing and Assets own business inputs. | Verify supplied evidence and reject missing or incompatible required inputs; detailed independent oracle pending. |
| valuation:B6-VALUATION-04 | `src/valuation/approaches/income.rs` | FC-382 | Delegate discounting and cash-flow arithmetic to Financial Math; specify terminal value, timing and scenario assumptions. | Verify supplied evidence and reject missing or incompatible required inputs; detailed independent oracle pending. |
| valuation:B6-VALUATION-03 | `src/valuation/approaches/market.rs` | FC-383 | Generic comparable-price and adjustment contracts; preserve source and adjustment evidence, no universal comparability assumptions. | Verify supplied evidence and reject missing or incompatible required inputs; detailed independent oracle pending. |
| valuation:B6-VALUATION-11 | `src/valuation/history/reproduction.rs` | FC-386 | Pin all inputs, method and algorithm versions, precision and reference editions; preserve old results and issue new revisions. | Verify supplied evidence and reject missing or incompatible required inputs; detailed independent oracle pending. |
| valuation:B6-VALUATION-02 | `src/valuation/inputs/evidence.rs` | FC-387 | Bind measurement subject, date, currency, unit, observations, assumptions and source editions. | Verify supplied evidence and reject missing or incompatible required inputs; detailed independent oracle pending. |
| valuation:B6-VALUATION-07 | `src/valuation/measurement/hierarchy.rs` | FC-389 | Represent observable and unobservable input evidence and measurement hierarchy; Accounting owns applicable standards classification and recognition. | Verify supplied evidence and reject missing or incompatible required inputs; detailed independent oracle pending. |
| valuation:B6-VALUATION-08 | `src/valuation/measurement/recoverable.rs` | FC-391 | Generic evidenced value-in-use and fair-value-less-disposal-cost results; Accounting owns impairment decisions and Group Accounting allocation. | Verify supplied evidence and reject missing or incompatible required inputs; detailed independent oracle pending. |
| valuation:B6-VALUATION-01 | `src/valuation/methods/registry.rs` | FC-393 | Versioned method identifiers, applicability, required inputs and model ownership; no dynamic unreviewed formula execution. | Verify supplied evidence and reject missing or incompatible required inputs; detailed independent oracle pending. |
| valuation:B6-VALUATION-06 | `src/valuation/pricing/options.rs` | FC-396 | Canonical reusable pricing interface with model assumptions and Greeks units; Statistics owns distributions and Financial Math owns discounting; specialist model relocation requires approval. | Verify supplied evidence and reject missing or incompatible required inputs; detailed independent oracle pending. |
| valuation:B6-VALUATION-10 | `src/valuation/results/quantisation.rs` | FC-398 | Return currency-tagged estimate, numerical bounds, method and evidence references; explicit quantisation only under supplied policy. | Verify supplied evidence and reject missing or incompatible required inputs; detailed independent oracle pending. |
| valuation:B6-VALUATION-09 | `src/valuation/uncertainty/sensitivity.rs` | FC-400 | Separate numerical enclosure, market uncertainty and model sensitivity; delegate generic statistics and derivative algorithms. | Verify supplied evidence and reject missing or incompatible required inputs; detailed independent oracle pending. |

## Batch 89 — Valuation initial closure review

See `common/rust/crates/common/assurance/VALUATION-ORIGINAL-CLOSURE-REVIEW.md` (archive-root path). Existing FC-381–400 selected anchors and FC-467–469 retained; 23 candidate bindings pending. Measurement composition belongs to Valuation; generic mathematics, statistics, actuarial models, observations and accounting recognition remain separate. Twelve proposed acceptance vectors, no execution. Fresh original opening review only; consumer source and full clauses pending. No register status or dependency edge changed. Initial specialist reviews: 13 of 16. D4 unverified.
