> **Second half of the design, not a rival to it.** [FINANCIAL-MATH-DESIGN.md](RECONCILED-REQUIREMENTS.md) governs the scope, file paths and module layout. This file adds the reconciled requirements, interfaces and acceptance cases. Any "authoritative", "replacement" or "candidate" wording below describes an earlier proposal. Paths beginning `common/rust/crates/common/` were moved; see [where each file went](../docs/MOVED-FILES.md).

# Financial Mathematics — authoritative consolidation baseline

Batch 333. Original repository comparison pending at 20489782b237c1f0b01303cb5a7a3be3f03eb7d7. No implementation admission. Historical evidence below is retained verbatim; historical status statements are not current readiness claims.

## Controlling requirements
Consumer-independent, Safe Rust, exact Money and rational intermediates, explicit precision and resource budgets. No hardcoded consumers, subscription policies, market acquisition, persistence, loan administration, recognition or posting. Generic solvers and differentiation provider allocation remains conditional. Calendar owns day counts, Statistics distributions, Actuarial contingencies, Valuation measurement. No new dependency edges or public signatures. Six-decimal journal interchange is not an internal precision limit.

## Canonical responsibilities
FC-309–325: eight functional and nine assembly contracts. FC-470–472 retain specification, vectors and test anchors. Assembly modules expose qualified children only. Existing detailed file contracts and prerequisites below remain controlling.

## Mathematical semantics
Ordinary discrete compounding uses positive base 1+r; integer powers exact where representable, fractional powers certified. Zero rate valid, absent rate unresolved. Preserve signed dated flows including negative terminal payments. Pin valuation date, currency, calendar, rate convention, precision and algorithm edition. No implicit annual compounding or negative-period clamping. Ordered distinct curve knots; exact knots reproduce values; explicit interpolation and extrapolation. Opening principal minus principal repayments equals closing principal; separate interest and residual. Explicit quantum and rounding preserve residual evidence. Sensitivity binds parameter units, method and error bounds; discontinuities require one-sided evidence or typed failure. IRR returns candidate roots, intervals, residual and search coverage, not unsupported global uniqueness. Distinguish missing, invalid, unsupported, nonconverged, cancelled, exhausted and incomplete. No guessed posting-ready partial result. Historical replay pins all inputs and editions.

## Qualification
Historical B106 records 136 exact rational checks; B157 records 14432 assertions. Neither qualifies Rust or root search. Preserve FMQ-01–12. All prerequisite routes and collective gates remain open. Accounting and Ledger Core unchanged.

## Retained evidence: specifications/financial_math/FINANCIAL-MODELS.md

# Financial mathematical models

Status: proposed normative design; not source verification or approved API. Governing Common ownership and exact numerical specifications apply.

## Model contract
Every calculation binds currency, cash-flow timing, calendar edition, rate convention, precision context and algorithm edition. Use exact decimal or rational intermediates; nonterminating results require certified bounds. Never substitute zero for absent rates. No posting or accounting recognition.

## Time value and curves
For periodic effective rate r and integer n, discount factor is (1+r)^(-n), with 1+r positive. Fractional powers require bounded approximation. Simple interest uses 1/(1+r*t) only in its admissible domain. Present value is sum of cash flows times factors, with one currency or explicit conversion evidence. Curve knots must be ordered and unique; interpolation and extrapolation are explicit conventions. Exact knots reproduce their stored values.

## Schedules and solvers
Amortisation separates principal, interest and explicit residual; opening principal minus principal repayments equals closing principal. IRR solves discounted cash-flow sum equal to zero; report multiple roots or unresolved search coverage, never claim uniqueness without proof. Sensitivities bind parameter units and differentiation method; discontinuities require one-sided results or failure. Quantization occurs only at an authorized boundary and retains residual evidence.

## Qualification
Zero rate gives factor one; 100 times 4/5 equals 80; equal-period flows -100,230,-132 have two admissible yields 0.1 and 0.2. Test negative rates within domain, missing fixings, duplicate knots, insufficient precision, cancellation and deterministic partitioning. Resource budgets are supplied, not hardcoded business limits. Historical replay uses pinned conventions. Financial Mathematics consumes Common solvers and does not duplicate them.

## Batch 46 refinement
See [SOLVER-AND-CURVE-CONTRACT](docs/specifications/SOLVER-AND-CURVE-CONTRACT.md) for the proposed interface and qualification obligations.


## Batch 54 — Financial semantics reconciliation

See `common/rust/crates/common/assurance/FINANCIAL-SEMANTICS-QUALIFICATION.md` for pinned source evidence and FS-01–10. Pricing requires validated domains, expiry and zero-volatility limits; retain compatibility exports.


## Batch 106 — Financial mathematical interfaces

FC-310–325 refined in `assurance/FINANCIAL-MATHEMATICAL-INTERFACE-CLOSURE.md` (Common-relative). 136 exact rational reference checks passed; no Rust tests. Explicit signed cash flows, zero-rate handling, multiple-root search coverage and typed failure required. No dependency or readiness promotion.


## Retained evidence: specifications/financial_math/SOLVER-AND-CURVE-CONTRACT.md

# Solver And Curve Contract

Batch 46 — proposed normative design; not implemented or D4-qualified.

## Evidence and scope
Repository `Benwellonedge28/Vimbai`, commit `a8b5ac33941a5a008718c45c6771f0d78de503d3`, original `rust/crates/common/financial_math/FINANCIAL-MATH-DESIGN.md`, blob `aaf25aab10e376d01c374a42d373fae98a836e86`. Opening sections inspected; complete semantic comparison pending. This extends `FINANCIAL-MODELS.md` without replacing its requirements or renumbering the original registers.

## Interface and authority
Accept ordered dated cash flows, rate convention, calendar edition, curve knots and requested precision. Delegate generic root isolation and bounded approximation to Common numerical primitives. Return certified root intervals, residual bounds and search coverage; distinguish no root from incomplete search. Extrapolation requires explicit policy.

## Execution and failure semantics
Use Safe Rust and explicit caller-supplied resource and precision contexts. Canonical input evidence must include algorithm edition and dependency editions. Reject incompatible units and currencies unless explicit conversion evidence is supplied. Distinguish missing input, invalid input, unsupported method, nonconvergence, cancellation and exhausted resources. Never convert failure into zero. Persist no authoritative financial records; orchestration and storage remain external. Historical replay must not consult mutable latest data.

## Acceptance obligations
Flows -100,230,-132 at equal periods have yields 0.1 and 0.2; return both in a search covering both. Reject duplicate knots and missing rate conventions. Exact knots reproduce their values. Budget exhaustion returns incomplete, never a guessed yield.

Test cancellation, resource exhaustion, invalid evidence, numerical ambiguity and deterministic replay. Qualification requires independent reference vectors, cross-platform tests and recorded evidence; these tests are specified, not executed.


## Batch 106 — Financial mathematical interfaces

FC-310–325 refined in `assurance/FINANCIAL-MATHEMATICAL-INTERFACE-CLOSURE.md` (Common-relative). 136 exact rational reference checks passed; no Rust tests. Explicit signed cash flows, zero-rate handling, multiple-root search coverage and typed failure required. No dependency or readiness promotion.


## Retained evidence: assurance/FINANCIAL-MATHEMATICS-ORIGINAL-CLOSURE-REVIEW.md

# Batch 90 — Financial Mathematics original closure review

Status: proposed design qualification; not implementation or D4 certification.

## Evidence
Repository Benwellonedge28/Vimbai, pinned commit a8b5ac33941a5a008718c45c6771f0d78de503d3. Fresh retrieval of rust/crates/common/financial_math/FINANCIAL-MATH-DESIGN.md, blob aaf25aab10e376d01c374a42d373fae98a836e86; opening 15,000 characters reviewed. Its embedded historical source findings refer to commit 7b5bbffc4e7bee61ebca07a0147e31514d971de9; not independently rechecked this batch.

## Ownership and migration
Financial Mathematics owns reusable interest, compounding, discounting, annuities, amortisation, financial curve construction and financial root-selection contracts. Money retains exact representation and arithmetic; Calendar owns day-count conventions; Statistics owns distributions; Actuarial owns life contingencies; Valuation owns measurement models; Accounting owns recognition; Ledger Core owns authoritative recording. Generic solver package allocation remains pending. No new dependency edges admitted. Preserve Finance Money-based discounting and existing convergence improvements through differential migration; do not migrate silent defaults from time_value.rs, irr.rs, discounting.rs, internal_rate_return.rs or net_present_value.rs. Split normal.rs distribution and pricing responsibilities through approved compatibility adapters, not duplicate algorithms.

## Numerical contract
Explicit rate units, compounding convention, signed cash flows, time basis, precision and rounding policy are mandatory. Exact rational or decimal results where representable; approximate operations return method version, error bound or declared tolerance, convergence evidence and input provenance. Never silently convert missing rates to zero, clamp negative periods, substitute zero for undefined ratios, or publish NaN. Root searches must distinguish no root, multiple roots, incomplete search and convergence; a bracketed solver cannot claim global uniqueness without proof. Curve interpolation and extrapolation require explicit policy and domain validation. Runtime supplies resource budget and cancellation; no partial authoritative result on exhaustion. Historical replay pins model, inputs, policies and numerical contract. Cross-platform approximate results require declared reproducibility criteria, not unsupported bitwise guarantees.

