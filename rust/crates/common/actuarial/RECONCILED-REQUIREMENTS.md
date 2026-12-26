> **Second half of the design, not a rival to it.** [ACTUARIAL-DESIGN.md](RECONCILED-REQUIREMENTS.md) governs the scope, file paths and module layout. This file adds the reconciled requirements, interfaces and acceptance cases. Any "authoritative", "replacement" or "candidate" wording below describes an earlier proposal. Paths beginning `common/rust/crates/common/` were moved; see [where each file went](../docs/MOVED-FILES.md).

# Actuarial — authoritative consolidation candidate

Batch 372. Archive-first consolidation; original repository feature confirmation pending. Controlling Common decisions supersede historical proposals below. ADR-003/R1 root-internal default; no package or dependency admission. Consumer-independent contracts, no consumer registry or domain imports. Safe Rust, exact Money, rational arithmetic and explicit bounded approximations; six-decimal journal interchange is not internal precision. No ambient clock, network, storage or scheduling. No arbitrary business caps; caller-supplied budgets and typed incomplete outcomes. Actuarial owns life-contingent and demographic models, assumption semantics, insurance loss and reserve mathematics and pension projections subject to approved specialist allocation. Statistics owns generic estimation and sampling; Financial Mathematics discounting; Calendar temporal conventions; Valuation measurement; Accounting recognition; Ledger Core commitment. Domain administration and regulatory policy external. Historical consumer examples are migration evidence, not provider readiness prerequisites.

## Controlling mathematical semantics

Conditional survival S(n)=product(1-q_i); q_i in [0,1]. Death mass in period i equals prior survival times conditional decrement. Competing decrements must share conditioning and time basis; nonnegative row entries sum to one, absorbing death stays absorbing. Do not normalise mortality across ages. Fractional ages and terminal extrapolation require explicit conventions. Expected present value sums signed benefit times applicable state/event probability times discount factor at qualified payment time. Preserve currency, timing and residual; no automatic recognition. Zero observed experience differs from missing; zero exposure makes rate undefined. Pin model, table, cohort, assumptions, calendar, effective and knowledge cutoffs, financial curve, precision, seed and stream partition where relevant. Assumption revision is not automatic adoption. Incomplete, invalid, unsupported, cancelled and exhausted results cannot masquerade as zero or authoritative completion. Distinguish numerical enclosure from statistical uncertainty; assurance evidence is not certification.

## Canonical contracts

FC-346–362: eight functional, nine assembly. All seven routes in the individual prerequisite assessment remain open; other collective gates remain open. Historical 4375 Fraction assertions and shared 194 reference checks are retained evidence, not Rust tests. No new contracts or edges. Original feature confirmation will use pinned commit 20489782b237c1f0b01303cb5a7a3be3f03eb7d7 and original blob 123943ac36d3c75931b5ebe23c74d00effa22137.


## Retained evidence: specifications/actuarial/LIFE-CONTINGENT-MODELS.md

# Life-contingent mathematical models

Status: proposed normative design; not source verification or approved API. Governing Common ownership and exact numerical specifications apply.

## Assumption evidence
Pin mortality table, age basis, improvement model, transition convention, calendar, discount basis and effective/recorded times. Historical revisions are immutable. Unknown age or missing assumption fails explicitly; no automatic extrapolation. Validate qx in [0,1], nonnegative lx and nonincreasing survival under the declared table convention.

## Survival and multi-state projection
For discrete periods, survival is product of conditional survival probabilities (1-qx). Multi-state transition matrices have nonnegative entries and rows summing to one; propagate state vector by matrix multiplication with exact rational or bounded decimal arithmetic. Absorbing states remain absorbing. Fractional age interpolation requires a named convention. Competing risks must conserve probability mass; do not sum incompatible marginal probabilities.

## Expected benefits and annuities
Expected present value is sum over times and states of probability times benefit times discount factor. Payment timing, currency, contingencies and expense assumptions are explicit. Unknown trigger is unresolved, not zero. Expected benefits are not settled cash flows or ledger entries. Experience comparisons bind exposure and event counts; zero exposure makes rate undefined. Assumption changes require external approval, never automatic adoption.

## Qualification and assurance
Certain survival reduces to ordinary annuity; zero event probability yields zero expected benefit; two-period survival equals conditional product; death cannot transition to alive in an absorbing model. Test invalid tables, missing ages, revised assumptions, mass conservation, extreme horizons and exhausted precision. Result evidence binds inputs, model and assumption editions, error bounds and limitations. No claim of actuarial certification, accounting recognition or insurance administration.

## Batch 46 refinement
See [CONTINGENT-PROJECTION-CONTRACT](docs/specifications/CONTINGENT-PROJECTION-CONTRACT.md) for the proposed interface and qualification obligations.


## Batch 107 — statistical and actuarial refinement
See `assurance/STATISTICAL-ACTUARIAL-INTERFACE-CLOSURE.md` for 18 individual contract dispositions, source evidence and 194 reference checks. Preserve distinct probability and monetary types, stable tail interfaces, immutable assumption editions and explicit incomplete results. No Rust tests, new dependency edges or D4 promotion. Baseline 300 findings, 487 contracts, 573 provisional edges and 187 incomplete contracts retained.


## Retained evidence: specifications/actuarial/CONTINGENT-PROJECTION-CONTRACT.md

# Contingent Projection Contract

Batch 46 — proposed normative design; not implemented or D4-qualified.

## Evidence and scope
Repository `Benwellonedge28/Vimbai`, commit `a8b5ac33941a5a008718c45c6771f0d78de503d3`, original `rust/crates/common/actuarial/ACTUARIAL-DESIGN.md`, blob `123943ac36d3c75931b5ebe23c74d00effa22137`. Opening sections inspected; complete semantic comparison pending. This extends `LIFE-CONTINGENT-MODELS.md` without replacing its requirements or renumbering the original registers.

## Interface and authority
Accept versioned mortality and transition assumptions, initial state distribution, benefit schedule, timing, discount basis and projection horizon. Delegate general estimation to Statistics and discounting to Financial Mathematics. Return state probabilities, expected benefits and certified error bounds, not reserves approved for accounting.

## Execution and failure semantics
Use Safe Rust and explicit caller-supplied resource and precision contexts. Canonical input evidence must include algorithm edition and dependency editions. Reject incompatible units and currencies unless explicit conversion evidence is supplied. Distinguish missing input, invalid input, unsupported method, nonconvergence, cancellation and exhausted resources. Never convert failure into zero. Persist no authoritative financial records; orchestration and storage remain external. Historical replay must not consult mutable latest data.

## Acceptance obligations
Conditional mortality 0.1 then 0.2 yields survival 0.72. A benefit of 100 payable on survival with factor 0.9 has expected present value 64.8. Reject transition rows not summing to one, missing ages and unsupported extrapolation. Absorbing death state remains absorbing.

Test cancellation, resource exhaustion, invalid evidence, numerical ambiguity and deterministic replay. Qualification requires independent reference vectors, cross-platform tests and recorded evidence; these tests are specified, not executed.


## Retained evidence: assurance/ACTUARIAL-ORIGINAL-CLOSURE-REVIEW.md

# Batch 92 — Actuarial original closure review

Proposed design qualification; not implementation or D4 certification.

## Evidence
Fresh retrieval of rust/crates/common/actuarial/ACTUARIAL-DESIGN.md at a8b5ac33941a5a008718c45c6771f0d78de503d3, blob 123943ac36d3c75931b5ebe23c74d00effa22137; opening 15,000 characters reviewed. Historical consumer observations refer to ec730a4c8d21ddf31b37d5c4dc56fb8381c213f3, not freshly verified.

## Ownership and migration
Actuarial owns life tables, mortality and morbidity assumptions, longevity, decrement and multistate models, life-contingent benefits, insurance loss and reserve mathematics, pension projections and demographic models. Statistics owns generic estimation and sampling; Financial Mathematics owns discounting; Calendar owns temporal conventions; Valuation owns measurement basis; Accounting owns recognition and pension roll-forward policy; Insurance, Pensions and Payroll own administration. Regulatory capital policy belongs to Risk and Compliance. Ledger Core remains unchanged. Historical pension implementations substitute expected return for actual zero and duplicate roll-forward arithmetic; migrate through checked adapters, preserving genuine zero and historical results. No new dependency edges admitted.

## Model and execution contract
Pin population, cohort, table edition, effective and knowledge times, improvement basis, benefit terms, currency, discount curve, model version and numerical tolerance. Validate probabilities in [0,1], nonnegative exposures, transition row sums and compatible time steps; distinguish competing decrements from independent probabilities. Survival is nonincreasing for a closed cohort; terminal age and extrapolation require explicit policy. Expected cash flows preserve signed amounts and use Money with explicit approximation bounds. Distinguish observed zero from missing experience. Reserve and premium estimates are conditional model outputs, not accounting recognition or regulatory approval. Stochastic execution pins generator, seed and partition; protect personal data and require reviewed segmentation. Runtime supplies budgets and cancellation; incomplete results cannot be authoritative. Preserve assumption revisions and reproducible evidence; no silent fallback or invented mortality rates.

## Proposed acceptance vectors (not executed)
| ID | Input | Expected |
|---|---|---|
| AQ-01 | q=0.1 | survival 0.9 |
| AQ-02 | successive q=0.1,0.2 | survival 0.72 |
| AQ-03 | q=1.1 | reject |
| AQ-04 | competing decrement probabilities 0.2,0.3 | remaining probability 0.5 |
| AQ-05 | transition row [0.7,0.4] | reject |
| AQ-06 | benefit 100, death probability 0.1, discount factor 0.8 | expected present value 8 |
| AQ-07 | survival benefit 100, survival 0.9, factor 0.8 | expected present value 72 |
| AQ-08 | actual investment return zero | preserve zero, never substitute expected return |
| AQ-09 | missing mortality edition | unavailable, no invented assumption |
| AQ-10 | revised assumptions published after cutoff | preserve historical replay |
| AQ-11 | identical simulation contract | reproducible declared stream |
| AQ-12 | exhausted budget | typed incomplete result, no authoritative posting |

## Register continuity
All sixteen initial specialist reviews now recorded. Existing OVL, CO, DA and FC registers unchanged; no D4 promotion. Individual bindings, full clause comparison, fresh consumer audits, package allocation and executable qualification remain pending. See specifications/actuarial/LIFE-CONTINGENT-MODELS.md and CONTINGENT-PROJECTION-CONTRACT.md.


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


## Retained evidence: assurance/INDIVIDUAL-ACTUARIAL-PREREQUISITES.md

# Batch 159 — Actuarial prerequisites

Archive-based assessment; no fresh source. All anchors remain open.

## FC-346 — Financial Mathematics

Original: | FC-346 `src/actuarial/annuities/life_contingent.rs` | Financial Mathematics → owner review: Exact interface or artifact binding required | 107 | Approve owner and exact interface for Financial Mathematics; reject duplicate implementations; demonstrate boundary and failure semantics before binding. |

Candidate FC-324 `src/financial_math/time_value/discounting.rs`. Discount each survival-contingent payment at its qualified time; no assumed payment timing. Acceptance: typed failures, explicit resource budget, independent vectors and consumer compilation; original facade or provider remains subject to qualification.

## FC-348 — Common versions

Original: | FC-348 `src/actuarial/assumptions/editions.rs` | Common versions → provider candidate: FC-140 src/primitives/versions/mod.rs | 107 | Bind exact export of FC-140 `src/primitives/versions/mod.rs`; prove Common versions semantics with valid and invalid input; compile consumer with declared features. |

Candidate FC-058 `src/primitives/versions/representation.rs`. Bind immutable assumption edition; preserve historical revisions. Acceptance: typed failures, explicit resource budget, independent vectors and consumer compilation; original facade or provider remains subject to qualification.

## FC-348 — Calendar

Original: | FC-348 `src/actuarial/assumptions/editions.rs` | Calendar → provider candidate: FC-190 src/calendar/mod.rs | 107 | Bind exact export of FC-190 `src/calendar/mod.rs`; prove Calendar semantics with valid and invalid input; compile consumer with declared features. |

Candidate FC-079 `src/temporal/interval.rs`. Separate effective and knowledge intervals; reject ambiguous selection. Acceptance: typed failures, explicit resource budget, independent vectors and consumer compilation; original facade or provider remains subject to qualification.

