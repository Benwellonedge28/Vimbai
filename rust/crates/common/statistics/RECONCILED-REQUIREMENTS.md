> **Second half of the design, not a rival to it.** [STATISTICS-DESIGN.md](RECONCILED-REQUIREMENTS.md) governs the scope, file paths and module layout. This file adds the reconciled requirements, interfaces and acceptance cases. Any "authoritative", "replacement" or "candidate" wording below describes an earlier proposal. Paths beginning `common/rust/crates/common/` were moved; see [where each file went](../docs/MOVED-FILES.md).

# Statistics — consolidated authoritative design candidate

Batch 342. Archive-first consolidation; original repository feature confirmation pending. Not frozen, implemented or D4-qualified. Controlling master registers and ADR-003/R1 prevail over historical proposals below. No new edges or signatures admitted. Historical consumer audits are migration evidence, not provider prerequisites. No consumer registry, reverse domain dependency, subscription gate or mandatory external service. Root-internal semantic modules remain default pending packaging approval.

## Controlling functional responsibilities

| FC | Relative logical path | Contract semantics |
|---|---|---|
|327|aggregation/scenarios.rs|Compatible units, scenario identity, explicit nonnegative weights, exact weighted aggregation; missing weights not zero.|
|329|descriptive/moments.rs|Exact sums and centered moments where representable; population/sample denominators explicit; empty and insufficient sample typed.|
|330|distributions/continuous.rs|CDF, survival and log tails independently stable; parameter validation and bounded approximation.|
|331|distributions/discrete.rs|Support and mass validation; exact rational probabilities where possible; truncation distinct from complete mass.|
|334|estimation/regression.rs|Rank and conditioning evidence, residual diagnostics; generic matrix solver ownership conditional.|
|336|forecasting/time_series.rs|Pinned training cutoff, ordered observations, explicit irregular sampling and missingness; no future leakage.|
|339|probability/weights.rs|Probability bounds, nonnegative weights, nonzero total; explicit normalization, no clipping.|
|341|ranking/quantiles.rs|Versioned rank and interpolation convention; empty sample undefined.|
|343|sampling/reproducibility.rs|Pinned generator edition, seed, stream and stable draw indices; partition-independent replay under declared policy.|
|344|uncertainty/intervals.rs|Separate confidence, prediction and numerical enclosure; assumptions and coverage explicit.|

Statistics owns generic statistical semantics, not Money, financial equations, actuarial assumptions, valuation pricing, risk decisions, accounting recognition or ledger commitment. Generic algorithms reuse qualified Common providers. No arbitrary business caps; explicit work and precision budgets, cancellation and incomplete outcomes. Safe Rust; no new floating-point implementation. Historical normal.rs evidence is retained, not a fresh source audit. All fourteen statistical G3 routes remain open. Existing signatures and facade contracts remain controlling. The 9604 historical Fraction assertions are reference arithmetic only, not Rust qualification.

## Retained source evidence and specifications

The following archive documents are reproduced verbatim for consolidation. Their historical status, proposed APIs, consumer audits and acceptance claims are not current admission decisions. In conflicts, the controlling master and preceding requirements prevail. Original documents remain unchanged in the archive.


---

## Retained evidence: specifications/statistics/STATISTICAL-MODELS.md

# Statistical mathematical models

Status: proposed normative design; not source verification or approved API. Governing Common ownership and exact numerical specifications apply.

## Observation and probability contract
Observations bind units, missingness, provenance and sampling design. Missing is not zero. Weights are nonnegative and sum to one exactly or with certified evidence; normalization is explicit. Discrete probabilities use rational arithmetic where possible. Continuous CDFs require bounded approximations, monotonicity and probability bounds. Density is not probability mass.

## Estimation and uncertainty
Mean is sum(w*x)/sum(w); population variance is sum(w*(x-mean)^2)/sum(w). Sample variance requires a declared sampling and degrees-of-freedom convention. Quantiles pin interpolation edition. Regression reports rank deficiency, residual diagnostics and model assumptions; no fabricated coefficients. Forecasts pin training cutoff, horizon and missing-data policy; prevent future leakage. Confidence, prediction and numerical error intervals remain distinct.

## Reproducible sampling
Pin algorithm edition, seed, stream and draw index. Partitioning must not change assigned draws. Simulation randomness is not cryptographic randomness. Scenario aggregation requires compatible units and qualified weights. Explicit resource budgets and convergence evidence govern approximation; exhausted computations cannot claim completion.

## Qualification
Mean of 1 and 3 is 2; population variance is 1; empty sample fails; fair binary mass is 1/2; singular regression reports rank deficiency; quantile midpoint of 1 and 3 is 2. Test invalid weights, tail accuracy, deterministic replay, missing observations and model revision. Statistics owns generic estimation, not financial risk decisions or actuarial assumptions.

## Batch 46 refinement
See [ESTIMATION-AND-REPLAY-CONTRACT](docs/specifications/ESTIMATION-AND-REPLAY-CONTRACT.md) for the proposed interface and qualification obligations.


## Batch 54 — Financial semantics reconciliation

See `common/rust/crates/common/assurance/FINANCIAL-SEMANTICS-QUALIFICATION.md` for pinned source evidence and FS-01–10. Probability primitives require stable tails and independent accuracy vectors; pricing is a separate owner.


## Batch 107 — statistical and actuarial refinement
See `assurance/STATISTICAL-ACTUARIAL-INTERFACE-CLOSURE.md` for 18 individual contract dispositions, source evidence and 194 reference checks. Preserve distinct probability and monetary types, stable tail interfaces, immutable assumption editions and explicit incomplete results. No Rust tests, new dependency edges or D4 promotion. Baseline 300 findings, 487 contracts, 573 provisional edges and 187 incomplete contracts retained.


---

## Retained evidence: specifications/statistics/ESTIMATION-AND-REPLAY-CONTRACT.md

# Estimation And Replay Contract

Batch 46 — proposed normative design; not implemented or D4-qualified.

## Evidence and scope
Repository `Benwellonedge28/Vimbai`, commit `a8b5ac33941a5a008718c45c6771f0d78de503d3`, original `rust/crates/common/statistics/STATISTICS-DESIGN.md`, blob `d6f6ec08794d816bc2df50b6aaa7f3f7174bb1b3`. Opening sections inspected; complete semantic comparison pending. This extends `STATISTICAL-MODELS.md` without replacing its requirements or renumbering the original registers.

## Interface and authority
Accept versioned observations, unit, missingness policy, estimator edition, weights, seed and stream mapping where applicable. Return estimate, uncertainty type, effective sample size and diagnostics. Partition-independent simulation uses stable draw indices; reduction uses declared canonical ordering or exact accumulators.

## Execution and failure semantics
Use Safe Rust and explicit caller-supplied resource and precision contexts. Canonical input evidence must include algorithm edition and dependency editions. Reject incompatible units and currencies unless explicit conversion evidence is supplied. Distinguish missing input, invalid input, unsupported method, nonconvergence, cancellation and exhausted resources. Never convert failure into zero. Persist no authoritative financial records; orchestration and storage remain external. Historical replay must not consult mutable latest data.

## Acceptance obligations
For observations 1 and 3, mean 2 and population variance 1. Reject negative weights, zero total weight and singular regression without a declared remedy. Replay identical draw indices across partitions. Reject observations recorded after training cutoff.

Test cancellation, resource exhaustion, invalid evidence, numerical ambiguity and deterministic replay. Qualification requires independent reference vectors, cross-platform tests and recorded evidence; these tests are specified, not executed.


---

## Retained evidence: assurance/STATISTICS-ORIGINAL-CLOSURE-REVIEW.md

# Batch 91 — Statistics original closure review

Status: proposed design qualification, not implementation or D4 certification.

## Evidence
Repository Benwellonedge28/Vimbai, pinned commit a8b5ac33941a5a008718c45c6771f0d78de503d3. Fresh retrieval of rust/crates/common/statistics/STATISTICS-DESIGN.md, blob d6f6ec08794d816bc2df50b6aaa7f3f7174bb1b3; opening 15,000 characters reviewed. Historical consumer findings refer to cd3725ea420d7ba3d669d08861957dec7d56bc80 and were not independently rechecked this batch.

## Ownership and migration
Statistics owns general distributions, estimation, regression, sampling, forecasting, simulation, survival analysis and mergeable statistical summaries. Actuarial owns mortality and pension assumptions; Valuation owns pricing models; Financial Mathematics owns financial rates; Risk owns confidence policy and exposure interpretation; Runtime owns distributed execution; Accounting owns recognition. No Ledger Core changes. Extract probability functions from normal.rs through compatibility adapters; pricing remains with Valuation and JSON decoding with boundary adapters. Reconcile market_risk/var.rs historical fixed diversification and ignored correlations/confidence through validated covariance and explicit quantile contracts. Generic numerical solver allocation remains pending. No new dependency edges admitted.

## Numerical and distributed contract
Declare sample versus population estimators, missing-data policy, weighting, quantile convention, confidence level, numerical representation and method edition. Empty samples, undefined ratios, invalid probabilities, nonfinite inputs and singular models must return typed outcomes. Validate covariance symmetry and positive semidefiniteness under declared tolerance; never silently repair matrices. Use stable centered or compensated accumulation, mergeable count/mean/second-moment summaries with checked counts, and deterministic partition ordering or declared error bounds. Simulation pins generator algorithm, seed, stream partition, model and draw count; statistical randomness is not cryptographic entropy. Preserve dataset identity, cutoff, exclusions and provenance. Runtime supplies cancellation and resource budgets; partial results explicitly marked incomplete, never authoritative. Forecasts and confidence intervals are conditional on assumptions, not guarantees. Protect sensitive inputs through existing security and storage boundaries.