## Proposed acceptance vectors (not executed)
| ID | Input | Expected |
|---|---|---|
| FMQ-01 | 100 at 10% compounded annually twice | 121 |
| FMQ-02 | 100 discounted one period at zero rate | 100 |
| FMQ-03 | missing rate | unresolved, not zero |
| FMQ-04 | cash flows -100, 90 | IRR -10% |
| FMQ-05 | cash flows -100, 230, -132 | roots 10% and 20%; no silent selection |
| FMQ-06 | Gordon denominator r-g = 0 | typed undefined result |
| FMQ-07 | zero investment profitability index | undefined |
| FMQ-08 | terminal cash flow -20 at factor 0.8 | -16 |
| FMQ-09 | unknown compounding convention | reject |
| FMQ-10 | NaN or infinity | reject |
| FMQ-11 | linear interpolation between (1,0.9) and (3,0.7) at 2 | 0.8 under declared linear policy |
| FMQ-12 | solver budget exhausted | incomplete/nonconverged, no posting |

## Register continuity and admission
Existing OVL, CO, DA and FC registers remain unchanged. Bind these vectors to existing financial mathematics file contracts only after individual path and prerequisite verification. See specifications/financial_math/FINANCIAL-MODELS.md and SOLVER-AND-CURVE-CONTRACT.md. Full original clause comparison, fresh consumer audit, dependency approval and executable qualification remain pending. No source changes.


## Retained evidence: assurance/FINANCIAL-MATHEMATICAL-INTERFACE-CLOSURE.md

# Batch 106 — Financial mathematical interface closure

Design-only; pinned repository commit a8b5ac33941a5a008718c45c6771f0d78de503d3. Freshly retrieved original `rust/crates/common/financial_math/FINANCIAL-MATH-DESIGN.md`, blob aaf25aab10e376d01c374a42d373fae98a836e86, opening 11000 characters. Its historical source findings refer to commit 7b5bbffc4e7bee61ebca07a0147e31514d971de9, not fresh consumer source inspection. Reported defects include missing rate default zero, unknown compounding annual, negative periods clamped, negative terminal cash flow omitted, negative IRR percentage inconsistency and NaN on failure. Preserve existing Money-based discounting improvements.

## Individual dispositions

| FC | Registered path | Proposed acceptance contract |
|---|---|---|
| FC-310 | `src/financial_math/cash_flows/present_value.rs` | Signed dated cash flows; explicit valuation date; missing rate fails. |
| FC-311 | `src/financial_math/curves/interpolation.rs` | Ordered unique knots; explicit interpolation/extrapolation; exact linear reference. |
| FC-312 | `src/financial_math/curves/mod.rs` | Exports curve contracts only; no market acquisition. |
| FC-313 | `src/financial_math/mod.rs` | Exports qualified financial mathematics; no reverse facade dependency. |
| FC-314 | `src/financial_math/rates/conventions.rs` | Typed nominal/effective conventions; explicit frequency and day count. |
| FC-315 | `src/financial_math/rates/mod.rs` | Exports rate conventions; no currency or market policy. |
| FC-316 | `src/financial_math/results/mod.rs` | Result includes assumptions, residual, precision and convergence status. |
| FC-317 | `src/financial_math/results/quantisation.rs` | Explicit quantum and rounding; preserve unrounded evidence. |
| FC-318 | `src/financial_math/schedules/amortisation.rs` | Principal conservation; signed payments; final residual explicit. |
| FC-319 | `src/financial_math/schedules/mod.rs` | Exports schedule semantics; no loan administration. |
| FC-320 | `src/financial_math/sensitivity/derivatives.rs` | Analytic or bounded numerical derivatives; generic differentiation ownership pending. |
| FC-321 | `src/financial_math/sensitivity/mod.rs` | Exports sensitivity contracts; no risk policy. |
| FC-322 | `src/financial_math/solvers/irr.rs` | Return candidate roots and search coverage; no arbitrary root selection. |
| FC-323 | `src/financial_math/solvers/mod.rs` | Exports solver contracts; generic solver ownership pending. |
| FC-324 | `src/financial_math/time_value/discounting.rs` | Signed cash flows; valid zero rate; reject invalid denominator. |
| FC-325 | `src/financial_math/time_value/mod.rs` | Exports time-value contracts; no valuation recognition. |

## Reference verification
Executed Python Fraction reference checks: 132 signed present/future value round trips (three principals, four rates, eleven periods), two roots of [-100,230,-132] at 10% and 20%, one negative IRR of -10% for [-100,90], one linear interpolation midpoint 0.8. Total 136 passed. These are reference identities, not Rust tests or a root-search algorithm test. Reproduce with exact rational powers and substitution in NPV.

## Admission and failure semantics
Financial Math owns compounding, discounting, amortisation and financial curve construction; Market Data owns observations, Calendar day counts, Statistics inference, Actuarial contingencies, Valuation measurement, Accounting recognition, Ledger Core commitment. Money remains authoritative magnitude. Missing rates are not zero; zero rate is valid; rate <= -1 for ordinary discrete discounting is outside domain; unsupported compounding fails. Solver results distinguish no root in searched interval, multiple roots, incomplete search and convergence failure. Do not claim global root completeness from a finite scan. Budget exhaustion returns typed incomplete result, not a posting-ready amount. Historical replay pins curve, policy, algorithm and evidence editions. No new dependency edges or status promotions; 187 incomplete prerequisite contracts remain the carried-forward baseline. Next Batch 107 statistical and actuarial interfaces.


## Retained evidence: assurance/INDIVIDUAL-FINANCIAL-MATHEMATICS-PREREQUISITES.md

# Batch 157 — Financial mathematics prerequisites

Archive-based assessment; no fresh repository retrieval. All anchors remain open.

## FC-310 — Calendar

Original: | FC-310 `src/financial_math/cash_flows/present_value.rs` | Calendar → provider candidate: FC-190 src/calendar/mod.rs | 106 | Bind exact export of FC-190 `src/calendar/mod.rs`; prove Calendar semantics with valid and invalid input; compile consumer with declared features. |

Candidate FC-186 `src/calendar/day_count/conventions.rs`. Explicit day count and valuation date; no implicit annual fraction. Acceptance: valid and invalid inputs, typed failure, explicit precision and budget, compile consumer and qualify dependency before admission.

## FC-310 — Common Money

Original: | FC-310 `src/financial_math/cash_flows/present_value.rs` | Common Money → provider candidate: FC-125 src/monetary/mod.rs | 106 | Bind exact export of FC-125 `src/monetary/mod.rs`; prove Common Money semantics with valid and invalid input; compile consumer with declared features. |

Candidate FC-024 `src/monetary/representation/amount.rs`. Preserve signed exact cash flows; currency identity via FC-025; no intermediate quantisation. Acceptance: valid and invalid inputs, typed failure, explicit precision and budget, compile consumer and qualify dependency before admission.

## FC-311 — Common numeric interpolation

Original: | FC-311 `src/financial_math/curves/interpolation.rs` | Common numeric interpolation → provider candidate: FC-021 src/numeric/approximation/interpolation.rs | 101, 106 | Bind exact export of FC-021 `src/numeric/approximation/interpolation.rs`; prove Common numeric interpolation semantics with valid and invalid input; compile consumer with declared features. |

Candidate FC-021 `src/numeric/approximation/interpolation.rs`. Require ordered distinct knots, declared extrapolation and curve convention; no hidden extrapolation. Acceptance: valid and invalid inputs, typed failure, explicit precision and budget, compile consumer and qualify dependency before admission.

## FC-314 — Calendar

Original: | FC-314 `src/financial_math/rates/conventions.rs` | Calendar → provider candidate: FC-190 src/calendar/mod.rs | 101, 106 | Bind exact export of FC-190 `src/calendar/mod.rs`; prove Calendar semantics with valid and invalid input; compile consumer with declared features. |

Candidate FC-186 `src/calendar/day_count/conventions.rs`. Bind day count edition; distinguish compounding frequency from elapsed time. Acceptance: valid and invalid inputs, typed failure, explicit precision and budget, compile consumer and qualify dependency before admission.

## FC-314 — Common numeric

Original: | FC-314 `src/financial_math/rates/conventions.rs` | Common numeric → provider candidate: FC-132 src/numeric/mod.rs | 101, 106 | Bind exact export of FC-132 `src/numeric/mod.rs`; prove Common numeric semantics with valid and invalid input; compile consumer with declared features. |

Candidate FC-008 `src/numeric/fractions/rational.rs`. Exact rational periodic rates; noninteger powers require FC-023 and FC-018. Acceptance: valid and invalid inputs, typed failure, explicit precision and budget, compile consumer and qualify dependency before admission.

## FC-317 — Common rounding

