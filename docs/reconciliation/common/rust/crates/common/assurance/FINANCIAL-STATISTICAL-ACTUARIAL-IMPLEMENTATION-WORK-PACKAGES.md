# Batch 185 — Financial mathematics, statistics and actuarial implementation work packages

Design only. Fresh pinned normal.rs inspection: commit a8b5ac33941a5a008718c45c6771f0d78de503d3, blob 659c69aa78b9b26481d995fbf38203db360ca914. Existing f64 normal and Black-Scholes functions lack typed domain validation; d1_d2 divides by volatility times sqrt(years); zero expiry and volatility require explicit boundary treatment. CDF uses subtraction-prone tail expression; erf uses fixed iteration and tolerance. payload_text collapses missing and invalid into empty. Separate statistical distribution, valuation model and encoding ownership; preserve legacy exports until qualified migration. No Rust execution. No new paths or dependency admission.

## FC-309 — `src/financial_math/cash_flows/mod.rs`

- **Responsibility:** Declare and curate financial_math/cash_flows module
- **Inputs:** Qualified child declarations: src/financial_math/cash_flows/present_value.rs
- **Outputs:** Reviewed module namespace
- **Invariant:** No independent algorithms or blanket exports
- **Failure:** Missing or duplicate child declaration
- **Semantic prerequisite:** src/financial_math/cash_flows/present_value.rs
- **Acceptance:** Compile checks resolve each child once and reject private imports

**Inherited interface:**

Assembly only: present_value.rs. Verify visibility and no duplicate implementations.

**Implementation change:** Declare qualified direct children src/financial_math/cash_flows/present_value.rs. Compile intended exports and reject private imports; no duplicated algorithms or types.

**Dependency routing:**

| FC-309 | `src/financial_math/cash_flows/mod.rs` | 4 | 15 | FC-310 |  | Compile checks resolve each child once and reject private imports |

**Completion evidence:** source and consumer inventory, compiled Rust interfaces, positive and negative regression results, edition and fixture digests, reviewer admission. Pending.

## FC-310 — `src/financial_math/cash_flows/present_value.rs`

- **Responsibility:** Calculate dated cash-flow present value
- **Inputs:** Cash flows, valuation date, discount factors, currency
- **Outputs:** Exact or bounded present value
- **Invariant:** No summing incompatible currencies
- **Failure:** Missing factor or incompatible currency
- **Semantic prerequisite:** Calendar; Common Money; time_value/discounting.rs
- **Acceptance:** 100 discounted by 4/5 equals 80

**Inherited interface:**

```rust
pub fn present_value(flows: &[DatedCashFlow], curve: &DiscountCurve, context: &FinancialMathContext, budget: &mut WorkBudget) -> Result<Bounded<Money>, FinancialMathError>;
```
Reject mixed currencies and missing discount factors; retain enclosure.
Acceptance: exercise stated invariant and its negative case, deterministic replay of identical inputs, explicit budget exhaustion.

**Implementation change:** Reject mixed currencies and missing discount factors; retain enclosure. Bind supplied precision, units, model assumptions and immutable edition where applicable; reject invalid domains and missing evidence; return qualified uncertainty or explicit nonconvergence. Add regression for the canonical counterexample and verify no partial result on failure.

**Dependency routing:**

| FC-310 | `src/financial_math/cash_flows/present_value.rs` | 3 | 14 | FC-324 | FC-125, FC-190 | 100 discounted by 4/5 equals 80 |

**Completion evidence:** source and consumer inventory, compiled Rust interfaces, positive and negative regression results, edition and fixture digests, reviewer admission. Pending.

## FC-311 — `src/financial_math/curves/interpolation.rs`

- **Responsibility:** Apply financial curve conventions
- **Inputs:** Ordered knots, query maturity, interpolation convention
- **Outputs:** Qualified factor and error bound
- **Invariant:** No implicit extrapolation
- **Failure:** Duplicate knots or unsupported extrapolation
- **Semantic prerequisite:** Common numeric interpolation; rates/conventions.rs
- **Acceptance:** Exact knot query returns original value

**Inherited interface:**

```rust
pub fn interpolate_discount(curve: &DiscountCurve, date: &CivilDate, policy: &InterpolationPolicy, budget: &mut WorkBudget) -> Result<Bounded<Decimal>, FinancialMathError>;
```
Delegate interpolation to numeric foundation; prohibit implicit extrapolation.
Acceptance: exercise stated invariant and its negative case, deterministic replay of identical inputs, explicit budget exhaustion.

**Implementation change:** Delegate interpolation to numeric foundation; prohibit implicit extrapolation. Bind supplied precision, units, model assumptions and immutable edition where applicable; reject invalid domains and missing evidence; return qualified uncertainty or explicit nonconvergence. Add regression for the canonical counterexample and verify no partial result on failure.

**Dependency routing:**

| FC-311 | `src/financial_math/curves/interpolation.rs` | 2 | 13 | FC-314 | FC-021 | Exact knot query returns original value |

**Completion evidence:** source and consumer inventory, compiled Rust interfaces, positive and negative regression results, edition and fixture digests, reviewer admission. Pending.

## FC-312 — `src/financial_math/curves/mod.rs`

- **Responsibility:** Declare and curate financial_math/curves module
- **Inputs:** Qualified child declarations: src/financial_math/curves/interpolation.rs
- **Outputs:** Reviewed module namespace
- **Invariant:** No independent algorithms or blanket exports
- **Failure:** Missing or duplicate child declaration
- **Semantic prerequisite:** src/financial_math/curves/interpolation.rs
- **Acceptance:** Compile checks resolve each child once and reject private imports

**Inherited interface:**

Assembly only: interpolation.rs. Verify visibility and no duplicate implementations.

**Implementation change:** Declare qualified direct children src/financial_math/curves/interpolation.rs. Compile intended exports and reject private imports; no duplicated algorithms or types.

**Dependency routing:**

| FC-312 | `src/financial_math/curves/mod.rs` | 3 | 14 | FC-311 |  | Compile checks resolve each child once and reject private imports |

**Completion evidence:** source and consumer inventory, compiled Rust interfaces, positive and negative regression results, edition and fixture digests, reviewer admission. Pending.

## FC-313 — `src/financial_math/mod.rs`