## Proposed acceptance vectors (not executed)
| ID | Input | Expected |
|---|---|---|
| STQ-01 | [1,2,3] | mean 2, population variance 2/3, sample variance 1 |
| STQ-02 | empty sample | undefined, not zero |
| STQ-03 | singleton sample variance | undefined |
| STQ-04 | [1,missing,3] | explicit missing policy; exclusion gives mean 2 and count 2 |
| STQ-05 | normal CDF at 0 | 0.5 within declared tolerance |
| STQ-06 | normal survival at 10 | positive approximately 7.619853e-24; avoid subtraction cancellation |
| STQ-07 | constant variable correlation | undefined |
| STQ-08 | correlation matrix [[1,2],[2,1]] | reject invalid matrix |
| STQ-09 | equal unit exposures, variances 1, correlation 0 versus 1 | portfolio variance 2 versus 4 |
| STQ-10 | standard normal quantiles 0.95 and 0.99 | approximately 1.644854 and 2.326348 |
| STQ-11 | merge [1,2] and [3,4] | count 4, mean 2.5, population variance 1.25 |
| STQ-12 | simulation replay or exhausted budget | same declared stream on replay; typed incomplete on exhaustion |

## Register continuity and admission
Existing OVL, CO, DA and FC registers unchanged. Bind vectors individually after path and prerequisite verification. See specifications/statistics/STATISTICAL-MODELS.md and ESTIMATION-AND-REPLAY-CONTRACT.md. Full clause comparison, fresh consumer audit, dependency approval and executable qualification pending. No source changes.


---

## Retained evidence: assurance/STATISTICAL-ACTUARIAL-INTERFACE-CLOSURE.md

# Batch 107 — Statistical and actuarial interface closure

Design refinement only. Pinned repository commit a8b5ac33941a5a008718c45c6771f0d78de503d3; freshly inspected complete common/src/normal.rs, blob 659c69aa78b9b26481d995fbf38203db360ca914. The existing CDF computes 0.5*(1+erf(x/sqrt(2))), losing small negative tails through cancellation. The test at -6 permits zero. erf uses fixed iteration and threshold policies; its comment claims compensation but the loop simply adds terms. Black-Scholes functions share this module and lack explicit domain validation; payload_text conflates absent and invalid strings. Preserve consolidation, migrate distributions to Statistics, pricing to Valuation and payload decoding to Wire or approved boundary. No fresh actuarial consumer source inspected.

## Individual dispositions (proposed, not verified)

- FC-327 `src/statistics/aggregation/scenarios.rs`: Scenario weights must be nonnegative, explicitly normalized or rejected; retain scenario identity.

- FC-329 `src/statistics/descriptive/moments.rs`: Exact sums and central moments where representable; distinguish population and sample denominators; empty and singleton cases typed.

- FC-330 `src/statistics/distributions/continuous.rs`: Separate CDF, survival and log-tail interfaces; validate parameters and report approximation bounds.

- FC-331 `src/statistics/distributions/discrete.rs`: Validate support and mass conservation; distinguish truncation from complete mass.

- FC-334 `src/statistics/estimation/regression.rs`: Rank deficiency and conditioning explicit; generic linear algebra owner remains open.

- FC-336 `src/statistics/forecasting/time_series.rs`: Preserve time ordering, missing observations and training cutoff; no future leakage.

- FC-339 `src/statistics/probability/weights.rs`: Probability in [0,1]; exact normalization and residual evidence; no silent clipping.

- FC-341 `src/statistics/ranking/quantiles.rs`: Quantile convention and interpolation version required; empty sample undefined.

- FC-343 `src/statistics/sampling/reproducibility.rs`: Record generator algorithm, seed, stream partition and draw order; reproducible independent of scheduling under declared policy.

- FC-344 `src/statistics/uncertainty/intervals.rs`: Distinguish confidence, prediction and numerical enclosure; coverage and assumptions explicit.

- FC-346 `src/actuarial/annuities/life_contingent.rs`: Life-contingent annuity timing and survival basis explicit; delegate discounting.

- FC-348 `src/actuarial/assumptions/editions.rs`: Immutable assumption edition with effective and recorded cutoffs; no implicit latest.

- FC-350 `src/actuarial/cash_flows/contingencies.rs`: Signed contingent cash flows with event probability and timing; no recognition or posting.

- FC-352 `src/actuarial/experience/assumption_changes.rs`: Separate actual zero from missing experience; reconcile assumption changes against pinned prior basis.

- FC-355 `src/actuarial/life_tables/validation.rs`: Validate ages, probabilities, exposure basis and decrement convention; reject inconsistent rows.

- FC-358 `src/actuarial/models/projection.rs`: Projection pins table, model, assumptions and financial curve; incomplete resource outcome not final.

- FC-359 `src/actuarial/results/assurance.rs`: Return model evidence, approximation bounds and completeness; not an audit opinion.

- FC-362 `src/actuarial/survival/transitions.rs`: Competing decrement probabilities must share basis; transition rows conserve mass; survival product exact where possible.

## Ownership and failure
Statistics owns generic distributions, estimation and sampling; Actuarial owns life-contingent assumptions and projections; Financial Mathematics owns discounting; Money owns exact amounts; Valuation owns measurement; domains own administration; Accounting owns recognition; Ledger Core owns commitment. Generic linear algebra ownership remains unresolved. Missing tables, invalid probabilities, ambiguous decrement bases, nonconvergence and exhausted budgets return typed incomplete or invalid outcomes, never zero or a posting instruction. Historical replay pins input data, model, seed, algorithm and assumption edition. No new edges admitted.

## Executed reference checks
121 two-period survival conservation cases with probabilities 0 through 1 in tenths; 66 competing decrement pairs with total at most 1; seven positive normal survival checks at z=0,1,2,4,6,8,10 using Python erfc. Total 194 assertions groups passed. These are reference identities, not Rust tests or accuracy certification. At z=10 the reference survival is approximately 7.619853e-24; computing 1-CDF in binary64 can yield zero. Proposed additional vectors: empty sample undefined, singleton sample variance undefined, constant correlation undefined, non-PSD covariance rejected, missing life table unavailable, actual zero preserved, invalid decrement sum 1.1 rejected, resource exhaustion incomplete, deterministic simulation replay. No readiness promotion.


---

## Retained evidence: assurance/INDIVIDUAL-STATISTICAL-PREREQUISITES.md

# Batch 158 — Statistical prerequisites

Archive-based assessment; no fresh source. All anchors remain open.

## FC-327 — Common accumulation

Original: | FC-327 `src/statistics/aggregation/scenarios.rs` | Common accumulation → provider candidate: FC-111 src/accumulation/mod.rs | 107 | Bind exact export of FC-111 `src/accumulation/mod.rs`; prove Common accumulation semantics with valid and invalid input; compile consumer with declared features. |

Candidate FC-069 `src/accumulation/sum.rs`. Weighted scenario totals use exact sums; reject missing weights and incompatible currencies; preserve scenario identity. Acceptance: typed failures, explicit resource budget, independent vectors and consumer compilation; original facade or provider remains subject to qualification.

## FC-329 — Common rational

Original: | FC-329 `src/statistics/descriptive/moments.rs` | Common rational → provider candidate: FC-008 src/numeric/fractions/rational.rs | 101, 107 | Bind exact export of FC-008 `src/numeric/fractions/rational.rs`; prove Common rational semantics with valid and invalid input; compile consumer with declared features. |

Candidate FC-008 `src/numeric/fractions/rational.rs`. Compute exact mean and central moments; distinguish population and sample denominators. Acceptance: typed failures, explicit resource budget, independent vectors and consumer compilation; original facade or provider remains subject to qualification.

## FC-329 — accumulation

Original: | FC-329 `src/statistics/descriptive/moments.rs` | accumulation → provider candidate: FC-111 src/accumulation/mod.rs | 101, 107 | Bind exact export of FC-111 `src/accumulation/mod.rs`; prove accumulation semantics with valid and invalid input; compile consumer with declared features. |

Candidate FC-069 `src/accumulation/sum.rs`. Use exact mergeable sums; empty sample and insufficient degrees of freedom are explicit failures. Acceptance: typed failures, explicit resource budget, independent vectors and consumer compilation; original facade or provider remains subject to qualification.

## FC-330 — Common approximation

Original: | FC-330 `src/statistics/distributions/continuous.rs` | Common approximation → provider candidate: FC-128 src/numeric/approximation/mod.rs | 101, 107 | Bind exact export of FC-128 `src/numeric/approximation/mod.rs`; prove Common approximation semantics with valid and invalid input; compile consumer with declared features. |

Candidate FC-018 `src/numeric/approximation/error_bounds.rs`. Require certified error bounds, tail stability and domain checks; FC-023 supplies transcendental primitives. Acceptance: typed failures, explicit resource budget, independent vectors and consumer compilation; original facade or provider remains subject to qualification.

## FC-331 — Common rational

Original: | FC-331 `src/statistics/distributions/discrete.rs` | Common rational → provider candidate: FC-008 src/numeric/fractions/rational.rs | 101, 107 | Bind exact export of FC-008 `src/numeric/fractions/rational.rs`; prove Common rational semantics with valid and invalid input; compile consumer with declared features. |