Original: | FC-317 `src/financial_math/results/quantisation.rs` | Common rounding → provider candidate: FC-134 src/numeric/rounding/mod.rs | 101, 106 | Bind exact export of FC-134 `src/numeric/rounding/mod.rs`; prove Common rounding semantics with valid and invalid input; compile consumer with declared features. |

Candidate FC-016 `src/numeric/rounding/quantization.rs`. Explicit quantum and rounding mode; preserve residual via FC-017. Acceptance: valid and invalid inputs, typed failure, explicit precision and budget, compile consumer and qualify dependency before admission.

## FC-317 — monetary conversion

Original: | FC-317 `src/financial_math/results/quantisation.rs` | monetary conversion → provider candidate: FC-124 src/monetary/conversion/mod.rs | 101, 106 | Bind exact export of FC-124 `src/monetary/conversion/mod.rs`; prove monetary conversion semantics with valid and invalid input; compile consumer with declared features. |

Candidate FC-034 `src/monetary/conversion/quantized.rs`. Return qualified monetary quantisation, not FX conversion. Acceptance: valid and invalid inputs, typed failure, explicit precision and budget, compile consumer and qualify dependency before admission.

## FC-318 — Calendar

Original: | FC-318 `src/financial_math/schedules/amortisation.rs` | Calendar → provider candidate: FC-190 src/calendar/mod.rs | 106 | Bind exact export of FC-190 `src/calendar/mod.rs`; prove Calendar semantics with valid and invalid input; compile consumer with declared features. |

Candidate FC-186 `src/calendar/day_count/conventions.rs`. Day count plus schedule boundaries FC-188; reject missing schedule policy. Acceptance: valid and invalid inputs, typed failure, explicit precision and budget, compile consumer and qualify dependency before admission.

## FC-318 — Common Money

Original: | FC-318 `src/financial_math/schedules/amortisation.rs` | Common Money → provider candidate: FC-125 src/monetary/mod.rs | 106 | Bind exact export of FC-125 `src/monetary/mod.rs`; prove Common Money semantics with valid and invalid input; compile consumer with declared features. |

Candidate FC-024 `src/monetary/representation/amount.rs`. Conserve principal; distinguish accrued interest, payment and closing balance. Acceptance: valid and invalid inputs, typed failure, explicit precision and budget, compile consumer and qualify dependency before admission.

## FC-320 — Common numerical approximation

Original: | FC-320 `src/financial_math/sensitivity/derivatives.rs` | Common numerical approximation → provider candidate: FC-128 src/numeric/approximation/mod.rs | 101, 106, 116 | Bind exact export of FC-128 `src/numeric/approximation/mod.rs`; prove Common numerical approximation semantics with valid and invalid input; compile consumer with declared features. |

Candidate FC-018 `src/numeric/approximation/error_bounds.rs`. Enclose sensitivity error; derivative provider remains conditional on extension admission. Acceptance: valid and invalid inputs, typed failure, explicit precision and budget, compile consumer and qualify dependency before admission.

## FC-322 — Common solvers

Original: | FC-322 `src/financial_math/solvers/irr.rs` | Common solvers → provider candidate: FC-022 src/numeric/approximation/solvers.rs | 101, 106 | Bind exact export of FC-022 `src/numeric/approximation/solvers.rs`; prove Common solvers semantics with valid and invalid input; compile consumer with declared features. |

Candidate FC-022 `src/numeric/approximation/solvers.rs`. Require bracket and residual certificate; distinguish multiple roots, no root and unresolved search. Acceptance: valid and invalid inputs, typed failure, explicit precision and budget, compile consumer and qualify dependency before admission.

## FC-324 — Common transcendental algorithms

Original: | FC-324 `src/financial_math/time_value/discounting.rs` | Common transcendental algorithms → provider candidate: FC-023 src/numeric/approximation/transcendental.rs | 101, 106 | Bind exact export of FC-023 `src/numeric/approximation/transcendental.rs`; prove Common transcendental algorithms semantics with valid and invalid input; compile consumer with declared features. |

Candidate FC-023 `src/numeric/approximation/transcendental.rs`. Qualify fractional powers and domain; exact integer powers where possible; bound error. Acceptance: valid and invalid inputs, typed failure, explicit precision and budget, compile consumer and qualify dependency before admission.

## Reference verification

14432 exact Fraction assertions across 7216 signed principal, rate and integer-period combinations. Forward and inverse compounding identities only; no fractional powers, root search, actual Rust or amortisation verification. Cumulative 76/312 assessed, all open.


## Retained evidence: financial_math/RECONCILIATION-WORKING.md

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



## Batch 334 — original feature confirmation, characters 1–15000

Repository Benwellonedge28/Vimbai, commit 20489782b237c1f0b01303cb5a7a3be3f03eb7d7, original path rust/crates/common/financial_math/FINANCIAL-MATH-DESIGN.md, blob aaf25aab10e376d01c374a42d373fae98a836e86, total 112078 characters. Sections 1–3 and partial 4.1. Original historical audit commit 7b5bbffc4e7bee61ebca07a0147e31514d971de9. Historical absence of directory and standalone package proposal are not current findings or package approval.

### Historical findings and disposition

Preserve the original 18 finding rows (17 numerical/validation issues and one ownership issue):

| Historical source | Finding | Reconciled obligation |
|---|---|---|
| common/src/numbers.rs | fixed two decimal currency rounding | explicit currency-aware publication quantum, no internal two-place cap |
| same | nonfinite floats passed through | reject nonfinite authoritative inputs |
| capital_valuation/src/time_value.rs | unknown compounding defaults annual | typed convention validation |
| same | f64 monetary calculations | shared Money, explicit bounded approximation |
| same | two-place output rounding | separate internal and publication precision |
| same | period multiplication and integer conversion | checked arithmetic and range validation |
| capital_valuation/src/irr.rs | negative IRR percentage inconsistency | signed conversion r × 100 |
| same | fixed fallback iterations | explicit WorkBudget |
| same | failed search NaN | typed nonconvergence/incomplete coverage |
| finance/src/discounting.rs | missing rate defaults zero | missing distinct from explicit zero |
| same | zero growth denominator returns zero | domain error |
| same | negative periods clamped | explicit temporal direction or typed rejection |
| same | negative residual excluded | signed terminal cash flows |
| finance/src/internal_rate_return.rs | fixed rate resets and float approximation | validated search domain and precision policy |
| same | inherited negative percentage inconsistency | signed conversion |
| finance/src/net_present_value.rs | zero discount rejected in comparisons | zero rate valid in admissible model |
| same | zero investment gives zero profitability index | undefined denominator error |
| common/src/normal.rs | distribution and Black-Scholes combined | Statistics owns distribution; Valuation owns pricing model; Financial Mathematics owns reusable financial arithmetic |

Historical source inventory: Capital Valuation acquisition_financing, allocation, appraisal, capital_budgeting, capital_returns, corporate_events, dcf, growth, irr, lib, merger, payback, queued, risk_return, time_value, valuation; Finance continue_shutdown, discounting, insurance_claims, internal_rate_return, investment_monitoring, lib, net_present_value, payback_period, personal_dates, personal_finance, personal_money, trade_finance; Common money, numbers, normal, fx, dates. These are migration evidence, not consumer registrations or new source audits. Preserve existing Finance shared discounting and Money use and improved IRR convergence; do not migrate defects as normative semantics. Historical B39 wording assigning pricing to financial_math is superseded by current ownership boundary: pricing model Valuation, reusable arithmetic Financial Mathematics, distributions Statistics. No new dependency edges.

### Objectives and scope

All 18 original objectives retained: mathematical correctness, monetary correctness, determinism, precision, universality, extensibility, offline-first, sovereignty, scalability, transparency, historical integrity, security, modularity, interoperability, resilience, portability, Safe Rust, longevity. Support signed dated cash flows, savings, borrowing, contributions, financing, investment, Islamic contractual structures, hyperinflation and multi-currency inputs without hardcoded consumer types. Pension/insurance contingencies remain Actuarial. Financial Mathematics owns rate semantics, interest, discounting, annuity, amortisation and financial root-solving contracts; generic solvers remain approved numerical foundation, Money authoritative, Currency identity/minor units, Calendar date/day-count, Statistics probability/estimation, Actuarial survival, Financial Instruments contractual definitions. No standalone package approval. No mandatory external provider.

### Proposed regression obligations (not executed)

1. Explicit zero rate discounts to factor one; absent rate unresolved.
2. Unknown compounding rejected rather than annual default.
3. Signed rate -0.125 converts to -12.5 percent.
4. Nonfinite approximate inputs rejected before authoritative conversion.
5. Exact amount retains digits beyond two and six decimal places internally.
6. Publication quantisation records residual and policy.
7. Period multiplication overflow typed failure.
8. Negative period is explicitly interpreted or rejected, never clamped.
9. Negative terminal flow participates in PV.
10. Growth denominator zero yields undefined/domain error, not zero.
11. Zero investment profitability ratio undefined.
12. Exhausted solver budget yields incomplete/nonconverged evidence, never NaN or guessed root.
13. Multiple roots remain distinct and search coverage explicit.
14. Same input and pinned algorithm edition replay deterministically within declared numerical contract.
15. New consumer uses generic input without registration or source edits.
16. Pricing model and distribution ownership do not duplicate shared algorithms.