## FC-350 — Contracts

Original: | FC-350 `src/actuarial/cash_flows/contingencies.rs` | Contracts → provider candidate: FC-274 src/contracts/mod.rs | 107 | Bind exact export of FC-274 `src/contracts/mod.rs`; prove Contracts semantics with valid and invalid input; compile consumer with declared features. |

Candidate FC-276 `src/contracts/terms/contingencies.rs`. Represent trigger evidence separately from probability; unknown trigger is not false. Acceptance: typed failures, explicit resource budget, independent vectors and consumer compilation; original facade or provider remains subject to qualification.

## FC-350 — Common Money

Original: | FC-350 `src/actuarial/cash_flows/contingencies.rs` | Common Money → provider candidate: FC-125 src/monetary/mod.rs | 107 | Bind exact export of FC-125 `src/monetary/mod.rs`; prove Common Money semantics with valid and invalid input; compile consumer with declared features. |

Candidate FC-024 `src/monetary/representation/amount.rs`. Use exact signed Money; separate currencies and preserve residual. Acceptance: typed failures, explicit resource budget, independent vectors and consumer compilation; original facade or provider remains subject to qualification.

## FC-352 — Statistics

Original: | FC-352 `src/actuarial/experience/assumption_changes.rs` | Statistics → provider candidate: FC-337 src/statistics/mod.rs | 107 | Bind exact export of FC-337 `src/statistics/mod.rs`; prove Statistics semantics with valid and invalid input; compile consumer with declared features. |

Candidate FC-329 `src/statistics/descriptive/moments.rs`. Compare qualified experience moments with explicit exposure and sample conventions; no automatic assumption replacement. Acceptance: typed failures, explicit resource budget, independent vectors and consumer compilation; original facade or provider remains subject to qualification.

## FC-355 — Statistics weights

Original: | FC-355 `src/actuarial/life_tables/validation.rs` | Statistics weights → owner review: Exact interface or artifact binding required | 107 | Approve owner and exact interface for Statistics weights; reject duplicate implementations; demonstrate boundary and failure semantics before binding. |

Candidate FC-339 `src/statistics/probability/weights.rs`. Validate conditional mortality probabilities individually; do not normalize across ages as mutually exclusive weights. Acceptance: typed failures, explicit resource budget, independent vectors and consumer compilation; original facade or provider remains subject to qualification.

## Reference verification

4375 exact Fraction assertions across 625 four-period conditional mortality sequences: survival monotonicity, conservation, nonnegative death mass and product identity. No Rust or actuarial table validation tested. Cumulative 91/312 assessed; all open.


## Retained evidence: actuarial/RECONCILIATION-WORKING.md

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


## Canonical extract: FINANCIAL-STATISTICAL-ACTUARIAL-SIGNATURE-RECONCILIATION.md

### FC-346 — `src/actuarial/annuities/life_contingent.rs`
```rust
pub fn life_annuity(terms: &AnnuityTerms, survival: &SurvivalProjection, curve: &DiscountCurve, budget: &mut WorkBudget) -> Result<Bounded<Money>, ActuarialError>;
```
Explicit payment timing and survival conditioning; no posting.
Acceptance: exercise stated invariant and its negative case, deterministic replay of identical inputs, explicit budget exhaustion.

### FC-347 — `src/actuarial/annuities/mod.rs`
Assembly only: life_contingent.rs. Verify visibility and no duplicate implementations.

### FC-348 — `src/actuarial/assumptions/editions.rs`
```rust
pub fn resolve_assumptions(id: &AssumptionEditionId, snapshot: &AssumptionSnapshot, budget: &mut WorkBudget) -> Result<AssumptionEdition, ActuarialError>;
```
Immutable edition; no silent latest substitution.
Acceptance: exercise stated invariant and its negative case, deterministic replay of identical inputs, explicit budget exhaustion.

### FC-349 — `src/actuarial/assumptions/mod.rs`
Assembly only: editions.rs. Verify visibility and no duplicate implementations.

### FC-350 — `src/actuarial/cash_flows/contingencies.rs`
```rust
pub fn contingent_cash_flows(terms: &ContingentTerms, projection: &SurvivalProjection, budget: &mut WorkBudget) -> Result<ExpectedCashFlows, ActuarialError>;
```
Distinguish expected from contractual flows; retain probability evidence.
Acceptance: exercise stated invariant and its negative case, deterministic replay of identical inputs, explicit budget exhaustion.

### FC-351 — `src/actuarial/cash_flows/mod.rs`
Assembly only: contingencies.rs. Verify visibility and no duplicate implementations.

### FC-352 — `src/actuarial/experience/assumption_changes.rs`
```rust
pub fn compare_assumptions(old: &AssumptionEdition, new: &AssumptionEdition, budget: &mut WorkBudget) -> Result<AssumptionChangeSet, ActuarialError>;
```
Preserve both editions; no automatic adoption.
Acceptance: exercise stated invariant and its negative case, deterministic replay of identical inputs, explicit budget exhaustion.

### FC-353 — `src/actuarial/experience/mod.rs`
Assembly only: assumption_changes.rs. Verify visibility and no duplicate implementations.

### FC-354 — `src/actuarial/life_tables/mod.rs`
Assembly only: validation.rs. Verify visibility and no duplicate implementations.

### FC-355 — `src/actuarial/life_tables/validation.rs`
```rust
pub fn validate_life_table(table: &LifeTable, policy: &LifeTablePolicy, budget: &mut WorkBudget) -> Result<QualifiedLifeTable, ActuarialError>;
```
Reject invalid probabilities and missing required ages; explicit terminal convention.
Acceptance: exercise stated invariant and its negative case, deterministic replay of identical inputs, explicit budget exhaustion.

### FC-356 — `src/actuarial/mod.rs`
Assembly only: annuities, assumptions, cash_flows, experience, life_tables, models, results, survival. Verify visibility and no duplicate implementations.

### FC-357 — `src/actuarial/models/mod.rs`
Assembly only: projection.rs. Verify visibility and no duplicate implementations.

### FC-358 — `src/actuarial/models/projection.rs`
```rust
pub fn project_survival(table: &QualifiedLifeTable, assumptions: &AssumptionEdition, interval: &ProjectionInterval, budget: &mut WorkBudget) -> Result<SurvivalProjection, ActuarialError>;
```
Bind time grid and assumptions; conserve probability mass.
Acceptance: exercise stated invariant and its negative case, deterministic replay of identical inputs, explicit budget exhaustion.

### FC-359 — `src/actuarial/results/assurance.rs`
```rust
pub fn assure_result(result: &ActuarialResult, requirements: &AssuranceRequirements, budget: &mut WorkBudget) -> Result<AssuranceEvidence, ActuarialError>;
```
Report unmet requirements; no fabricated assurance.
Acceptance: exercise stated invariant and its negative case, deterministic replay of identical inputs, explicit budget exhaustion.

### FC-360 — `src/actuarial/results/mod.rs`
Assembly only: assurance.rs. Verify visibility and no duplicate implementations.

### FC-361 — `src/actuarial/survival/mod.rs`
Assembly only: transitions.rs. Verify visibility and no duplicate implementations.

### FC-362 — `src/actuarial/survival/transitions.rs`
```rust
pub fn transition(state: &SurvivalState, decrements: &QualifiedDecrements, budget: &mut WorkBudget) -> Result<SurvivalState, ActuarialError>;
```
Competing decrement probabilities conserve mass; reject invalid totals.
Acceptance: exercise stated invariant and its negative case, deterministic replay of identical inputs, explicit budget exhaustion.


## Batch 185 — Financial mathematics, statistics and actuarial enrichment

See `common/rust/crates/common/assurance/FINANCIAL-STATISTICAL-ACTUARIAL-IMPLEMENTATION-WORK-PACKAGES.md` for FC-309–362, 54 contracts (28 assembly, 26 functional). Cumulative 362/487 enriched. Pinned normal.rs inspected; no Rust execution; all admissions pending.


## Canonical extract: FINANCIAL-STATISTICAL-ACTUARIAL-IMPLEMENTATION-WORK-PACKAGES.md

## FC-346 — `src/actuarial/annuities/life_contingent.rs`

- **Responsibility:** Calculate life-contingent annuity value
- **Inputs:** Payment schedule, survival probabilities, discount factors
- **Outputs:** Exact or bounded expected present value
- **Invariant:** Payment timing explicit
- **Failure:** Missing mortality or discount evidence
- **Semantic prerequisite:** survival/transitions.rs; Financial Mathematics
- **Acceptance:** Certain survival reduces to ordinary annuity

**Inherited interface:**

```rust
pub fn life_annuity(terms: &AnnuityTerms, survival: &SurvivalProjection, curve: &DiscountCurve, budget: &mut WorkBudget) -> Result<Bounded<Money>, ActuarialError>;
```
Explicit payment timing and survival conditioning; no posting.
Acceptance: exercise stated invariant and its negative case, deterministic replay of identical inputs, explicit budget exhaustion.

**Implementation change:** Explicit payment timing and survival conditioning; no posting. Bind supplied precision, units, model assumptions and immutable edition where applicable; reject invalid domains and missing evidence; return qualified uncertainty or explicit nonconvergence. Add regression for the canonical counterexample and verify no partial result on failure.

**Dependency routing:**

| FC-346 | `src/actuarial/annuities/life_contingent.rs` | 4 | 15 | FC-362 |  | Certain survival reduces to ordinary annuity |

**Completion evidence:** source and consumer inventory, compiled Rust interfaces, positive and negative regression results, edition and fixture digests, reviewer admission. Pending.

## FC-347 — `src/actuarial/annuities/mod.rs`

- **Responsibility:** Declare and curate actuarial/annuities module
- **Inputs:** Qualified child declarations: src/actuarial/annuities/life_contingent.rs
- **Outputs:** Reviewed module namespace
- **Invariant:** No independent algorithms or blanket exports
- **Failure:** Missing or duplicate child declaration
- **Semantic prerequisite:** src/actuarial/annuities/life_contingent.rs
- **Acceptance:** Compile checks resolve each child once and reject private imports

**Inherited interface:**

Assembly only: life_contingent.rs. Verify visibility and no duplicate implementations.

**Implementation change:** Declare qualified direct children src/actuarial/annuities/life_contingent.rs. Compile intended exports and reject private imports; no duplicated algorithms or types.

**Dependency routing:**

| FC-347 | `src/actuarial/annuities/mod.rs` | 5 | 16 | FC-346 |  | Compile checks resolve each child once and reject private imports |

**Completion evidence:** source and consumer inventory, compiled Rust interfaces, positive and negative regression results, edition and fixture digests, reviewer admission. Pending.

## FC-348 — `src/actuarial/assumptions/editions.rs`

- **Responsibility:** Bind immutable actuarial assumption sets
- **Inputs:** Table editions, improvement model, effective and recorded dates
- **Outputs:** Qualified assumption snapshot
- **Invariant:** No retrospective overwrite
- **Failure:** Missing edition or contradictory validity
- **Semantic prerequisite:** Common versions; Calendar
- **Acceptance:** Revised mortality retains earlier valuation basis

**Inherited interface:**

```rust
pub fn resolve_assumptions(id: &AssumptionEditionId, snapshot: &AssumptionSnapshot, budget: &mut WorkBudget) -> Result<AssumptionEdition, ActuarialError>;
```
Immutable edition; no silent latest substitution.
Acceptance: exercise stated invariant and its negative case, deterministic replay of identical inputs, explicit budget exhaustion.

**Implementation change:** Immutable edition; no silent latest substitution. Bind supplied precision, units, model assumptions and immutable edition where applicable; reject invalid domains and missing evidence; return qualified uncertainty or explicit nonconvergence. Add regression for the canonical counterexample and verify no partial result on failure.

**Dependency routing:**

| FC-348 | `src/actuarial/assumptions/editions.rs` | 1 | 12 |  | FC-140, FC-190 | Revised mortality retains earlier valuation basis |

**Completion evidence:** source and consumer inventory, compiled Rust interfaces, positive and negative regression results, edition and fixture digests, reviewer admission. Pending.

## FC-349 — `src/actuarial/assumptions/mod.rs`

