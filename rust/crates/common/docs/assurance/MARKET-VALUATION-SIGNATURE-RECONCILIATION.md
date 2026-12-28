# Batch 131 — Market Data and Valuation signatures
Fresh evidence: complete common/src/fx.rs at a8b5ac33941a5a008718c45c6771f0d78de503d3, blob dfbb3fe43bbfae3bdbb6e67eb42d1edc1b658b18. Rate::new accepts invalid rates; dated checks shape only; in_force has no recorded cutoff and equal-date ties depend on order; latest has no freshness check; gap hardcodes 5% and two decimals; balances subtracts its own computed residual. Preserve signed Money differences. Accounting owns translation policy.
Proposed signatures only; borrowed inputs, owned results, typed budget failures; no I/O or posting. Provider types and edges remain unqualified.
### FC-363 — `src/market_data/curves/mod.rs`
Assembly only: observations.rs. Verify visibility and no duplicate implementations.

### FC-364 — `src/market_data/curves/observations.rs`
```rust
pub fn curve_observations(snapshot: &MarketSnapshot, query: &CurveQuery, budget: &mut WorkBudget) -> Result<CurveObservations, MarketDataError>;
```
Reject mixed conventions and missing tenors; curve fitting belongs to Financial Mathematics.
Acceptance: positive and negative cases for stated invariant; deterministic replay and explicit budget exhaustion.

### FC-365 — `src/market_data/datasets/mod.rs`
Assembly only: portability.rs. Verify visibility and no duplicate implementations.

### FC-366 — `src/market_data/datasets/portability.rs`
```rust
pub fn export_dataset(snapshot: &MarketSnapshot, edition: &EncodingEdition, budget: &mut WorkBudget) -> Result<PortableDataset, MarketDataError>;
```
Preserve original evidence, provenance and digest; no network I/O.
Acceptance: positive and negative cases for stated invariant; deterministic replay and explicit budget exhaustion.

### FC-367 — `src/market_data/exchange_rates/authority.rs`
```rust
pub fn qualify_rate(quote: &FxQuote, policy: &RateAuthorityPolicy, budget: &mut WorkBudget) -> Result<QualifiedRate, MarketDataError>;
```
Positive rate, explicit direction and source authority; no posting policy.
Acceptance: positive and negative cases for stated invariant; deterministic replay and explicit budget exhaustion.

### FC-368 — `src/market_data/exchange_rates/mod.rs`
Assembly only: authority.rs. Verify visibility and no duplicate implementations.

### FC-369 — `src/market_data/mod.rs`
Assembly only: curves, datasets, exchange_rates, observations, quality, quotes, selection, series. Verify visibility and no duplicate implementations.

### FC-370 — `src/market_data/observations/identity.rs`
```rust
pub fn observation_identity(observation: &Observation, budget: &mut WorkBudget) -> Result<ObservationId, MarketDataError>;
```
Separate source identity, revision and content digest.
Acceptance: positive and negative cases for stated invariant; deterministic replay and explicit budget exhaustion.

### FC-371 — `src/market_data/observations/mod.rs`
Assembly only: identity.rs, time.rs. Verify visibility and no duplicate implementations.

### FC-372 — `src/market_data/observations/time.rs`
```rust
pub fn validate_times(times: &ObservationTimes, cutoff: &ReferenceCutoff, budget: &mut WorkBudget) -> Result<QualifiedTimes, MarketDataError>;
```
Validate effective and recorded times separately; no future knowledge.
Acceptance: positive and negative cases for stated invariant; deterministic replay and explicit budget exhaustion.

### FC-373 — `src/market_data/quality/eligibility.rs`
```rust
pub fn assess_eligibility(observation: &Observation, policy: &QualityPolicy, budget: &mut WorkBudget) -> Result<EligibilityEvidence, MarketDataError>;
```
Distinguish stale, missing, conflicting and rejected data.
Acceptance: positive and negative cases for stated invariant; deterministic replay and explicit budget exhaustion.