No tests executed; these supplement existing FMQ obligations without changing canonical FC-309–325 or prerequisite routes. Next original offset 15001. Collective qualification, packaging and freeze pending.


## B335 — Original feature confirmation, characters 15001–30000
Source: pinned commit 20489782b237c1f0b01303cb5a7a3be3f03eb7d7, blob aaf25aab10e376d01c374a42d373fae98a836e86. Sections 4.1 remainder, 4.2 and 5 partial. Original directory names are feature inventory, not admitted paths. No fresh consumer audit. Historical standalone package and dependency diagram are not binding. Retain root Common packaging default pending ADR003/R1. Never introduce reverse dependency from Common into Accounting, Valuation, Treasury, Investment or Ledger Core. Observed rates belong to Market Data; contract administration, lending, portfolio, treasury, risk, recognition, depreciation policy, tax, posting, security, persistence and execution remain external. No consumer registration. Resolve shared primitive cycles through approved architecture only.

### Feature disposition and mathematical contracts
- Foundation and identity: calculation request/result/context/status/method/version/constraints/capabilities/policy/limitations, calculation ID, method ID/version, policy ID, input snapshot and evidence reference. Generic envelope and provenance contracts reused, not a new runtime or ID provider.
- Primitives: rate, ratio, percentage, basis points, factor, weight, spread, monetary/currency/signed amount, financial period/fraction, bounded and optional values. Reuse exact Money, Numeric, Currency and Calendar; distinguish units and missingness. FC314 financial convention semantics only.
- Precision: decimal context, significant digits, working/output precision, rounding policy/boundary, currency/cash rounding, residual, approximation, error bound, exactness and validation. FC317 coordinates publication quantisation; shared Money owns rounding arithmetic. No implicit currency quantum.
- Rates: basis, period, conversion, nominal/effective/periodic/annualised/continuous, fixed/floating/variable/stepped/tiered/negative/zero, spread/cap/floor/reset/real/equivalent and validation. FC314 owns convention conversion. Contract terms and observations supplied, not fetched. Cap/floor application order explicit. One basis point = 1/10000 dimensionless rate.
- Temporal: calculation/reference date, period/year fraction/day count/schedule references, payment timing, accrual interval, irregular periods and validation. Calendar owns dates and fractions. No assumed 365-day basis.
- Interest and compounding: simple, compound, continuous, accrued, unpaid, capitalised, declining/daily/average balance, variable/tiered/stepped, arrears and adjustment; discrete/continuous/irregular/variable compounding, schedule and equivalent conventions. FC324 factors and FC314 conventions; balance histories supplied, no actual receivable state. Simple interest P*r*t; discrete factor (1+r)^n in declared domain; continuous exp(r*t) certified approximation. No silent default.
- Time value and discounting: PV/FV/accumulated value, principal/period/rate inverse, equivalence, simple/compound/continuous/periodic/dated/variable/curve factors, conversion and schedule. FC324 factors, FC310 aggregation, FC322 root interpretation where applicable. Inverse domain and identifiability explicit.
- Cash flows: direction/timing, periodic/dated/irregular/terminal/residual/conditional, aggregation/normalisation/equivalence/validation/iterator. FC310 signed flows, explicit currency and reference date; unresolved conditional flows not zero. No implicit netting across currencies.
- Annuities: ordinary/due/deferred/growing/declining/irregular, PV/FV/payment/rate/period inverse. Perpetuities: level/growing/deferred/due and convergence. Use existing factor and cash-flow contracts; no new API admission. Zero-rate finite level annuity PV = payment * count; ordinary growing perpetuity requires r>g and admissible factors, PV=C1/(r-g). Divergence is not zero.
- Amortisation FC318: context/method/schedule/row/result, outstanding principal, principal/interest/payment components, residual and rounding reconciliation. Nine methods equal payment, equal principal, interest only, bullet, balloon, negative amortisation, graduated, variable, custom. Eight adjustments additional payment, partial prepayment, early settlement, payment holiday, rate change, payment change, term change, recalculation. Validate balance/payment/interest/schedule reconciliation. Capitalised interest and additional advances explicitly change principal; closing = opening + advances + capitalised interest - principal repayments. No loan administration or inferred actual payment.
- Effective interest: solver, schedule, initial amount, transaction cost inputs, fee flows, premium/discount amortisation, revised flows, carrying-amount rollforward and validation. Mathematical rollforward only; accounting selects eligible fees, measurement basis and recognition. FC322/318/310 reuse; no duplicate IFRS engine.
- Capital budgeting: NPV, dated NPV, IRR, dated IRR, MIRR, profitability index, payback/discounted payback, equivalent annual value/cost, incremental flows/returns, crossover rate and validation. FC310/322 reuse. MIRR financing and reinvestment rates supplied independently; zero denominator undefined. No investment recommendation. Payback crossing and interpolation policy explicit.
- Debt mathematics: principal, coupon amount/accrual, accrued coupon, clean/dirty conversion, redemption/premium, issue discount, sinking fund, current yield, yield to maturity/call/put, discount/money-market/bond-equivalent/zero-coupon yield. Terms and conventions supplied; yield is not fair value. Clean plus accrued equals dirty only on compatible quotation basis. FC314/324/310/322 reuse.
- Returns: simple/total/holding-period/cumulative/compounded/annualised/logarithmic/money-weighted/time-weighted/modified Dietz/real/nominal/gross-net, chain and validation. Explicit flow timing, denominator, fees and annualisation; log requires positive ratio. Growth: absolute/percentage/compound/CAGR/geometric/declining/doubling time/factor. No fabricated baseline; zero baseline percentage undefined. Generic operations reuse qualified Numeric; specialist coverage not proof of admitted new functions.
- Inflation: factor, purchasing power, nominal-real conversion, Fisher equation, index ratio/rebasing, indexed principal/payment, cumulative inflation and deflation. Exact real rate = (1+nominal)/(1+inflation)-1 in admissible domain; observations and base editions supplied. No inflation accounting policy.
- Currency mathematics: conversion, direction, reciprocal, cross rate, triangulation, spread, bid/ask, forward points/rates, interest parity and conversion difference. Currency and existing FX ownership/ADR012 control; no duplicate converter or market acquisition. Explicit quote orientation and compatible timestamps; zero reciprocal denominator invalid; no implicit unity for unknown rate.
- Allocation: proportional/weighted/equal/remainder/largest remainder/constrained/reconciliation/validation. Root Money owns generic allocation and conservation; financial application supplies weights/constraints. No second allocator. Ratios: percentage change/difference, weighted ratio, margin/markup/discount/coverage/leverage/break-even and undefined ratio. Generic Numeric reused; financial interpretation external. Distinguish margin denominator revenue from markup cost.
- Capital cost: weighted cost, debt/equity cost arithmetic, supplied tax adjustment and weights. No tax policy or cost-of-capital estimation model; Valuation owns economic model selection. Fees: fixed/proportional/tiered/min/max/recurring/inclusive/exclusive/allocation/validation; supplied thresholds, ordering and currency, no fee policy. Curves FC311: point/reference, zero-rate/spot-forward/discount-factor conversion, implied forward, curve discounting/interpolation reference/validation. No market calibration or implicit extrapolation. Probability-weighted mathematics begins with weighted cash flow; remaining inventory pending next read. Statistics owns probability semantics.

### Proposed regression obligations (not executed)
1. One basis point converts exactly to 0.0001; signed rates preserved.
2. Explicit zero-rate annuity equals payment times count.
3. Growing perpetuity with r=g reports nonconvergence/domain failure.
4. Negative terminal and irregular dated flows retain sign and timing.
5. Conditional unresolved payment is not substituted with zero.
6. Rate cap/floor order and convention pinned.
7. Calendar year fraction supplied rather than assumed.
8. Negative amortisation increases principal only through explicit capitalisation.
9. Additional advance and prepayment conserve principal with residual evidence.
10. Payment holiday does not imply interest waiver.
11. Revised schedule preserves previous calculation evidence.
12. Effective-interest fee eligibility is supplied, not inferred.
13. MIRR binds distinct financing and reinvestment rates.
14. Clean/dirty conversion rejects incompatible quotation bases.
15. Zero baseline growth and zero investment ratios remain undefined.
16. Log return rejects nonpositive ratio.
17. Fisher conversion uses exact multiplicative relationship.
18. FX reciprocal rejects zero and preserves orientation.
19. Margin and markup use distinct denominators.
20. Allocation delegates to authoritative Money and conserves signed total.
21. Fee tiers require explicit boundary and ordering.
22. Curve interpolation preserves exact knots and rejects implicit extrapolation.

All FC-001–487, OVL-001–300, CO-01–20, DA-01–36 and 126 G3 routes unchanged. No new dependency edge or admitted interface. Original source coverage 30000/112078; next offset 30001. No Rust tests run. Collective qualification and freeze pending.