- **Responsibility:** Declare and curate financial_math module
- **Inputs:** Qualified child declarations: src/financial_math/cash_flows/mod.rs, src/financial_math/curves/mod.rs, src/financial_math/rates/mod.rs, src/financial_math/results/mod.rs, src/financial_math/schedules/mod.rs, src/financial_math/sensitivity/mod.rs, src/financial_math/solvers/mod.rs, src/financial_math/time_value/mod.rs
- **Outputs:** Reviewed module namespace
- **Invariant:** No independent algorithms or blanket exports
- **Failure:** Missing or duplicate child declaration
- **Semantic prerequisite:** src/financial_math/cash_flows/mod.rs; src/financial_math/curves/mod.rs; src/financial_math/rates/mod.rs; src/financial_math/results/mod.rs; src/financial_math/schedules/mod.rs; src/financial_math/sensitivity/mod.rs; src/financial_math/solvers/mod.rs; src/financial_math/time_value/mod.rs
- **Acceptance:** Compile checks resolve each child once and reject private imports

**Inherited interface:**

Assembly only: cash_flows, curves, rates, results, schedules, sensitivity, solvers, time_value. Verify visibility and no duplicate implementations.

**Implementation change:** Declare qualified direct children src/financial_math/cash_flows/mod.rs, src/financial_math/curves/mod.rs, src/financial_math/rates/mod.rs, src/financial_math/results/mod.rs, src/financial_math/schedules/mod.rs, src/financial_math/sensitivity/mod.rs, src/financial_math/solvers/mod.rs, src/financial_math/time_value/mod.rs. Compile intended exports and reject private imports; no duplicated algorithms or types.

**Dependency routing:**

| FC-313 | `src/financial_math/mod.rs` | 6 | 17 | FC-309, FC-312, FC-315, FC-316, FC-319, FC-321, FC-323, FC-325 |  | Compile checks resolve each child once and reject private imports |

**Completion evidence:** source and consumer inventory, compiled Rust interfaces, positive and negative regression results, edition and fixture digests, reviewer admission. Pending.

## FC-314 — `src/financial_math/rates/conventions.rs`

- **Responsibility:** Represent rate quotation conventions
- **Inputs:** Rate, compounding basis, day-count edition
- **Outputs:** Qualified rate convention
- **Invariant:** Nominal and effective rates distinct
- **Failure:** Missing basis or invalid domain
- **Semantic prerequisite:** Calendar; Common numeric
- **Acceptance:** Zero rate converts exactly to zero

**Inherited interface:**

```rust
pub fn convert_rate(rate: &QualifiedRate, target: &RateConvention, precision: &PrecisionContext, budget: &mut WorkBudget) -> Result<Bounded<Decimal>, FinancialMathError>;
```
Validate compounding and day count; reject undefined bases.
Acceptance: exercise stated invariant and its negative case, deterministic replay of identical inputs, explicit budget exhaustion.

**Implementation change:** Validate compounding and day count; reject undefined bases. Bind supplied precision, units, model assumptions and immutable edition where applicable; reject invalid domains and missing evidence; return qualified uncertainty or explicit nonconvergence. Add regression for the canonical counterexample and verify no partial result on failure.

**Dependency routing:**

| FC-314 | `src/financial_math/rates/conventions.rs` | 1 | 12 |  | FC-132, FC-190 | Zero rate converts exactly to zero |

**Completion evidence:** source and consumer inventory, compiled Rust interfaces, positive and negative regression results, edition and fixture digests, reviewer admission. Pending.

## FC-315 — `src/financial_math/rates/mod.rs`

- **Responsibility:** Declare and curate financial_math/rates module
- **Inputs:** Qualified child declarations: src/financial_math/rates/conventions.rs
- **Outputs:** Reviewed module namespace
- **Invariant:** No independent algorithms or blanket exports
- **Failure:** Missing or duplicate child declaration
- **Semantic prerequisite:** src/financial_math/rates/conventions.rs
- **Acceptance:** Compile checks resolve each child once and reject private imports

**Inherited interface:**

Assembly only: conventions.rs. Verify visibility and no duplicate implementations.

**Implementation change:** Declare qualified direct children src/financial_math/rates/conventions.rs. Compile intended exports and reject private imports; no duplicated algorithms or types.

**Dependency routing:**

| FC-315 | `src/financial_math/rates/mod.rs` | 2 | 13 | FC-314 |  | Compile checks resolve each child once and reject private imports |

**Completion evidence:** source and consumer inventory, compiled Rust interfaces, positive and negative regression results, edition and fixture digests, reviewer admission. Pending.

## FC-316 — `src/financial_math/results/mod.rs`

- **Responsibility:** Declare and curate financial_math/results module
- **Inputs:** Qualified child declarations: src/financial_math/results/quantisation.rs
- **Outputs:** Reviewed module namespace
- **Invariant:** No independent algorithms or blanket exports
- **Failure:** Missing or duplicate child declaration
- **Semantic prerequisite:** src/financial_math/results/quantisation.rs
- **Acceptance:** Compile checks resolve each child once and reject private imports

**Inherited interface:**

Assembly only: quantisation.rs. Verify visibility and no duplicate implementations.

**Implementation change:** Declare qualified direct children src/financial_math/results/quantisation.rs. Compile intended exports and reject private imports; no duplicated algorithms or types.

**Dependency routing:**

| FC-316 | `src/financial_math/results/mod.rs` | 2 | 10 | FC-317 |  | Compile checks resolve each child once and reject private imports |

**Completion evidence:** source and consumer inventory, compiled Rust interfaces, positive and negative regression results, edition and fixture digests, reviewer admission. Pending.

## FC-317 — `src/financial_math/results/quantisation.rs`

- **Responsibility:** Apply authorized financial result quantization
- **Inputs:** Exact or bounded result, target quantum, rounding rule
- **Outputs:** Quantized value and residual evidence
- **Invariant:** No implicit rounding
- **Failure:** Unresolved rounding interval
- **Semantic prerequisite:** Common rounding and monetary conversion
- **Acceptance:** Half-even tie resolves only with sufficient evidence

**Inherited interface:**

```rust
pub fn quantise_result(value: &Bounded<Money>, policy: &QuantizationPolicy, budget: &mut WorkBudget) -> Result<Quantized<Money>, FinancialMathError>;
```
Reject enclosure crossing rounding boundary; retain residual evidence.
Acceptance: exercise stated invariant and its negative case, deterministic replay of identical inputs, explicit budget exhaustion.