### FC-374 — `src/market_data/quality/mod.rs`
Assembly only: eligibility.rs. Verify visibility and no duplicate implementations.

### FC-375 — `src/market_data/quotes/mod.rs`
Assembly only: normalisation.rs. Verify visibility and no duplicate implementations.

### FC-376 — `src/market_data/quotes/normalisation.rs`
```rust
pub fn normalise_quote(quote: &RawQuote, convention: &QuoteConvention, budget: &mut WorkBudget) -> Result<NormalisedQuote, MarketDataError>;
```
Preserve original units, direction and exact conversion residual.
Acceptance: positive and negative cases for stated invariant; deterministic replay and explicit budget exhaustion.

### FC-377 — `src/market_data/selection/evidence.rs`
```rust
pub fn select_observation(snapshot: &MarketSnapshot, query: &ObservationQuery, policy: &SelectionPolicy, budget: &mut WorkBudget) -> Result<SelectionEvidence, MarketDataError>;
```
Deterministic tie handling; report ambiguity, no input-order winner.
Acceptance: positive and negative cases for stated invariant; deterministic replay and explicit budget exhaustion.

### FC-378 — `src/market_data/selection/mod.rs`
Assembly only: evidence.rs. Verify visibility and no duplicate implementations.

### FC-379 — `src/market_data/series/mod.rs`
Assembly only: revisions.rs. Verify visibility and no duplicate implementations.

### FC-380 — `src/market_data/series/revisions.rs`
```rust
pub fn validate_revisions(series: &ObservationSeries, budget: &mut WorkBudget) -> Result<QualifiedSeries, MarketDataError>;
```
Immutable lineage; reject cycles and conflicting duplicate revisions.
Acceptance: positive and negative cases for stated invariant; deterministic replay and explicit budget exhaustion.

### FC-381 — `src/valuation/approaches/cost.rs`
```rust
pub fn cost_approach(inputs: &CostInputs, context: &ValuationContext, budget: &mut WorkBudget) -> Result<MeasurementResult, ValuationError>;
```
Explicit replacement basis and obsolescence; no accounting posting.
Acceptance: positive and negative cases for stated invariant; deterministic replay and explicit budget exhaustion.

### FC-382 — `src/valuation/approaches/income.rs`
```rust
pub fn income_approach(inputs: &IncomeInputs, context: &ValuationContext, budget: &mut WorkBudget) -> Result<MeasurementResult, ValuationError>;
```
Delegate discounting; preserve assumptions and uncertainty.
Acceptance: positive and negative cases for stated invariant; deterministic replay and explicit budget exhaustion.

### FC-383 — `src/valuation/approaches/market.rs`
```rust
pub fn market_approach(inputs: &ComparableInputs, context: &ValuationContext, budget: &mut WorkBudget) -> Result<MeasurementResult, ValuationError>;
```
Require qualified comparables and explicit adjustments.
Acceptance: positive and negative cases for stated invariant; deterministic replay and explicit budget exhaustion.

### FC-384 — `src/valuation/approaches/mod.rs`
Assembly only: cost.rs, income.rs, market.rs. Verify visibility and no duplicate implementations.

### FC-385 — `src/valuation/history/mod.rs`
Assembly only: reproduction.rs. Verify visibility and no duplicate implementations.

### FC-386 — `src/valuation/history/reproduction.rs`
```rust
pub fn reproduce_measurement(record: &MeasurementRecord, snapshot: &ValuationSnapshot, budget: &mut WorkBudget) -> Result<MeasurementResult, ValuationError>;
```
Bind historical model and input editions; no latest substitution.
Acceptance: positive and negative cases for stated invariant; deterministic replay and explicit budget exhaustion.

### FC-387 — `src/valuation/inputs/evidence.rs`
```rust
pub fn qualify_inputs(inputs: &ValuationInputs, policy: &InputPolicy, budget: &mut WorkBudget) -> Result<QualifiedValuationInputs, ValuationError>;
```
Reject missing evidence and incompatible units.
Acceptance: positive and negative cases for stated invariant; deterministic replay and explicit budget exhaustion.