Candidate FC-008 `src/numeric/fractions/rational.rs`. Validate nonnegative masses and exact normalization; no silent renormalization. Acceptance: typed failures, explicit resource budget, independent vectors and consumer compilation; original facade or provider remains subject to qualification.

## FC-334 — Common solvers

Original: | FC-334 `src/statistics/estimation/regression.rs` | Common solvers → provider candidate: FC-022 src/numeric/approximation/solvers.rs | 101, 107, 116 | Bind exact export of FC-022 `src/numeric/approximation/solvers.rs`; prove Common solvers semantics with valid and invalid input; compile consumer with declared features. |

Candidate FC-022 `src/numeric/approximation/solvers.rs`. Scalar root solving only where mathematically appropriate; general regression requires conditional matrix solve extension; rank deficiency explicit. Acceptance: typed failures, explicit resource budget, independent vectors and consumer compilation; original facade or provider remains subject to qualification.

## FC-336 — Calendar

Original: | FC-336 `src/statistics/forecasting/time_series.rs` | Calendar → provider candidate: FC-190 src/calendar/mod.rs | 107 | Bind exact export of FC-190 `src/calendar/mod.rs`; prove Calendar semantics with valid and invalid input; compile consumer with declared features. |

Candidate FC-076 `src/temporal/instant.rs`. Use exact instants and declared calendar edition; distinguish irregular sampling and missing observations; calendar facade remains companion. Acceptance: typed failures, explicit resource budget, independent vectors and consumer compilation; original facade or provider remains subject to qualification.

## FC-339 — Common rational arithmetic

Original: | FC-339 `src/statistics/probability/weights.rs` | Common rational arithmetic → provider candidate: FC-008 src/numeric/fractions/rational.rs | 101, 107 | Bind exact export of FC-008 `src/numeric/fractions/rational.rs`; prove Common rational arithmetic semantics with valid and invalid input; compile consumer with declared features. |

Candidate FC-008 `src/numeric/fractions/rational.rs`. Reject negative weights and zero total; normalize exactly under explicit policy. Acceptance: typed failures, explicit resource budget, independent vectors and consumer compilation; original facade or provider remains subject to qualification.

## Reference verification

9604 exact Fraction assertions across 2401 ordered four-element samples from -3 to 3: central/raw moment equivalence, nonnegative variance, translation invariance at 10^50, reversal invariance. No Rust, distribution, regression or sampling implementation tested. Cumulative 84/312 assessed; all open.


---

## Retained evidence: statistics/RECONCILIATION-WORKING.md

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


## Existing statistical G3 routes (verbatim)

| FC-327 `src/statistics/aggregation/scenarios.rs` | Common accumulation → provider candidate: FC-111 src/accumulation/mod.rs | `INDIVIDUAL-STATISTICAL-PREREQUISITES.md` | Verify leaf symbol, visibility, features, error and precision contracts; compile consumer. Open. |
| FC-329 `src/statistics/descriptive/moments.rs` | Common rational → provider candidate: FC-008 src/numeric/fractions/rational.rs | `INDIVIDUAL-STATISTICAL-PREREQUISITES.md` | Verify leaf symbol, visibility, features, error and precision contracts; compile consumer. Open. |
| FC-329 `src/statistics/descriptive/moments.rs` | accumulation → provider candidate: FC-111 src/accumulation/mod.rs | `INDIVIDUAL-STATISTICAL-PREREQUISITES.md` | Verify leaf symbol, visibility, features, error and precision contracts; compile consumer. Open. |
| FC-330 `src/statistics/distributions/continuous.rs` | Common approximation → provider candidate: FC-128 src/numeric/approximation/mod.rs | `INDIVIDUAL-STATISTICAL-PREREQUISITES.md` | Verify leaf symbol, visibility, features, error and precision contracts; compile consumer. Open. |
| FC-331 `src/statistics/distributions/discrete.rs` | Common rational → provider candidate: FC-008 src/numeric/fractions/rational.rs | `INDIVIDUAL-STATISTICAL-PREREQUISITES.md` | Verify leaf symbol, visibility, features, error and precision contracts; compile consumer. Open. |
| FC-334 `src/statistics/estimation/regression.rs` | Common solvers → provider candidate: FC-022 src/numeric/approximation/solvers.rs | `INDIVIDUAL-STATISTICAL-PREREQUISITES.md` | Verify leaf symbol, visibility, features, error and precision contracts; compile consumer. Open. |
| FC-336 `src/statistics/forecasting/time_series.rs` | Calendar → provider candidate: FC-190 src/calendar/mod.rs | `INDIVIDUAL-STATISTICAL-PREREQUISITES.md` | Verify leaf symbol, visibility, features, error and precision contracts; compile consumer. Open. |
| FC-339 `src/statistics/probability/weights.rs` | Common rational arithmetic → provider candidate: FC-008 src/numeric/fractions/rational.rs | `INDIVIDUAL-STATISTICAL-PREREQUISITES.md` | Verify leaf symbol, visibility, features, error and precision contracts; compile consumer. Open. |
| FC-341 `src/statistics/ranking/quantiles.rs` | Common comparison → owner review: Exact interface or artifact binding required | `INDIVIDUAL-FINAL-FOUNDATIONAL-PREREQUISITES.md` | Approve unique owner and exact interface; distinguish facade from implementation. Open. |
| FC-341 `src/statistics/ranking/quantiles.rs` | interpolation → provider candidate: FC-021 src/numeric/approximation/interpolation.rs | `INDIVIDUAL-FINAL-FOUNDATIONAL-PREREQUISITES.md` | Verify leaf symbol, visibility, features, error and precision contracts; compile consumer. Open. |
| FC-343 `src/statistics/sampling/reproducibility.rs` | Common integers → provider candidate: FC-131 src/numeric/integer/mod.rs | `INDIVIDUAL-FINAL-FOUNDATIONAL-PREREQUISITES.md` | Verify leaf symbol, visibility, features, error and precision contracts; compile consumer. Open. |
| FC-343 `src/statistics/sampling/reproducibility.rs` | distributions → owner review: Exact interface or artifact binding required | `INDIVIDUAL-FINAL-FOUNDATIONAL-PREREQUISITES.md` | Approve unique owner and exact interface; distinguish facade from implementation. Open. |
| FC-344 `src/statistics/uncertainty/intervals.rs` | distributions → owner review: Exact interface or artifact binding required | `INDIVIDUAL-FINAL-FOUNDATIONAL-PREREQUISITES.md` | Approve unique owner and exact interface; distinguish facade from implementation. Open. |
| FC-344 `src/statistics/uncertainty/intervals.rs` | Common approximation → provider candidate: FC-128 src/numeric/approximation/mod.rs | `INDIVIDUAL-FINAL-FOUNDATIONAL-PREREQUISITES.md` | Verify leaf symbol, visibility, features, error and precision contracts; compile consumer. Open. |


## Batch 343 — original feature confirmation, opening sections 1–5 (partial)

Evidence: repository Benwellonedge28/Vimbai, pinned commit 20489782b237c1f0b01303cb5a7a3be3f03eb7d7, original statistics/STATISTICS-DESIGN.md blob d6f6ec08794d816bc2df50b6aaa7f3f7174bb1b3, characters 1–15000 of 131287. Historical source audit commit cd3725ea420d7ba3d669d08861957dec7d56bc80; its 725-entry inspection and historical absence of statistics/ are not current tree assertions. Standalone vimbai_statistics remains a historical packaging proposal, not approved by this batch.

### Capability retention and qualification
Existing FC327–344 contracts remain controlling. Preserve general descriptive and inferential statistics, probability distributions, survey sampling, correlation/covariance/dependence, regression, time series, multivariate methods, Bayesian inference, robust/nonparametric estimation, hypothesis testing, stochastic processes, simulation, anomaly detection, general survival, experimental design, econometrics, quality control and uncertainty quantification. Generic optimisation/integration reuse approved numerical primitives; streaming summaries and partitionable computation are mathematical contracts, not a distributed runtime. Where these capabilities exceed admitted FC scope, retain as candidate requirements for collective placement, not new APIs or edges. Statistical anomaly scores are not fraud determinations; survival estimation is not actuarial assumption selection; experiment design is not operational authorisation; survey weights are not automatically probabilities. Bayesian results require explicit prior, likelihood and conditioning evidence. Quality control thresholds and econometric causal interpretations require supplied assumptions, not universal defaults.

### Historical findings and disposition
The original records eleven rows: normal.rs mixes normal probability and Black–Scholes (Statistics vs Valuation); unrelated JSON helper (boundary adapter); extreme-tail precision loss (FC330); numbers.rs two-decimal monetary rounding (Money); lib.rs zero classified adverse (external interpretation); market_risk/var.rs fixed 0.85 diversification, ignored correlations, ignored confidence, hardcoded risk thresholds (validated covariance and quantile semantics; external risk policy); options.rs unknown type becomes put (external valuation validation); ledger-core/analytics.rs missing JSON fields become zero and division by zero becomes zero (two distinct historical rows, external owner). No Ledger Core change, no fresh defect assertion. Preserve original source inventory: common normal/numbers/money/lib; budgeting forecasting; market_risk credit/distress/fraud/operational/options/regulatory/var; treasury_fx analytics/cash_forecast/hedging_analytics; variance generic/labour/sales; analytics benchmarking; audit sampling; budgeting rolling_forecast; treasury treasury_analytics; ledger-core analytics/double_entry/hash_chain/reversal/lib. This is migration evidence, not a consumer registry.