**Implementation change:** Reject enclosure crossing rounding boundary; retain residual evidence. Bind supplied precision, units, model assumptions and immutable edition where applicable; reject invalid domains and missing evidence; return qualified uncertainty or explicit nonconvergence. Add regression for the canonical counterexample and verify no partial result on failure.

**Dependency routing:**

| FC-317 | `src/financial_math/results/quantisation.rs` | 1 | 9 |  | FC-124, FC-134 | Half-even tie resolves only with sufficient evidence |

**Completion evidence:** source and consumer inventory, compiled Rust interfaces, positive and negative regression results, edition and fixture digests, reviewer admission. Pending.

## FC-318 — `src/financial_math/schedules/amortisation.rs`

- **Responsibility:** Calculate contractual amortisation schedule
- **Inputs:** Principal, rate, dates, payment rule
- **Outputs:** Schedule with principal and interest components
- **Invariant:** Principal conservation and explicit residual
- **Failure:** Invalid schedule or nonconvergence
- **Semantic prerequisite:** Calendar; Common Money; rates/conventions.rs
- **Acceptance:** Zero-interest equal principal schedule conserves principal

**Inherited interface:**

```rust
pub fn amortise(terms: &LoanTerms, calendar: &CalendarEdition, context: &FinancialMathContext, budget: &mut WorkBudget) -> Result<AmortisationSchedule, FinancialMathError>;
```
Conserve principal; explicit final residual and dates.
Acceptance: exercise stated invariant and its negative case, deterministic replay of identical inputs, explicit budget exhaustion.

**Implementation change:** Conserve principal; explicit final residual and dates. Bind supplied precision, units, model assumptions and immutable edition where applicable; reject invalid domains and missing evidence; return qualified uncertainty or explicit nonconvergence. Add regression for the canonical counterexample and verify no partial result on failure.

**Dependency routing:**

| FC-318 | `src/financial_math/schedules/amortisation.rs` | 2 | 13 | FC-314 | FC-125, FC-190 | Zero-interest equal principal schedule conserves principal |

**Completion evidence:** source and consumer inventory, compiled Rust interfaces, positive and negative regression results, edition and fixture digests, reviewer admission. Pending.

## FC-319 — `src/financial_math/schedules/mod.rs`

- **Responsibility:** Declare and curate financial_math/schedules module
- **Inputs:** Qualified child declarations: src/financial_math/schedules/amortisation.rs
- **Outputs:** Reviewed module namespace
- **Invariant:** No independent algorithms or blanket exports
- **Failure:** Missing or duplicate child declaration
- **Semantic prerequisite:** src/financial_math/schedules/amortisation.rs
- **Acceptance:** Compile checks resolve each child once and reject private imports

**Inherited interface:**

Assembly only: amortisation.rs. Verify visibility and no duplicate implementations.

**Implementation change:** Declare qualified direct children src/financial_math/schedules/amortisation.rs. Compile intended exports and reject private imports; no duplicated algorithms or types.

**Dependency routing:**

| FC-319 | `src/financial_math/schedules/mod.rs` | 3 | 14 | FC-318 |  | Compile checks resolve each child once and reject private imports |

**Completion evidence:** source and consumer inventory, compiled Rust interfaces, positive and negative regression results, edition and fixture digests, reviewer admission. Pending.

## FC-320 — `src/financial_math/sensitivity/derivatives.rs`

- **Responsibility:** Calculate financial sensitivity
- **Inputs:** Qualified model, parameter, differentiation convention
- **Outputs:** Derivative or bounded estimate
- **Invariant:** Units and perturbation recorded
- **Failure:** Discontinuity or unbounded error
- **Semantic prerequisite:** Common numerical approximation
- **Acceptance:** Linear payoff slope exact away from kink

**Inherited interface:**

```rust
pub fn sensitivity(model: &FinancialModel, point: &ParameterPoint, precision: &PrecisionContext, budget: &mut WorkBudget) -> Result<SensitivityResult, FinancialMathError>;
```
Delegate generic differentiation; distinguish nondifferentiability.
Acceptance: exercise stated invariant and its negative case, deterministic replay of identical inputs, explicit budget exhaustion.

**Implementation change:** Delegate generic differentiation; distinguish nondifferentiability. Bind supplied precision, units, model assumptions and immutable edition where applicable; reject invalid domains and missing evidence; return qualified uncertainty or explicit nonconvergence. Add regression for the canonical counterexample and verify no partial result on failure.

**Dependency routing:**

| FC-320 | `src/financial_math/sensitivity/derivatives.rs` | 1 | 8 |  | FC-128 | Linear payoff slope exact away from kink |

**Completion evidence:** source and consumer inventory, compiled Rust interfaces, positive and negative regression results, edition and fixture digests, reviewer admission. Pending.

## FC-321 — `src/financial_math/sensitivity/mod.rs`

- **Responsibility:** Declare and curate financial_math/sensitivity module
- **Inputs:** Qualified child declarations: src/financial_math/sensitivity/derivatives.rs
- **Outputs:** Reviewed module namespace
- **Invariant:** No independent algorithms or blanket exports
- **Failure:** Missing or duplicate child declaration
- **Semantic prerequisite:** src/financial_math/sensitivity/derivatives.rs
- **Acceptance:** Compile checks resolve each child once and reject private imports

**Inherited interface:**

Assembly only: derivatives.rs. Verify visibility and no duplicate implementations.

**Implementation change:** Declare qualified direct children src/financial_math/sensitivity/derivatives.rs. Compile intended exports and reject private imports; no duplicated algorithms or types.

**Dependency routing:**

| FC-321 | `src/financial_math/sensitivity/mod.rs` | 2 | 9 | FC-320 |  | Compile checks resolve each child once and reject private imports |

**Completion evidence:** source and consumer inventory, compiled Rust interfaces, positive and negative regression results, edition and fixture digests, reviewer admission. Pending.

## FC-322 — `src/financial_math/solvers/irr.rs`

- **Responsibility:** Solve cash-flow yield equation
- **Inputs:** Dated signed flows, search domain, precision budget
- **Outputs:** Root candidates and convergence evidence
- **Invariant:** No assumption of unique root
- **Failure:** No root, multiple roots or exhausted search
- **Semantic prerequisite:** Common solvers; cash_flows/present_value.rs
- **Acceptance:** Flows -100,230,-132 have roots 10% and 20% for equal periods