## B336 — Remaining logical structure and precision confirmation

Source: pinned commit 20489782b237c1f0b01303cb5a7a3be3f03eb7d7, blob aaf25aab10e376d01c374a42d373fae98a836e86, characters 30001–45000 of 112078. Sections 5 remainder, 5.1, 6–9 and opening 10.1. Existing canonical contracts govern; original directory proposal is feature evidence, not file admission.

### Remaining feature dispositions

- Probability-weighted cash flows, expected monetary amount and expected PV: compose FC310 with qualified probability evidence; Statistics owns probability semantics and estimation. Missing probability is not zero; incomplete mass cannot silently normalize.
- Depreciation arithmetic: straight-line, declining balance, units of production, sum-of-years-digits, residual floor and validation. Reusable arithmetic only; accounting policy, useful life, residual estimates, impairment and asset state external. No new canonical file admitted; unresolved method placement requires collective qualification.
- Contractual arithmetic: scheduled, adjusted, indexed, deferred payments, profit rate, profit sharing, lease, rental and settlement arithmetic. Terms and entitlement external; use supplied facts and qualified rate, discount and schedule operations. No universal interest assumption.
- FC322 solver semantics: equation, request/result, policy, search domain, bracket, initial estimate, backend, convergence, residual, multiple roots, no root, isolation, selection, diagnostics and validation. Generic root algorithms belong to Common Numeric. A failed search is not proof of absence; repeated roots may lack sign changes; selection is explicit and separate from discovery.
- Numerical references: checked decimal/rational operations, power, exponential, logarithm, summation, interpolation, tolerance, domain, stability and approximation evidence. Reuse shared Numeric; FC311 owns financial curve semantics, not a second generic interpolator.
- Execution: calculation plan/context, work budget, cancellation, status, batch/incremental/streaming processing and receipt. Pure bounded computation; Runtime owns scheduling and background execution. Partial output must carry completeness and cannot masquerade as final. No hidden clock, network or mutable global configuration.
- Results: monetary/rate/ratio/schedule/root values, breakdown, warning, explanation and validation. FC317 owns financial quantisation boundary, shared Money owns arithmetic and residual allocation. Method definitions, lookup, versions, capabilities, compatibility, deprecation and reviewed extensions are immutable supplied descriptors; no executable metadata or mandatory registry service.
- Historical calculation reproduction pins method, input snapshot, precision policy, temporal convention and revision. Provenance retains input/method lineage, precision/convergence/rounding evidence and reproducibility manifest; digest does not prove correctness or authorization.
- Validation covers amount, rate, ratio, currency, period, cash flow, schedule, denominator, mathematical domain, precision, solver and budget. Diagnostics distinguish invalid/missing input, precision loss, instability, invalid domain, convergence failure, ambiguous root, rounding difference and exhaustion.
- Interoperability: versioned canonical schema, decimal/rate/schedule encoding, calculation exchange and standards references through shared Wire; no silent float conversion. Legacy time value, discounting, IRR, NPV, payback, rounding, FX, rate conversion and result mapping retain original evidence; migration execution external.

Logical data families: request/result/rate/cash-flow/schedule/policy schemas; method definitions for interest, compounding, discounting, annuities, amortisation, returns and solvers; reference calculations, numerical policies, standards references, manifests and licences. Physical placement and rights pending. Original test families retained as requirements, including differential, property, fuzz, concurrency, offline, recovery, scale and integration. Fourteen benchmark families: decimal arithmetic, rate conversion, compound interest, discounting, annuity, amortisation, NPV, IRR, irregular flows, currency conversion, allocation, large amounts, batch and concurrent calculation. No benchmark executed.

### Primitive and calculation contracts

Thirteen original semantic primitives: Rate, Percentage, BasisPoints, Ratio, Factor, Weight, Spread, FinancialPeriod, PeriodFraction, CurrencyAmount, CashFlow, PrecisionPolicy, CalculationMethodReference. These are semantic concepts, not newly admitted types. 5 percent = 0.05 = 500 basis points; bare 5 cannot imply percentage. Ratios require compatible quantities; currency amount reuses Money and currency identity; cash flow is signed and explicitly timed.

Original illustrative CalculationContext fields method, precision, temporal, budget; CalculationResult<T> fields value, exactness, evidence, diagnostics; FinancialCalculation associated Input/Output, validate(&self,input:&Self::Input,context:&CalculationContext)->Result<(),FinancialMathError>, calculate(&self,input:&Self::Input,context:&CalculationContext)->Result<CalculationResult<Self::Output>,FinancialMathError>. Historical proposal only: existing FC signatures and mutable WorkBudget remain authoritative pending collective binding. Validated constructors, immutable inputs, no hidden I/O.

### Precision and rounding

Nine layers: input digits, authoritative internal Money, exact rational where applicable, explicit working precision, approximation tolerance/error bounds, approved monetary wire, currency display, cash settlement increment, reporting presentation. Six-decimal journal wire is not an internal precision cap. Five exactness states: exact, rounded, bounded approximation, estimated approximation, indeterminate. A tolerance is not proof of an error bound; estimated results cannot be promoted to exact. Irrational and repeating values require explicit representation or approximation evidence. Seven rounding directions/modes: half-even, half-up, half-down, toward zero, away from zero, floor, ceiling; increment-based rounding is an orthogonal quantum policy, not an eighth direction. Shared Money owns rounding and allocation. Example 100.00 / 3 -> 33.34,33.33,33.33 under declared stable residual policy; no lost cent. Entitlements external. Opening rate formula EAR=(1+r/m)^m-1 requires explicit nominal rate and positive frequency; detailed source continuation pending.

### Proposed regression obligations (not executed)

1. 5% equals 0.05 and 500 bp; reject ambiguous bare rate.
2. Preserve supplied precision beyond six decimals internally.
3. Repeating division is not falsely exact.
4. Estimated approximation cannot claim certified bound.
5. Quantisation records policy, quantum and residual.
6. Equal allocation of 100.00 conserves total under stable tie rule.
7. Signed allocation delegates to Money, including negative residual.
8. Missing probability differs from zero; incomplete mass explicit.
9. Depreciation arithmetic respects supplied residual floor without inventing policy.
10. Profit-sharing calculation does not imply interest or entitlement.
11. Solver exhaustion differs from no-root proof.
12. Repeated root search does not assume sign change completeness.
13. Cancellation returns typed incomplete outcome.
14. Streaming and batch results agree under declared reduction policy.
15. Historical method and input snapshot remain pinned across update.
16. Decimal interchange preserves exact digits or rejects unsupported encoding.
17. Hidden clock/network access prohibited in pure calculation.
18. Unsupported method or extension fails explicitly without executing metadata.
19. Invalid denominator does not return fabricated zero.
20. Benchmark evidence records dataset, budget and environment; no universal throughput assertion.

No new canonical contracts, dependency edges, package approval, implementation or test execution. All original feature groups are mapped to existing responsibilities or explicit pending collective placement; no consumer registration. Accounting and Ledger Core untouched.


## B337 — Original formula confirmation (characters 45001–60000)
Source: pinned commit 20489782b237c1f0b01303cb5a7a3be3f03eb7d7, blob aaf25aab10e376d01c374a42d373fae98a836e86. Sections 10–25 and partial 26. Original source evidence is not implementation admission. Existing FC-309–325 and prerequisite routes govern placement.

### Rates, interest and time value
Nominal annual r, positive integer frequency m: EAR=(1+r/m)^m−1. Simple interest I=Prt; compound A=P(1+r/m)^(mt); continuous A=P exp(rt). Validate positive bases for general real exponents; integer-power exceptions require explicit method domain. Signed principal where meaningful; zero and negative rates, irregular periods, tiered balances, changing rates and capitalisation. No automatic obligation. Solve principal, future/present value, rate and duration; inverse logarithms require positive ratios and nonzero logarithmic denominator. Zero-rate inverse problems may be nonunique or impossible. Calendar supplies Actual/360, Actual/365 Fixed, Actual/Actual, 30/360, Business/252, irregular coupon intervals, leap-year fractions and adjusted schedules. No independent holiday registry or assumed 365-day year.

### Signed cash flows and discounting
Original illustrative DatedCashFlow { amount: CurrencyAmount, effective_at: FinancialDateReference }, CashFlowSeries { currency: CurrencyReference, flows: Vec<DatedCashFlow> }; not admitted types, streaming representation required. Positive, negative, zero, regular, irregular, deferred, terminal, residual and explicitly probability-weighted flows. No implicit FX conversion. DF=(1+r)^(-t), PV=CF*DF; continuous DF=exp(-rt); varying periodic DF=product(1+r_t)^(-1). Simple discount convention must be explicit. Pure arithmetic only: no vimbai_store, JSON service defaults or StoreError. Negative terminal decommissioning amounts retained. Mathematical flows are not ledger entries.