### Engineering and boundary clarification
Preserve sixteen objectives: universality, correctness, precision, determinism under declared conditions, scalability, extensibility, sovereignty, offline-first, resilience, transparency, privacy, interoperability, historical integrity, maintainability, resource awareness and Safe Rust. No reverse dependencies on specialist domains, Actuarial, Accounting, Ledger Core or Valuation. Money, Currency, Units, Calendar, Economic Events, Contracts and Market Data retain their own semantics; statistical inputs use approved compatible representations without adding dependency edges. No database, AI platform, cryptographic engine, distributed runtime, market-data provider, reporting/visualisation, budgeting application or specialist risk engine. Privacy requires minimised input and diagnostic exposure; access enforcement external. Historical architecture diagram is illustrative composition, not an approved graph.

### Proposed regression obligations (not executed)
1. Stable extreme-tail CDF/survival against independent oracle. 2. Missing observation distinct from zero. 3. Zero denominator undefined. 4. Covariance respects supplied correlations. 5. Quantile respects supplied confidence. 6. No implicit diversification factor. 7. No hardcoded risk classification. 8. Unknown option type rejected by external owner. 9. No two-decimal assumption. 10. Zero numerical variance not automatically adverse. 11. Survey weight semantics explicit. 12. Bayesian prior and likelihood versioned. 13. Survival censoring assumptions explicit. 14. Partitioned summaries agree under declared precision contract. 15. Diagnostics avoid unnecessary sensitive observations. 16. Generic statistical methods callable without specialist consumers. All obligations remain proposed; no Rust tests or new canonical contracts admitted.


## Batch 344 — original directory feature confirmation (sections 5–6 partial)

Pinned original blob d6f6ec08794d816bc2df50b6aaa7f3f7174bb1b3, commit 20489782b237c1f0b01303cb5a7a3be3f03eb7d7, characters 15001–30000/131287. Logical inventory only; existing FC contracts and acyclic dependency graph control. No new package, file contract or dependency admitted.

### Capability placement and semantic requirements
Foundation and identity reuse shared method/version, dataset, observation, experiment and calculation references; assumptions and limitations accompany evidence. Numeric contracts include finite and extended real distinctions, checked conversions, tolerance, compensated/pairwise sums, log-sum-exp, scaled products and reproducible reduction; generic algorithms remain with approved numerical primitives. Observations retain weights, status, intervals, measurement references, quality, censoring and truncation. Dataset views support population, paired, weighted, grouped, stratified, panel, longitudinal, sparse and partitioned samples without owning storage. Data quality includes completeness, consistency, duplicate detection, range, missingness, sampling/selection/survivorship bias, measurement error and contamination. Preprocessing includes centering, standardisation, normalisation, log, Box-Cox, Yeo-Johnson, differencing, discretisation, winsorisation, trimming, encoding and alignment; mean, median, interpolation and multiple imputation require explicit policy and evidence, never overwrite observations.

FC329 descriptive semantics preserve count, sum, extrema, range, frequency, histogram, arithmetic/weighted/geometric/harmonic/quadratic/trimmed means, median, mode; population/sample/weighted variance, standard deviation, mean/median absolute deviation, IQR, coefficient of variation, raw/central/standardised moments, skewness and kurtosis. FC341 rank, percentile, quantile, quartile, decile, weighted quantile require explicit method and ties. FC339 joint/marginal/conditional probability, independence, expectation, conditional expectation, total probability, Bayes, bounds, characteristic and moment generating functions retain explicit assumptions. Generic factorial/log-factorial, permutations, combinations, binomial/multinomial coefficients and special functions erf/erfc/inverse erf, gamma/log gamma/incomplete gamma, beta/incomplete beta, digamma/trigamma, Bessel and hypergeometric functions require collective numerical ownership qualification.

FC331 discrete families: Bernoulli, binomial, negative binomial, geometric, Poisson, hypergeometric, categorical, multinomial, discrete uniform, Zipf, Skellam. FC330 continuous: normal, lognormal, uniform, exponential, gamma, beta, Weibull, Student t, chi-squared, Fisher F, Cauchy, Laplace, logistic, Pareto, triangular, Rayleigh, inverse Gaussian, inverse gamma, Gumbel, generalized extreme value, generalized Pareto, Gompertz, Burr (23). Multivariate normal, multivariate Student t, Dirichlet, Wishart, inverse Wishart; composite mixture, compound, truncated, zero-inflated, hurdle, transformed; empirical distribution, empirical CDF, kernel density, empirical quantile. These 49 families/methods are retained as coverage candidates where not already admitted. Distinguish density from mass, CDF from survival and log probability, inverse CDF and undefined moments; validate support and parameterisation.

Dependence: covariance and correlation matrices, Pearson, Spearman, Kendall, partial/cross/distance correlation, tail dependence, Gaussian/Student t/Clayton/Frank/Gumbel/vine copulas. Validate matrix symmetry and positive semidefiniteness within declared tolerance, no silent repair. FC343 sampling plan/frame/size/weight/inclusion probability/error/finite population correction; simple random, systematic, stratified, cluster, multistage, PPS, reservoir, importance, rejection, inverse transform, with/without replacement. Explicit design and replay; no universal sample size. Estimation includes point/interval, MLE/MAP, moments, ordinary/weighted/generalised least squares, EM, unbiased/shrinkage/robust estimates and bias/variance diagnostics. FC344 inference: hypothesis, statistic, significance, p-value, confidence/prediction/tolerance intervals, standard error, effect size, power and type I/II error. Preserve z, one/two sample/Welch/paired t, chi-square, Fisher exact, F, proportion, equivalence tests; Mann-Whitney, Wilcoxon, Kruskal-Wallis, Friedman, sign, runs, permutation; KS, Anderson-Darling, Shapiro-Wilk, Jarque-Bera, chi-square fit; Bonferroni, Holm, Benjamini-Hochberg and FDR. Original grouping is not a definitive statistical taxonomy (Fisher exact is not assumed parametric). Resampling: bootstrap, parametric/block/stratified bootstrap, intervals/bias correction, jackknife, permutation and diagnostics. FC334 regression: simple/multiple/polynomial/weighted/constrained linear, GLM logistic/probit/Poisson/negative binomial/gamma/link, ridge/lasso/elastic net, Huber/Theil-Sen/LAD, nonlinear least squares/exponential/spline/quantile, mixed/random effects/multilevel. Preserve design matrix, coefficients, residuals, predictions, uncertainty, R squared/adjusted, collinearity/VIF, heteroscedasticity, leverage, Cook distance and specification diagnostics. FC336 time series: index/frequency/irregular/alignment, lag/lead, rolling/expanding windows, ACF/PACF; moving/weighted average, exponential smoothing, Holt/Holt-Winters/LOESS; trend/seasonality/residual, additive/multiplicative/STL, ADF/KPSS stationarity. Source ends mid filename; next batch completes inventory.

### Proposed verification obligations (not executed)
Explicit missing vs zero; censoring vs truncation; imputation lineage; sample vs population denominator; weight semantics; undefined geometric mean domain; undefined Cauchy mean; stable tail survival; discrete mass normalization; continuous density integration; quantile ties; covariance PSD; copula marginal consistency; inclusion probabilities; without-replacement uniqueness; replay of resampling; rank-deficient regression; explicit regularisation; multiple testing policy; time series no look-ahead; partitioned reduction tolerance; resource-bounded special functions. No consumer registration, no storage or Runtime duplication. All placement candidates subject to collective qualification.


## Batch 345 — advanced directory feature confirmation (section 6 continued)
Pinned original blob d6f6ec08794d816bc2df50b6aaa7f3f7174bb1b3; commit 20489782b237c1f0b01303cb5a7a3be3f03eb7d7; characters 30001–45000/131287. Logical capability candidates only; existing FC contracts control.