**Inherited interface:**

```rust
pub fn internal_rates_of_return(flows: &[DatedCashFlow], policy: &RootSelectionPolicy, budget: &mut WorkBudget) -> Result<RootSet, FinancialMathError>;
```
Report multiple roots and unresolved intervals; no false completeness.
Acceptance: exercise stated invariant and its negative case, deterministic replay of identical inputs, explicit budget exhaustion.

**Implementation change:** Report multiple roots and unresolved intervals; no false completeness. Bind supplied precision, units, model assumptions and immutable edition where applicable; reject invalid domains and missing evidence; return qualified uncertainty or explicit nonconvergence. Add regression for the canonical counterexample and verify no partial result on failure.

**Dependency routing:**

| FC-322 | `src/financial_math/solvers/irr.rs` | 4 | 15 | FC-310 | FC-022 | Flows -100,230,-132 have roots 10% and 20% for equal periods |

**Completion evidence:** source and consumer inventory, compiled Rust interfaces, positive and negative regression results, edition and fixture digests, reviewer admission. Pending.

## FC-323 — `src/financial_math/solvers/mod.rs`

- **Responsibility:** Declare and curate financial_math/solvers module
- **Inputs:** Qualified child declarations: src/financial_math/solvers/irr.rs
- **Outputs:** Reviewed module namespace
- **Invariant:** No independent algorithms or blanket exports
- **Failure:** Missing or duplicate child declaration
- **Semantic prerequisite:** src/financial_math/solvers/irr.rs
- **Acceptance:** Compile checks resolve each child once and reject private imports

**Inherited interface:**

Assembly only: irr.rs. Verify visibility and no duplicate implementations.

**Implementation change:** Declare qualified direct children src/financial_math/solvers/irr.rs. Compile intended exports and reject private imports; no duplicated algorithms or types.

**Dependency routing:**

| FC-323 | `src/financial_math/solvers/mod.rs` | 5 | 16 | FC-322 |  | Compile checks resolve each child once and reject private imports |

**Completion evidence:** source and consumer inventory, compiled Rust interfaces, positive and negative regression results, edition and fixture digests, reviewer admission. Pending.

## FC-324 — `src/financial_math/time_value/discounting.rs`

- **Responsibility:** Compute discount and accumulation factors
- **Inputs:** Rate convention, exact time fraction, precision context
- **Outputs:** Exact rational or certified factor
- **Invariant:** Positive admissible factor; no float fallback
- **Failure:** Invalid rate domain or exhausted precision
- **Semantic prerequisite:** rates/conventions.rs; Common transcendental algorithms
- **Acceptance:** Zero rate yields factor one

**Inherited interface:**

```rust
pub fn discount_factor(rate: &QualifiedRate, interval: &DateInterval, precision: &PrecisionContext, budget: &mut WorkBudget) -> Result<Bounded<Decimal>, FinancialMathError>;
```
Explicit convention and valid domain; zero interval gives one.
Acceptance: exercise stated invariant and its negative case, deterministic replay of identical inputs, explicit budget exhaustion.

**Implementation change:** Explicit convention and valid domain; zero interval gives one. Bind supplied precision, units, model assumptions and immutable edition where applicable; reject invalid domains and missing evidence; return qualified uncertainty or explicit nonconvergence. Add regression for the canonical counterexample and verify no partial result on failure.

**Dependency routing:**

| FC-324 | `src/financial_math/time_value/discounting.rs` | 2 | 13 | FC-314 | FC-023 | Zero rate yields factor one |

**Completion evidence:** source and consumer inventory, compiled Rust interfaces, positive and negative regression results, edition and fixture digests, reviewer admission. Pending.

## FC-325 — `src/financial_math/time_value/mod.rs`

- **Responsibility:** Declare and curate financial_math/time_value module
- **Inputs:** Qualified child declarations: src/financial_math/time_value/discounting.rs
- **Outputs:** Reviewed module namespace
- **Invariant:** No independent algorithms or blanket exports
- **Failure:** Missing or duplicate child declaration
- **Semantic prerequisite:** src/financial_math/time_value/discounting.rs
- **Acceptance:** Compile checks resolve each child once and reject private imports

**Inherited interface:**

Assembly only: discounting.rs. Verify visibility and no duplicate implementations.

**Implementation change:** Declare qualified direct children src/financial_math/time_value/discounting.rs. Compile intended exports and reject private imports; no duplicated algorithms or types.

**Dependency routing:**

| FC-325 | `src/financial_math/time_value/mod.rs` | 3 | 14 | FC-324 |  | Compile checks resolve each child once and reject private imports |

**Completion evidence:** source and consumer inventory, compiled Rust interfaces, positive and negative regression results, edition and fixture digests, reviewer admission. Pending.

## FC-326 — `src/statistics/aggregation/mod.rs`

- **Responsibility:** Declare and curate statistics/aggregation module
- **Inputs:** Qualified child declarations: src/statistics/aggregation/scenarios.rs
- **Outputs:** Reviewed module namespace
- **Invariant:** No independent algorithms or blanket exports
- **Failure:** Missing or duplicate child declaration
- **Semantic prerequisite:** src/statistics/aggregation/scenarios.rs
- **Acceptance:** Compile checks resolve each child once and reject private imports

**Inherited interface:**

Assembly only: scenarios.rs. Verify visibility and no duplicate implementations.

**Implementation change:** Declare qualified direct children src/statistics/aggregation/scenarios.rs. Compile intended exports and reject private imports; no duplicated algorithms or types.

**Dependency routing:**

| FC-326 | `src/statistics/aggregation/mod.rs` | 3 | 9 | FC-327 |  | Compile checks resolve each child once and reject private imports |

**Completion evidence:** source and consumer inventory, compiled Rust interfaces, positive and negative regression results, edition and fixture digests, reviewer admission. Pending.

## FC-327 — `src/statistics/aggregation/scenarios.rs`

- **Responsibility:** Aggregate weighted scenario outcomes
- **Inputs:** Outcomes, weights, units, scenario IDs
- **Outputs:** Expectation and provenance
- **Invariant:** No incompatible units or silent normalization
- **Failure:** Invalid weights or missing outcome
- **Semantic prerequisite:** probability/weights.rs; Common accumulation
- **Acceptance:** Equal weights on 2 and 4 yield 3