### Annuities and perpetuities
Ordinary, due, deferred, growing, declining, irregular and fixed-term. Ordinary PV=PMT*(1-(1+r)^(-n))/r; FV=PMT*((1+r)^n-1)/r. At zero rate both equal PMT*n. Due factor 1+r (reconciliation clarification of missing rendered source symbol); deferred timing explicit. Level perpetuity C/r and growing C1/(r-g) require convergence, conventionally r>0 and r>g respectively with positive discount base and applicable growth domain. General signed series require their own convergence proof. No fabricated terminal value. Actuarial supplies life-contingent probabilities; Valuation determines model suitability.

### Amortisation and effective interest
Equal payment PMT=P*r/(1-(1+r)^(-n)), zero rate P/n, n positive. Equal principal, interest-only, bullet, balloon, graduated, variable, irregular and negative amortisation preserved. Opening matches prior closing; payment composition reconciles; principal movement reconciles; capitalised amounts and advances explicit; residual preserved; rounding reconciled; dates follow supplied conventions; historical actual payments never rewritten. Bclose=Bopen+A+C-P. Projection is not actual payment evidence. EIR solves P=sum(CF_t/(1+r)^t); premium/discount amortisation, supplied fees and transaction costs, revised flows and carrying amount rollforward. Accounting chooses eligible costs and IFRS 9/IPSAS 41 classification.

### NPV, IRR and capital budgeting
NPV=sum(CF_t/(1+r)^t), time-zero flow included; multiple investments, negative terminal amounts, zero and valid negative rates, dated and changing curves. Original example -10000 then five annual 3000 flows at 10% gives 1372.36 rounded after aggregation. IRR equation NPV=0; -100,+230,-132 has roots 10% and 20%. Unique only with coverage evidence, multiple roots, no root established (not proof of absence), indeterminate, nonconvergent, invalid equation. Distinguish proven absence from incomplete search; selection explicit. XNPV=sum(CF_i/(1+r)^tau_i), XIRR corresponding root; Calendar supplies tau, versioned spreadsheet 365 convention optional. MIRR=(FVpositive/(-PVnegative))^(1/n)-1; require positive and negative components, positive duration, valid financing and reinvestment rates. Preserve NPV, IRR, MIRR, profitability index, payback, discounted payback, equivalent annual cost/value, incremental return and crossover rate. No ranking, approval or capital allocation policy. Debt coupon amount and accrual confirmed; remainder next batch.

### Proposed regression obligations (not executed)
1. Nominal 12% monthly effective rate approximately 12.682503%.
2. Unknown compounding rejected.
3. Simple 1000 at 10% for ten years gives 2000; annual compound approximately 2593.74.
4. Zero rate accumulation and discount identity.
5. Negative valid rate accepted; invalid real-power base rejected.
6. Inverse duration zero-rate nonunique/impossible distinguished.
7. Calendar supplied fractions preserved across conventions.
8. Signed terminal decommissioning flow included.
9. Variable discount product equals sequential factors.
10. Streaming and materialised flows equivalent under declared reduction policy.
11. Ordinary annuity zero-rate limit.
12. Due timing factor and deferred timing verified.
13. Divergent perpetuity rejected.
14. Zero-rate amortisation P/n and positive n validation.
15. Principal conservation including advances and capitalisation.
16. Fees and rounding residual independently reconciled.
17. Schedule revision preserves historical actual payments externally.
18. EIR consumes supplied costs without classification.
19. NPV example aggregates before rounding.
20. IRR two-root example preserves both roots.
21. Incomplete root search never claims proven absence or uniqueness.
22. XIRR uses explicit year fractions.
23. MIRR missing sign component rejected.
24. Undefined profitability denominator not zero.

No new public contracts, graph edges, packages or implementation admission. Collective placement and qualification remain open. No Rust tests executed. Next source offset 60001 of 112078.


## REC B338 — Original feature confirmation: debt through historical reproducibility

Source: `rust/crates/common/financial_math/FINANCIAL-MATH-DESIGN.md`, pinned commit `20489782b237c1f0b01303cb5a7a3be3f03eb7d7`, blob `aaf25aab10e376d01c374a42d373fae98a836e86`, characters 60001–75000 of 112078. Sections 26 remainder, 27–41, 42 partial. This is source-design confirmation, not a new implementation audit. Canonical FC309–325 and existing prerequisite routes retain precedence; no new public API, file contract or dependency edge is admitted.

### Mathematical model dispositions

- Debt: coupon amount and accrual, clean/dirty conversion and yield equation arithmetic retained. Dirty = clean + accrued interest only on compatible quotation bases; monetary price and percentage of par require explicit conversion. Calendar and instrument terms supply dates; Financial Instruments supplies face value and terms; Market Data supplies quotations; Valuation selects measurement methodology; risk assumptions and debt administration remain external.
- Returns: simple, holding-period, total, cumulative, annualised, money-weighted, time-weighted, Modified Dietz, real and logarithmic. Chain-link product(1+r_i)-1. External flows, portfolio boundaries, valuation points and measurement policies supplied, never inferred. Logarithmic return requires positive ratio. Modified Dietz requires valid weighted denominator and timing convention. Money-weighted return inherits root ambiguity.
- Growth: absolute, percentage, compound, annualised, declining and doubling time. CAGR=(end/start)^(1/n)-1 under positive start, compatible positive end for ordinary logarithmic evaluation, positive duration; zero end may be admitted explicitly as a limiting case. Negative start or zero denominator not silently substituted. Forecasting external.
- Inflation: real=(1+nominal)/(1+inflation)-1, denominator nonzero and applicable index factor positive. 15% nominal and 20% inflation yields -1/24, approximately -4.1667%. Index ratios, rebasing, purchasing power, indexed amounts retained. Market Data owns observations, Currency owns redenomination definitions, Accounting owns IAS 29 treatment. Index rebasing is not redenomination.
- FX: amount B = amount A × rate A→B. Explicit base, quote, direction, quotation basis, timestamp evidence and quantisation. Reciprocal requires nonzero rate; cross-rate requires compatible intermediate currency and observation policy. Preserve ADR012 and existing canonical Currency/FX ownership rather than create a second conversion engine. No hardcoded currency enumeration or default rate. Source selection, trading, hedging and accounting external. Historical fx.rs audit requirement retained as migration evidence.
- Allocation: equal, proportional, weighted, constrained and deterministic remainder. A_i=A*w_i/sum(w), valid nonzero denominator; authoritative Money allocation owns conservation and signed residual correction. No recipient entitlement decisions or competing algorithm.
- Ratios: percentage change, margin, markup, coverage, leverage, weighted ratio, break-even quantity. Compatible units, explicit denominator, undefined zero denominator; accounting measure selection and interpretation external.
- WACC: E/(D+E)*Re + D/(D+E)*Rd*(1-T), supplied compatible amounts, rates and tax adjustment; validate denominator and applicability. No default tax, required return or capital structure. Valuation chooses discount methodology.
- Fees: fixed, proportional, tiered, recurring, capped, minimum, inclusive, exclusive. Explicit tier boundary, marginal versus whole-amount policy, cap/floor ordering, timing and base. No subscription pricing or monetisation policy.
- Curves: implied accumulation factor DF(t1)/DF(t2), not itself a forward rate. Positive compatible discount factors, ordered dates, explicit year fraction and compounding for conversion. Market Data owns observations, Valuation construction/calibration, shared numerical foundation generic interpolation/optimisation, Financial Mathematics financial semantics. FC311 retains financial interpolation contract, not a second generic interpolation implementation.
- Probability-weighted monetary expectation: sum(p_i*X_i), compatible currency and complete supplied probability basis; explicit normalisation policy, missing mass not zero. Statistics owns probability representation and estimation; risk and actuarial assumptions external.
- Depreciation: straight line (cost-residual)/periods, declining balance, units of production, sum-of-years-digits are candidate arithmetic only where collective ownership approves. Positive denominator, explicit residual and period basis. Accounting/Assets retain policy, useful life, impairment, revaluation, componentisation, lifecycle and posting. No new depreciation contract admitted.
- Alternative arrangements: Murabaha markup/payment, Ijara rental, Mudarabah supplied profit ratios, Musharakah contributions/distributions, Sukuk cash flows, interest-free lending principal schedule, cooperative contributions/distributions. Generic supplied inputs, no hardcoded product or consumer registry; no legal or religious certification.

### Solver and outcome contract

Original illustrative SolverPolicy fields: search_domain, absolute_tolerance, relative_tolerance, residual_tolerance, execution_budget, root_selection. Retained as source intent, not admitted API. Newton-Raphson, bisection, secant, Brent-type, interval root isolation and arbitrary precision are candidate shared numerical strategies. FC322 owns financial equation semantics. Report domain, estimate or enclosure, residual, convergence, method version, limitations and coverage. Step-size convergence alone is insufficient. Root selection never erases ambiguity; absence of discovered roots is not proof of no roots. Repeated roots and incomplete search remain explicit.

Original numerical safety conditions: division by zero, invalid logarithm, invalid fractional exponent, nonfinite input, overflow, correctness-affecting underflow, precision loss, nonconvergence, multiple roots, unsupported precision, budget exhaustion, invalid convention. Typed outcomes; no silent clamps or defaults. Defensive bounds must be representation/algorithm/resource justified, not arbitrary business limits.