### FC-388 — `src/valuation/inputs/mod.rs`
Assembly only: evidence.rs. Verify visibility and no duplicate implementations.

### FC-389 — `src/valuation/measurement/hierarchy.rs`
```rust
pub fn classify_hierarchy(inputs: &QualifiedValuationInputs, policy: &HierarchyPolicy, budget: &mut WorkBudget) -> Result<HierarchyEvidence, ValuationError>;
```
Apply caller supplied framework; preserve significant unobservable inputs.
Acceptance: positive and negative cases for stated invariant; deterministic replay and explicit budget exhaustion.

### FC-390 — `src/valuation/measurement/mod.rs`
Assembly only: hierarchy.rs, recoverable.rs. Verify visibility and no duplicate implementations.

### FC-391 — `src/valuation/measurement/recoverable.rs`
```rust
pub fn recoverable_amount(inputs: &RecoverabilityInputs, context: &ValuationContext, budget: &mut WorkBudget) -> Result<MeasurementResult, ValuationError>;
```
Compare qualified measurement bases; no automatic impairment posting.
Acceptance: positive and negative cases for stated invariant; deterministic replay and explicit budget exhaustion.

### FC-392 — `src/valuation/methods/mod.rs`
Assembly only: registry.rs. Verify visibility and no duplicate implementations.

### FC-393 — `src/valuation/methods/registry.rs`
```rust
pub fn resolve_method(id: &MethodEditionId, registry: &MethodRegistry, budget: &mut WorkBudget) -> Result<MethodDescriptor, ValuationError>;
```
Reject unsupported edition; no implicit fallback.
Acceptance: positive and negative cases for stated invariant; deterministic replay and explicit budget exhaustion.

### FC-394 — `src/valuation/mod.rs`
Assembly only: approaches, history, inputs, measurement, methods, pricing, results, uncertainty. Verify visibility and no duplicate implementations.

### FC-395 — `src/valuation/pricing/mod.rs`
Assembly only: options.rs. Verify visibility and no duplicate implementations.

### FC-396 — `src/valuation/pricing/options.rs`
```rust
pub fn price_option(terms: &DerivativeTerms, inputs: &OptionInputs, context: &ValuationContext, budget: &mut WorkBudget) -> Result<MeasurementResult, ValuationError>;
```
Validate domains, explicit zero maturity and volatility limits; delegate distributions.
Acceptance: positive and negative cases for stated invariant; deterministic replay and explicit budget exhaustion.

### FC-397 — `src/valuation/results/mod.rs`
Assembly only: quantisation.rs. Verify visibility and no duplicate implementations.

### FC-398 — `src/valuation/results/quantisation.rs`
```rust
pub fn quantise_measurement(result: &MeasurementResult, policy: &QuantizationPolicy, budget: &mut WorkBudget) -> Result<Quantized<Money>, ValuationError>;
```
Reject enclosure crossing rounding boundary; retain residual.
Acceptance: positive and negative cases for stated invariant; deterministic replay and explicit budget exhaustion.

### FC-399 — `src/valuation/uncertainty/mod.rs`
Assembly only: sensitivity.rs. Verify visibility and no duplicate implementations.

### FC-400 — `src/valuation/uncertainty/sensitivity.rs`
```rust
pub fn measure_sensitivity(model: &QualifiedValuationModel, scenario: &ParameterScenario, context: &ValuationContext, budget: &mut WorkBudget) -> Result<SensitivityResult, ValuationError>;
```
Delegate generic differentiation; preserve units and nondifferentiability.
Acceptance: positive and negative cases for stated invariant; deterministic replay and explicit budget exhaustion.


## Batch 186 — Market Data and Valuation enrichment

See `common/rust/crates/common/assurance/MARKET-VALUATION-IMPLEMENTATION-WORK-PACKAGES.md` for FC-363–400, 38 contracts (18 assembly, 20 functional). Cumulative 400/487 enriched. Pinned fx.rs inspected; no Rust execution; all admissions pending.