Time series: unit root and structural breaks; AR, MA, ARMA, ARIMA, SARIMA, ARIMAX, ETS, VAR, VECM, ARCH, GARCH; state-space transition and observation models, Kalman filter/smoother, extended Kalman and particle filter; periodogram, spectral density, Fourier reference and frequency analysis. FC336 forecasting preserves origin, horizon, naive, seasonal naive, drift, trend, probabilistic, quantile, ensemble, hierarchical reconciliation, scenario, prediction interval, model selection and diagnostics. No look-ahead or implicit future observations.
Multivariate: PCA, factor analysis, canonical correlation, discriminant analysis, multidimensional scaling, correspondence analysis, ICA, Mahalanobis distance, outliers and dimensionality diagnostics. Clustering: distance metric, k-means, k-medoids, hierarchical, density, Gaussian mixture, silhouette and validation. Bayesian: prior, likelihood, posterior, posterior predictive, credible interval, Bayes factor, conjugate prior, hierarchical and empirical Bayes, variational inference; Metropolis-Hastings, Gibbs, Hamiltonian Monte Carlo, chain state/configuration, ESS, R-hat, posterior checks and convergence. No convergence claim from a single diagnostic.
Stochastic: states, transitions, random walk, discrete/continuous Markov, hidden Markov, Brownian/geometric Brownian motion, Poisson and renewal processes, mean reversion, Ornstein-Uhlenbeck, jumps and SDEs. Simulation: Monte Carlo, quasi-Monte Carlo, Sobol/Halton, scenarios, discrete events, convergence, antithetic/control variates, stratification and importance sampling. FC343 randomness: algorithm/version, seed derivation, stream partition, counter-based generator, state and diagnostics; deterministic draw identity, not security entropy. Checkpoint semantics mathematical only; Runtime owns persistence and scheduling.
Survival: time to event, censoring/truncation, survival/hazard/cumulative hazard, Kaplan-Meier, Nelson-Aalen, log-rank, Cox, accelerated failure time, competing risks, recurrent events and diagnostics. Actuarial owns specialist assumptions. Extreme values: block maxima, peaks over threshold, tail index, return level/period and diagnostics. Uncertainty: parameter, measurement, model, aleatory, epistemic, propagation, local/global sensitivity, Sobol indices and budget; FC344 statistical intervals distinct from numerical bounds. Robust location/scale, influence, breakdown, M-estimation, contamination; anomaly score/threshold, z/modified z, IQR, residual/distribution/change point/CUSUM/seasonal detection and explanation; operational decisions external.
Experimental design: randomisation, controls, blocking, factorial/fractional factorial, crossover, repeated measures, response surface, power; one/two-way/repeated ANOVA, ANCOVA, post hoc. Causal inference: assumptions, treatment effects, confounding, propensity, matching, inverse probability weighting, difference-in-differences, discontinuity, instrumental variables, sensitivity. Association not causation. Econometrics: panel, fixed/random effects, 2SLS, GMM, cointegration, Granger predictability, elasticity and diagnostics. Index numbers: weights, Laspeyres, Paasche, Fisher, Tornqvist, chaining, rebasing, validation; Financial Math uses supplied indices, Market Data owns observations. Inequality: Lorenz, Gini, Theil, Atkinson, concentration, quantile ratio and decomposition. Survey: design, weights, design effect, population estimate, nonresponse, post-stratification, calibration, ratio and variance. Spatial: observations, weights, autocorrelation, Moran I, Geary C, variogram, kriging, regression; no GIS ownership. Information theory: entropy, cross/conditional entropy, mutual information, KL and Jensen-Shannon. Reliability: failure distribution/rate, reliability, MTTF/MTBF and estimation; maintenance decisions external. Quality control: limits, capability, variability, acceptance sampling, X-bar, range, SD, proportion/count, CUSUM, EWMA; policy supplied.
Generic linear algebra (vectors/matrices/sparse/symmetric/PSD, condition number, solvers, Cholesky/QR/LU/SVD/eigen), numerical analysis (interpolation, spline, monotone, extrapolation, differentiation, finite differences, trapezoid/Simpson/Gaussian/adaptive quadrature, bisection/Newton/secant/Brent), optimisation (objectives/constraints/stopping, gradient/Hessian, gradient descent/Newton/BFGS/L-BFGS/Nelder-Mead/coordinate/constrained/convex/QP) are collective numerical ownership candidates, not duplicate engines. Statistics owns statistical objective and model semantics.
Model evaluation: training/validation/holdout, cross-validation, rolling origin/walk forward, AIC/BIC, calibration, over/underfitting, leakage; MAE/MSE/RMSE/MAPE/symmetric percentage/MASE, log loss, Brier, quantile loss, interval coverage, CRPS. Undefined denominators explicit. Streaming: online mean/variance/covariance/regression/histogram/quantile, rolling/incremental estimates, merge/snapshot/diagnostics. Approximation: error contract, KLL, t-digest, cardinality/HyperLogLog, count-min and merge; distinguish exact from approximate. Distributed: partition descriptor, partial statistics, deterministic merge, validation, duplicate detection, covariance/regression/sampling/simulation and evidence; no duplicate partitions or scheduler. Execution: profile, computation/memory/iteration/precision budgets, cancellation, progress, checkpoint, replay mode and diagnostics; reuse shared WorkBudget. Registry: method/distribution/model definitions, descriptors, capabilities, versions, snapshot, validation, custom declarative methods; no arbitrary executable code or consumer registry. Validation begins context/report, parameter/sample/distribution/matrix/assumption validation; remainder next batch.

Proposed verification obligations (unexecuted): forecast cutoff; irregular time alignment; state-space missing observation; PCA rank; clustering seed replay; Bayesian prior provenance; MCMC convergence limitations; transition probability conservation; simulation partition replay; checkpoint compatibility; censoring risk sets; competing risk distinction; tail extrapolation disclosure; uncertainty separation; zero-scale anomaly; experimental randomisation replay; causal assumption disclosure; index base compatibility; survey weight semantics; spatial weight validation; KL support; reliability censoring; zero denominator metrics; holdout leakage; sketch error bounds; duplicate partition rejection; cancellation incomplete outcome. No new FC contracts or dependency edges.


## Batch 346 — original directory closure and statistical model (sections 6–14 partial)
Pinned blob d6f6ec08794d816bc2df50b6aaa7f3f7174bb1b3; commit 20489782b237c1f0b01303cb5a7a3be3f03eb7d7; characters 45001–60000/131287.
Validation includes assumptions, convergence, precision and resources. Provenance includes calculation, dataset, transformation, model, method, parameter and seed lineage and replay evidence. Privacy candidates: aggregation disclosure, disclosure risk, suppression policy reference, sensitivity bounds, differential privacy mechanism, privacy budget reference and diagnostics. Privacy accounting and authorisation external; a reproducible simulation seed must not be exposed or reused as secret privacy noise. No privacy guarantee without stated adjacency, mechanism, composition and approved budget. Interoperability: statistical schema, statistical/model/result exchange, schema version, mapping report, SDMX observation and metadata, JSON/CSV/columnar mapping. Compatibility: legacy normal, probability, numeric, forecast, sampling, risk mappings, schema migration and report. Diagnostics: insufficient data, invalid distribution/parameter, missing observation, singular matrix, instability, nonconvergence, assumption violation, excessive uncertainty, misspecification, leakage, exhaustion. Preserve source records.
Data inventory: method definitions (descriptive, probability, inference, regression, forecasting, sampling, simulation), distribution definitions (discrete, continuous, multivariate, composite), constants, coefficients, tables, benchmark datasets, numerical/statistical vectors, metadata, mappings, schemas, snapshots, manifests and licences. Documentation and test directories mirror capability groups, integration and assurance; no new canonical paths authorised. Eighteen benchmark subjects: descriptive, distributions, quantiles, covariance, regression, time series, forecasting, sampling, Monte Carlo, survival, matrix decomposition, integration, optimisation, streaming, approximation, distributed merge, memory, concurrency. Record hardware, input size, precision, algorithm, resource budget and accuracy; benchmarks not executed.
Single authoritative implementation: normal distribution FC330; generic erf and least squares, roots and matrix decomposition use approved numerical ownership rather than competing algorithms; regression FC334 consumes solver; importance sampling reused by simulation; quantiles FC341; intervals FC344 reused by forecasts FC336. Approved Safe Rust libraries may be wrapped after qualification, not automatically selected.
Original six-part calculation model: identity (calculation, method, version); input (dataset, observation, measurement, sampling); mathematics (parameters, assumptions, precision, convergence); execution (budget, replay mode, randomness, partitions); result (estimate, uncertainty, numerical error, diagnostics, convergence); evidence (dataset/transformation/algorithm/parameter lineage and replay). Reuse shared envelope; no new API admission. Original illustrative StatisticalMethod associated Input/Output evaluate(&self,input:&Self::Input,context:&StatisticalContext)->Result<StatisticalResult<Self::Output>,StatisticsError>; ContinuousDistribution density(x:f64)->Result<f64,StatisticsError>, cumulative/survival(x:f64)->Result<Probability,StatisticsError>, quantile(Probability)->Result<QuantileValue,StatisticsError>; MergeableStatistic associated Observation/Output, update(&mut self,observation:Self::Observation), merge(&mut self,other:&Self) both Result<(),StatisticsError>, finalise(&self)->Result<Self::Output,StatisticsError>. Illustrations only: explicit budget, endpoint, numeric and merge contracts control; no blanket f64 admission.
Precision: checked integer counts/frequencies, authoritative Money observations, exact rational weights, validated probabilities, controlled estimates/densities/matrix coefficients, explicit numerical error and simulation sampling uncertainty. Checked operations, compensated summation, stable variance, scaled products, log probabilities, conditioning, convergence and configurable accuracy; generic numerical primitives shared. Six-decimal wire is not statistical precision. Float estimates cannot become authoritative monetary balances without validated conversion.
Observation concepts: observed, zero, missing, invalid, estimated, imputed, censored, truncated, suppressed, not applicable. Overlapping dimensions (value, provenance, validity, selection, disclosure) not a closed mutually exclusive enum. Quality checks: missing, duplicates, inconsistent measurements, invalid numbers, sampling/selection/survivorship bias, measurement error, inconsistent frequency, incompatible units/denominations, insufficient data, leakage, unrepresentative sample. Findings separate from original data; no silent mutation.
Descriptive reference: [100,150,200,250,300] count 5, mean/median 200, population variance 5000, SD sqrt(5000) approximately 70.710678, range 200; sample variance 6250. Population variance sum squared deviations/N requires N>0; sample variance sum squared deviations/(n-1) requires n>=2. Probability: conditional/joint/marginal, independence, expectations and bounds; Bayes P(A|B)=P(B|A)P(A)/P(B) requires positive denominator and compatible probabilities. Density may exceed one, unlike probability. Distribution operation inventory begins PDF and PMF; continue next batch.
Proposed verification obligations (unexecuted): assumption validation; convergence failure; precision exhaustion; dataset lineage replay; privacy sensitivity; privacy budget reference; secret noise separation; SDMX missingness mapping; schema version rejection; legacy error mapping; benchmark evidence; duplicate algorithm prevention; distribution endpoints; incompatible accumulator merge; exact count overflow; monetary conversion boundary; descriptive reference vector and singleton sample variance; Bayes zero denominator and density above one. No new FC or dependency edges.