Original eleven outcome labels: Exact, Rounded, Approximated, Conditional, MultipleSolutions, Undefined, Indeterminate, Unsupported, NonConvergent, Cancelled, Failed. Reconcile as separate exactness, solution multiplicity, completion and diagnostic dimensions under existing result contracts; not a new closed enum. Zero, missing, undefined and failure are distinct.

Historical manifest source fields: calculation identity, method identity/version, input values or immutable references, currency references, calendar conventions, precision, rounding, numerical backend, solver configuration, execution result, approximation evidence, lineage, integrity references. Preserve original method and separately identify corrections; external persistence and accounting correction decisions. Section 42 continues in next batch.

### Proposed regression obligations (not executed)

1. Clean/dirty conversion round-trip with compatible quotation basis.
2. Reject mixed monetary and percentage-of-par inputs without conversion.
3. Chain-linked returns preserve ordering and supplied subperiod boundaries.
4. Log return rejects invalid ratio.
5. Money-weighted return retains multiple roots.
6. Modified Dietz rejects zero weighted denominator.
7. CAGR rejects zero start and nonpositive duration.
8. Nominal 15%, inflation 20% gives exact rational -1/24 before quantisation.
9. Reject invalid inflation denominator; distinguish rebasing from redenomination.
10. FX reciprocal and cross-rate require explicit compatible directions.
11. Missing FX observation never becomes one.
12. Signed allocation conserves total under deterministic residual policy.
13. Zero ratio denominator is undefined, not zero.
14. WACC rejects zero total capital and missing required tax input.
15. Tiered fees distinguish marginal and whole-amount application.
16. Curve accumulation factor is not mislabeled as a rate.
17. Curve conversion validates time fraction and compounding.
18. Expected monetary amount rejects incompatible currencies.
19. Incomplete probability mass is not silently normalised.
20. Depreciation candidate rejects invalid denominator and preserves residual policy.
21. Interest-free schedule does not invent interest.
22. Profit sharing uses supplied ratios, not inferred entitlement.
23. Solver rejects step-only convergence with excessive residual.
24. Repeated roots and incomplete coverage remain distinguishable.
25. Budget exhaustion and cancellation never publish false success.
26. Historical method revision preserves original evidence and identifies corrected result.

All 487 canonical contracts, OVL001–300, CO01–20, DA01–36 and 126 G3 routes remain unchanged. No Rust tests or benchmarks executed. Collective qualification, physical packaging approval and freeze remain open.


## REC B339 — Method governance, execution and resilience

Source: original FINANCIAL-MATH-DESIGN.md, commit 20489782b237c1f0b01303cb5a7a3be3f03eb7d7, blob aaf25aab10e376d01c374a42d373fae98a836e86, characters 75001–90000 of 112078; section 42 remainder, 43–55 and partial 56. Existing canonical contracts and prerequisite routes take precedence. This is design confirmation, not implementation verification.

Historical corrections produce distinct results; Accounting alone determines restatement or adjustment. Method metadata: permanent identity, immutable version, documented formula, validated input schema, canonical output schema, explicit domain, precision requirements, approximation behaviour, approved dependencies, reference verification, compatibility and status (approved, experimental, deprecated, withdrawn). Generic compatibility is not a consumer registry. Custom methods compose approved operations, never arbitrary untrusted executable code. Registry persistence, approval and activation remain external; supplied immutable method descriptors are sufficient for pure execution.

Execution stages: request, resolve method, validate input dimensions and domain, resolve precision, plan resources, execute authoritative primitives, verify residuals/invariants/error bounds, generate evidence, return result. No implicit clock, network, storage or posting. WorkBudget and existing canonical result contracts take precedence over illustrative execution types. Streaming, lazy schedules and incremental aggregation must preserve declared ordering and numerical semantics; partial results cannot masquerade as complete. Cancellation and worker recovery are distinct; Runtime owns scheduling and recovery.

Ledger boundary: calculate interest, PV, amortisation, allocation via Money and rates; never construct authoritative journals, validate double entry, maintain balances, create ledger hash chains, reverse transactions, enforce ledger immutability, recover ledger or implement transaction atomicity. Accounting examples (not dependencies): accrual, effective interest, leases, depreciation conditional on ownership, provisions, FX, employee benefits, revenue allocation, hyperinflation, impairment and ratios. Accounting owns recognition, classification, measurement policy, disclosures and journal construction. Valuation examples: PV, annuity, coupon, yield, discount factor, weighted arithmetic, rate conversion and inflation adjustment. Black-Scholes and economic pricing remain Valuation; normal distributions Statistics. Actuarial owns life contingencies. Pure arithmetic does not require Statistics unless its specific approved contract needs it. No reverse dependencies or new edges.

Continuous as-of calculation consumes supplied principal history, rate, accrual convention and cutoff; calculated amounts are not posted amounts. No period close prerequisite for arithmetic; legitimate external controls remain. Offline core: simple and compound interest, amortisation, PV/FV, NPV/IRR, FX with supplied rate, inflation with supplied index, historical reproduction with retained inputs and methods. Obtaining new observations external. No cloud, commercial calculator or subscription dependency.

Five illustrative deployment profiles: offline mobile, desktop, self-hosted server, institutional and distributed. Configurable precision, streaming, lazy schedules, incremental aggregation, cancellation and bounded execution. No arbitrary counts of flows, currencies, periods, organisations or requests. Respect physical memory, time and representation constraints. Nine resilience scenarios: independent concurrent calculations; pinned input snapshot; pinned method version; explicit cancellation; controlled resource failure; isolated numerical failure; unaffected batch results; external Runtime recovery; external tenancy isolation. No distributed scheduler, database, event bus or sync engine.

Ten threat dispositions: manipulated amounts validated; huge exponents budgeted; precision requests budgeted; invalid rates rejected; numerical DoS bounded; custom methods restricted to approved operations; tampering evidence through shared integrity contracts (digest alone not authentication); rounding policy explicit; financial authorisation external; tenant isolation external. Safe Rust; no duplicate identity, RBAC, ABAC, cryptography, keys or zero-trust enforcement.

Ten illustrative diagnostic applications: effective borrowing rate, interest breakdown, schedule reconciliation, NPV/IRR comparison, purchasing power, invalid ratios, conversion validation, rounding differences, growth, projection consistency. Intelligence owns interpretation and must not invent assumptions. OCR+ candidate sources: loan agreements, bank statements, handwritten books, bonds, invoices, repayment schedules and other evidence. Extracted 12% is insufficient without explicit annual/monthly/nominal/effective or other convention; retain uncertainty and evidence externally, reject unresolved required inputs. OCR remains external. Seven book examples in this slice (personal, household, community, sole trader, company, government, nonprofit) are migration evidence only, not hardcoded registrations; section 56 continues.

### Proposed regression obligations (not executed)
1. Method revision cannot mutate historical results.
2. Unknown method/version fails explicitly.
3. Untrusted executable method rejected.
4. Missing input convention cannot default silently.
5. Validation precedes expensive arithmetic.
6. Budget exhaustion returns typed incomplete/failure status.
7. Cancellation never publishes complete result.
8. Concurrent input revision does not change pinned calculation.
9. Concurrent method update does not change pinned version.
10. Streaming and materialised results agree under declared numerical policy.
11. Lazy schedule preserves row reconciliation.
12. Batch failure does not erase independent successes.
13. Historical reproduction requires retained inputs and method.
14. Offline supplied-rate conversion needs no network.
15. Offline supplied-index adjustment needs no network.
16. As-of accrual uses supplied cutoff, not wall clock.
17. Calculated amount does not imply posting or recognition.
18. Huge exponent and precision requests respect budget.
19. Rounding evidence identifies policy and residual.
20. OCR rate without convention is unresolved.
21. Evidence digest does not confer authorisation.
22. Pure arithmetic requires no consumer registration or subscription.

All 487 canonical contracts, OVL001–300, CO01–20, DA01–36 and 126 G3 routes remain unchanged. No Rust tests or benchmarks executed. Collective qualification, physical packaging approval and freeze remain open.


## REC B340 — Migration and acceptance confirmation

Source: original FINANCIAL-MATH-DESIGN.md, pinned commit 20489782b237c1f0b01303cb5a7a3be3f03eb7d7, blob aaf25aab10e376d01c374a42d373fae98a836e86, characters 90001–105000 of 112078. Sections 56 remainder, 57–63 and partial 64. Canonical contracts prevail. Book examples (financial institution, international organisation, agricultural organisation, future books) are illustrative only; no entitlement or consumer registry.