**Inherited interface:**

```rust
pub fn aggregate_scenarios(scenarios: &[WeightedScenario], precision: &PrecisionContext, budget: &mut WorkBudget) -> Result<Bounded<Decimal>, StatisticsError>;
```
Validate weights; no implicit normalisation.
Acceptance: exercise stated invariant and its negative case, deterministic replay of identical inputs, explicit budget exhaustion.

**Implementation change:** Validate weights; no implicit normalisation. Bind supplied precision, units, model assumptions and immutable edition where applicable; reject invalid domains and missing evidence; return qualified uncertainty or explicit nonconvergence. Add regression for the canonical counterexample and verify no partial result on failure.

**Dependency routing:**

| FC-327 | `src/statistics/aggregation/scenarios.rs` | 2 | 8 | FC-339 | FC-111 | Equal weights on 2 and 4 yield 3 |

**Completion evidence:** source and consumer inventory, compiled Rust interfaces, positive and negative regression results, edition and fixture digests, reviewer admission. Pending.

## FC-328 — `src/statistics/descriptive/mod.rs`

- **Responsibility:** Declare and curate statistics/descriptive module
- **Inputs:** Qualified child declarations: src/statistics/descriptive/moments.rs
- **Outputs:** Reviewed module namespace
- **Invariant:** No independent algorithms or blanket exports
- **Failure:** Missing or duplicate child declaration
- **Semantic prerequisite:** src/statistics/descriptive/moments.rs
- **Acceptance:** Compile checks resolve each child once and reject private imports

**Inherited interface:**

Assembly only: moments.rs. Verify visibility and no duplicate implementations.

**Implementation change:** Declare qualified direct children src/statistics/descriptive/moments.rs. Compile intended exports and reject private imports; no duplicated algorithms or types.

**Dependency routing:**

| FC-328 | `src/statistics/descriptive/mod.rs` | 2 | 9 | FC-329 |  | Compile checks resolve each child once and reject private imports |

**Completion evidence:** source and consumer inventory, compiled Rust interfaces, positive and negative regression results, edition and fixture digests, reviewer admission. Pending.

## FC-329 — `src/statistics/descriptive/moments.rs`

- **Responsibility:** Compute descriptive moments
- **Inputs:** Observations, weights, population or sample convention
- **Outputs:** Mean and variance with exactness evidence
- **Invariant:** Sample and population denominators distinct
- **Failure:** Empty sample or undefined degrees of freedom
- **Semantic prerequisite:** Common rational and accumulation
- **Acceptance:** Population variance of 1 and 3 equals 1

**Inherited interface:**

```rust
pub fn moments(sample: &[Decimal], policy: &MomentPolicy, precision: &PrecisionContext, budget: &mut WorkBudget) -> Result<MomentEstimate, StatisticsError>;
```
Distinguish population and sample; reject insufficient observations.
Acceptance: exercise stated invariant and its negative case, deterministic replay of identical inputs, explicit budget exhaustion.

**Implementation change:** Distinguish population and sample; reject insufficient observations. Bind supplied precision, units, model assumptions and immutable edition where applicable; reject invalid domains and missing evidence; return qualified uncertainty or explicit nonconvergence. Add regression for the canonical counterexample and verify no partial result on failure.

**Dependency routing:**

| FC-329 | `src/statistics/descriptive/moments.rs` | 1 | 8 |  | FC-008, FC-111 | Population variance of 1 and 3 equals 1 |

**Completion evidence:** source and consumer inventory, compiled Rust interfaces, positive and negative regression results, edition and fixture digests, reviewer admission. Pending.

## FC-330 — `src/statistics/distributions/continuous.rs`

- **Responsibility:** Evaluate continuous distribution functions
- **Inputs:** Distribution edition, parameters, argument, precision
- **Outputs:** Bounded density or probability
- **Invariant:** CDF monotone within certified bounds
- **Failure:** Invalid parameters or insufficient precision
- **Semantic prerequisite:** Common approximation; probability/weights.rs
- **Acceptance:** CDF bounds remain within zero and one

**Inherited interface:**

```rust
pub fn survival_probability(distribution: &ContinuousDistribution, value: &Decimal, precision: &PrecisionContext, budget: &mut WorkBudget) -> Result<Bounded<Probability>, StatisticsError>;
```
Direct stable tail evaluation; validate parameters and bounds.
Acceptance: exercise stated invariant and its negative case, deterministic replay of identical inputs, explicit budget exhaustion.

**Implementation change:** Direct stable tail evaluation; validate parameters and bounds. Bind supplied precision, units, model assumptions and immutable edition where applicable; reject invalid domains and missing evidence; return qualified uncertainty or explicit nonconvergence. Add regression for the canonical counterexample and verify no partial result on failure.

**Dependency routing:**

| FC-330 | `src/statistics/distributions/continuous.rs` | 2 | 8 | FC-339 | FC-128 | CDF bounds remain within zero and one |

**Completion evidence:** source and consumer inventory, compiled Rust interfaces, positive and negative regression results, edition and fixture digests, reviewer admission. Pending.

## FC-331 — `src/statistics/distributions/discrete.rs`

- **Responsibility:** Evaluate discrete probability masses
- **Inputs:** Support, parameters, outcome
- **Outputs:** Exact or bounded mass
- **Invariant:** Mass nonnegative and normalized
- **Failure:** Invalid support or parameters
- **Semantic prerequisite:** probability/weights.rs; Common rational
- **Acceptance:** Fair two-outcome mass is 1/2 each

**Inherited interface:**

```rust
pub fn discrete_probability(distribution: &DiscreteDistribution, outcome: &Integer, precision: &PrecisionContext, budget: &mut WorkBudget) -> Result<Bounded<Probability>, StatisticsError>;
```
Validate support and probability mass.
Acceptance: exercise stated invariant and its negative case, deterministic replay of identical inputs, explicit budget exhaustion.

**Implementation change:** Validate support and probability mass. Bind supplied precision, units, model assumptions and immutable edition where applicable; reject invalid domains and missing evidence; return qualified uncertainty or explicit nonconvergence. Add regression for the canonical counterexample and verify no partial result on failure.

**Dependency routing:**

| FC-331 | `src/statistics/distributions/discrete.rs` | 2 | 4 | FC-339 | FC-008 | Fair two-outcome mass is 1/2 each |