- **Responsibility:** Declare and curate actuarial/assumptions module
- **Inputs:** Qualified child declarations: src/actuarial/assumptions/editions.rs
- **Outputs:** Reviewed module namespace
- **Invariant:** No independent algorithms or blanket exports
- **Failure:** Missing or duplicate child declaration
- **Semantic prerequisite:** src/actuarial/assumptions/editions.rs
- **Acceptance:** Compile checks resolve each child once and reject private imports

**Inherited interface:**

Assembly only: editions.rs. Verify visibility and no duplicate implementations.

**Implementation change:** Declare qualified direct children src/actuarial/assumptions/editions.rs. Compile intended exports and reject private imports; no duplicated algorithms or types.

**Dependency routing:**

| FC-349 | `src/actuarial/assumptions/mod.rs` | 2 | 13 | FC-348 |  | Compile checks resolve each child once and reject private imports |

**Completion evidence:** source and consumer inventory, compiled Rust interfaces, positive and negative regression results, edition and fixture digests, reviewer admission. Pending.

## FC-350 — `src/actuarial/cash_flows/contingencies.rs`

- **Responsibility:** Evaluate contingent expected cash flows
- **Inputs:** Benefit terms, transition probabilities, timing
- **Outputs:** Expected cash-flow candidates
- **Invariant:** Expectation not actual payment
- **Failure:** Unknown trigger or incompatible currency
- **Semantic prerequisite:** survival/transitions.rs; Contracts; Common Money
- **Acceptance:** Zero event probability gives zero expected benefit

**Inherited interface:**

```rust
pub fn contingent_cash_flows(terms: &ContingentTerms, projection: &SurvivalProjection, budget: &mut WorkBudget) -> Result<ExpectedCashFlows, ActuarialError>;
```
Distinguish expected from contractual flows; retain probability evidence.
Acceptance: exercise stated invariant and its negative case, deterministic replay of identical inputs, explicit budget exhaustion.

**Implementation change:** Distinguish expected from contractual flows; retain probability evidence. Bind supplied precision, units, model assumptions and immutable edition where applicable; reject invalid domains and missing evidence; return qualified uncertainty or explicit nonconvergence. Add regression for the canonical counterexample and verify no partial result on failure.

**Dependency routing:**

| FC-350 | `src/actuarial/cash_flows/contingencies.rs` | 4 | 16 | FC-362 | FC-125, FC-274 | Zero event probability gives zero expected benefit |

**Completion evidence:** source and consumer inventory, compiled Rust interfaces, positive and negative regression results, edition and fixture digests, reviewer admission. Pending.

## FC-351 — `src/actuarial/cash_flows/mod.rs`

- **Responsibility:** Declare and curate actuarial/cash_flows module
- **Inputs:** Qualified child declarations: src/actuarial/cash_flows/contingencies.rs
- **Outputs:** Reviewed module namespace
- **Invariant:** No independent algorithms or blanket exports
- **Failure:** Missing or duplicate child declaration
- **Semantic prerequisite:** src/actuarial/cash_flows/contingencies.rs
- **Acceptance:** Compile checks resolve each child once and reject private imports

**Inherited interface:**

Assembly only: contingencies.rs. Verify visibility and no duplicate implementations.

**Implementation change:** Declare qualified direct children src/actuarial/cash_flows/contingencies.rs. Compile intended exports and reject private imports; no duplicated algorithms or types.

**Dependency routing:**

| FC-351 | `src/actuarial/cash_flows/mod.rs` | 5 | 17 | FC-350 |  | Compile checks resolve each child once and reject private imports |

**Completion evidence:** source and consumer inventory, compiled Rust interfaces, positive and negative regression results, edition and fixture digests, reviewer admission. Pending.

## FC-352 — `src/actuarial/experience/assumption_changes.rs`

- **Responsibility:** Compare experience and assumption revisions
- **Inputs:** Observed exposures, events, old and new assumptions
- **Outputs:** Experience diagnostics and attribution
- **Invariant:** No automatic assumption adoption
- **Failure:** Missing exposure or incomparable basis
- **Semantic prerequisite:** Statistics; assumptions/editions.rs
- **Acceptance:** Zero exposure yields undefined rate not zero

**Inherited interface:**

```rust
pub fn compare_assumptions(old: &AssumptionEdition, new: &AssumptionEdition, budget: &mut WorkBudget) -> Result<AssumptionChangeSet, ActuarialError>;
```
Preserve both editions; no automatic adoption.
Acceptance: exercise stated invariant and its negative case, deterministic replay of identical inputs, explicit budget exhaustion.

**Implementation change:** Preserve both editions; no automatic adoption. Bind supplied precision, units, model assumptions and immutable edition where applicable; reject invalid domains and missing evidence; return qualified uncertainty or explicit nonconvergence. Add regression for the canonical counterexample and verify no partial result on failure.

**Dependency routing:**

| FC-352 | `src/actuarial/experience/assumption_changes.rs` | 2 | 15 | FC-348 | FC-337 | Zero exposure yields undefined rate not zero |

**Completion evidence:** source and consumer inventory, compiled Rust interfaces, positive and negative regression results, edition and fixture digests, reviewer admission. Pending.

## FC-353 — `src/actuarial/experience/mod.rs`

- **Responsibility:** Declare and curate actuarial/experience module
- **Inputs:** Qualified child declarations: src/actuarial/experience/assumption_changes.rs
- **Outputs:** Reviewed module namespace
- **Invariant:** No independent algorithms or blanket exports
- **Failure:** Missing or duplicate child declaration
- **Semantic prerequisite:** src/actuarial/experience/assumption_changes.rs
- **Acceptance:** Compile checks resolve each child once and reject private imports

**Inherited interface:**

Assembly only: assumption_changes.rs. Verify visibility and no duplicate implementations.

**Implementation change:** Declare qualified direct children src/actuarial/experience/assumption_changes.rs. Compile intended exports and reject private imports; no duplicated algorithms or types.

**Dependency routing:**

| FC-353 | `src/actuarial/experience/mod.rs` | 3 | 16 | FC-352 |  | Compile checks resolve each child once and reject private imports |

**Completion evidence:** source and consumer inventory, compiled Rust interfaces, positive and negative regression results, edition and fixture digests, reviewer admission. Pending.

## FC-354 — `src/actuarial/life_tables/mod.rs`

- **Responsibility:** Declare and curate actuarial/life_tables module
- **Inputs:** Qualified child declarations: src/actuarial/life_tables/validation.rs
- **Outputs:** Reviewed module namespace
- **Invariant:** No independent algorithms or blanket exports
- **Failure:** Missing or duplicate child declaration
- **Semantic prerequisite:** src/actuarial/life_tables/validation.rs
- **Acceptance:** Compile checks resolve each child once and reject private imports

**Inherited interface:**

Assembly only: validation.rs. Verify visibility and no duplicate implementations.

**Implementation change:** Declare qualified direct children src/actuarial/life_tables/validation.rs. Compile intended exports and reject private imports; no duplicated algorithms or types.

**Dependency routing:**

| FC-354 | `src/actuarial/life_tables/mod.rs` | 3 | 14 | FC-355 |  | Compile checks resolve each child once and reject private imports |

**Completion evidence:** source and consumer inventory, compiled Rust interfaces, positive and negative regression results, edition and fixture digests, reviewer admission. Pending.

## FC-355 — `src/actuarial/life_tables/validation.rs`

- **Responsibility:** Validate mortality and survival tables
- **Inputs:** Age basis, qx, lx, table edition
- **Outputs:** Qualified life table
- **Invariant:** Probabilities bounded and survival nonincreasing
- **Failure:** Inconsistent table or missing required age
- **Semantic prerequisite:** Statistics weights; assumptions/editions.rs
- **Acceptance:** qx greater than one rejected

**Inherited interface:**

```rust
pub fn validate_life_table(table: &LifeTable, policy: &LifeTablePolicy, budget: &mut WorkBudget) -> Result<QualifiedLifeTable, ActuarialError>;
```
Reject invalid probabilities and missing required ages; explicit terminal convention.
Acceptance: exercise stated invariant and its negative case, deterministic replay of identical inputs, explicit budget exhaustion.

**Implementation change:** Reject invalid probabilities and missing required ages; explicit terminal convention. Bind supplied precision, units, model assumptions and immutable edition where applicable; reject invalid domains and missing evidence; return qualified uncertainty or explicit nonconvergence. Add regression for the canonical counterexample and verify no partial result on failure.

**Dependency routing:**

| FC-355 | `src/actuarial/life_tables/validation.rs` | 2 | 13 | FC-348 |  | qx greater than one rejected |

**Completion evidence:** source and consumer inventory, compiled Rust interfaces, positive and negative regression results, edition and fixture digests, reviewer admission. Pending.

## FC-356 — `src/actuarial/mod.rs`

- **Responsibility:** Declare and curate actuarial module
- **Inputs:** Qualified child declarations: src/actuarial/annuities/mod.rs, src/actuarial/assumptions/mod.rs, src/actuarial/cash_flows/mod.rs, src/actuarial/experience/mod.rs, src/actuarial/life_tables/mod.rs, src/actuarial/models/mod.rs, src/actuarial/results/mod.rs, src/actuarial/survival/mod.rs
- **Outputs:** Reviewed module namespace
- **Invariant:** No independent algorithms or blanket exports
- **Failure:** Missing or duplicate child declaration
- **Semantic prerequisite:** src/actuarial/annuities/mod.rs; src/actuarial/assumptions/mod.rs; src/actuarial/cash_flows/mod.rs; src/actuarial/experience/mod.rs; src/actuarial/life_tables/mod.rs; src/actuarial/models/mod.rs; src/actuarial/results/mod.rs; src/actuarial/survival/mod.rs
- **Acceptance:** Compile checks resolve each child once and reject private imports

**Inherited interface:**

Assembly only: annuities, assumptions, cash_flows, experience, life_tables, models, results, survival. Verify visibility and no duplicate implementations.

**Implementation change:** Declare qualified direct children src/actuarial/annuities/mod.rs, src/actuarial/assumptions/mod.rs, src/actuarial/cash_flows/mod.rs, src/actuarial/experience/mod.rs, src/actuarial/life_tables/mod.rs, src/actuarial/models/mod.rs, src/actuarial/results/mod.rs, src/actuarial/survival/mod.rs. Compile intended exports and reject private imports; no duplicated algorithms or types.

**Dependency routing:**

| FC-356 | `src/actuarial/mod.rs` | 8 | 20 | FC-347, FC-349, FC-351, FC-353, FC-354, FC-357, FC-360, FC-361 |  | Compile checks resolve each child once and reject private imports |

**Completion evidence:** source and consumer inventory, compiled Rust interfaces, positive and negative regression results, edition and fixture digests, reviewer admission. Pending.

## FC-357 — `src/actuarial/models/mod.rs`

- **Responsibility:** Declare and curate actuarial/models module
- **Inputs:** Qualified child declarations: src/actuarial/models/projection.rs
- **Outputs:** Reviewed module namespace
- **Invariant:** No independent algorithms or blanket exports
- **Failure:** Missing or duplicate child declaration
- **Semantic prerequisite:** src/actuarial/models/projection.rs
- **Acceptance:** Compile checks resolve each child once and reject private imports

**Inherited interface:**

Assembly only: projection.rs. Verify visibility and no duplicate implementations.

**Implementation change:** Declare qualified direct children src/actuarial/models/projection.rs. Compile intended exports and reject private imports; no duplicated algorithms or types.

**Dependency routing:**

| FC-357 | `src/actuarial/models/mod.rs` | 6 | 18 | FC-358 |  | Compile checks resolve each child once and reject private imports |

**Completion evidence:** source and consumer inventory, compiled Rust interfaces, positive and negative regression results, edition and fixture digests, reviewer admission. Pending.

## FC-358 — `src/actuarial/models/projection.rs`

- **Responsibility:** Project multi-state actuarial model
- **Inputs:** Initial state, transition assumptions, horizon, scenario
- **Outputs:** State probabilities and expected flows
- **Invariant:** Probability mass conserved
- **Failure:** Invalid transition or resource exhaustion
- **Semantic prerequisite:** survival/transitions.rs; cash_flows/contingencies.rs
- **Acceptance:** Absorbing death state cannot return to alive

**Inherited interface:**