## B347 — Original feature confirmation: distribution, inference and stochastic contracts

Evidence: Benwellonedge28/Vimbai, commit 20489782b237c1f0b01303cb5a7a3be3f03eb7d7, rust/crates/common/statistics/STATISTICS-DESIGN.md, blob d6f6ec08794d816bc2df50b6aaa7f3f7174bb1b3, characters 60001–75000 of 131287. Remainder of section 14 through partial section 29.2. These requirements refine existing contracts; no new interfaces, graph edges or implementation admission.

### Distribution and dependence
Preserve PDF, PMF, CDF, survival, quantile, log PDF, log PMF, log survival, mean, variance and sampling, where applicable. Distinguish undefined and infinite moments from finite zero. Quantile endpoints follow distribution support and versioned inverse convention. Tail operations require stable evaluation rather than unconditional subtraction from one. Normal CDF/PDF belong to Statistics; erf is a shared special-function placement candidate subject to collective numerical ownership; d1_d2 and Black–Scholes call/put belong to approved specialist pricing ownership; payload_text belongs to shared payload infrastructure. Preserve legacy interfaces until verified migration; historical audit is not a new code audit.
Pearson, Spearman, Kendall, partial and cross-correlation, covariance matrices and dependence models require compatible observations, explicit missingness and tie conventions. Constant-series Pearson is undefined. Validate dimensions, symmetry, positive semidefiniteness where required, and conditioning; no silent matrix repair. Correlation is not causal evidence.

### Sampling, inference and estimation
Preserve simple random, systematic, stratified, cluster, multistage, reservoir, importance, probability-proportional-to-size and bootstrap methods. Supply sampling frame, replacement policy, inclusion probabilities and applicable weights; do not embed audit or survey operational policy. Hypothesis results retain null and alternative references, method, statistic, applicable degrees of freedom, significance level, p-value, effect size, confidence interval, assumption diagnostics and interpretation limitations. P-value is not posterior probability of the null. Statistical significance is not practical significance. Thresholds are supplied, not fixed. Preserve simple, multiple, polynomial, logistic, Poisson, regularised, robust, nonlinear and hierarchical regression; coefficients, residuals, assumptions, uncertainty and applicable fit metrics; detect rank deficiency, multicollinearity, invalid parameters and insufficient observations. Generic solver ownership remains external to statistical semantics.

### Time series and forecasting
Support regular and irregular observations with Calendar-owned temporal conventions. Preserve moving averages, exponential smoothing, trend decomposition, seasonality, autocorrelation, stationarity tests, ARIMA, state-space and conditional variance models. Missing period is not zero. Distinguish observed, fitted, forecast and scenario values, confidence and prediction intervals. Forecast is not occurrence evidence. Preserve holdout, cross-validation, rolling-origin, walk-forward, AIC, BIC, residual diagnostics and calibration. Compare information criteria only on compatible likelihood/data bases. Pin training cutoff, transformations and evaluation partitions; prevent future-data leakage. No universal fit threshold or embedded budget workflow.

### Bayesian, multivariate and stochastic methods
Preserve priors, likelihood, posterior, posterior predictive, credible intervals and estimation. Pin prior assumptions; effective sample size and R-hat are diagnostics, not proof of convergence. Nonconverged posterior is not verified. Preserve PCA, factor analysis, canonical correlation, discriminant analysis, clustering, multivariate distributions and covariance analysis; mathematical components do not automatically carry business labels. Preserve random walk, Markov chain, Brownian motion, Poisson process, renewal, mean-reverting, jump and hidden Markov processes. Validate transition probabilities and applicable process assumptions; specialist interpretation remains external.

### Simulation, randomness and survival
Configurable paths, convergence, reproducible streams, checkpoint references, variance reduction and uncertainty; no arbitrary path ceiling. For independent paths with finite outcome SD 20 and n=10000, standard error 0.2 and approximate normal 95% margin 0.392; not a simulated result or universal interval guarantee. Correlated/weighted paths require applicable uncertainty methods. Pin RNG algorithm/version, seed, stream partition, draw indexing and execution configuration. Distinct workers must not reuse streams accidentally; partition replay must be defined by contract. Statistical PRNG is not suitable for keys, tokens, cryptographic nonces or secure identity generation. General survival, hazard, Kaplan–Meier, Nelson–Aalen, Cox, censoring and competing risks remain reusable for any time-to-event data. Survival is not restricted to human mortality. Actuarial owns mortality table semantics, improvement and life expectancy assumptions, life-contingent annuities, pension projections, premium/reserve models and specialist claim development; Statistics owns generic distributions, hazards, estimators, stochastic models and simulation. Valuation/Accounting own applicable measurement/recognition; Ledger infrastructure owns authorised recording. No hardcoded consumer registry or new dependency edge.

### Proposed regression obligations (not executed)
1. Undefined/infinite moments not zero. 2. Tail survival/log survival stable against reference. 3. Quantile endpoints explicit. 4. Legacy Normal compatibility and single authority. 5. Constant Pearson undefined. 6. Covariance dimension/symmetry/PSD rejection. 7. Rank ties documented. 8. Sampling replacement/inclusion policy reproducible. 9. Reservoir partition assumptions explicit. 10. Importance weights validated. 11. Hypothesis p-value semantics preserved. 12. Supplied significance threshold honoured. 13. Singular regression typed outcome. 14. Irregular series explicit temporal basis. 15. Missing period not zero. 16. Forecast not observed occurrence. 17. Training cutoff prevents leakage. 18. Incompatible AIC/BIC comparison rejected. 19. Prior changes retained in evidence. 20. Nonconverged MCMC not verified. 21. Cluster labels not business conclusions. 22. Markov transition probability conservation. 23. Independent-path standard error reference. 24. Budget exhaustion explicit. 25. Distinct random streams and checkpoint replay. 26. Statistical RNG not cryptographic. 27. Censoring and competing risks retain semantics. 28. Actuarial specialist ownership preserved.

## B348 — original feature confirmation, characters 75001–90000
Source: repository Benwellonedge28/Vimbai, pinned commit 20489782b237c1f0b01303cb5a7a3be3f03eb7d7, original blob d6f6ec08794d816bc2df50b6aaa7f3f7174bb1b3. Sections 29 continuation through 48 and beginning 49. This supplement is controlling only within existing canonical contracts; additional methods are placement candidates, not admitted interfaces.

### Ownership and mathematical semantics
General Gompertz distribution remains statistical; mortality parameters, age conventions, population applicability and life-contingent consequences belong to Actuarial. Financial Mathematics owns interest, discount factors, EIR, amortisation, IRR, return conventions and financial cash flows. Generic root finding/integration use approved shared numerical authority, not another IRR engine. Valuation owns measurement methodology, economic assumptions and interpretation; Statistics supplies estimation, distributions, simulation and uncertainty. Market Data owns observed prices, exchange rates, timestamps using Calendar, provenance and publication; Statistics computes derived volatility, correlation, trends and distributions from supplied observations, not feeds. Risk owns exposure definitions, financial VaR, Expected Shortfall, stress scenarios, regulation and classifications; generic quantiles and tail expectations are statistical. Historical fixed 0.85 diversification and ignored correlation findings are migration evidence, not freshly audited code. No mandatory consumer dependencies.

Covariance quadratic form w^T Sigma w requires compatible dimensions, units, symmetric positive semidefinite covariance, finite weights and declared exposure basis; do not silently normalise weights or repair invalid matrices. Example equal weights, standard deviations .2 and .3: variance .0325+.03*rho, rho in [-1,1]; at rho=0 standard deviation sqrt(.0325)=.18027756..., at -1=.05 and +1=.25. A tiny negative computed variance requires explicit numerical error assessment, not unconditional clipping. Statistical anomaly scores retain threshold, evidence and uncertainty; no automatic fraud, accounting error or security classification.

### Advanced methods
Econometrics: panel regression, fixed/random effects, instrumental variables, cointegration, elasticity and GMM; retain identification assumptions, instrument validity diagnostics, model specification and uncertainty. No official policy or national statistics without external authority. Index numbers: Laspeyres base quantities, Paasche current quantities, Fisher geometric combination, Törnqvist share-weighted log relatives, chaining and rebasing. Declare price/quantity basis, compatible baskets, weights, base period, missing items and denominator restrictions. Laspeyres=sum(p1*q0)/sum(p0*q0); Paasche=sum(p1*q1)/sum(p0*q1); Fisher=sqrt(L*P) within valid domain. Chaining and rebasing preserve versioned links; no invented price relatives. Inequality: Lorenz, Gini, concentration, Theil, Atkinson and quantile ratios; explicit definition, ordering, weights, negative values and zero-total restrictions. Survey: design, weighted population estimates, nonresponse adjustment, stratification, calibration, design effects and sampling uncertainty; no collection administration. Spatial: autocorrelation, Moran I, Geary C, variogram, regression, kriging; supplied coordinate reference and spatial weights, no GIS or invented adjacency. Reliability: general failure distributions, defect rates, process variation and service reliability; no asset or maintenance ownership. Causal methods: difference-in-differences, matching, propensity scores, instruments and regression discontinuity; declare identification assumptions, overlap, confounding, sensitivity and limitations; association alone does not establish causation.