**Completion evidence:** source and consumer inventory, compiled Rust interfaces, positive and negative regression results, edition and fixture digests, reviewer admission. Pending.

## FC-332 — `src/statistics/distributions/mod.rs`

- **Responsibility:** Declare and curate statistics/distributions module
- **Inputs:** Qualified child declarations: src/statistics/distributions/continuous.rs, src/statistics/distributions/discrete.rs
- **Outputs:** Reviewed module namespace
- **Invariant:** No independent algorithms or blanket exports
- **Failure:** Missing or duplicate child declaration
- **Semantic prerequisite:** src/statistics/distributions/continuous.rs; src/statistics/distributions/discrete.rs
- **Acceptance:** Compile checks resolve each child once and reject private imports

**Inherited interface:**

Assembly only: continuous.rs, discrete.rs. Verify visibility and no duplicate implementations.

**Implementation change:** Declare qualified direct children src/statistics/distributions/continuous.rs, src/statistics/distributions/discrete.rs. Compile intended exports and reject private imports; no duplicated algorithms or types.

**Dependency routing:**

| FC-332 | `src/statistics/distributions/mod.rs` | 3 | 9 | FC-330, FC-331 |  | Compile checks resolve each child once and reject private imports |

**Completion evidence:** source and consumer inventory, compiled Rust interfaces, positive and negative regression results, edition and fixture digests, reviewer admission. Pending.

## FC-333 — `src/statistics/estimation/mod.rs`

- **Responsibility:** Declare and curate statistics/estimation module
- **Inputs:** Qualified child declarations: src/statistics/estimation/regression.rs
- **Outputs:** Reviewed module namespace
- **Invariant:** No independent algorithms or blanket exports
- **Failure:** Missing or duplicate child declaration
- **Semantic prerequisite:** src/statistics/estimation/regression.rs
- **Acceptance:** Compile checks resolve each child once and reject private imports

**Inherited interface:**

Assembly only: regression.rs. Verify visibility and no duplicate implementations.

**Implementation change:** Declare qualified direct children src/statistics/estimation/regression.rs. Compile intended exports and reject private imports; no duplicated algorithms or types.

**Dependency routing:**

| FC-333 | `src/statistics/estimation/mod.rs` | 3 | 10 | FC-334 |  | Compile checks resolve each child once and reject private imports |

**Completion evidence:** source and consumer inventory, compiled Rust interfaces, positive and negative regression results, edition and fixture digests, reviewer admission. Pending.

## FC-334 — `src/statistics/estimation/regression.rs`

- **Responsibility:** Fit qualified regression model
- **Inputs:** Design matrix, response, weights, method
- **Outputs:** Coefficients and diagnostics
- **Invariant:** No silent rank deficiency
- **Failure:** Singular design or convergence failure
- **Semantic prerequisite:** Common solvers; descriptive/moments.rs
- **Acceptance:** Constant predictor with intercept reports rank deficiency

**Inherited interface:**

```rust
pub fn regress(design: &DesignMatrix, response: &[Decimal], policy: &RegressionPolicy, budget: &mut WorkBudget) -> Result<RegressionResult, StatisticsError>;
```
Delegate linear algebra; report rank deficiency and diagnostics.
Acceptance: exercise stated invariant and its negative case, deterministic replay of identical inputs, explicit budget exhaustion.

**Implementation change:** Delegate linear algebra; report rank deficiency and diagnostics. Bind supplied precision, units, model assumptions and immutable edition where applicable; reject invalid domains and missing evidence; return qualified uncertainty or explicit nonconvergence. Add regression for the canonical counterexample and verify no partial result on failure.

**Dependency routing:**

| FC-334 | `src/statistics/estimation/regression.rs` | 2 | 9 | FC-329 | FC-022 | Constant predictor with intercept reports rank deficiency |

**Completion evidence:** source and consumer inventory, compiled Rust interfaces, positive and negative regression results, edition and fixture digests, reviewer admission. Pending.

## FC-335 — `src/statistics/forecasting/mod.rs`

- **Responsibility:** Declare and curate statistics/forecasting module
- **Inputs:** Qualified child declarations: src/statistics/forecasting/time_series.rs
- **Outputs:** Reviewed module namespace
- **Invariant:** No independent algorithms or blanket exports
- **Failure:** Missing or duplicate child declaration
- **Semantic prerequisite:** src/statistics/forecasting/time_series.rs
- **Acceptance:** Compile checks resolve each child once and reject private imports

**Inherited interface:**

Assembly only: time_series.rs. Verify visibility and no duplicate implementations.

**Implementation change:** Declare qualified direct children src/statistics/forecasting/time_series.rs. Compile intended exports and reject private imports; no duplicated algorithms or types.

**Dependency routing:**

| FC-335 | `src/statistics/forecasting/mod.rs` | 4 | 13 | FC-336 |  | Compile checks resolve each child once and reject private imports |

**Completion evidence:** source and consumer inventory, compiled Rust interfaces, positive and negative regression results, edition and fixture digests, reviewer admission. Pending.

## FC-336 — `src/statistics/forecasting/time_series.rs`

- **Responsibility:** Evaluate versioned time-series model
- **Inputs:** Ordered observations, model edition, horizon
- **Outputs:** Forecast and uncertainty evidence
- **Invariant:** No future observation leakage
- **Failure:** Missing time policy or invalid model
- **Semantic prerequisite:** estimation/regression.rs; uncertainty/intervals.rs; Calendar
- **Acceptance:** Training cutoff excludes later observations

**Inherited interface:**

```rust
pub fn forecast(series: &QualifiedSeries, model: &ForecastModel, horizon: &ForecastHorizon, budget: &mut WorkBudget) -> Result<ForecastResult, StatisticsError>;
```
Reject incompatible time grid; preserve uncertainty and model edition.
Acceptance: exercise stated invariant and its negative case, deterministic replay of identical inputs, explicit budget exhaustion.

**Implementation change:** Reject incompatible time grid; preserve uncertainty and model edition. Bind supplied precision, units, model assumptions and immutable edition where applicable; reject invalid domains and missing evidence; return qualified uncertainty or explicit nonconvergence. Add regression for the canonical counterexample and verify no partial result on failure.

**Dependency routing:**