```rust
pub fn project_survival(table: &QualifiedLifeTable, assumptions: &AssumptionEdition, interval: &ProjectionInterval, budget: &mut WorkBudget) -> Result<SurvivalProjection, ActuarialError>;
```
Bind time grid and assumptions; conserve probability mass.
Acceptance: exercise stated invariant and its negative case, deterministic replay of identical inputs, explicit budget exhaustion.

**Implementation change:** Bind time grid and assumptions; conserve probability mass. Bind supplied precision, units, model assumptions and immutable edition where applicable; reject invalid domains and missing evidence; return qualified uncertainty or explicit nonconvergence. Add regression for the canonical counterexample and verify no partial result on failure.

**Dependency routing:**

| FC-358 | `src/actuarial/models/projection.rs` | 5 | 17 | FC-350, FC-362 |  | Absorbing death state cannot return to alive |

**Completion evidence:** source and consumer inventory, compiled Rust interfaces, positive and negative regression results, edition and fixture digests, reviewer admission. Pending.

## FC-359 — `src/actuarial/results/assurance.rs`

- **Responsibility:** Bind actuarial results to reproducibility evidence
- **Inputs:** Model edition, assumptions, inputs, numerical bounds
- **Outputs:** Qualified result evidence
- **Invariant:** No regulatory certification claim
- **Failure:** Missing provenance or unresolved precision
- **Semantic prerequisite:** assumptions/editions.rs; models/projection.rs
- **Acceptance:** Changed assumption edition changes result evidence

**Inherited interface:**

```rust
pub fn assure_result(result: &ActuarialResult, requirements: &AssuranceRequirements, budget: &mut WorkBudget) -> Result<AssuranceEvidence, ActuarialError>;
```
Report unmet requirements; no fabricated assurance.
Acceptance: exercise stated invariant and its negative case, deterministic replay of identical inputs, explicit budget exhaustion.

**Implementation change:** Report unmet requirements; no fabricated assurance. Bind supplied precision, units, model assumptions and immutable edition where applicable; reject invalid domains and missing evidence; return qualified uncertainty or explicit nonconvergence. Add regression for the canonical counterexample and verify no partial result on failure.

**Dependency routing:**

| FC-359 | `src/actuarial/results/assurance.rs` | 6 | 18 | FC-348, FC-358 |  | Changed assumption edition changes result evidence |

**Completion evidence:** source and consumer inventory, compiled Rust interfaces, positive and negative regression results, edition and fixture digests, reviewer admission. Pending.

## FC-360 — `src/actuarial/results/mod.rs`

- **Responsibility:** Declare and curate actuarial/results module
- **Inputs:** Qualified child declarations: src/actuarial/results/assurance.rs
- **Outputs:** Reviewed module namespace
- **Invariant:** No independent algorithms or blanket exports
- **Failure:** Missing or duplicate child declaration
- **Semantic prerequisite:** src/actuarial/results/assurance.rs
- **Acceptance:** Compile checks resolve each child once and reject private imports

**Inherited interface:**

Assembly only: assurance.rs. Verify visibility and no duplicate implementations.

**Implementation change:** Declare qualified direct children src/actuarial/results/assurance.rs. Compile intended exports and reject private imports; no duplicated algorithms or types.

**Dependency routing:**

| FC-360 | `src/actuarial/results/mod.rs` | 7 | 19 | FC-359 |  | Compile checks resolve each child once and reject private imports |

**Completion evidence:** source and consumer inventory, compiled Rust interfaces, positive and negative regression results, edition and fixture digests, reviewer admission. Pending.

## FC-361 — `src/actuarial/survival/mod.rs`

- **Responsibility:** Declare and curate actuarial/survival module
- **Inputs:** Qualified child declarations: src/actuarial/survival/transitions.rs
- **Outputs:** Reviewed module namespace
- **Invariant:** No independent algorithms or blanket exports
- **Failure:** Missing or duplicate child declaration
- **Semantic prerequisite:** src/actuarial/survival/transitions.rs
- **Acceptance:** Compile checks resolve each child once and reject private imports

**Inherited interface:**

Assembly only: transitions.rs. Verify visibility and no duplicate implementations.

**Implementation change:** Declare qualified direct children src/actuarial/survival/transitions.rs. Compile intended exports and reject private imports; no duplicated algorithms or types.

**Dependency routing:**

| FC-361 | `src/actuarial/survival/mod.rs` | 4 | 15 | FC-362 |  | Compile checks resolve each child once and reject private imports |

**Completion evidence:** source and consumer inventory, compiled Rust interfaces, positive and negative regression results, edition and fixture digests, reviewer admission. Pending.

## FC-362 — `src/actuarial/survival/transitions.rs`

- **Responsibility:** Compute survival and state transitions
- **Inputs:** Qualified table, interval, transition convention
- **Outputs:** Survival or transition probabilities
- **Invariant:** No negative mass or implicit interpolation
- **Failure:** Unsupported age or invalid transition
- **Semantic prerequisite:** life_tables/validation.rs; Calendar
- **Acceptance:** Survival over two periods equals product of conditional survivals

**Inherited interface:**

```rust
pub fn transition(state: &SurvivalState, decrements: &QualifiedDecrements, budget: &mut WorkBudget) -> Result<SurvivalState, ActuarialError>;
```
Competing decrement probabilities conserve mass; reject invalid totals.
Acceptance: exercise stated invariant and its negative case, deterministic replay of identical inputs, explicit budget exhaustion.

**Implementation change:** Competing decrement probabilities conserve mass; reject invalid totals. Bind supplied precision, units, model assumptions and immutable edition where applicable; reject invalid domains and missing evidence; return qualified uncertainty or explicit nonconvergence. Add regression for the canonical counterexample and verify no partial result on failure.

**Dependency routing:**

| FC-362 | `src/actuarial/survival/transitions.rs` | 3 | 14 | FC-355 | FC-190 | Survival over two periods equals product of conditional survivals |

**Completion evidence:** source and consumer inventory, compiled Rust interfaces, positive and negative regression results, edition and fixture digests, reviewer admission. Pending.


## B373 — Original Actuarial feature confirmation (1–15000)

Source: rust/crates/common/actuarial/ACTUARIAL-DESIGN.md, commit 20489782b237c1f0b01303cb5a7a3be3f03eb7d7, blob 123943ac36d3c75931b5ebe23c74d00effa22137, 124389 characters, next offset 15001. Historical audit ec730a4c8d21ddf31b37d5c4dc56fb8381c213f3 is evidence, not a fresh source audit. Original proposed standalone package is subordinate to ADR-003/R1; root internal module remains default. No new edges or contracts admitted.

### Historical migration evidence
Original source identifies pension.rs in equity_payroll and group_accounting, IFRS provisions.rs, payroll benefits.rs, finance insurance_claims.rs, receivables provision.rs, Common money/normal/numbers/dates and Ledger Core lib/analytics/double_entry/hash_chain/reversal. Preserve the thirteen reported findings: f64 pension money; duplicate roll-forward; actual zero return replaced by expected return in Equity Payroll; same documented substitution in Group Accounting; two-decimal rounding; supplied actuarial gains/losses; five fixed benefit types; four fixed leave types; invalid money becomes zero; claims retrieval limit 500; basic settlement arithmetic; normal functions mixed with Black-Scholes; absent probability flag defaults probable. These are historical findings, not fresh defects. Pension roll-forward is accounting, not actuarial projection. Benefits/leave catalogues and claims pagination belong to owning domains. Recognition evidence belongs to Accounting. Statistics owns normal distribution, Valuation owns pricing. No domain migration required for independent provider readiness.

### Capability preservation
Sixteen profiles: life insurance (mortality benefits/premiums); general insurance (frequency/severity/aggregate loss); health (morbidity/utilisation/cost); pensions (retirement obligations); social security (population/contributions); employee benefits (long-term obligations); reinsurance (retained/transferred loss); annuities (life-contingent payments); disability (incidence/recovery/duration); demography (transitions/longevity); public finance (social expenditure); agriculture (exposure/loss); microinsurance; cooperative finance (mutual benefit/pooling); Takaful (cooperative insurance mathematics); future arrangements. These are open capability examples, never consumer registration or commercial policy. Actuarial owns contingent mathematical semantics, not insurance/pension administration, recognition or economic measurement policy.

### Nineteen original engineering objectives
Correctness, universality, monetary integrity, statistical integrity, financial integrity, determinism, transparency, historical integrity, extensibility, privacy, fairness, offline-first, sovereignty, scalability, resilience, portability, security, safety, longevity. Fairness means reviewable segmentation, evidence and assumptions, not a claim of certified fairness or automatic permission to use sensitive attributes. Minimise personal data; external authority supplies lawful scope. Reuse Money, Currency, Financial Mathematics, Statistics and approved sampling primitives only through admitted contracts. Actuarial owns mortality, longevity, life tables, survival-contingent models, insurance loss models, actuarial premium and reserve estimates, pension obligation models and demographic actuarial projections. Generic statistical fitting and sampling remain external; actuarial model applicability and interpretation remain local. No mandatory provider, network, clock or universal population assumptions. Explicit resource budgets and typed failure, Safe Rust. Historical editions remain reproducible.

### Proposed regression obligations (not executed)
1. Observed zero investment return remains zero. 2. Missing return is distinct from zero. 3. Invalid money is rejected. 4. Exact monetary inputs beyond binary float precision survive. 5. Currency precision is explicit, not universal two decimals. 6. Pension roll-forward remains external. 7. Supplied actuarial gain/loss is distinguishable from independently calculated evidence. 8. Unknown benefit types do not require provider changes. 9. Unknown leave types do not require provider changes. 10. Large claims datasets use explicit budgets, not fixed 500 limit. 11. Missing recognition probability never becomes probable. 12. Normal distribution uses shared Statistics. 13. Black-Scholes is not actuarial ownership. 14. Unknown consumer uses generic contracts. 15. Offline retained inputs produce reproducible results. 16. Assumption revision is pinned. 17. Segmentation rationale is explicit. 18. Sensitive attributes are not mandatory identity fields. 19. Resource exhaustion is typed. 20. No financial posting side effect.

Status: first 15000/124389 original characters confirmed; seven individually assessed prerequisite routes remain open. No Rust tests run, no implementation admission or freeze. Continue original offset 15001.


## B374 — Original feature confirmation, characters 15001–30000
Evidence: repository Benwellonedge28/Vimbai, commit 20489782b237c1f0b01303cb5a7a3be3f03eb7d7, rust/crates/common/actuarial/ACTUARIAL-DESIGN.md, blob 123943ac36d3c75931b5ebe23c74d00effa22137, total 124389 characters. This is a logical capability inventory subordinate to FC346–362 and ADR003/R1, not new package or file admission. Original dependency illustration is not a new graph. No reverse dependencies on consumers; external observations supplied as immutable snapshots. Contracts, Market Data, Valuation, Risk, Standards, Jurisdiction, Accounting, Ledger Core, storage/runtime and Security retain their authorities. Policy/claims/pension administration and enrolment remain external.

