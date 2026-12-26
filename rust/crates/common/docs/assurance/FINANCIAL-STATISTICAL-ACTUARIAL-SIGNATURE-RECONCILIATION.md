# Batch 130 — Financial mathematics, statistics and actuarial signatures
Evidence: complete normal.rs retrieved in preceding turn at pinned commit a8b5ac33941a5a008718c45c6771f0d78de503d3, blob 659c69aa78b9b26481d995fbf38203db360ca914. Ordinary summation, tail cancellation, fixed thresholds, unchecked Black-Scholes inputs and unrelated payload helper. Historical specialist evidence B106–107.
Proposed signatures only. Borrow immutable inputs; owned results; budget failures propagate through typed errors. Generic numerical algorithms remain in numeric; Statistics owns distributions; Valuation owns Black-Scholes measurement; Actuarial owns life-contingent semantics. No I/O or posting. Type names and provider edges require qualification.
### FC-309 — `src/financial_math/cash_flows/mod.rs`
Assembly only: present_value.rs. Verify visibility and no duplicate implementations.

### FC-310 — `src/financial_math/cash_flows/present_value.rs`
```rust
pub fn present_value(flows: &[DatedCashFlow], curve: &DiscountCurve, context: &FinancialMathContext, budget: &mut WorkBudget) -> Result<Bounded<Money>, FinancialMathError>;
```
Reject mixed currencies and missing discount factors; retain enclosure.
Acceptance: exercise stated invariant and its negative case, deterministic replay of identical inputs, explicit budget exhaustion.

### FC-311 — `src/financial_math/curves/interpolation.rs`
```rust
pub fn interpolate_discount(curve: &DiscountCurve, date: &CivilDate, policy: &InterpolationPolicy, budget: &mut WorkBudget) -> Result<Bounded<Decimal>, FinancialMathError>;
```
Delegate interpolation to numeric foundation; prohibit implicit extrapolation.
Acceptance: exercise stated invariant and its negative case, deterministic replay of identical inputs, explicit budget exhaustion.

### FC-312 — `src/financial_math/curves/mod.rs`
Assembly only: interpolation.rs. Verify visibility and no duplicate implementations.

### FC-313 — `src/financial_math/mod.rs`
Assembly only: cash_flows, curves, rates, results, schedules, sensitivity, solvers, time_value. Verify visibility and no duplicate implementations.

### FC-314 — `src/financial_math/rates/conventions.rs`
```rust
pub fn convert_rate(rate: &QualifiedRate, target: &RateConvention, precision: &PrecisionContext, budget: &mut WorkBudget) -> Result<Bounded<Decimal>, FinancialMathError>;
```
Validate compounding and day count; reject undefined bases.
Acceptance: exercise stated invariant and its negative case, deterministic replay of identical inputs, explicit budget exhaustion.

### FC-315 — `src/financial_math/rates/mod.rs`
Assembly only: conventions.rs. Verify visibility and no duplicate implementations.

### FC-316 — `src/financial_math/results/mod.rs`
Assembly only: quantisation.rs. Verify visibility and no duplicate implementations.

### FC-317 — `src/financial_math/results/quantisation.rs`
```rust
pub fn quantise_result(value: &Bounded<Money>, policy: &QuantizationPolicy, budget: &mut WorkBudget) -> Result<Quantized<Money>, FinancialMathError>;
```
Reject enclosure crossing rounding boundary; retain residual evidence.
Acceptance: exercise stated invariant and its negative case, deterministic replay of identical inputs, explicit budget exhaustion.

### FC-318 — `src/financial_math/schedules/amortisation.rs`
```rust
pub fn amortise(terms: &LoanTerms, calendar: &CalendarEdition, context: &FinancialMathContext, budget: &mut WorkBudget) -> Result<AmortisationSchedule, FinancialMathError>;
```
Conserve principal; explicit final residual and dates.
Acceptance: exercise stated invariant and its negative case, deterministic replay of identical inputs, explicit budget exhaustion.