| FC-336 | `src/statistics/forecasting/time_series.rs` | 3 | 12 | FC-334, FC-344 | FC-190 | Training cutoff excludes later observations |

**Completion evidence:** source and consumer inventory, compiled Rust interfaces, positive and negative regression results, edition and fixture digests, reviewer admission. Pending.

## FC-337 — `src/statistics/mod.rs`

- **Responsibility:** Declare and curate statistics module
- **Inputs:** Qualified child declarations: src/statistics/aggregation/mod.rs, src/statistics/descriptive/mod.rs, src/statistics/distributions/mod.rs, src/statistics/estimation/mod.rs, src/statistics/forecasting/mod.rs, src/statistics/probability/mod.rs, src/statistics/ranking/mod.rs, src/statistics/sampling/mod.rs, src/statistics/uncertainty/mod.rs
- **Outputs:** Reviewed module namespace
- **Invariant:** No independent algorithms or blanket exports
- **Failure:** Missing or duplicate child declaration
- **Semantic prerequisite:** src/statistics/aggregation/mod.rs; src/statistics/descriptive/mod.rs; src/statistics/distributions/mod.rs; src/statistics/estimation/mod.rs; src/statistics/forecasting/mod.rs; src/statistics/probability/mod.rs; src/statistics/ranking/mod.rs; src/statistics/sampling/mod.rs; src/statistics/uncertainty/mod.rs
- **Acceptance:** Compile checks resolve each child once and reject private imports

**Inherited interface:**

Assembly only: aggregation, descriptive, distributions, estimation, forecasting, probability, ranking, sampling, uncertainty. Verify visibility and no duplicate implementations.

**Implementation change:** Declare qualified direct children src/statistics/aggregation/mod.rs, src/statistics/descriptive/mod.rs, src/statistics/distributions/mod.rs, src/statistics/estimation/mod.rs, src/statistics/forecasting/mod.rs, src/statistics/probability/mod.rs, src/statistics/ranking/mod.rs, src/statistics/sampling/mod.rs, src/statistics/uncertainty/mod.rs. Compile intended exports and reject private imports; no duplicated algorithms or types.

**Dependency routing:**

| FC-337 | `src/statistics/mod.rs` | 5 | 14 | FC-326, FC-328, FC-332, FC-333, FC-335, FC-338, FC-340, FC-342, FC-345 |  | Compile checks resolve each child once and reject private imports |

**Completion evidence:** source and consumer inventory, compiled Rust interfaces, positive and negative regression results, edition and fixture digests, reviewer admission. Pending.

## FC-338 — `src/statistics/probability/mod.rs`

- **Responsibility:** Declare and curate statistics/probability module
- **Inputs:** Qualified child declarations: src/statistics/probability/weights.rs
- **Outputs:** Reviewed module namespace
- **Invariant:** No independent algorithms or blanket exports
- **Failure:** Missing or duplicate child declaration
- **Semantic prerequisite:** src/statistics/probability/weights.rs
- **Acceptance:** Compile checks resolve each child once and reject private imports

**Inherited interface:**

Assembly only: weights.rs. Verify visibility and no duplicate implementations.

**Implementation change:** Declare qualified direct children src/statistics/probability/weights.rs. Compile intended exports and reject private imports; no duplicated algorithms or types.

**Dependency routing:**

| FC-338 | `src/statistics/probability/mod.rs` | 2 | 4 | FC-339 |  | Compile checks resolve each child once and reject private imports |

**Completion evidence:** source and consumer inventory, compiled Rust interfaces, positive and negative regression results, edition and fixture digests, reviewer admission. Pending.

## FC-339 — `src/statistics/probability/weights.rs`

- **Responsibility:** Validate probability weights
- **Inputs:** Exact or bounded weights, normalization policy
- **Outputs:** Qualified distribution weights
- **Invariant:** Nonnegative and total one unless explicit normalization
- **Failure:** Negative or zero total
- **Semantic prerequisite:** Common rational arithmetic
- **Acceptance:** Weights 1/3 and 2/3 sum exactly to one

**Inherited interface:**

```rust
pub fn validate_weights(weights: &[Rational], policy: &WeightPolicy, budget: &mut WorkBudget) -> Result<ProbabilityWeights, StatisticsError>;
```
Reject negative weights and zero total; explicit normalisation only.
Acceptance: exercise stated invariant and its negative case, deterministic replay of identical inputs, explicit budget exhaustion.

**Implementation change:** Reject negative weights and zero total; explicit normalisation only. Bind supplied precision, units, model assumptions and immutable edition where applicable; reject invalid domains and missing evidence; return qualified uncertainty or explicit nonconvergence. Add regression for the canonical counterexample and verify no partial result on failure.

**Dependency routing:**

| FC-339 | `src/statistics/probability/weights.rs` | 1 | 3 |  | FC-008 | Weights 1/3 and 2/3 sum exactly to one |

**Completion evidence:** source and consumer inventory, compiled Rust interfaces, positive and negative regression results, edition and fixture digests, reviewer admission. Pending.

## FC-340 — `src/statistics/ranking/mod.rs`

- **Responsibility:** Declare and curate statistics/ranking module
- **Inputs:** Qualified child declarations: src/statistics/ranking/quantiles.rs
- **Outputs:** Reviewed module namespace
- **Invariant:** No independent algorithms or blanket exports
- **Failure:** Missing or duplicate child declaration
- **Semantic prerequisite:** src/statistics/ranking/quantiles.rs
- **Acceptance:** Compile checks resolve each child once and reject private imports

**Inherited interface:**

Assembly only: quantiles.rs. Verify visibility and no duplicate implementations.

**Implementation change:** Declare qualified direct children src/statistics/ranking/quantiles.rs. Compile intended exports and reject private imports; no duplicated algorithms or types.

**Dependency routing:**

| FC-340 | `src/statistics/ranking/mod.rs` | 2 | 5 | FC-341 |  | Compile checks resolve each child once and reject private imports |

**Completion evidence:** source and consumer inventory, compiled Rust interfaces, positive and negative regression results, edition and fixture digests, reviewer admission. Pending.

## FC-341 — `src/statistics/ranking/quantiles.rs`

- **Responsibility:** Compute convention-specific quantiles
- **Inputs:** Ordered sample, probability, interpolation edition
- **Outputs:** Quantile with convention evidence
- **Invariant:** No hidden interpolation choice
- **Failure:** Empty sample or invalid probability
- **Semantic prerequisite:** Common comparison and interpolation
- **Acceptance:** Median of 1 and 3 under midpoint convention is 2