### Confirmed logical groups and feature coverage
- foundation: calculation/request/result/context/method/status/capabilities/constraints/limitations.
- identity: model ID/version, assumption ID/version, table ID/version, cohort, scenario, projection, evidence reference; reuse generic identity primitives.
- primitives: age, attained/entry age, duration, exposure, life/event counts, probability reference, hazard and transition rates, benefit amount, factor, period. Calendar and Units authoritative; rate and probability not interchangeable.
- assumptions: set, definition, basis, snapshot, versioning, dependencies, override, selection, validation, uncertainty, comparison. Demographic: mortality, longevity, fertility, migration, retirement, disability, recovery, withdrawal, dependants. Economic: discount, inflation, salary growth, indexation, medical inflation, investment return, expense growth. Behavioural: lapse, surrender, renewal, contribution, benefit option, policyholder behaviour. Explicit edition, scope, provenance and applicability; no silent defaults.
- population: definition/snapshot, cohort definition/membership/aggregation, age/exposure distributions, weights, segmentation, representativeness, validation. Mathematical cohort membership only, not personal registry. No assumption of representativeness or automatic fairness.
- life_tables: row, metadata, basis, period/cohort/select/ultimate/select-ultimate/abridged/complete/multiple decrement, lookup/interpolation/extrapolation/conversion/comparison/terminal-age policy/validation. No implicit extrapolation or terminal age.
- mortality: rates, death probability, central death rate, force, exposure, expected deaths, ratios, adjustments, excess and cause-specific mortality, improvement/projection/graduation/validation. Gompertz, Makeham, Gompertz-Makeham, Heligman-Pollard, Lee-Carter, Cairns-Blake-Dowd, age-period-cohort and custom models. Statistical fitting delegated; model semantics retained.
- survival: probability/function/conditional/deferred survival, cumulative hazard, curve, quantile, expectation, fractional age, uniform deaths, constant force, censoring reference, competing risks, validation. Explicit interval and conditioning; no independent-life assumption.
- longevity: life expectancy, remaining lifetime, complete/curtate expectations, lifetime distribution, improvement, projection, scenario/stress/validation. Distinguish truncated expectation from full lifetime expectation.
- morbidity: rate/incidence/prevalence/recovery/recurrence/disability probability and duration/hospitalisation/utilisation/medical cost projection/validation. Incidence and prevalence not interchangeable.
- transitions: state/definition/transition definition/probability/matrix/intensity/absorbing state/occupancy/multiple decrement and increment/Markov and semi-Markov references/competing transition/projection/validation. Nonnegative probabilities, mass conservation, absorbing states preserved, time basis explicit.
- life_contingencies: payment/cash flow/expected payment/present and accumulated value/payment probability/survival/death/disability/deferred contingencies/joint life/last survivor/multiple life/dependent lives/validation. Signed amounts, timing, dependence and discount evidence explicit; Financial Mathematics supplies discounting.
- commutation: table/basis/Dx/Nx/Sx/Cx/Mx/Rx/validation. Pin mortality, interest, timing and indexing conventions; no reuse across incompatible bases.
- annuities: life/temporary/whole/deferred/joint/survivor/guaranteed period/increasing/indexed/disability/due/immediate/factor/validation. Distinguish guaranteed payments from survival contingent payments.
- insurance_math: exposure, coverage reference, insured event, trigger, expected benefit. Life: term, whole, endowment, pure endowment, deferred, increasing, decreasing, joint, benefit projection. General: property, casualty, motor, marine, aviation, liability, agriculture, catastrophe, interruption. Health: medical, hospital, disability, critical illness, long-term care, cost projection. Cooperative: mutual pool, takaful contribution, participant fund, surplus and deficit. Mathematical profiles not policy administration or commercial pricing decisions.
- loss_models: definition/exposure/distribution/expected/aggregate/retained/transferred loss. Frequency: claim frequency, Poisson/binomial/negative binomial references/calibration. Severity: claim severity, gamma/lognormal/Pareto/Weibull/heavy tail references/calibration. Aggregate: compound/collective/individual risk, Panjer recursion, convolution/dependence references/validation. Statistics owns generic distributions; E[S]=E[N]E[X] only under sufficient conditional mean assumptions; divergent moments explicit.
- coverage_math: deductible, policy limit, coinsurance, copayment, attachment, layer, excess loss, aggregate limit, waiting period, validation. Terms supplied by authoritative contracts; ordering and basis explicit, no duplicate deductions.
- premiums: basis, net/gross/single/recurring/level/risk premium, expense/contingency/profit loading, equivalence, solver, sensitivity, validation. Mathematical estimate not approved tariff; no universal loading.
- reserves: basis/context/estimate/prospective/retrospective/net and gross premium/best estimate cash flows/uncertainty/sensitivity/reconciliation/validation. No accounting recognition or automatic equivalence of prospective and retrospective bases.
- claims_development: triangle/cell/accident/development/reporting periods/incremental and cumulative triangles/factors/ultimate/reported/paid/outstanding/IBNR/IBNER/tail/inflation/validation. Chain ladder, Bornhuetter-Ferguson, Cape Cod, expected loss ratio, Mack chain ladder, bootstrap, frequency-severity, stochastic reserving. Missing cells distinct from zero; denominator validity, tail and exposure evidence; no silent negative-increment clipping.
- credibility (partial): credibility weight, full and partial credibility; remainder to confirm next batch.

### Proposed regression obligations (not executed)
1. Unknown model edition rejected. 2. Missing assumption distinct from zero. 3. Override preserves original revision. 4. Incompatible age conventions rejected. 5. Exposure denominator zero typed. 6. Missing table age not extrapolated silently. 7. Select duration retained. 8. Period and cohort tables distinguished. 9. Fractional-age convention explicit. 10. Force not treated as probability. 11. Conditional survival conditioning validated. 12. Competing decrements conserve mass. 13. Absorbing state preserved. 14. Dependent lives not treated as independent. 15. Complete and curtate expectation distinguished. 16. Incidence not prevalence. 17. Commutation basis mismatch rejected. 18. Due versus immediate timing preserved. 19. Guarantee not survival conditioned. 20. Aggregate loss dependence explicit. 21. Infinite severity mean not zero. 22. Coverage order preserved. 23. Premium loading not defaulted. 24. Reserve basis retained. 25. Missing triangle cell not zero. 26. Invalid development denominator typed. 27. Tail factor explicit. 28. Historical snapshots immutable. 29. Budget exhaustion typed. 30. Generic consumer fixture requires no registration.

No new canonical contracts, graph edges, Rust implementations, or consumer migration. Seven individually assessed prerequisite routes remain open. Next source offset 30001.


## B375 — Original feature confirmation: credibility through diagnostics

Source: rust/crates/common/actuarial/ACTUARIAL-DESIGN.md, commit 20489782b237c1f0b01303cb5a7a3be3f03eb7d7, blob 123943ac36d3c75931b5ebe23c74d00effa22137, characters 30001–45000 of 124389. The original source directory inventory is now fully inspected; tests inventory continues in the next slice. The following is a capability reconciliation, not physical file admission. Existing FC-346–362, dependency decisions and prerequisites control. Root internal packaging remains the default pending approval.

| Logical group | Preserved capabilities and ownership constraints |
|---|---|
| credibility | Full/partial credibility, limited fluctuation, Bühlmann, Bühlmann–Straub, empirical Bayes references, experience weighting and validation. P=ZX+(1−Z)M only for compatible estimates and justified weight Z in [0,1]. Generic estimation belongs to Statistics. |
| reinsurance | Terms references, retained/ceded risk, quota share, surplus share, excess of loss, aggregate excess, stop loss, catastrophe layers, reinstatement, expected recovery, retained loss distribution and validation. Apply supplied contract terms; no contract administration or settlement. |
| pensions | Basis, projection, obligation, cash flow and factors. Eleven benefit profiles: defined benefit, defined contribution projection, career average, final salary, flat rate, hybrid, cash balance, survivor, disability, lump sum, indexed. Seven service concepts: credited service, service projection, salary projection, benefit accrual, vesting, retirement and withdrawal probability. Six cost methods: projected unit credit, traditional unit credit, entry age normal, attained age normal, aggregate cost, individual level premium. Funding projection, funded ratio, gap, contribution projection, normal cost, sensitivity and validation. Remeasurement: assumption change, experience adjustment, obligation change, gain/loss and attribution. No universal retirement age, accrual formula, recognition or scheme administration. |
| employee_benefits | Long service awards, post-employment medical, gratuity, deferred compensation, long-term leave, death in service, disability obligations and validation. Supplied eligibility and contractual terms only. |
| demography | Basis, fertility, mortality references, migration, population projection, cohort-component method, age structure, dependency ratio, workforce and household projection, validation. Distinguish counts, expected counts and rates; migration may be signed. |
| social_protection | Contributor and beneficiary projections, pay-as-you-go, social pensions, unemployment, disability, public health, contribution rate, expenditure and sustainability indicators. No policy setting or eligibility adjudication. |
| cash_flows | Contingent series, expected, premium, benefit, expense, claim, recovery and contribution flows, projection and reconciliation. Signed flows, timing, event probability and discount evidence; no posting. |
| experience | Dataset, exposure, actual/expected, mortality, morbidity, claims, lapse, expense, benefit, variance and validation. Zero actual experience is valid; zero expected denominator is undefined for ratio. |
| calibration | Request/result, parameter estimation, fitting, graduation, constraints, goodness-of-fit reference, residuals, out-of-sample validation and evidence. Statistics owns generic estimation; termination does not establish convergence. |
| scenarios | Baseline, adverse, favourable, mortality, longevity, morbidity, inflation, discount, catastrophe, pandemic, climate exposure, combined and comparison. Hypothetical inputs not observations; no implied scenario probabilities. |
| stochastic | Request/context/result, random stream and seed references, Monte Carlo, life/claim/population paths, variance reduction, convergence and validation. Statistics owns random generation; stable draw identity and partition-independent reproducibility where promised. |
| uncertainty | Parameter, process, model, data, estimation/prediction intervals, propagation, decomposition and disclosure. Numerical error remains distinct. |
| sensitivity | Request/result, mortality, longevity, discount, salary, inflation, expense, lapse and combined sensitivity. Pin baseline and changed inputs; no hidden shock defaults. |
| risk_math | Insurance loss quantile, tail expectation, ruin probability, capital loss distribution, concentration, diversification and dependency references. Actuarial composes loss models; Statistics owns generic quantiles; Risk owns enterprise aggregation and capital decisions. |
| asset_liability_math | Liability flows, asset flow references, matching, duration gap reference, funding gap, liquidity projection and mismatch sensitivity. Financial Mathematics owns duration arithmetic; no investment execution or treasury decisions. |
| precision | Probability/factor precision, approximation evidence, error propagation and rounding references. Reuse authoritative Money and approved numerical foundation; no new floating point arithmetic under controlling Common policy. |
| models | Definition, registry, reference, version, capabilities, assumptions, limitations, compatibility, deprecation and approved extensions. No arbitrary executable model code. |
| registry | Snapshot, table/assumption/dataset registries, lookup, versions, overlays, validation, identity/jurisdiction/population/effective-date indexes. International, national, industry, organisation and private overlays are examples of generic scopes, not fixed routing or precedence. |
| execution | Engine/context/plan/budget, cancellation, batch/cohort/streaming/incremental/partitioned projection and receipt. Runtime owns scheduling and durable recovery. |
| results | Actuarial, probability, monetary, projection, reserve, premium, pension, scenario, uncertainty, breakdown, explanation and validation. Distinguish partial, failed and indeterminate from successful zero. |
| historical | Model, table, assumption, population, projection, reproduction and revision. Pin effective and knowledge cutoffs independently; never overwrite old evidence. |
| provenance | Source, dataset, table, assumption, model, calibration, lineage, reproducibility and verification evidence. Digest is not authentication. |
| privacy | Minimum inputs, aggregate inputs, pseudonymous references, sensitive attribute and disclosure risk references, validation. No identity registry; pseudonymisation does not imply anonymity. |
| model_governance | Model card, intended/prohibited use, review, approval, validation status, segmentation, bias and professional review references. Approval authority external; no claim of fairness or certification from metadata alone. |
| validation | Probability, age, exposure, life table, transition matrix, assumptions, population, cash flow, model domain, projection, precision, resource budget and report. Reuse canonical validators. |
| interoperability | Canonical schema/version, life and mortality tables, claims triangles, assumptions, projections, results and standards references. Preserve semantics and explicit unsupported editions. |
| compatibility | Legacy equity payroll/group accounting pension, benefit, insurance, probability and monetary inputs, result mapping and migration report. External migration evidence, not consumer registration. |
| updates | Dataset/table/assumption update, manifest, validation, integrity, activation and compatibility. External authenticated distribution and atomic activation; preserve historical editions. |
| diagnostics | Missing assumption/table, invalid probability, insufficient exposure, unsupported population, invalid transition, instability, mismatch, extrapolation warning, stale dataset, convergence failure, precision loss and diagnostic. Typed deterministic errors; no fabricated successful result. |

Data inventory: life tables (international, national, insurance, pension, historical, synthetic); mortality (baseline, improvement scales, historical, projection parameters); morbidity (incidence, recovery, disability, healthcare utilisation); demographic datasets (Africa, Asia, Europe, North America, South America, Oceania, international); assumption templates, model definitions, reference calculations, claims triangles, standards references, schemas, snapshots, manifests and licences. Geography is metadata, not a closed registry. Synthetic data must be labelled; no private population records or unlicensed datasets in source control. Large production snapshots are externally managed.