Preserve original error meanings: InvalidAmount, InvalidRate, InvalidPercentage, InvalidRatio, InvalidWeight, InvalidSpread, InvalidCurrency, InvalidPeriod, InvalidDate, InvalidDayCountReference, InvalidCompoundingConvention, InvalidPaymentTiming, InvalidCashFlow, InvalidSchedule, InvalidPrecisionPolicy, InvalidRoundingPolicy, InvalidSolverPolicy, InvalidMathematicalDomain, MissingInput, MissingRate, MissingCurrency, MissingTemporalConvention, MissingCashFlow, CurrencyMismatch, UnitMismatch, TemporalMismatch, DivisionByZero, UndefinedRatio, InvalidLogarithm, InvalidExponent, ArithmeticOverflow, ArithmeticUnderflow, PrecisionLoss, ApproximationFailure, ApproximationToleranceExceeded, NumericalInstability, InvalidRootBracket, MultipleRoots, RootNotEstablished, ConvergenceFailure, ScheduleReconciliationFailure, AllocationReconciliationFailure, ResourceBudgetExceeded, ExecutionCancelled, UnsupportedMethod, UnknownMethodVersion, CompatibilityFailure, IntegrityFailure. These are semantic requirements, not a new enum; multiple roots are a solution outcome, not necessarily failure. Machine-readable deterministic localisable diagnostics; no database errors in pure contracts.

Migration evidence: Capital Valuation time_value, irr, dcf, payback, growth, capital_returns supply reusable arithmetic; allocation delegates Money; risk_return separates Statistics/Risk/financial arithmetic; capital_budgeting, valuation, merger retain external workflows/methodologies. Finance discounting, internal_rate_return, net_present_value, payback_period, continue_shutdown, personal_money, personal_finance retain external payload/workflow/compatibility ownership. Common money remains authoritative; numbers generic helpers and rounding; normal splits Statistics/Valuation; fx audit and approved ownership; dates Calendar; document_money preserves document semantics. No deletion by name similarity. Migration execution separate from provider readiness.

Original 15 regression cases: unknown compounding reject; missing rate error; explicit zero valid; invalid discount domain; signed negative IRR; multiple IRRs preserved; no established IRR explicit; negative terminal flow included; unsupported negative duration error; zero profitability denominator undefined; beyond f64 precision preserve Money; nonfinite input reject; non-two-decimal currency rounding; huge period count checked or budget failure; nonconvergence never fabricated success. All remain unexecuted Rust obligations.

15 invariants: monetary, rate, currency, temporal integrity; allocation conservation; schedule reconciliation; discount consistency; root residual validity; numerical approximation integrity; missing-input integrity; deterministic execution; historical method integrity; security; single authoritative operation; ledger isolation. 18 test families: unit, reference, differential, property, regression, boundary, precision, solver, schedule, currency, Calendar integration, fuzz, concurrency, offline, recovery, scale, integration, cross-platform. External consumer integration is separate from independent provider qualification.

Original FM1–40 sequence retained semantically: FM1 governance; FM2 source audit; FM3 consumer audit (external migration evidence); FM4 dependency reconciliation; FM5 Money/numeric ownership; FM6 rates/ratios; FM7 precision/rounding; FM8 temporal; FM9 rate conversions; FM10 interest; FM11 compounding; FM12 time value; FM13 discounting; FM14 flows; FM15 annuities; FM16 perpetuities; FM17 amortisation; FM18 effective interest; FM19 NPV; FM20 IRR; FM21 dated flows; FM22 MIRR/payback; FM23 debt; FM24 returns/growth; FM25 inflation; FM26 currency; FM27 allocation/ratios; FM28 fees/contracts; FM29 curves; FM30 method versions; FM31 historical reproduction; FM32 execution budgets; FM33 Capital Valuation migration; FM34 Finance migration; FM35 Accounting migration; FM36 Valuation/Actuarial integration (FM33–36 external); FM37 ledger isolation; FM38 numerical conformance; FM39 concurrency/scale; FM40 independent acceptance. Existing gates and dependency decisions control admission, not this historical sequence.

Eight 100% targets: approved contract coverage, applicable reference tests, monetary precision compliance, successful solver residual compliance, historical method identification, allocation reconciliation, amortisation reconciliation, supported offline calculations. Ten zero targets: silent substitutions, fabricated successes, undocumented rounding, duplicate authoritative formulas, duplicate Money, duplicate accounting, duplicate ledger, unsafe crate-owned Rust, arbitrary business limits, mandatory external providers. Denominators must be approved and evidence-backed; no achievement claimed.

File contract headings confirmed so far: PURPOSE, STATUS, SCOPE, NON_SCOPE, PUBLIC_CONTRACTS, DEPENDENCIES, INVARIANTS, DATA_MODEL, FORMULAE, ALGORITHMS, MATHEMATICAL_DOMAIN, NUMERICAL_SEMANTICS, PRECISION_POLICY, ROUNDING_POLICY, TEMPORAL_SEMANTICS, ERROR_SEMANTICS, SECURITY, CONCURRENCY, RESOURCE_MANAGEMENT, PROVENANCE, INTEROPERABILITY, COMPATIBILITY, VERIFICATION, ACCEPTANCE_CRITERIA. Section 64 continues. Apply to admitted canonical files, not every illustrative proposed file.

No new contracts or dependency edges. Accounting and Ledger Core unchanged. No Rust tests or benchmarks executed; collective qualification and freeze remain open.


## B341 — Final original-source confirmation and specialist handoff

Source: repository Benwellonedge28/Vimbai, commit 20489782b237c1f0b01303cb5a7a3be3f03eb7d7, rust/crates/common/financial_math/FINANCIAL-MATH-DESIGN.md, blob aaf25aab10e376d01c374a42d373fae98a836e86, characters 105001–112078. Original sections 64–70 completed; all 112078 characters inspected across B334–341. Historical status and proposed standalone package are not current authority.

### File specification completion
PURPOSE, STATUS, SCOPE, NON_SCOPE, PUBLIC_CONTRACTS, DEPENDENCIES, INVARIANTS, DATA_MODEL, FORMULAE, ALGORITHMS, MATHEMATICAL_DOMAIN, NUMERICAL_SEMANTICS, PRECISION_POLICY, ROUNDING_POLICY, TEMPORAL_SEMANTICS, ERROR_SEMANTICS, SECURITY, CONCURRENCY, RESOURCE_MANAGEMENT, PROVENANCE, INTEROPERABILITY, COMPATIBILITY, VERIFICATION, ACCEPTANCE_CRITERIA, FREEZE_CRITERIA. Apply to admitted canonical files, not every historical proposed path. No empty modules, placeholder algorithms, fabricated outputs or unverified approximations qualify.

### Original D4 criteria — disposition, not pass claims
P = independent provider evidence; C = collective foundation or architecture evidence; M = external migration/integration evidence; F = final independent acceptance. All remain subject to applicable verification; design coverage does not imply execution success.

| Original criterion | Qualification |
|---|---|
| 1. Complete repository governance inspection | C |
| 2. Complete existing mathematical source audit | M |
| 3. Complete consumer audit | M |
| 4. Approve acyclic dependency graph | C |
| 5. Authoritative Money integration | C |
| 6. Canonical rate and ratio contracts | P |
| 7. Precision and rounding architecture | C |
| 8. Calendar integration | C |
| 9. Interest and compounding specifications | P |
| 10. Time-value specifications | P |
| 11. Discounting specifications | P |
| 12. Cash-flow contracts | P |
| 13. Annuity and perpetuity specifications | P |
| 14. Amortisation specifications | P |
| 15. Effective-interest specifications | P |
| 16. NPV and IRR specifications | P |
| 17. Multiple-root and convergence contracts | P |
| 18. Debt mathematics specifications | P |
| 19. Return and growth specifications | P |
| 20. Inflation mathematics specifications | P |
| 21. Currency mathematics specifications | C |
| 22. Allocation and ratio specifications | C |
| 23. Financial curve arithmetic | P |
| 24. Statistics and Actuarial integration | M |
| 25. Historical reproducibility | P |
| 26. Security and resource management | P |
| 27. Existing calculation migration plan | M |
| 28. Accounting and Valuation integration | M |
| 29. Ledger Core isolation | C |
| 30. Individual file specifications | P |
| 31. Independent D4 acceptance | F |

### Handoff and outstanding evidence
The original section 68 explicitly reports incomplete mathematical source and consumer audits, numerical backend selection, dependency reconciliation, file specifications and D4 certification. Its earlier repository snapshot and 11/15 design coverage are historical, not current counts. The proposed separate Cargo package remains conditional on ADR003/R1; default internal specialist placement remains controlling. Consumer audit and migration do not block independent provider design qualification. No new dependency edges or APIs are admitted by this handoff. FC309–325 and FC470–472 remain controlling, including all existing prerequisite routes. Capabilities beyond their admitted scope require collective placement decisions, not silent expansion. Financial Mathematics owns reusable financial equations and conventions; Money owns monetary representation and allocation; generic numerics owns algorithms; Calendar owns time conventions; Statistics owns probability distributions; Actuarial owns contingencies; Valuation owns economic measurement; Accounting owns recognition; Ledger Core owns recording integrity. No consumer registry or reverse dependency. Preserve offline operation, immutable evidence, explicit budgets, exactness and typed failures. The specialist is consolidated for collective design review, not frozen, implemented or certified. No Rust tests or benchmarks run in B341. Next specialist: Statistics, using existing ZIP evidence first and repository only for feature confirmation.