### FC-319 — `src/financial_math/schedules/mod.rs`
Assembly only: amortisation.rs. Verify visibility and no duplicate implementations.

### FC-320 — `src/financial_math/sensitivity/derivatives.rs`
```rust
pub fn sensitivity(model: &FinancialModel, point: &ParameterPoint, precision: &PrecisionContext, budget: &mut WorkBudget) -> Result<SensitivityResult, FinancialMathError>;
```
Delegate generic differentiation; distinguish nondifferentiability.
Acceptance: exercise stated invariant and its negative case, deterministic replay of identical inputs, explicit budget exhaustion.

### FC-321 — `src/financial_math/sensitivity/mod.rs`
Assembly only: derivatives.rs. Verify visibility and no duplicate implementations.

### FC-322 — `src/financial_math/solvers/irr.rs`
```rust
pub fn internal_rates_of_return(flows: &[DatedCashFlow], policy: &RootSelectionPolicy, budget: &mut WorkBudget) -> Result<RootSet, FinancialMathError>;
```
Report multiple roots and unresolved intervals; no false completeness.
Acceptance: exercise stated invariant and its negative case, deterministic replay of identical inputs, explicit budget exhaustion.

### FC-323 — `src/financial_math/solvers/mod.rs`
Assembly only: irr.rs. Verify visibility and no duplicate implementations.

### FC-324 — `src/financial_math/time_value/discounting.rs`
```rust
pub fn discount_factor(rate: &QualifiedRate, interval: &DateInterval, precision: &PrecisionContext, budget: &mut WorkBudget) -> Result<Bounded<Decimal>, FinancialMathError>;
```
Explicit convention and valid domain; zero interval gives one.
Acceptance: exercise stated invariant and its negative case, deterministic replay of identical inputs, explicit budget exhaustion.

### FC-325 — `src/financial_math/time_value/mod.rs`
Assembly only: discounting.rs. Verify visibility and no duplicate implementations.

### FC-326 — `src/statistics/aggregation/mod.rs`
Assembly only: scenarios.rs. Verify visibility and no duplicate implementations.

### FC-327 — `src/statistics/aggregation/scenarios.rs`
```rust
pub fn aggregate_scenarios(scenarios: &[WeightedScenario], precision: &PrecisionContext, budget: &mut WorkBudget) -> Result<Bounded<Decimal>, StatisticsError>;
```
Validate weights; no implicit normalisation.
Acceptance: exercise stated invariant and its negative case, deterministic replay of identical inputs, explicit budget exhaustion.

### FC-328 — `src/statistics/descriptive/mod.rs`
Assembly only: moments.rs. Verify visibility and no duplicate implementations.

### FC-329 — `src/statistics/descriptive/moments.rs`
```rust
pub fn moments(sample: &[Decimal], policy: &MomentPolicy, precision: &PrecisionContext, budget: &mut WorkBudget) -> Result<MomentEstimate, StatisticsError>;
```
Distinguish population and sample; reject insufficient observations.
Acceptance: exercise stated invariant and its negative case, deterministic replay of identical inputs, explicit budget exhaustion.

### FC-330 — `src/statistics/distributions/continuous.rs`
```rust
pub fn survival_probability(distribution: &ContinuousDistribution, value: &Decimal, precision: &PrecisionContext, budget: &mut WorkBudget) -> Result<Bounded<Probability>, StatisticsError>;
```
Direct stable tail evaluation; validate parameters and bounds.
Acceptance: exercise stated invariant and its negative case, deterministic replay of identical inputs, explicit budget exhaustion.

### FC-331 — `src/statistics/distributions/discrete.rs`
```rust
pub fn discrete_probability(distribution: &DiscreteDistribution, outcome: &Integer, precision: &PrecisionContext, budget: &mut WorkBudget) -> Result<Bounded<Probability>, StatisticsError>;
```
Validate support and probability mass.
Acceptance: exercise stated invariant and its negative case, deterministic replay of identical inputs, explicit budget exhaustion.