Documentation inventory: architecture, contracts, decisions, mathematical foundations, mortality, survival, longevity, morbidity, life tables, life contingencies, insurance mathematics, loss models, premiums, reserving, claims development, credibility, reinsurance, pension mathematics, employee benefits, demography, social protection, stochastic modelling, uncertainty, calibration, model governance, data governance, privacy, security, performance, migration, verification and file specifications. Existing documents remain authoritative; do not create empty directories or redundant documents merely to match the original tree.

### Proposed regression obligations (not executed)
1. Credibility endpoints Z=0 and Z=1 preserve the selected estimate
2. Reject out-of-range credibility weight
3. Reject incompatible exposure bases
4. Quota-share retained plus ceded equals covered loss
5. Excess-of-loss below attachment gives zero recovery
6. Layer exhaustion respects supplied limits
7. Reinstatement requires explicit terms
8. Pension benefit formula is supplied and versioned
9. No implicit retirement age
10. Zero funded-ratio denominator is undefined
11. Actual zero return remains distinct from missing return
12. Remeasurement attribution reconciles with explicit residual
13. Signed migration preserves population accounting
14. Expected fractional counts are not rounded to observed counts
15. No fabricated eligibility in social protection
16. Contingent flows preserve signs and payment timing
17. Actual/expected ratio rejects zero denominator
18. Calibration budget exhaustion is not convergence
19. Scenario shocks do not mutate baseline
20. Simulation stream edition and draw identity retained
21. Prediction interval distinct from parameter interval
22. Sensitivity uses pinned baseline
23. No implicit diversification coefficient
24. Duration arithmetic reused rather than duplicated
25. Probability approximation retains bounds
26. Registry scope does not imply precedence
27. Duplicate partition cannot double-count projection
28. Historical replay uses pinned editions
29. Pseudonymous data not declared anonymous
30. Model review reference does not confer approval
31. Unknown schema version fails explicitly
32. Update preserves prior snapshot
33. Missing table cannot become zero mortality
34. Cancellation does not claim durable completion

All seven individually assessed prerequisite routes remain open. No implementation, benchmark, package, graph edge or freeze admission. Accounting and Ledger Core unchanged.


## REC B376 — original feature confirmation, characters 45001–60000

Source: Benwellonedge28/Vimbai, commit 20489782b237c1f0b01303cb5a7a3be3f03eb7d7, blob 123943ac36d3c75931b5ebe23c74d00effa22137, total 124389 characters. Sections 6–16 and partial 17. Existing canonical contracts control; no new file admission or graph edges.

### Inventory and boundaries
Tests include social protection, cash flows, experience, calibration, scenarios, stochastic, uncertainty, sensitivity, risk math, asset-liability math, precision, registry, historical, provenance, privacy, governance, interoperability, compatibility, conformance, regression, differential, property, fuzz, concurrency, offline, recovery, scale, integration and fixtures. Fourteen benchmark subjects: life table lookup, mortality projection, survival, life annuity, pension projection, aggregate loss, claims triangle, chain ladder, stochastic reserving, Monte Carlo projection, population projection, cohort aggregation, assumption resolution, concurrent projection. Reference files reuse authoritative operations: Poisson from Statistics, discount rate as assumption, duration mathematics from Financial Mathematics, rounding from authoritative Common monetary/numerical contracts (clarification of original rounding reference), mortality projection from Actuarial. Consolidate overlapping files rather than creating duplicate engines.

### Primitives and calculation envelope
Fourteen concepts: Age, AttainedAge, Exposure, LifeCount, EventCount, Probability, HazardRate, TransitionRate, ActuarialFactor, BenefitAmount, AssumptionSet, LifeTableReference, ProjectionHorizon, ModelReference. Probability in [0,1]; nonnegative hazard/intensity may exceed one per declared time unit. Counts distinguish observed integers from modelled quantities. Original illustrative ActuarialContext fields model, assumptions, valuation_date, precision, execution_budget; ActuarialResult<T> value, uncertainty, evidence, diagnostics; ActuarialCalculation associated Input/Output and validate/calculate. These are not admitted APIs. Immutable inputs; no implicit clock, network, mutable organisation configuration or table refresh.

### Assumptions and datasets
Nine categories: demographic, economic, behavioural, insurance, health, expenses, financial, environmental, contractual. Fifteen assumption fields: permanent identity, version, intended purpose, population, jurisdiction references, effective date, knowledge date, sources, mathematical definitions, parameters, uncertainty, dependencies, limitations, approval references, integrity evidence. Missing mortality, inflation or discount rate is not zero; explicit zero accepted in valid domain. Ten coverage profiles: countries, territories, historical, national, insured, pension, occupational, private organisation, international and future populations. Eight potential source families: national statistical agencies, UN datasets, Human Mortality Database, professional bodies, regulators, social security authorities, public health agencies, plus authorised organisational studies. Licensing, quality, provenance and applicability required. No claim of universal data availability. Approved proxy assumptions explicit, not silent. Source acquisition and access enforcement external.

### Life tables and survival
Eight quantities: x age, l_x survivors, d_x deaths, q_x death probability, p_x survival probability, L_x person-years in interval, T_x future person-years, e_x remaining expectation. Symbols missing from retrieved table restored as conventional notation, not verbatim source. d_x=l_x-l_(x+1), q_x=d_x/l_x for positive l_x, p_x=1-q_x. Synthetic rows (age,l,d,q percent): (60,100000,1000,1.000), (61,99000,1200,1.212), (62,97800,1400,1.431), (63,96400,1600,1.660), (64,94800,1800,1.899). Rounded displayed probabilities are not authoritative exact ratios. Eight table families: period, cohort, select, ultimate, select-and-ultimate, abridged, complete, multiple decrement. No universal terminal age. For differentiable positive survival S, hazard mu=-d ln(S)/dt; S(t)=exp(-integral_0^t mu(u)du) under S(0)=1. Use approved numerical foundations with error evidence. Conditional annual survival product and life table ratio l_(x+t)/l_x for compatible table and positive denominator. Constant synthetic mortality 2% for 30 years yields 0.98^30, about 54.55%, 54548 expected survivors per 100000 rounded. Not personal prediction. Conditional, deferred, cumulative hazard, quantile and fractional-age conventions explicit; no implicit interpolation or extrapolation.

### Longevity, morbidity and transitions
Complete expectation integral_0^infinity S(t)dt; curtate expectation sum_(k>=1) S(k), with convergence or explicit tail bounds. Distinguish complete, curtate, median, quantile, period and cohort expectations; no prediction of certain individual death date. Eight morbidity capabilities: incidence, prevalence, recovery, disability duration, recurrence, hospitalisation, medical utilisation, long-term care. Distinguish rate, probability, stock and flow; no diagnosis or medical record ownership. Discrete transition matrix nonnegative entries and rows sum to one; continuous generator off-diagonal nonnegative and rows sum to zero (explicit clarification), diagonal nonpositive. Absorbing state, competing risks, multiple decrements, recovery, occupancy and duration-dependent transitions. Generic matrix and Markov operations reused. No silent renormalisation of invalid rows.

### Contingencies and commutation (partial)
APV=sum_t C_t * event_probability_t * discount_factor_t, with compatible currency, payment timing, signed flows and probability event semantics. Survival occupancy is not death incidence; dependent lives require explicit joint law or justified independence. Single, joint, last-survivor and dependent-life arrangements. Original commutation section begins six conventional functions D,N,S,C,M,R; D_x=v^x l_x, N_x=sum_(k=x)^omega D_k. Symbols restored conventionally where omitted; remaining commutation section to be confirmed next. Constant discount and terminal basis must be explicit.

### Proposed regression obligations (not executed)
1 probability outside bounds; 2 hazard above one valid; 3 intensity units mismatch; 4 observed count versus modelled count; 5 immutable model edition; 6 missing mortality; 7 explicit zero mortality; 8 missing inflation; 9 explicit zero discount; 10 knowledge cutoff; 11 unlicensed dataset; 12 proxy assumption provenance; 13 zero survivor denominator; 14 increasing survivors in closed single-decrement table; 15 exact death ratio versus rounded display; 16 unsupported terminal age; 17 conditional survival product; 18 compatible life-table ratio; 19 hazard integration error; 20 fractional-age convention absent; 21 infinite expectation convergence; 22 period versus cohort; 23 incidence versus prevalence; 24 invalid transition row; 25 generator row sum; 26 absorbing state integrity; 27 competing decrement conservation; 28 signed contingent payments; 29 dependent lives without joint evidence; 30 commutation basis mismatch; 31 resource exhaustion; 32 no implicit network or clock. All seven individually assessed prerequisite routes remain open. No Rust tests or benchmarks executed.


## REC B377 — original feature confirmation, characters 60001–75000

Source: Benwellonedge28/Vimbai, commit 20489782b237c1f0b01303cb5a7a3be3f03eb7d7, blob 123943ac36d3c75931b5ebe23c74d00effa22137, total 124389 characters. Completion of section 17, sections 18–32 and beginning of 33. Existing canonical contracts control; no new file admission or dependency edges.

### Contingent benefits
Commutation functions require an explicit basis and cannot substitute for general time-varying projections. Ten annuity profiles: whole-life, temporary, deferred, joint-life, last-survivor, guaranteed-period, indexed, disability, immediate, due. These are composable characteristics rather than mutually exclusive categories. Temporary annuity-immediate factor sum(t=1..n) v^t * survival(t); general discount factors for variable rates. Guaranteed payments must not be multiplied by survival during the guaranteed interval unless the supplied contract requires it. Life assurance profiles: term, whole-life, endowment, pure endowment, increasing/decreasing, deferred and joint-life. Term assurance end-of-year death payment APV=B*sum(k=0..n-1) v^(k+1)*survival(k)*q_(x+k). Moment-of-death payment requires a different timing model. Explicit event probabilities, joint law, benefit currency, timing and discount basis. Insurance and Contracts own actual terms and enforceability.

### General insurance and coverage
Property, motor, liability, marine, aviation, agricultural, engineering, business interruption, catastrophe and future exposures compose common models. Aggregate loss S=sum(i=1..N) X_i; E[S]=E[N]*E[X] under appropriate independence and identical distribution assumptions and finite expectations. Support dependent and heterogeneous exposures; no universal independence. Original example displays 500 expected claims and USD 1m expected aggregate loss at five claims per 100 exposure units; exposure and severity inputs are omitted in retrieved text, so not independently verified as source vector. Ten distribution families: Poisson, binomial, negative binomial, Gamma, lognormal, Pareto, Weibull, empirical, mixture, plus custom. Statistics owns distributions; Actuarial owns exposure semantics and suitability. Coverage includes deductible, limit, coinsurance, attachment, excess layers and waiting periods. Ordinary deductible then insurer-payment cap Y=min(max(X-d,0),L), for nonnegative compatible amounts. Other ordering explicitly supplied; existing Finance capped-claim-minus-deductible convention is not universal. Example added for regression: loss 8000, deductible 1000, payment cap 5000 yields 5000; cap-before-deductible yields 4000. Actual eligibility and settlement external.

### Premiums and reserves
Net, gross, single, recurring, level, risk-based and expense-loaded premium models. Equivalence APV(premiums)=APV(benefits and applicable expenses); simplified net premium APV(benefits)/APV(unit premium payments), denominator must be valid and nonzero. Seven components: benefit cost, expense, contingency, profit, reinsurance, taxes/levies, indicated premium. Commercial approval and underwriting external. Prospective reserve APV(future outflows)-APV(future inflows); retrospective reserve supported with explicit basis. Net/gross premium reserves, claim obligations, future benefits, uncertainty. Signed negative estimates preserved unless authorised basis explicitly requires floor; accounting recognition external.

### Claims development and credibility
Original cumulative triangle in thousands: 2023 [100,150,180,190]; 2024 [120,180,216,missing]; 2025 [140,210,missing,missing]; 2026 [160,missing,missing,missing]. Missing future cells are not observed zeros. Eight methods: chain ladder, Bornhuetter-Ferguson, Cape Cod, expected loss ratio, Mack, bootstrap, frequency-severity, stochastic. Distinguish paid, reported, case estimates, ultimate, IBNR, IBNER with edition-specific definitions. No universal monotonicity assumption for corrected cumulative claims. Added illustrative volume-weighted chain ladder factors 1.5,1.2,19/18 under compatible data and explicit no-tail assumption; projected ultimate 2024=228, 2025=266, 2026=304, total future development=172 (thousands). Not a source-provided answer or accounting liability. Credibility Z*observed+(1-Z)*collective; limited fluctuation, Buhlmann, Buhlmann-Straub, empirical Bayes. Validate weight in [0,1] for conventional blend; generic estimation external.