**Inherited interface:**

```rust
pub fn quantile(sample: &[Decimal], probability: &Probability, convention: &QuantileConvention, budget: &mut WorkBudget) -> Result<Bounded<Decimal>, StatisticsError>;
```
Explicit interpolation convention and empty sample failure.
Acceptance: exercise stated invariant and its negative case, deterministic replay of identical inputs, explicit budget exhaustion.

**Implementation change:** Explicit interpolation convention and empty sample failure. Bind supplied precision, units, model assumptions and immutable edition where applicable; reject invalid domains and missing evidence; return qualified uncertainty or explicit nonconvergence. Add regression for the canonical counterexample and verify no partial result on failure.

**Dependency routing:**

| FC-341 | `src/statistics/ranking/quantiles.rs` | 1 | 4 |  | FC-021 | Median of 1 and 3 under midpoint convention is 2 |

**Completion evidence:** source and consumer inventory, compiled Rust interfaces, positive and negative regression results, edition and fixture digests, reviewer admission. Pending.

## FC-342 — `src/statistics/sampling/mod.rs`

- **Responsibility:** Declare and curate statistics/sampling module
- **Inputs:** Qualified child declarations: src/statistics/sampling/reproducibility.rs
- **Outputs:** Reviewed module namespace
- **Invariant:** No independent algorithms or blanket exports
- **Failure:** Missing or duplicate child declaration
- **Semantic prerequisite:** src/statistics/sampling/reproducibility.rs
- **Acceptance:** Compile checks resolve each child once and reject private imports

**Inherited interface:**

Assembly only: reproducibility.rs. Verify visibility and no duplicate implementations.

**Implementation change:** Declare qualified direct children src/statistics/sampling/reproducibility.rs. Compile intended exports and reject private imports; no duplicated algorithms or types.

**Dependency routing:**

| FC-342 | `src/statistics/sampling/mod.rs` | 2 | 5 | FC-343 |  | Compile checks resolve each child once and reject private imports |

**Completion evidence:** source and consumer inventory, compiled Rust interfaces, positive and negative regression results, edition and fixture digests, reviewer admission. Pending.

## FC-343 — `src/statistics/sampling/reproducibility.rs`

- **Responsibility:** Specify reproducible sampling stream
- **Inputs:** Algorithm edition, seed, stream ID, draw index
- **Outputs:** Deterministic sample evidence
- **Invariant:** No use as security randomness
- **Failure:** Unsupported edition or exhausted stream
- **Semantic prerequisite:** Common integers; distributions
- **Acceptance:** Same seed and stream reproduce draws independent of partition

**Inherited interface:**

```rust
pub fn sample_reproducibly(distribution: &Distribution, plan: &SamplingPlan, source: &mut impl RandomSource, budget: &mut WorkBudget) -> Result<SampleResult, StatisticsError>;
```
Bind algorithm edition and seed provenance; no ambient randomness.
Acceptance: exercise stated invariant and its negative case, deterministic replay of identical inputs, explicit budget exhaustion.

**Implementation change:** Bind algorithm edition and seed provenance; no ambient randomness. Bind supplied precision, units, model assumptions and immutable edition where applicable; reject invalid domains and missing evidence; return qualified uncertainty or explicit nonconvergence. Add regression for the canonical counterexample and verify no partial result on failure.

**Dependency routing:**

| FC-343 | `src/statistics/sampling/reproducibility.rs` | 1 | 4 |  | FC-131 | Same seed and stream reproduce draws independent of partition |

**Completion evidence:** source and consumer inventory, compiled Rust interfaces, positive and negative regression results, edition and fixture digests, reviewer admission. Pending.

## FC-344 — `src/statistics/uncertainty/intervals.rs`

- **Responsibility:** Construct qualified uncertainty intervals
- **Inputs:** Estimate, method, coverage, assumptions
- **Outputs:** Interval and interpretation
- **Invariant:** Confidence not prediction or numerical error
- **Failure:** Invalid coverage or missing assumptions
- **Semantic prerequisite:** distributions; Common approximation
- **Acceptance:** Coverage outside zero to one rejected

**Inherited interface:**

```rust
pub fn confidence_interval(estimate: &Estimate, method: &IntervalMethod, level: &Probability, budget: &mut WorkBudget) -> Result<ConfidenceInterval, StatisticsError>;
```
Distinguish confidence from prediction; reject unsupported assumptions.
Acceptance: exercise stated invariant and its negative case, deterministic replay of identical inputs, explicit budget exhaustion.

**Implementation change:** Distinguish confidence from prediction; reject unsupported assumptions. Bind supplied precision, units, model assumptions and immutable edition where applicable; reject invalid domains and missing evidence; return qualified uncertainty or explicit nonconvergence. Add regression for the canonical counterexample and verify no partial result on failure.

**Dependency routing:**

| FC-344 | `src/statistics/uncertainty/intervals.rs` | 1 | 8 |  | FC-128 | Coverage outside zero to one rejected |

**Completion evidence:** source and consumer inventory, compiled Rust interfaces, positive and negative regression results, edition and fixture digests, reviewer admission. Pending.

## FC-345 — `src/statistics/uncertainty/mod.rs`

- **Responsibility:** Declare and curate statistics/uncertainty module
- **Inputs:** Qualified child declarations: src/statistics/uncertainty/intervals.rs
- **Outputs:** Reviewed module namespace
- **Invariant:** No independent algorithms or blanket exports
- **Failure:** Missing or duplicate child declaration
- **Semantic prerequisite:** src/statistics/uncertainty/intervals.rs
- **Acceptance:** Compile checks resolve each child once and reject private imports

**Inherited interface:**

Assembly only: intervals.rs. Verify visibility and no duplicate implementations.

**Implementation change:** Declare qualified direct children src/statistics/uncertainty/intervals.rs. Compile intended exports and reject private imports; no duplicated algorithms or types.

**Dependency routing:**

| FC-345 | `src/statistics/uncertainty/mod.rs` | 2 | 9 | FC-344 |  | Compile checks resolve each child once and reject private imports |

**Completion evidence:** source and consumer inventory, compiled Rust interfaces, positive and negative regression results, edition and fixture digests, reviewer admission. Pending.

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