### Optimisation and shared numerical primitives
Eight original optimisation evidence fields: objective, constraints, starting parameters, iteration budget, convergence status, tolerance, final objective and diagnostics. Termination does not establish convergence or global optimality; preserve feasible/infeasible/indeterminate outcomes and local versus global claims. Shared matrix multiplication, decompositions, linear solvers, eigenvalues and conditioning must have one approved implementation; sparse representations where appropriate. Statistical model semantics remain Statistics; generic numerical ownership and provider selection remain collective decisions.

### Streaming, distributed and approximate computation
Online mean, variance, covariance, rolling statistics, mergeable accumulators and streaming quantiles operate on supplied observations without requiring complete dataset materialisation. Runtime delivers observations and storage persists approved snapshots. Recorded transaction, current financial balance, statistical average, forecast balance, statistical anomaly and reconciled balance remain six distinct concepts. Statistical analysis may use any authorised time window without requiring period close, but never modifies authoritative balances or substitutes projections for statements.

Merge evidence includes partition identity, method version, dataset version, precision, observation count and duplicate detection. Also require compatible parameters, units, coverage and non-overlap evidence; distinct partition IDs alone do not prove disjoint observations. Declare exact, tolerance-bounded or unsupported merge semantics and deterministic reduction order where needed. No silent approximation or scheduler. Quantile sketch, KLL, t-digest, HyperLogLog, count-min sketch and reservoir sampling retain method/version, configuration, applicable error characteristics, merge constraints and randomness evidence. Approximate distinct counts are not authoritative transaction counts. Six deployment profiles: offline mobile, desktop, self-hosted server, enterprise, government and distributed infrastructure; illustrative scale, not guaranteed capacity. Dynamic budgets for memory, representation, computation, observations, variables, parameters, paths, groups and partitions; no arbitrary business limits.

### Proposed regression obligations (not executed)
1. Gompertz general vs mortality interpretation. 2. No duplicate IRR engine. 3. Market observations not fabricated. 4. Covariance example at rho=-1,0,+1. 5. Invalid covariance rejected. 6. Weights not silently normalised. 7. Anomaly not fraud. 8. Econometric identification diagnostics. 9. Laspeyres/Paasche distinct weights. 10. Fisher domain validated. 11. Chaining and rebasing preserve provenance. 12. Zero-total inequality undefined where required. 13. Negative-value inequality method restrictions. 14. Survey design and weights retained. 15. Spatial reference mismatch rejected. 16. Reliability not maintenance decision. 17. Causal assumptions explicit. 18. Termination not convergence. 19. Sparse/dense equivalent within contract. 20. Online versus batch statistics within declared precision. 21. Duplicate partition rejected. 22. Overlapping partition evidence rejected or indeterminate. 23. Incompatible method/dataset versions rejected. 24. Unsupported merge explicit. 25. Sketch accuracy metadata retained. 26. Approximate count not exact. 27. Budget exhaustion typed. 28. Forecast never replaces recorded balance.
## B349 — original feature confirmation, characters 90001–105000
Source: pinned commit 20489782b237c1f0b01303cb5a7a3be3f03eb7d7, blob d6f6ec08794d816bc2df50b6aaa7f3f7174bb1b3. Sections 49–61 and beginning 62. Existing canonical contracts control; new capabilities remain placement candidates.

### Resource and reproducibility contracts
Nine controls: memory allocation budget, CPU profile, runtime worker capacity, simulation work, optimisation iterations, numerical accuracy, external temporary storage, runtime cancellation, resumable mathematical state. Validate dimensions and checked size arithmetic before allocation; consume supplied budgets across nested operations, do not reset on retry. Exhaustion is typed error or explicitly incomplete output, not a verified result. Checkpoints bind method/version, dataset snapshot, parameters, reduction order and random stream position; incompatible resume rejected. Runtime owns scheduling and storage owns persistence.
Five modes: strict (approved algorithm and fixed ordering), tolerance-based (declared comparison tolerance), performance-oriented (documented variation), seeded simulation (reproducible streams), historical reproduction (original methods, parameters and dataset versions). These are potentially overlapping guarantees, not necessarily exclusive enum variants. Strict bitwise guarantees require qualified hardware/compiler/floating-point semantics and reduction ordering; no universal cross-platform promise. Seeded replay alone does not establish numerical equivalence.
Eighteen evidence fields: method identifier/version, dataset reference/version, observation count, excluded count, missing count, transformation references, parameters, assumptions, precision, convergence, random algorithm reference, seed reference, partition references, approximation, uncertainty, integrity reference. Counts require declared inclusion semantics; references do not imply access or authenticity. Independent verification conditional on authorised access and retained algorithms/data. Historical views distinguish as-known-at-time, corrected data, newer method, historical forecast origin and later actual outcome. Preserve original evidence; no ledger hash chain.

### Security and privacy
Twelve original threats: malformed inputs, invalid probability parameters, overflow, resource exhaustion, malicious matrix dimensions, infinite computation, dataset manipulation, fabricated results, random stream reuse, unauthorised access, sensitive disclosure, malicious custom methods. Controls respectively strict validation, validated constructors, checked arithmetic, budgets, checked dimensions/allocation, cancellation/convergence, shared integrity, calculation evidence, stream partitioning, external authorisation, approved privacy controls, restricted expressions. All owned Rust forbids unsafe; dependencies require security and Safe Rust compatibility review. No RBAC/ABAC/authentication/encryption/key management/zero-trust engine. Evidence is not proof of truth without trusted inputs and verification.
Privacy mathematics: disclosure-risk measures, aggregation sensitivity, suppression metadata, approved differential privacy mechanisms. Explicit adjacency, sensitivity, mechanism/version, epsilon/delta where applicable and composition assumptions; external authority approves and accounts for privacy budget before release. Secure randomness supplied through approved security boundary; no ordinary simulation seed, no public replay seed for private noise. No automatic anonymity, including small cells or differencing attacks. Suppressed values are not zero. Diagnostics must not leak private observations or noise secrets.

### Offline and registry
Offline with required inputs: descriptive, distributions, regression, inference, sampling, forecasting, Monte Carlo, survival, anomaly detection, local streaming, historical reproduction. Distributed work conditional on participating nodes. No mandatory external API. Registry describes method IDs, versions, definitions, input types, parameters, assumptions, execution modes, accuracy, resource profiles, approximation, verification, compatibility. Definition registration does not imply installed executable or verified support. Restricted expressions only through approved mechanism, with validation and resource controls; no arbitrary executable code or consumer registration.

### Interoperability and external boundaries
Original thirteen references: ISO 3534, 5725, 2859, 3951, 16269; SDMX; DDI; W3C PROV; IEEE 754; NIST statistical reference datasets; SNA; GFS; SEEA. These are potential references, not claims of conformance; pin editions and applicable scope, respect rights. Standards owns metadata; official compilation/classification external. Intelligence examples (migration evidence only): unusual expenditure, spending trends, cash flow, seasonal revenue, supplier comparison, uncertainty, duplicate patterns, budget deviations, customer behaviour, inventory demand, equipment failure, economic patterns, model reliability. Statistics returns mathematical evidence, not contextual recommendations. OCR+ supplies extracted observations/confidence; calibration requires labelled evidence and declared population, raw confidence not probability of correctness. No OCR or multimodal processing.
Fourteen original book examples (Personal, Household, Community, Sole Trader, Company, Agriculture, Manufacturing, Investment, Insurance, Pensions, Government, Nonprofit, International organisations, future books) are migration evidence only. No book enumeration or entitlement policy in Statistics; adding a consumer does not require rewriting it. Ledger Core exclusions: journal creation, double-entry validation, balance authority, reconciliation, reversal, immutability, hash chain, ordering, recovery, durability. No statistical forecast or simulation dependency for trusted transaction validation. Historical ledger analytics migration proposal is external evidence, not permission to modify Ledger Core. Normal migration: stable tails, direct survival/log probability, compatibility, pricing external, payload external; generic special functions placement collective.

### Proposed regression obligations (not executed)
1. Checked dimension overflow. 2. Nested budget accounting. 3. Cancellation incomplete. 4. Resume snapshot mismatch. 5. Strict ordering replay. 6. Tolerance mode comparison. 7. Performance variation disclosure. 8. Seeded stream non-overlap. 9. Historical as-known cutoff. 10. Corrected data retains original evidence. 11. Evidence count semantics. 12. Missing algorithm explicit. 13. Invalid probability rejected. 14. Malicious expression bounded. 15. No authorisation bypass. 16. Suppression distinct from zero. 17. Differential privacy sensitivity declared. 18. External privacy budget approval. 19. Secure randomness distinct from simulation. 20. No private noise seed disclosure. 21. Offline reproduction with pinned inputs. 22. Missing nodes explicit. 23. Registered but unimplemented method unsupported. 24. Standards edition pinned. 25. OCR confidence not calibrated by default. 26. No consumer registration or commercial policy. 27. No ledger validation dependence on forecasts. 28. Stable direct survival tail and legacy compatibility.

## B350 — original feature confirmation, characters 105001–120000
Pinned commit 20489782b237c1f0b01303cb5a7a3be3f03eb7d7; blob d6f6ec08794d816bc2df50b6aaa7f3f7174bb1b3. Sections 62.2–67 and partial 68. Original B349 duplicate removed from both authoritative documents; originally delivered B348 byte identity not established.