### Reinsurance and pensions
Eight reinsurance concepts: quota share, surplus share, excess of loss, stop loss, catastrophe layers, reinstatement, retention, recovery. Simplified recovery min(max(X-A,0),L); attachment and limit explicit, retained plus transferred loss conserved on compatible basis before separately specified expenses. No purchasing, counterparty assessment or actual recovery administration. Pension profiles include defined benefit/contribution, career average, final salary, cash balance, hybrid, survivor, disability, public pension. Simplified final salary B=accrual*salary*credited service; actual caps, floors, indexation, restrictions and adjustments supplied. DBO=sum expected benefit_t*discount factor_t, explicit attribution and contingencies. Six cost methods: projected unit credit, traditional unit credit, entry age normal, attained age normal, aggregate cost, individual level premium. Funding and accounting methods not interchangeable; IAS19, IPSAS39 and national applicability external. Funded ratio assets/obligation for compatible measurements and valid denominator; source example assets 85m, obligation 100m, ratio 85%, deficit 15m. No funding decision or recognition.

### Experience and population
Eight original attribution sources: mortality changes, longevity improvements, discount changes, salary growth, retirement experience, withdrawal experience, inflation, actual experience. Reconciled movement analysis with explicit attribution order, interaction/residual treatment and consistent basis; no automatic OCI or profit/loss classification. Seven employee benefit profiles: long-service awards, post-employment medical, gratuities, deferred compensation, long-term compensated absences, death-in-service, disability. No employee database or leave administration. Demographic movement P_next=P_current+births-deaths+net migration; cohort-component and other approved models. Remaining demographic section next batch.

### Proposed regression obligations (not executed)
1 commutation with changing rates; 2 immediate versus due; 3 guaranteed versus contingent payment; 4 joint dependence; 5 deferred timing; 6 death incidence versus survival; 7 moment versus year-end payment; 8 aggregate loss independence; 9 heterogeneous exposures; 10 infinite expectation; 11 distribution suitability; 12 deductible order; 13 zero coverage; 14 incompatible currency; 15 zero premium denominator; 16 loading separation; 17 negative reserve; 18 missing triangle cell; 19 observed zero; 20 development factor denominator; 21 explicit tail; 22 IBNR definitions; 23 credibility bounds; 24 reinsurance conservation; 25 layer attachment; 26 pension benefit caps; 27 funding versus accounting method; 28 zero obligation denominator; 29 incompatible funding dates; 30 experience attribution reconciliation; 31 valid zero experience; 32 demographic conservation. All seven individually assessed prerequisite routes remain open. No Rust tests or benchmarks executed.


## B378 — Original feature confirmation (characters 75001–90000)

Source: pinned commit 20489782b237c1f0b01303cb5a7a3be3f03eb7d7, blob 123943ac36d3c75931b5ebe23c74d00effa22137. Sections 33 remainder, 34–48 and beginning of 49. Existing canonical contracts and ADR003/R1 control physical placement; no new edges or consumer registration.

- Demography: age structures, workforce, retirement and dependant populations; distinguish observed counts from projections. Population balance P_next=P+B-D+M, signed net migration; compatible cohort/time basis and nonnegative resulting populations. Public profiles: national pensions, social security, public healthcare, disability, unemployment, survivor benefits, public employee pensions, social insurance. PAYG c=E/W with explicit compatible contribution base; zero denominator undefined; no policy authority.
- Mutual, community, cooperative, microinsurance and Takaful: contributions, expected losses, pool funding, expense allocation, surplus, deficit and benefit distributions; no legal or religious compliance determination.
- Experience: mortality, morbidity, claims, lapse, retirement, withdrawal, expenses. Actual/expected ratio requires compatible exposures and nonzero expected events; preserve missingness, censoring, observation periods and uncertainty. No automatic assumption replacement. Calibration defines actuarial objective, population, constraints and exposure; generic estimation belongs to approved mathematical owners. Preserve parameters, uncertainty, fit diagnostics, datasets, validation and limitations; historical fit not future suitability.
- Stochastic: mortality paths, claim paths, aggregate losses, pension funding paths, demographic scenarios, reserve distributions. Pin RNG algorithm edition, seed/stream, partition strategy, scenario, model edition, execution policy and convergence evidence. No duplicate RNG; parallelism must respect declared replay guarantees. Original chart lacks numeric series, not a verified vector.
- Six uncertainty classes: process, parameter, model, data, scenario, numerical. Confidence/prediction intervals, scenario ranges and deterministic stresses distinct. Nine stress subjects: mortality, longevity, discount, inflation, salary growth, morbidity, lapse, expenses, catastrophe; individual and combined. No inferred probabilities for stresses. Original sensitivity chart lacks values.
- Actuarial loss quantiles, ruin, tail expectations, retained loss and capital-loss projections reuse generic statistics. Risk owns enterprise appetite, regulatory aggregation and monitoring; no universal solvency threshold. Liability cash flows and sensitivity are actuarial; asset definitions external, discount Financial Mathematics, asset measurement Valuation, liability basis supplied, strategy external. No portfolio execution.
- Framework references: IAS19, IFRS17, IAS37, IPSAS39, ISAP, Solvency II, Insurance Capital Standard, national actuarial standards, AAOIFI, social security guidance. Standards owns metadata; interpretation external; model availability not certification. IFRS17 expected claims/benefits and uncertainty are actuarial inputs; discount arithmetic Financial Mathematics; rate methodology Accounting/Valuation; risk adjustment policy, grouping, CSM, loss components, revenue recognition and statements external; Ledger recording external. No IFRS17 engine or framework-specific consumer coupling.
- Money remains authoritative. Distinguish money, probability, rate, factor and statistical approximation precision. Six-decimal journal wire is not an intermediate probability ceiling: q=0.000012345678 must retain supplied precision. Explicit approximation and quantisation evidence.
- Registry: international, national, regional, industry, historical, organisation, private overlays, approved models, immutable snapshots are generic scope examples, not closed routing. Preserve dataset identity, authority, publication date, observation period, population, methodology, licence, validation, integrity. Private overlays cannot overwrite public definitions; table updates need not recompile; executable extensions require software verification. Storage and access enforcement external.
- Replay manifest: calculation identity, model edition, assumption snapshot, life tables, population snapshot, exposures, contractual inputs, currencies, calendar conventions, financial references, statistical backend edition, precision, random stream, execution configuration, uncertainty, breakdown, integrity. Effective and knowledge cutoffs distinct; later table editions never rewrite historical results.
- Model card: identity, version, intended/prohibited use, population, assumptions, calibration data, validation, limitations, uncertainty, professional review and approval references. References do not confer qualifications or permissions. Privacy: minimum inputs, aggregated cohorts, pseudonymous references and exposure summaries; no unnecessary names, addresses or medical documents. Section 49 continues next batch.

Proposed regression obligations (not executed): population conservation; negative resulting population rejection; zero PAYG denominator; zero expected-event denominator; missing versus observed zero; incompatible exposures; censored observation preservation; no assumption mutation; calibration limitations; stable random stream partitioning; nonconvergence explicit; six uncertainty classes distinct; stress not probability; no implicit solvency threshold; no duplicate distributions; incompatible asset/liability bases; no automatic accounting recognition; probability precision beyond wire scale; private overlay isolation; immutable historical snapshots; knowledge cutoff; missing replay input; model approval reference not authorisation; minimum input privacy. These are clarifications, not new canonical contracts. Seven individual prerequisite routes remain open.


## B379 — Original feature confirmation: privacy, execution and migration

Source: pinned commit 20489782b237c1f0b01303cb5a7a3be3f03eb7d7, blob 123943ac36d3c75931b5ebe23c74d00effa22137, characters 90001–105000 of 124389. Completes §49, covers §§50–60, begins §61. Original design evidence, not a fresh implementation audit. Controlling canonical contracts and ADR003/R1 remain unchanged.

### Privacy and execution
Preserve eight privacy requirements: minimum input, confidentiality, small-cohort disclosure control, authorised sensitive segmentation, population transparency, fairness review, legal restrictions and external human oversight. No inference of protected characteristics or automated eligibility/benefit denial. Pseudonymisation is not anonymisation; disclosure and authorisation decisions remain external. No personal identifiers in diagnostics unless explicitly justified by external policy.
On-demand as-of calculation uses immutable population, assumptions, contractual terms and observations. External orchestration may resolve inputs, invoke Actuarial, apply Financial Mathematics, verify, recognise/report and record authorised movements. No downstream dependency or registration, no automatic posting, no period-control bypass. Forecasts are not balances.
Ten offline operations: life-table lookup, mortality, survival, pension, annuity, premium indication, claims reserving, demography, stochastic simulation subject to budgets, historical replay with retained inputs. New dataset acquisition external; stale and unavailable distinct. Six deployment examples: personal device, workstation, self-hosted, insurance institution, government, international. Streaming, cohort aggregation, lazy, partitioned and incremental projections, configurable simulation budgets, cancellation, memory awareness. No fixed business ceiling; checked arithmetic and explicit work budgets. Runtime owns scheduling and recovery.
Ten resilience conditions: independent concurrent inputs; pin assumption and table versions; isolate failed cohorts; controlled exhaustion; interrupted simulation explicitly incomplete; cancellation status; deterministic or declared numerical aggregation; no cross-organisation propagation; external recovery. Proposed clarification: partial results carry coverage and cannot masquerade as complete; partition identity and duplicate/overlap detection required when aggregating disjoint cohorts. No own database, scheduler, sync or recovery engine.

### Security and external integrations
Safe Rust forbid unsafe_code. Ten threat/control pairs: manipulated tables/provenance and integrity; malicious assumptions/immutable approved snapshots; excessive simulations/budgets; invalid probabilities/validation; malicious models/qualified registry; sensitive leakage/minimum input; tampering/canonical evidence; hidden changes/versioning; unauthorised decisions/external security; cross-organisation access/tenancy. Digest alone does not authenticate. No crypto, identity, RBAC, ABAC, key management or zero-trust enforcement duplication. No untrusted executable model loading.
Ten original intelligence examples: funding gaps, unusual claims, premium attribution, longevity exposure, inconsistent assumptions, reserve uncertainty, demographic changes, outdated mortality assumptions, obligation comparisons, excessive sensitivity. Mathematical evidence only, no fabricated assumptions, no approval or fraud inference. OCR+ extracts candidates from pension statements, actuarial reports, insurance documents, mortality tables, handwritten records, claims schedules and benefit documents. Validate survivor counts and probabilities; no OCR or source storage ownership; extraction confidence is not verification.
Twelve original book examples (migration evidence only): Personal, Household, Community, Sole Trader, Company, Government, Nonprofit, Insurance Institution, Pension Institution, Agricultural Organisation, International Organisation, Future Books. No consumer registry, book-specific branches or subscription policy. Ledger Core owns double-entry, hash-chain, reversal, authoritative journals/balances, immutability, atomicity and recovery. Actuarial owns mortality, expected loss, pension estimates, reserve estimates and contingent projections; no ledger dependency.

### Typed error semantics
Original 48 concepts (not newly admitted enum variants): InvalidAge, InvalidDuration, InvalidExposure, InvalidProbability, InvalidHazardRate, InvalidLifeCount, InvalidEventCount, InvalidLifeTable, InvalidMortalityTable, InvalidSurvivalCurve, InvalidTransitionMatrix, InvalidAssumption, InvalidPopulation, InvalidCohort, InvalidBenefit, InvalidCoverage, InvalidClaimsTriangle, InvalidPremiumBasis, InvalidReserveBasis, InvalidPensionBasis, InvalidModelDomain, MissingAssumption, MissingLifeTable, MissingPopulationData, MissingExposureData, MissingDiscountBasis, InsufficientExperience, UnsupportedPopulation, UnsupportedModel, UnknownModelVersion, IncompatibleAssumptions, CurrencyMismatch, TemporalMismatch, ProbabilityReconciliationFailure, PopulationReconciliationFailure, CashFlowReconciliationFailure, InvalidExtrapolation, CalibrationFailure, ModelInstability, NumericalFailure, PrecisionLoss, ConvergenceFailure, SimulationIncomplete, ResourceBudgetExceeded, ExecutionCancelled, PrivacyContractViolation, DatasetIntegrityFailure, CompatibilityFailure. Reuse canonical error envelope; machine-readable, localisable, no fabricated zero success. Distinguish invalid, missing, unsupported, incomplete and indeterminate.