### FC-332 — `src/statistics/distributions/mod.rs`
Assembly only: continuous.rs, discrete.rs. Verify visibility and no duplicate implementations.

### FC-333 — `src/statistics/estimation/mod.rs`
Assembly only: regression.rs. Verify visibility and no duplicate implementations.

### FC-334 — `src/statistics/estimation/regression.rs`
```rust
pub fn regress(design: &DesignMatrix, response: &[Decimal], policy: &RegressionPolicy, budget: &mut WorkBudget) -> Result<RegressionResult, StatisticsError>;
```
Delegate linear algebra; report rank deficiency and diagnostics.
Acceptance: exercise stated invariant and its negative case, deterministic replay of identical inputs, explicit budget exhaustion.

### FC-335 — `src/statistics/forecasting/mod.rs`
Assembly only: time_series.rs. Verify visibility and no duplicate implementations.

### FC-336 — `src/statistics/forecasting/time_series.rs`
```rust
pub fn forecast(series: &QualifiedSeries, model: &ForecastModel, horizon: &ForecastHorizon, budget: &mut WorkBudget) -> Result<ForecastResult, StatisticsError>;
```
Reject incompatible time grid; preserve uncertainty and model edition.
Acceptance: exercise stated invariant and its negative case, deterministic replay of identical inputs, explicit budget exhaustion.

### FC-337 — `src/statistics/mod.rs`
Assembly only: aggregation, descriptive, distributions, estimation, forecasting, probability, ranking, sampling, uncertainty. Verify visibility and no duplicate implementations.

### FC-338 — `src/statistics/probability/mod.rs`
Assembly only: weights.rs. Verify visibility and no duplicate implementations.

### FC-339 — `src/statistics/probability/weights.rs`
```rust
pub fn validate_weights(weights: &[Rational], policy: &WeightPolicy, budget: &mut WorkBudget) -> Result<ProbabilityWeights, StatisticsError>;
```
Reject negative weights and zero total; explicit normalisation only.
Acceptance: exercise stated invariant and its negative case, deterministic replay of identical inputs, explicit budget exhaustion.

### FC-340 — `src/statistics/ranking/mod.rs`
Assembly only: quantiles.rs. Verify visibility and no duplicate implementations.

### FC-341 — `src/statistics/ranking/quantiles.rs`
```rust
pub fn quantile(sample: &[Decimal], probability: &Probability, convention: &QuantileConvention, budget: &mut WorkBudget) -> Result<Bounded<Decimal>, StatisticsError>;
```
Explicit interpolation convention and empty sample failure.
Acceptance: exercise stated invariant and its negative case, deterministic replay of identical inputs, explicit budget exhaustion.

### FC-342 — `src/statistics/sampling/mod.rs`
Assembly only: reproducibility.rs. Verify visibility and no duplicate implementations.

### FC-343 — `src/statistics/sampling/reproducibility.rs`
```rust
pub fn sample_reproducibly(distribution: &Distribution, plan: &SamplingPlan, source: &mut impl RandomSource, budget: &mut WorkBudget) -> Result<SampleResult, StatisticsError>;
```
Bind algorithm edition and seed provenance; no ambient randomness.
Acceptance: exercise stated invariant and its negative case, deterministic replay of identical inputs, explicit budget exhaustion.

### FC-344 — `src/statistics/uncertainty/intervals.rs`
```rust
pub fn confidence_interval(estimate: &Estimate, method: &IntervalMethod, level: &Probability, budget: &mut WorkBudget) -> Result<ConfidenceInterval, StatisticsError>;
```
Distinguish confidence from prediction; reject unsupported assumptions.
Acceptance: exercise stated invariant and its negative case, deterministic replay of identical inputs, explicit budget exhaustion.

### FC-345 — `src/statistics/uncertainty/mod.rs`
Assembly only: intervals.rs. Verify visibility and no duplicate implementations.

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