### Migration disposition
Retain historical paths as migration evidence only: common/src/numbers.rs and lib.rs (generic helpers; Money owns monetary rounding); calculations/market_risk/src/var.rs (external confidence, covariance, risk policy); calculations/budgeting/src/forecasting.rs, domains/budgeting/src/rolling_forecast.rs, calculations/treasury_fx/src/cash_forecast.rs (generic forecasts versus external planning); domains/audit/src/sampling.rs (generic sampling versus audit materiality and conclusions); domains/analytics/src/benchmarking.rs, domains/treasury/src/treasury_analytics.rs, kernel/ledger-core/src/analytics.rs (generic mathematics versus external interpretation). No consumer audit prerequisite for independent Common design; no consumer code changes.

### Original typed error meanings (42)
InvalidObservation, MissingObservation, NonFiniteInput, InsufficientObservations, InvalidWeight, InvalidProbability, InvalidDistributionParameter, InvalidDistributionSupport, UndefinedStatistic, UndefinedMoment, DivisionByZero, NumericOverflow, NumericUnderflow, PrecisionRequirementNotMet, NumericalInstability, InvalidMatrixDimensions, SingularMatrix, InvalidCovarianceMatrix, InvalidCorrelationMatrix, InvalidSamplingFrame, InvalidSampleSize, InvalidHypothesis, InvalidConfidenceLevel, InvalidRegressionModel, InvalidTimeSeries, InvalidForecastHorizon, InvalidModelAssumption, InvalidSimulationConfiguration, InvalidRandomStream, InvalidSurvivalObservation, InvalidOptimisationConstraint, NonConvergence, UnsupportedMethod, UnsupportedExecutionMode, IncompatiblePartialStatistics, DuplicatePartition, ApproximationRequirementNotMet, MissingReproducibilityEvidence, PrivacyRequirementNotMet, ResourceBudgetExceeded, CalculationCancelled, CompatibilityFailure. Preserve meanings through canonical shared errors; no new enum admission. Undefined is not zero; machine-readable, localisable, testable.

### Eighteen invariants
Probability bounds; distribution support and normalisation; monotonic CDF; nonnegative variance within explicit numerical tolerance (no silent clipping); covariance symmetry and applicable matrix validity; correlation bounds; inclusion probability correctness; missing distinct from zero; declared quantile convention; explicit inference assumptions; forecasts distinct from observations; reproducible simulation configuration; explicit nonconvergence; declared precision/error; pinned historical methods and datasets; no ledger mutation; controlled budgets; authorised disclosure boundaries (external enforcement).

### Twenty-five original regression obligations (not executed)
Empty dataset -> insufficient data; one observation sample variance -> undefined; missing -> not zero; constant correlation -> undefined; negative variance parameter -> invalid; invalid probability -> invalid; extreme normal tail -> stable reference; Cauchy mean -> undefined; singular regression -> diagnostic or approved solver; invalid covariance -> reject or explicit approved repair with evidence; forecast leakage -> detect; identical simulation configuration -> declared replay guarantee; duplicate partition -> reject; incompatible accumulator versions -> reject; nonconverged optimisation -> explicit; approximate quantile -> disclose; invalid sampling weight -> reject; negative path count -> reject at boundary; exhaustion -> controlled failure; cancellation -> explicit; mixed currency -> no unapproved aggregation; missing ledger analytics field -> no fabricated zero (external); VaR confidence -> respected (external); portfolio correlation -> respected (external); statistical result -> cannot mutate ledger (boundary test).

### Thirteen verification families
Analytical solutions, reference datasets, high-precision oracle, property, metamorphic, differential, fuzz, numerical stress, concurrency, distributed merge, reproducibility, integration and performance. Pin reference edition, rights, method, expected tolerance and execution evidence. Independent provider tests use generic fixtures; consumer integration separate.

### Original implementation sequence ST01–75 (historical plan, not admission)
ST01 governance; 02 source inventory; 03 consumer audit (external migration only); 04 actuarial reconciliation; 05 financial math/valuation reconciliation; 06 numerical ownership; 07 canonical contracts; 08 numeric representations; 09 observations/datasets; 10 quality; 11 descriptive; 12 combinatorics; 13 special functions; 14 probability; 15 discrete; 16 continuous; 17 multivariate distributions; 18 composite; 19 normal migration; 20 dependence; 21 randomness; 22 sampling; 23 solvers; 24 linear algebra; 25 optimisation; 26 estimation; 27 inference; 28 resampling; 29 regression; 30 time series; 31 forecasting; 32 multivariate; 33 Bayesian; 34 stochastic; 35 simulation; 36 survival; 37 extremes; 38 uncertainty; 39 robust; 40 anomaly; 41 experimental design; 42 causal; 43 econometrics; 44 indices; 45 inequality; 46 survey; 47 spatial; 48 information theory; 49 reliability; 50 quality control; 51 model evaluation; 52 streaming; 53 approximation; 54 merge; 55 budgets; 56 registry; 57 provenance; 58 privacy mathematics; 59 interoperability; 60 compatibility; 61–67 external integration (Actuarial, Financial Mathematics, Valuation, Market Data, Risk, Audit/Budgeting, Intelligence respectively); 68 Accounting/Ledger isolation; 69 reference verification; 70 stability; 71 security/privacy; 72 offline/distributed; 73 scalability; 74 migration; 75 independent acceptance. ST04–07 collective design qualification; ST08–60 conditional on canonical placement and admission, generic algorithms not duplicated; ST19/60 split provider compatibility and external migration; ST68–75 assurance, external integration not independent provider prerequisite. No placeholders or fabricated results. Seven original 100% targets: approved method coverage, applicable reference tests, accuracy, declared reproducibility, applicable migration, declared offline functionality, provenance. Remaining zero targets continue next slice; no target claimed achieved.

## B351 — final original feature confirmation, characters 120001–131287
Pinned commit 20489782b237c1f0b01303cb5a7a3be3f03eb7d7; blob d6f6ec08794d816bc2df50b6aaa7f3f7174bb1b3. Sections 68–75 complete. All 131287 characters and 75 sections inspected across B343–351. Historical source claims of absent Statistics directory and fifteen designs describe the original drafting context, not the current pinned repository. The 17-document inventory (root plus 16 specialists including Internationalisation) controls. Proposed vimbai_statistics package remains conditional on ADR003/R1; preserve existing root sources until approved migration. Original source audit limitations remain historical evidence; no claim of fresh consumer audit or implementation verification.

### Acceptance targets
Seven 100% targets in B350; thirteen zero targets: silent missing substitutions, fabricated results, undisclosed approximations, undisclosed nonconvergence, duplicate probability, actuarial, financial mathematics, valuation, accounting and ledger engines, unsafe crate-owned Rust, arbitrary hardcoded business limits, mandatory external calculation services. Denominators must be pinned to approved scope, method editions and applicable tests; no target claimed achieved. Migration target external, not a prerequisite to independent provider readiness.

### Individual file specification (29 original headings)
PURPOSE, STATUS, SCOPE, NON_SCOPE, PUBLIC_CONTRACTS, DEPENDENCIES, MATHEMATICAL_DEFINITION, FORMULAS, ASSUMPTIONS, ALGORITHM, INPUT_DOMAIN, OUTPUT_DOMAIN, EDGE_CASES, INVARIANTS, NUMERICAL_PRECISION, NUMERICAL_STABILITY, CONVERGENCE, COMPLEXITY, ERROR_SEMANTICS, SECURITY, PRIVACY, CONCURRENCY, RESOURCE_MANAGEMENT, DETERMINISM, PROVENANCE, COMPATIBILITY, VERIFICATION, ACCEPTANCE_CRITERIA, FREEZE_CRITERIA. Apply to admitted files; nonapplicable headings require rationale. Candidate file names do not supersede canonical FC326–344 or admit APIs.

### Original 35 D4 criteria — disposition, not completion
P = independent provider evidence; C = collective architecture/assurance; M = external migration; F = final independent acceptance. 01 governance audit C; 02 existing statistical source audit P; 03 consumer dependency audit M; 04 numerical responsibility boundaries C; 05 acyclic graph C; 06 Actuarial design C; 07 Financial Mathematics design C; 08 Valuation design C; 09 canonical statistical contracts C; 10 numerical precision P; 11 observations/datasets P; 12 descriptive P; 13 probability P; 14 distributions P; 15 sampling P; 16 inference P; 17 regression P; 18 time series P; 19 forecasting P; 20 Bayesian P; 21 stochastic processes P; 22 simulation P; 23 survival P; 24 numerical optimisation P (generic algorithm placement C); 25 streaming P; 26 distributed merge P; 27 approximation P; 28 resource management P; 29 reproducibility P; 30 privacy/security P (external enforcement C); 31 existing implementation migration M (provider compatibility P); 32 Accounting/Ledger Core isolation C; 33 individual file specifications P; 34 independent mathematical verification P; 35 independent D4 acceptance F. Totals P23 C9 M2 F1. Original checklist was 0/35; no new completion claims. All G3 routes and implementation gates remain open. Independent readiness does not require registering consumers or migrating every domain.

### Specialist handoff
Existing archive specifications, original feature inventory, historical migration findings and canonical contracts consolidated. No competing generic numerical, financial, actuarial, accounting or ledger authority. One authoritative implementation per approved mathematical operation; explicit uncertainty, reproducible evidence, Safe Rust, offline mathematics, configurable budgets. Collective review must resolve shared types, numerical ownership, conditional candidate placement, precedence and dependency qualification before owner freeze. No source code, Cargo changes, tests or benchmarks executed in this batch. Next specialist Market Data; original source feature confirmation complete for Statistics only, not D4. Previously delivered B348 byte identity remains unverified; B350 duplicate correction retained.