### Migration disposition
Historical paths calculations/equity_payroll/src/pension.rs and calculations/group_accounting/src/pension.rs: mortality, future benefit projection and actuarial attribution belong to Actuarial; roll-forward, plan assets, expense, OCI and presentation remain Accounting/Reporting; compatibility external adapters. Do not copy accounting roll-forward. domains/payroll/src/benefits.rs: enrolment, contributions, leave and records remain Payroll; classifications external. domains/finance/src/insurance_claims.rs: records, settlement and retrieval-limit remediation external; expected loss, coverage and reserve mathematics Actuarial. common/src/normal.rs generic distributions Statistics and pricing Valuation; numbers.rs financial arithmetic Financial Mathematics; money.rs authoritative Money retained; dates.rs Calendar. These are original migration references, not new dependencies or current defect verification. Accounting independently reconciled; Ledger Core untouched.

### Proposed regression obligations (not executed)
1. Missing input cannot yield successful zero. 2. Explicit zero remains valid where appropriate. 3. Small cohort output respects supplied disclosure contract. 4. No protected attribute inference. 5. No automatic eligibility decision. 6. No private identifiers in ordinary diagnostics. 7. As-of snapshot pinned. 8. No implicit clock. 9. No period-close prerequisite for mathematics. 10. No journal side effect. 11. Offline replay with complete retained inputs. 12. Stale snapshot labelled. 13. Missing dataset explicit. 14. Checked cohort counts. 15. Budget exhaustion typed. 16. Cancellation explicit. 17. Concurrent assumption revision cannot alter in-flight results. 18. Table revision pinned. 19. Failed partition cannot be silently omitted. 20. Duplicate partition rejected where disjoint required. 21. Overlap detected. 22. Incomplete simulation labelled. 23. Partition reproducibility verified under declared policy. 24. No cross-tenant state. 25. Tampered dataset rejected. 26. Digest not treated as authentication. 27. Unqualified executable model rejected. 28. OCR candidate not treated as verified. 29. No consumer registration. 30. No accounting roll-forward duplication. 31. No fixed business retrieval ceiling. 32. Historical response compatibility qualified externally.

All seven individual prerequisite routes remain open. No new canonical contracts, dependency edges, Rust implementation, test execution or design-freeze admission. Next source offset 105001.


## B380 — Original acceptance and verification closure (partial source confirmation)

Source: rust/crates/common/actuarial/ACTUARIAL-DESIGN.md, pinned commit 20489782b237c1f0b01303cb5a7a3be3f03eb7d7, blob 123943ac36d3c75931b5ebe23c74d00effa22137, characters 105001–120000 of 124389. Sections 61–68 completed; section 69 partial. Source design evidence, not a fresh implementation audit. Existing canonical contracts and ADR003/R1 control packaging and admission.

### Invariants (14)
Probability validity; life-table consistency; survival monotonicity for identical initial cohort and event definition; exposure units; transition constraints; population conservation under declared model; monetary precision; currency compatibility or explicit conversion; assumption integrity; historical version retention; numerical approximation disclosure; uncertainty integrity; minimum necessary information; ledger isolation. No new file or dependency admission.

### Original regression obligations (20)
1. Actual pension asset return zero preserved; 2. missing return explicitly missing; 3. probability above one rejected; 4. negative mortality probability rejected; 5. valid hazard above one accepted; 6. missing mortality table explicit error; 7. invalid survivor sequence rejected; 8. unknown age convention rejected; 9. missing terminal-age treatment explicit limitation; 10. inconsistent claims triangle rejected; 11. missing claims observation remains missing; 12. observed zero claim remains zero; 13. undefined funding ratio explicit; 14. invalid transition matrix rejected; 15. nonconvergent calibration explicit failure; 16. incomplete simulation not complete; 17. stale mortality dataset diagnostic; 18. historical assumption change preserves basis; 19. money beyond f64 precision preserved; 20. cross-organisation access prevented by external security. Cases 1–2 retain external accounting migration responsibility for asset-return accounting, with provider-independent zero/missing semantics. Case 20 is external enforcement evidence, not a Common authorization engine. These are requirements, not executed tests.

### Verification families (21)
Unit, reference, differential, property, mortality, life table, survival, pension, reserving, credibility, reinsurance, stochastic, calibration, privacy, regression, fuzz, concurrency, offline, scale, integration, cross-platform. Independent reference evidence must not be generated solely by the implementation under test. Professional validation is separate from compilation. Integration with arbitrary compatible callers is a provider contract test; named consumer migration is external.

### Original implementation sequence and controlling disposition
ACT1 governance; ACT2 source audit; ACT3 consumer audit (historical migration evidence); ACT4 responsibility approval; ACT5 Statistics and Financial Mathematics reconciliation (collective binding); ACT6 primitives; ACT7 assumptions; ACT8 population/exposure; ACT9 life tables; ACT10 mortality; ACT11 survival; ACT12 longevity; ACT13 morbidity; ACT14 multi-state; ACT15 contingencies; ACT16 commutation; ACT17 annuities; ACT18 life insurance; ACT19 general insurance; ACT20 frequency/severity; ACT21 coverage; ACT22 premiums; ACT23 reserves; ACT24 claims development; ACT25 credibility; ACT26 reinsurance; ACT27 pension benefits; ACT28 cost methods; ACT29 funding; ACT30 remeasurement; ACT31 employee benefits; ACT32 demography; ACT33 social protection; ACT34 experience; ACT35 calibration; ACT36 stochastic; ACT37 uncertainty/sensitivity; ACT38 registry/history; ACT39 provenance/replay; ACT40 governance; ACT41 privacy/security verification (provider minimum-input and external enforcement distinguished); ACT42 pension integration; ACT43 Payroll/Insurance integration; ACT44 Accounting/Valuation integration (external migration); ACT45 ledger isolation; ACT46 scale/concurrency; ACT47 independent actuarial validation; ACT48 acceptance. ACT6–40 conditional on admitted canonical contracts, no placeholder engines. Sequence does not override dependency graph or gates.

### Acceptance targets (not results)
Eight 100% targets: approved contract coverage, applicable reference tests, life-table validation, probability validation, assumption provenance, historical model identification, applicable reconciliation tests, declared offline calculation support. Twelve zero targets: silent missing-assumption substitution, fabricated success, undocumented approximation, duplicate Money, duplicate distributions, duplicate financial mathematics, duplicate pension administration, duplicate accounting, duplicate Ledger Core, unsafe crate-owned Rust, arbitrary hardcoded business limits, mandatory external actuarial providers. Denominators must be versioned and independently reviewed; unsupported or untested capability cannot count as passing.

### Individual file specification headings (27)
PURPOSE, STATUS, SCOPE, NON_SCOPE, PUBLIC_CONTRACTS, DEPENDENCIES, INVARIANTS, DATA_MODEL, FORMULAE, ALGORITHMS, ASSUMPTIONS, MODEL_DOMAIN, NUMERICAL_SEMANTICS, UNCERTAINTY, TEMPORAL_SEMANTICS, PRECISION_POLICY, ERROR_SEMANTICS, PRIVACY, SECURITY, CONCURRENCY, RESOURCE_MANAGEMENT, PROVENANCE, INTEROPERABILITY, COMPATIBILITY, VERIFICATION, ACCEPTANCE_CRITERIA, FREEZE_CRITERIA. Apply to canonical files, not every historical proposed leaf.

### Original D4 criteria (35) — proposed disposition, not passes
P independent provider: governance inspection (1), source audit (2, provider scope), primitives (9), assumptions (10), population/exposure (11), life tables (12), mortality (13), survival/longevity (14), morbidity (15), multiple-state (16), life contingencies (17), insurance loss (18), premiums/reserves (19), claims development (20), credibility/reinsurance (21), pensions/benefits (22), demography (23), social protection (24), stochastic replay (25), uncertainty/sensitivity (26), registry/provenance (27), privacy/model governance (28, provider scope), historical replay (29), ledger isolation (32), file specifications (33), independent actuarial review (34). C collective: acyclic graph (4), Money (5), Statistics (6), Financial Mathematics (7), Calendar (8). M external migration: consumer audit (3), existing implementation migration (30), Accounting/Valuation integration (31). F final: independent D4 acceptance (35). Totals P26 C5 M3 F1. External enforcement and migration remain separately evidenced; independent provider readiness does not imply system D4. Original checklist 0/35 was historical, not current measured progress.

Original section 68 proposed standalone Cargo.toml and directory layout; retained as historical capability inventory only, superseded by controlling root-internal default. Section 69 historical 12/15 design coverage is not current reconciliation status. Next source offset 120001. Seven Actuarial prerequisite routes remain open; no Rust tests or benchmarks run. Preserve 487 FC, 300 OVL, 20 CO, 36 DA, 126 G3 routes. Accounting and Ledger Core unchanged.


## B381 — Final original-design confirmation and consolidation disposition

Source: rust/crates/common/actuarial/ACTUARIAL-DESIGN.md at commit 20489782b237c1f0b01303cb5a7a3be3f03eb7d7, blob 123943ac36d3c75931b5ebe23c74d00effa22137. Final range 120001–124389, next_offset null. Sections 69–72 complete; cumulative original feature confirmation 124389/124389 characters, 72 numbered sections. This is design-source confirmation, not fresh implementation inspection.

### Historical verification disposition
The original section 70 records 22 verification items: repository access and pinned commit verified; Common listing complete; eleven earlier designs present; Actuarial directory then absent; Calculations and Domains recursively listed; Equity Payroll pension, Group Accounting pension, Payroll benefits, Finance claims, Common normal, IFRS provisions, Financial Mathematics design and AGENTS.md partially inspected; Ledger Core interface fully inspected; consumer audit, dependency reconciliation, dataset acquisition/licensing, file specifications and independent professional validation outstanding; D4 not achieved; no repository modifications. These statuses belong to the original drafting context, not the current repository. The current pinned design exists. Historical 12/15 coverage and remaining Economic Events, Contracts and Statistics are superseded by the current reconciliation inventory, not by an assertion of implemented capabilities.

### Controlling ownership and packaging
Currency identifies denominations; Units measures quantities; Calendar defines temporal conventions; Financial Instruments defines instruments; Market Data represents observations; Financial Mathematics supplies financial arithmetic; Statistics supplies probability and statistical mathematics; Actuarial supplies contingent financial consequences; Valuation supplies economic measurement; Accounting owns recognition and reporting; Ledger Core owns authoritative recording. These are semantic boundaries, not dependency declarations. ADR003/R1 root-internal default supersedes the historical vimbai_actuarial standalone package proposal. No consumer registry, reverse domain dependency, book-specific workflow or mandatory external provider. Generic numerical algorithms and Money remain with approved owners. No implicit assumptions, clock, network, extrapolation or fabricated successful zero. Immutable snapshots, explicit uncertainty, bounded approximations, typed errors and configurable work budgets apply equally to individual and population-scale calculations.

### Consolidation handoff
Existing archive specifications, assurance evidence, canonical FC346–362 dispositions and B372–381 original feature confirmation are consolidated in this authoritative design. Historical file trees are capability inventories, not permission to create competing files. Retain 487 FC, 300 OVL, 20 CO, 36 DA and 126 G3 routes. All seven individual Actuarial prerequisite routes remain open. Original 35 D4 criteria retain B380 P26/C5/M3/F1 proposed disposition; none is promoted by document completion. Dataset rights, professional validation, collective signatures, implementation admission and owner freeze approval require separate evidence. No Rust tests or benchmarks executed. Accounting and Ledger Core unchanged. Individual design consolidation complete; collective qualification and freeze pending. Next specialist: Internationalisation, using existing archive evidence first and pinned original design only for feature confirmation.
