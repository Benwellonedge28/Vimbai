# Batch 186 — Market Data and Valuation implementation work packages

Design only. Fresh pinned fx.rs inspection: commit a8b5ac33941a5a008718c45c6771f0d78de503d3, blob dfbb3fe43bbfae3bdb6e67eb42d1edc1b658b18. Rate::new does not validate positive rates or dates; dated validates shape only; in_force lacks knowledge cutoff and equal-date ties depend on order; latest lacks freshness qualification. gap hardcodes 5 percent and two decimals, and accepts negative rates. balances subtracts its own computed residual and is not independent verification. Accounting owns translation policy; preserve signed differences and original observations. No Rust execution or admission.

## FC-363 — `src/market_data/curves/mod.rs`

- **Responsibility:** Declare and curate market_data/curves module
- **Inputs:** Qualified child declarations: src/market_data/curves/observations.rs
- **Outputs:** Reviewed module namespace
- **Invariant:** No independent algorithms or blanket exports
- **Failure:** Missing or duplicate child declaration
- **Semantic prerequisite:** src/market_data/curves/observations.rs
- **Acceptance:** Compile checks resolve each child once and reject private imports

**Inherited interface:**

Assembly only: observations.rs. Verify visibility and no duplicate implementations.

**Implementation change:** Declare qualified direct children src/market_data/curves/observations.rs. Compile intended exports and reject private imports; no duplicated algorithms or types.

**Dependency routing:**

| FC-363 | `src/market_data/curves/mod.rs` | 3 | 21 | FC-364 |  | Compile checks resolve each child once and reject private imports |

**Completion evidence:** source and consumer inventory, compiled Rust interfaces, positive and negative regression results, edition and fixture digests, reviewer admission. Pending.

## FC-364 — `src/market_data/curves/observations.rs`

- **Responsibility:** Represent observed curve knots without fitting
- **Inputs:** Instrument, maturity, quote basis, observations
- **Outputs:** Versioned observed curve
- **Invariant:** Unique qualified knots; no inferred prices
- **Failure:** Conflicting knots or missing basis
- **Semantic prerequisite:** observations/identity.rs; quotes/normalisation.rs
- **Acceptance:** Duplicate maturity with conflicting values is unresolved

**Inherited interface:**

```rust
pub fn curve_observations(snapshot: &MarketSnapshot, query: &CurveQuery, budget: &mut WorkBudget) -> Result<CurveObservations, MarketDataError>;
```
Reject mixed conventions and missing tenors; curve fitting belongs to Financial Mathematics.
Acceptance: positive and negative cases for stated invariant; deterministic replay and explicit budget exhaustion.

**Implementation change:** Reject mixed conventions and missing tenors; curve fitting belongs to Financial Mathematics. Bind effective and knowledge cutoffs for observations, explicit source authority and immutable model editions where applicable; reject missing or conflicting evidence, preserve original quote and residual, and qualify valuation uncertainty. Add regression for the canonical counterexample and verify no partial result on failure.

**Dependency routing:**

| FC-364 | `src/market_data/curves/observations.rs` | 2 | 20 | FC-370, FC-376 |  | Duplicate maturity with conflicting values is unresolved |

**Completion evidence:** source and consumer inventory, compiled Rust interfaces, positive and negative regression results, edition and fixture digests, reviewer admission. Pending.

## FC-365 — `src/market_data/datasets/mod.rs`

- **Responsibility:** Declare and curate market_data/datasets module
- **Inputs:** Qualified child declarations: src/market_data/datasets/portability.rs
- **Outputs:** Reviewed module namespace
- **Invariant:** No independent algorithms or blanket exports
- **Failure:** Missing or duplicate child declaration
- **Semantic prerequisite:** src/market_data/datasets/portability.rs
- **Acceptance:** Compile checks resolve each child once and reject private imports

**Inherited interface:**

Assembly only: portability.rs. Verify visibility and no duplicate implementations.

**Implementation change:** Declare qualified direct children src/market_data/datasets/portability.rs. Compile intended exports and reject private imports; no duplicated algorithms or types.

**Dependency routing:**

| FC-365 | `src/market_data/datasets/mod.rs` | 4 | 22 | FC-366 |  | Compile checks resolve each child once and reject private imports |

**Completion evidence:** source and consumer inventory, compiled Rust interfaces, positive and negative regression results, edition and fixture digests, reviewer admission. Pending.

## FC-366 — `src/market_data/datasets/portability.rs`

- **Responsibility:** Export and verify portable observation datasets
- **Inputs:** Records, schema edition, manifest and digest
- **Outputs:** Verified dataset or explicit incomplete status
- **Invariant:** Original evidence bytes retained
- **Failure:** Digest mismatch or missing record
- **Semantic prerequisite:** Common encoding and digests; series/revisions.rs
- **Acceptance:** Truncated dataset cannot verify

**Inherited interface:**

```rust
pub fn export_dataset(snapshot: &MarketSnapshot, edition: &EncodingEdition, budget: &mut WorkBudget) -> Result<PortableDataset, MarketDataError>;
```
Preserve original evidence, provenance and digest; no network I/O.
Acceptance: positive and negative cases for stated invariant; deterministic replay and explicit budget exhaustion.

**Implementation change:** Preserve original evidence, provenance and digest; no network I/O. Bind effective and knowledge cutoffs for observations, explicit source authority and immutable model editions where applicable; reject missing or conflicting evidence, preserve original quote and residual, and qualify valuation uncertainty. Add regression for the canonical counterexample and verify no partial result on failure.

**Dependency routing:**

| FC-366 | `src/market_data/datasets/portability.rs` | 3 | 21 | FC-380 | FC-113, FC-118 | Truncated dataset cannot verify |

**Completion evidence:** source and consumer inventory, compiled Rust interfaces, positive and negative regression results, edition and fixture digests, reviewer admission. Pending.

## FC-367 — `src/market_data/exchange_rates/authority.rs`

- **Responsibility:** Represent rate source and approval evidence separately
- **Inputs:** Directed rate, source, effective time, external approval reference
- **Outputs:** Qualified observation with authority reference
- **Invariant:** Observation never grants posting authority
- **Failure:** Missing source or inconsistent orientation
- **Semantic prerequisite:** Currency; observations/time.rs
- **Acceptance:** Market quote alone cannot become approved posting rate

**Inherited interface:**

```rust
pub fn qualify_rate(quote: &FxQuote, policy: &RateAuthorityPolicy, budget: &mut WorkBudget) -> Result<QualifiedRate, MarketDataError>;
```
Positive rate, explicit direction and source authority; no posting policy.
Acceptance: positive and negative cases for stated invariant; deterministic replay and explicit budget exhaustion.

**Implementation change:** Positive rate, explicit direction and source authority; no posting policy. Bind effective and knowledge cutoffs for observations, explicit source authority and immutable model editions where applicable; reject missing or conflicting evidence, preserve original quote and residual, and qualify valuation uncertainty. Add regression for the canonical counterexample and verify no partial result on failure.

**Dependency routing:**

| FC-367 | `src/market_data/exchange_rates/authority.rs` | 2 | 13 | FC-372 | FC-167 | Market quote alone cannot become approved posting rate |

**Completion evidence:** source and consumer inventory, compiled Rust interfaces, positive and negative regression results, edition and fixture digests, reviewer admission. Pending.

## FC-368 — `src/market_data/exchange_rates/mod.rs`

- **Responsibility:** Declare and curate market_data/exchange_rates module
- **Inputs:** Qualified child declarations: src/market_data/exchange_rates/authority.rs
- **Outputs:** Reviewed module namespace
- **Invariant:** No independent algorithms or blanket exports
- **Failure:** Missing or duplicate child declaration
- **Semantic prerequisite:** src/market_data/exchange_rates/authority.rs
- **Acceptance:** Compile checks resolve each child once and reject private imports

**Inherited interface:**

Assembly only: authority.rs. Verify visibility and no duplicate implementations.

**Implementation change:** Declare qualified direct children src/market_data/exchange_rates/authority.rs. Compile intended exports and reject private imports; no duplicated algorithms or types.

**Dependency routing:**

| FC-368 | `src/market_data/exchange_rates/mod.rs` | 3 | 14 | FC-367 |  | Compile checks resolve each child once and reject private imports |

**Completion evidence:** source and consumer inventory, compiled Rust interfaces, positive and negative regression results, edition and fixture digests, reviewer admission. Pending.

## FC-369 — `src/market_data/mod.rs`

- **Responsibility:** Declare and curate market_data module
- **Inputs:** Qualified child declarations: src/market_data/curves/mod.rs, src/market_data/datasets/mod.rs, src/market_data/exchange_rates/mod.rs, src/market_data/observations/mod.rs, src/market_data/quality/mod.rs, src/market_data/quotes/mod.rs, src/market_data/selection/mod.rs, src/market_data/series/mod.rs
- **Outputs:** Reviewed module namespace
- **Invariant:** No independent algorithms or blanket exports
- **Failure:** Missing or duplicate child declaration
- **Semantic prerequisite:** src/market_data/curves/mod.rs; src/market_data/datasets/mod.rs; src/market_data/exchange_rates/mod.rs; src/market_data/observations/mod.rs; src/market_data/quality/mod.rs; src/market_data/quotes/mod.rs; src/market_data/selection/mod.rs; src/market_data/series/mod.rs
- **Acceptance:** Compile checks resolve each child once and reject private imports

**Inherited interface:**

Assembly only: curves, datasets, exchange_rates, observations, quality, quotes, selection, series. Verify visibility and no duplicate implementations.

**Implementation change:** Declare qualified direct children src/market_data/curves/mod.rs, src/market_data/datasets/mod.rs, src/market_data/exchange_rates/mod.rs, src/market_data/observations/mod.rs, src/market_data/quality/mod.rs, src/market_data/quotes/mod.rs, src/market_data/selection/mod.rs, src/market_data/series/mod.rs. Compile intended exports and reject private imports; no duplicated algorithms or types.

**Dependency routing:**

| FC-369 | `src/market_data/mod.rs` | 5 | 23 | FC-363, FC-365, FC-368, FC-371, FC-374, FC-375, FC-378, FC-379 |  | Compile checks resolve each child once and reject private imports |

**Completion evidence:** source and consumer inventory, compiled Rust interfaces, positive and negative regression results, edition and fixture digests, reviewer admission. Pending.

## FC-370 — `src/market_data/observations/identity.rs`

- **Responsibility:** Identify immutable observations
- **Inputs:** Provider namespace, instrument, source record, revision
- **Outputs:** Scoped observation identity
- **Invariant:** Equal prices do not imply equal observations
- **Failure:** Conflicting identity payload
- **Semantic prerequisite:** Common identifiers; Financial Instruments
- **Acceptance:** Two providers quoting same price remain distinct

**Inherited interface:**

```rust
pub fn observation_identity(observation: &Observation, budget: &mut WorkBudget) -> Result<ObservationId, MarketDataError>;
```
Separate source identity, revision and content digest.
Acceptance: positive and negative cases for stated invariant; deterministic replay and explicit budget exhaustion.

**Implementation change:** Separate source identity, revision and content digest. Bind effective and knowledge cutoffs for observations, explicit source authority and immutable model editions where applicable; reject missing or conflicting evidence, preserve original quote and residual, and qualify valuation uncertainty. Add regression for the canonical counterexample and verify no partial result on failure.

**Dependency routing:**

| FC-370 | `src/market_data/observations/identity.rs` | 1 | 19 |  | FC-135, FC-286 | Two providers quoting same price remain distinct |

**Completion evidence:** source and consumer inventory, compiled Rust interfaces, positive and negative regression results, edition and fixture digests, reviewer admission. Pending.

## FC-371 — `src/market_data/observations/mod.rs`

- **Responsibility:** Declare and curate market_data/observations module
- **Inputs:** Qualified child declarations: src/market_data/observations/identity.rs, src/market_data/observations/time.rs
- **Outputs:** Reviewed module namespace
- **Invariant:** No independent algorithms or blanket exports
- **Failure:** Missing or duplicate child declaration
- **Semantic prerequisite:** src/market_data/observations/identity.rs; src/market_data/observations/time.rs
- **Acceptance:** Compile checks resolve each child once and reject private imports

**Inherited interface:**

Assembly only: identity.rs, time.rs. Verify visibility and no duplicate implementations.

**Implementation change:** Declare qualified direct children src/market_data/observations/identity.rs, src/market_data/observations/time.rs. Compile intended exports and reject private imports; no duplicated algorithms or types.

**Dependency routing:**

| FC-371 | `src/market_data/observations/mod.rs` | 2 | 20 | FC-370, FC-372 |  | Compile checks resolve each child once and reject private imports |

**Completion evidence:** source and consumer inventory, compiled Rust interfaces, positive and negative regression results, edition and fixture digests, reviewer admission. Pending.

## FC-372 — `src/market_data/observations/time.rs`

- **Responsibility:** Represent observation and receipt times
- **Inputs:** Effective time, publication time, receipt time, precision
- **Outputs:** Qualified temporal evidence
- **Invariant:** No look-ahead in as-known selection
- **Failure:** Missing required time or ambiguous timezone
- **Semantic prerequisite:** Common temporal; Calendar
- **Acceptance:** Late publication excluded from earlier as-known query

**Inherited interface:**

```rust
pub fn validate_times(times: &ObservationTimes, cutoff: &ReferenceCutoff, budget: &mut WorkBudget) -> Result<QualifiedTimes, MarketDataError>;
```
Validate effective and recorded times separately; no future knowledge.
Acceptance: positive and negative cases for stated invariant; deterministic replay and explicit budget exhaustion.

**Implementation change:** Validate effective and recorded times separately; no future knowledge. Bind effective and knowledge cutoffs for observations, explicit source authority and immutable model editions where applicable; reject missing or conflicting evidence, preserve original quote and residual, and qualify valuation uncertainty. Add regression for the canonical counterexample and verify no partial result on failure.

**Dependency routing:**

| FC-372 | `src/market_data/observations/time.rs` | 1 | 12 |  | FC-142, FC-190 | Late publication excluded from earlier as-known query |

**Completion evidence:** source and consumer inventory, compiled Rust interfaces, positive and negative regression results, edition and fixture digests, reviewer admission. Pending.

## FC-373 — `src/market_data/quality/eligibility.rs`

- **Responsibility:** Evaluate supplied observation eligibility policy
- **Inputs:** Observation, freshness policy, cutoff, quality evidence
- **Outputs:** Eligible, ineligible or unresolved with reasons
- **Invariant:** No universal hardcoded staleness threshold
- **Failure:** Missing policy or timestamp
- **Semantic prerequisite:** observations/time.rs; quotes/normalisation.rs
- **Acceptance:** Expired quote rejected under supplied policy

**Inherited interface:**

```rust
pub fn assess_eligibility(observation: &Observation, policy: &QualityPolicy, budget: &mut WorkBudget) -> Result<EligibilityEvidence, MarketDataError>;
```
Distinguish stale, missing, conflicting and rejected data.
Acceptance: positive and negative cases for stated invariant; deterministic replay and explicit budget exhaustion.

**Implementation change:** Distinguish stale, missing, conflicting and rejected data. Bind effective and knowledge cutoffs for observations, explicit source authority and immutable model editions where applicable; reject missing or conflicting evidence, preserve original quote and residual, and qualify valuation uncertainty. Add regression for the canonical counterexample and verify no partial result on failure.

**Dependency routing:**

| FC-373 | `src/market_data/quality/eligibility.rs` | 2 | 14 | FC-372, FC-376 |  | Expired quote rejected under supplied policy |

**Completion evidence:** source and consumer inventory, compiled Rust interfaces, positive and negative regression results, edition and fixture digests, reviewer admission. Pending.

## FC-374 — `src/market_data/quality/mod.rs`

- **Responsibility:** Declare and curate market_data/quality module
- **Inputs:** Qualified child declarations: src/market_data/quality/eligibility.rs
- **Outputs:** Reviewed module namespace
- **Invariant:** No independent algorithms or blanket exports
- **Failure:** Missing or duplicate child declaration
- **Semantic prerequisite:** src/market_data/quality/eligibility.rs
- **Acceptance:** Compile checks resolve each child once and reject private imports

**Inherited interface:**

Assembly only: eligibility.rs. Verify visibility and no duplicate implementations.

**Implementation change:** Declare qualified direct children src/market_data/quality/eligibility.rs. Compile intended exports and reject private imports; no duplicated algorithms or types.

**Dependency routing:**

| FC-374 | `src/market_data/quality/mod.rs` | 3 | 15 | FC-373 |  | Compile checks resolve each child once and reject private imports |

**Completion evidence:** source and consumer inventory, compiled Rust interfaces, positive and negative regression results, edition and fixture digests, reviewer admission. Pending.

## FC-375 — `src/market_data/quotes/mod.rs`

- **Responsibility:** Declare and curate market_data/quotes module
- **Inputs:** Qualified child declarations: src/market_data/quotes/normalisation.rs
- **Outputs:** Reviewed module namespace
- **Invariant:** No independent algorithms or blanket exports
- **Failure:** Missing or duplicate child declaration
- **Semantic prerequisite:** src/market_data/quotes/normalisation.rs
- **Acceptance:** Compile checks resolve each child once and reject private imports

**Inherited interface:**

Assembly only: normalisation.rs. Verify visibility and no duplicate implementations.

**Implementation change:** Declare qualified direct children src/market_data/quotes/normalisation.rs. Compile intended exports and reject private imports; no duplicated algorithms or types.

**Dependency routing:**

| FC-375 | `src/market_data/quotes/mod.rs` | 2 | 14 | FC-376 |  | Compile checks resolve each child once and reject private imports |

**Completion evidence:** source and consumer inventory, compiled Rust interfaces, positive and negative regression results, edition and fixture digests, reviewer admission. Pending.

## FC-376 — `src/market_data/quotes/normalisation.rs`

- **Responsibility:** Normalize quote units and basis losslessly
- **Inputs:** Bid, ask, currency, quantity basis, quote convention
- **Outputs:** Qualified quote and original representation
- **Invariant:** No silent midpoint or inversion
- **Failure:** Incompatible units or invalid spread under declared convention
- **Semantic prerequisite:** Currency; Units; Common numeric
- **Acceptance:** Bid 99 ask 101 preserved separately

**Inherited interface:**

```rust
pub fn normalise_quote(quote: &RawQuote, convention: &QuoteConvention, budget: &mut WorkBudget) -> Result<NormalisedQuote, MarketDataError>;
```
Preserve original units, direction and exact conversion residual.
Acceptance: positive and negative cases for stated invariant; deterministic replay and explicit budget exhaustion.

**Implementation change:** Preserve original units, direction and exact conversion residual. Bind effective and knowledge cutoffs for observations, explicit source authority and immutable model editions where applicable; reject missing or conflicting evidence, preserve original quote and residual, and qualify valuation uncertainty. Add regression for the canonical counterexample and verify no partial result on failure.

**Dependency routing:**

| FC-376 | `src/market_data/quotes/normalisation.rs` | 1 | 13 |  | FC-132, FC-167, FC-176 | Bid 99 ask 101 preserved separately |

**Completion evidence:** source and consumer inventory, compiled Rust interfaces, positive and negative regression results, edition and fixture digests, reviewer admission. Pending.

## FC-377 — `src/market_data/selection/evidence.rs`

- **Responsibility:** Select observations under explicit policy
- **Inputs:** Eligible candidates, ranking rule, cutoff
- **Outputs:** Selected observation references and rejected alternatives
- **Invariant:** No silent tie resolution
- **Failure:** Unresolved tie or missing eligible observation
- **Semantic prerequisite:** quality/eligibility.rs; series/revisions.rs
- **Acceptance:** Equal priority conflicting quotes remain unresolved

**Inherited interface:**

```rust
pub fn select_observation(snapshot: &MarketSnapshot, query: &ObservationQuery, policy: &SelectionPolicy, budget: &mut WorkBudget) -> Result<SelectionEvidence, MarketDataError>;
```
Deterministic tie handling; report ambiguity, no input-order winner.
Acceptance: positive and negative cases for stated invariant; deterministic replay and explicit budget exhaustion.

**Implementation change:** Deterministic tie handling; report ambiguity, no input-order winner. Bind effective and knowledge cutoffs for observations, explicit source authority and immutable model editions where applicable; reject missing or conflicting evidence, preserve original quote and residual, and qualify valuation uncertainty. Add regression for the canonical counterexample and verify no partial result on failure.

**Dependency routing:**

| FC-377 | `src/market_data/selection/evidence.rs` | 3 | 21 | FC-373, FC-380 |  | Equal priority conflicting quotes remain unresolved |

**Completion evidence:** source and consumer inventory, compiled Rust interfaces, positive and negative regression results, edition and fixture digests, reviewer admission. Pending.

## FC-378 — `src/market_data/selection/mod.rs`

- **Responsibility:** Declare and curate market_data/selection module
- **Inputs:** Qualified child declarations: src/market_data/selection/evidence.rs
- **Outputs:** Reviewed module namespace
- **Invariant:** No independent algorithms or blanket exports
- **Failure:** Missing or duplicate child declaration
- **Semantic prerequisite:** src/market_data/selection/evidence.rs
- **Acceptance:** Compile checks resolve each child once and reject private imports

**Inherited interface:**

Assembly only: evidence.rs. Verify visibility and no duplicate implementations.

**Implementation change:** Declare qualified direct children src/market_data/selection/evidence.rs. Compile intended exports and reject private imports; no duplicated algorithms or types.

**Dependency routing:**

| FC-378 | `src/market_data/selection/mod.rs` | 4 | 22 | FC-377 |  | Compile checks resolve each child once and reject private imports |

**Completion evidence:** source and consumer inventory, compiled Rust interfaces, positive and negative regression results, edition and fixture digests, reviewer admission. Pending.

## FC-379 — `src/market_data/series/mod.rs`

- **Responsibility:** Declare and curate market_data/series module
- **Inputs:** Qualified child declarations: src/market_data/series/revisions.rs
- **Outputs:** Reviewed module namespace
- **Invariant:** No independent algorithms or blanket exports
- **Failure:** Missing or duplicate child declaration
- **Semantic prerequisite:** src/market_data/series/revisions.rs
- **Acceptance:** Compile checks resolve each child once and reject private imports

**Inherited interface:**

Assembly only: revisions.rs. Verify visibility and no duplicate implementations.

**Implementation change:** Declare qualified direct children src/market_data/series/revisions.rs. Compile intended exports and reject private imports; no duplicated algorithms or types.

**Dependency routing:**

| FC-379 | `src/market_data/series/mod.rs` | 3 | 21 | FC-380 |  | Compile checks resolve each child once and reject private imports |

**Completion evidence:** source and consumer inventory, compiled Rust interfaces, positive and negative regression results, edition and fixture digests, reviewer admission. Pending.

## FC-380 — `src/market_data/series/revisions.rs`

- **Responsibility:** Maintain immutable observation revision semantics
- **Inputs:** Original identity, revision, correction reason, recorded time
- **Outputs:** Revision lineage
- **Invariant:** No overwrite of historical evidence
- **Failure:** Cycle or conflicting revision
- **Semantic prerequisite:** observations/identity.rs; observations/time.rs
- **Acceptance:** Earlier as-known query returns earlier revision

**Inherited interface:**

```rust
pub fn validate_revisions(series: &ObservationSeries, budget: &mut WorkBudget) -> Result<QualifiedSeries, MarketDataError>;
```
Immutable lineage; reject cycles and conflicting duplicate revisions.
Acceptance: positive and negative cases for stated invariant; deterministic replay and explicit budget exhaustion.

**Implementation change:** Immutable lineage; reject cycles and conflicting duplicate revisions. Bind effective and knowledge cutoffs for observations, explicit source authority and immutable model editions where applicable; reject missing or conflicting evidence, preserve original quote and residual, and qualify valuation uncertainty. Add regression for the canonical counterexample and verify no partial result on failure.

**Dependency routing:**

| FC-380 | `src/market_data/series/revisions.rs` | 2 | 20 | FC-370, FC-372 |  | Earlier as-known query returns earlier revision |

**Completion evidence:** source and consumer inventory, compiled Rust interfaces, positive and negative regression results, edition and fixture digests, reviewer admission. Pending.

## FC-381 — `src/valuation/approaches/cost.rs`

- **Responsibility:** Evaluate supplied cost approach model
- **Inputs:** Replacement cost, deterioration evidence, units, currency
- **Outputs:** Qualified measurement and assumptions
- **Invariant:** No implicit depreciation or accounting posting
- **Failure:** Missing adjustment evidence
- **Semantic prerequisite:** Common Money; Units; inputs/evidence.rs
- **Acceptance:** Cost 100 less qualified adjustment 20 equals 80

**Inherited interface:**

```rust
pub fn cost_approach(inputs: &CostInputs, context: &ValuationContext, budget: &mut WorkBudget) -> Result<MeasurementResult, ValuationError>;
```
Explicit replacement basis and obsolescence; no accounting posting.
Acceptance: positive and negative cases for stated invariant; deterministic replay and explicit budget exhaustion.

**Implementation change:** Explicit replacement basis and obsolescence; no accounting posting. Bind effective and knowledge cutoffs for observations, explicit source authority and immutable model editions where applicable; reject missing or conflicting evidence, preserve original quote and residual, and qualify valuation uncertainty. Add regression for the canonical counterexample and verify no partial result on failure.

**Dependency routing:**

| FC-381 | `src/valuation/approaches/cost.rs` | 2 | 25 | FC-387 | FC-125, FC-176 | Cost 100 less qualified adjustment 20 equals 80 |

**Completion evidence:** source and consumer inventory, compiled Rust interfaces, positive and negative regression results, edition and fixture digests, reviewer admission. Pending.

## FC-382 — `src/valuation/approaches/income.rs`

- **Responsibility:** Evaluate income approach using shared financial mathematics
- **Inputs:** Forecast cash flows, discount basis, terminal assumptions
- **Outputs:** Present value with uncertainty evidence
- **Invariant:** No duplicate discount engine
- **Failure:** Missing factor or incompatible currency
- **Semantic prerequisite:** Financial Mathematics; inputs/evidence.rs
- **Acceptance:** 100 at factor 4/5 yields 80

**Inherited interface:**

```rust
pub fn income_approach(inputs: &IncomeInputs, context: &ValuationContext, budget: &mut WorkBudget) -> Result<MeasurementResult, ValuationError>;
```
Delegate discounting; preserve assumptions and uncertainty.
Acceptance: positive and negative cases for stated invariant; deterministic replay and explicit budget exhaustion.

**Implementation change:** Delegate discounting; preserve assumptions and uncertainty. Bind effective and knowledge cutoffs for observations, explicit source authority and immutable model editions where applicable; reject missing or conflicting evidence, preserve original quote and residual, and qualify valuation uncertainty. Add regression for the canonical counterexample and verify no partial result on failure.

**Dependency routing:**

| FC-382 | `src/valuation/approaches/income.rs` | 2 | 25 | FC-387 |  | 100 at factor 4/5 yields 80 |

**Completion evidence:** source and consumer inventory, compiled Rust interfaces, positive and negative regression results, edition and fixture digests, reviewer admission. Pending.

## FC-383 — `src/valuation/approaches/market.rs`

- **Responsibility:** Evaluate comparable market approach
- **Inputs:** Qualified comparables, adjustment model, measurement basis
- **Outputs:** Measurement and comparable references
- **Invariant:** No invented comparable or automatic midpoint
- **Failure:** Missing comparable or adjustment evidence
- **Semantic prerequisite:** Market Data; inputs/evidence.rs
- **Acceptance:** Unqualified comparable excluded with reason

**Inherited interface:**

```rust
pub fn market_approach(inputs: &ComparableInputs, context: &ValuationContext, budget: &mut WorkBudget) -> Result<MeasurementResult, ValuationError>;
```
Require qualified comparables and explicit adjustments.
Acceptance: positive and negative cases for stated invariant; deterministic replay and explicit budget exhaustion.

**Implementation change:** Require qualified comparables and explicit adjustments. Bind effective and knowledge cutoffs for observations, explicit source authority and immutable model editions where applicable; reject missing or conflicting evidence, preserve original quote and residual, and qualify valuation uncertainty. Add regression for the canonical counterexample and verify no partial result on failure.

**Dependency routing:**

| FC-383 | `src/valuation/approaches/market.rs` | 2 | 25 | FC-387 | FC-369 | Unqualified comparable excluded with reason |

**Completion evidence:** source and consumer inventory, compiled Rust interfaces, positive and negative regression results, edition and fixture digests, reviewer admission. Pending.

## FC-384 — `src/valuation/approaches/mod.rs`

- **Responsibility:** Declare and curate valuation/approaches module
- **Inputs:** Qualified child declarations: src/valuation/approaches/cost.rs, src/valuation/approaches/income.rs, src/valuation/approaches/market.rs
- **Outputs:** Reviewed module namespace
- **Invariant:** No independent algorithms or blanket exports
- **Failure:** Missing or duplicate child declaration
- **Semantic prerequisite:** src/valuation/approaches/cost.rs; src/valuation/approaches/income.rs; src/valuation/approaches/market.rs
- **Acceptance:** Compile checks resolve each child once and reject private imports

**Inherited interface:**

Assembly only: cost.rs, income.rs, market.rs. Verify visibility and no duplicate implementations.

**Implementation change:** Declare qualified direct children src/valuation/approaches/cost.rs, src/valuation/approaches/income.rs, src/valuation/approaches/market.rs. Compile intended exports and reject private imports; no duplicated algorithms or types.

**Dependency routing:**

| FC-384 | `src/valuation/approaches/mod.rs` | 3 | 26 | FC-381, FC-382, FC-383 |  | Compile checks resolve each child once and reject private imports |

**Completion evidence:** source and consumer inventory, compiled Rust interfaces, positive and negative regression results, edition and fixture digests, reviewer admission. Pending.

## FC-385 — `src/valuation/history/mod.rs`

- **Responsibility:** Declare and curate valuation/history module
- **Inputs:** Qualified child declarations: src/valuation/history/reproduction.rs
- **Outputs:** Reviewed module namespace
- **Invariant:** No independent algorithms or blanket exports
- **Failure:** Missing or duplicate child declaration
- **Semantic prerequisite:** src/valuation/history/reproduction.rs
- **Acceptance:** Compile checks resolve each child once and reject private imports

**Inherited interface:**

Assembly only: reproduction.rs. Verify visibility and no duplicate implementations.

**Implementation change:** Declare qualified direct children src/valuation/history/reproduction.rs. Compile intended exports and reject private imports; no duplicated algorithms or types.

**Dependency routing:**

| FC-385 | `src/valuation/history/mod.rs` | 3 | 26 | FC-386 |  | Compile checks resolve each child once and reject private imports |

**Completion evidence:** source and consumer inventory, compiled Rust interfaces, positive and negative regression results, edition and fixture digests, reviewer admission. Pending.

## FC-386 — `src/valuation/history/reproduction.rs`

- **Responsibility:** Reproduce historical measurement from pinned evidence
- **Inputs:** Model edition, input snapshot, precision and policy
- **Outputs:** Reproduced result or explicit mismatch
- **Invariant:** No substitution of latest observation
- **Failure:** Unavailable edition or digest mismatch
- **Semantic prerequisite:** methods/registry.rs; inputs/evidence.rs; Common encoding
- **Acceptance:** Later quote cannot change pinned historical result

**Inherited interface:**

```rust
pub fn reproduce_measurement(record: &MeasurementRecord, snapshot: &ValuationSnapshot, budget: &mut WorkBudget) -> Result<MeasurementResult, ValuationError>;
```
Bind historical model and input editions; no latest substitution.
Acceptance: positive and negative cases for stated invariant; deterministic replay and explicit budget exhaustion.

**Implementation change:** Bind historical model and input editions; no latest substitution. Bind effective and knowledge cutoffs for observations, explicit source authority and immutable model editions where applicable; reject missing or conflicting evidence, preserve original quote and residual, and qualify valuation uncertainty. Add regression for the canonical counterexample and verify no partial result on failure.

**Dependency routing:**

| FC-386 | `src/valuation/history/reproduction.rs` | 2 | 25 | FC-387, FC-393 | FC-118 | Later quote cannot change pinned historical result |

**Completion evidence:** source and consumer inventory, compiled Rust interfaces, positive and negative regression results, edition and fixture digests, reviewer admission. Pending.

## FC-387 — `src/valuation/inputs/evidence.rs`

- **Responsibility:** Bind measurement inputs and assumptions
- **Inputs:** Observation references, currency, units, dates, model assumptions
- **Outputs:** Qualified input snapshot
- **Invariant:** Missing distinct from zero; no future leakage
- **Failure:** Missing required evidence or incompatible basis
- **Semantic prerequisite:** Market Data; Currency; Units; Calendar
- **Acceptance:** Missing discount rate fails rather than zero

**Inherited interface:**

```rust
pub fn qualify_inputs(inputs: &ValuationInputs, policy: &InputPolicy, budget: &mut WorkBudget) -> Result<QualifiedValuationInputs, ValuationError>;
```
Reject missing evidence and incompatible units.
Acceptance: positive and negative cases for stated invariant; deterministic replay and explicit budget exhaustion.

**Implementation change:** Reject missing evidence and incompatible units. Bind effective and knowledge cutoffs for observations, explicit source authority and immutable model editions where applicable; reject missing or conflicting evidence, preserve original quote and residual, and qualify valuation uncertainty. Add regression for the canonical counterexample and verify no partial result on failure.

**Dependency routing:**

| FC-387 | `src/valuation/inputs/evidence.rs` | 1 | 24 |  | FC-167, FC-176, FC-190, FC-369 | Missing discount rate fails rather than zero |

**Completion evidence:** source and consumer inventory, compiled Rust interfaces, positive and negative regression results, edition and fixture digests, reviewer admission. Pending.

## FC-388 — `src/valuation/inputs/mod.rs`

- **Responsibility:** Declare and curate valuation/inputs module
- **Inputs:** Qualified child declarations: src/valuation/inputs/evidence.rs
- **Outputs:** Reviewed module namespace
- **Invariant:** No independent algorithms or blanket exports
- **Failure:** Missing or duplicate child declaration
- **Semantic prerequisite:** src/valuation/inputs/evidence.rs
- **Acceptance:** Compile checks resolve each child once and reject private imports

**Inherited interface:**

Assembly only: evidence.rs. Verify visibility and no duplicate implementations.

**Implementation change:** Declare qualified direct children src/valuation/inputs/evidence.rs. Compile intended exports and reject private imports; no duplicated algorithms or types.

**Dependency routing:**

| FC-388 | `src/valuation/inputs/mod.rs` | 2 | 25 | FC-387 |  | Compile checks resolve each child once and reject private imports |

**Completion evidence:** source and consumer inventory, compiled Rust interfaces, positive and negative regression results, edition and fixture digests, reviewer admission. Pending.

## FC-389 — `src/valuation/measurement/hierarchy.rs`

- **Responsibility:** Classify input observability under supplied measurement policy
- **Inputs:** Input evidence, hierarchy edition, significance rule
- **Outputs:** Classification and rationale
- **Invariant:** No universal hierarchy across standards
- **Failure:** Missing policy or unresolved significance
- **Semantic prerequisite:** Standards; inputs/evidence.rs
- **Acceptance:** Significant unobservable input cannot be labelled observable solely by other inputs

**Inherited interface:**

```rust
pub fn classify_hierarchy(inputs: &QualifiedValuationInputs, policy: &HierarchyPolicy, budget: &mut WorkBudget) -> Result<HierarchyEvidence, ValuationError>;
```
Apply caller supplied framework; preserve significant unobservable inputs.
Acceptance: positive and negative cases for stated invariant; deterministic replay and explicit budget exhaustion.

**Implementation change:** Apply caller supplied framework; preserve significant unobservable inputs. Bind effective and knowledge cutoffs for observations, explicit source authority and immutable model editions where applicable; reject missing or conflicting evidence, preserve original quote and residual, and qualify valuation uncertainty. Add regression for the canonical counterexample and verify no partial result on failure.

**Dependency routing:**

| FC-389 | `src/valuation/measurement/hierarchy.rs` | 2 | 25 | FC-387 | FC-229 | Significant unobservable input cannot be labelled observable solely by other inputs |

**Completion evidence:** source and consumer inventory, compiled Rust interfaces, positive and negative regression results, edition and fixture digests, reviewer admission. Pending.

## FC-390 — `src/valuation/measurement/mod.rs`

- **Responsibility:** Declare and curate valuation/measurement module
- **Inputs:** Qualified child declarations: src/valuation/measurement/hierarchy.rs, src/valuation/measurement/recoverable.rs
- **Outputs:** Reviewed module namespace
- **Invariant:** No independent algorithms or blanket exports
- **Failure:** Missing or duplicate child declaration
- **Semantic prerequisite:** src/valuation/measurement/hierarchy.rs; src/valuation/measurement/recoverable.rs
- **Acceptance:** Compile checks resolve each child once and reject private imports

**Inherited interface:**

Assembly only: hierarchy.rs, recoverable.rs. Verify visibility and no duplicate implementations.

**Implementation change:** Declare qualified direct children src/valuation/measurement/hierarchy.rs, src/valuation/measurement/recoverable.rs. Compile intended exports and reject private imports; no duplicated algorithms or types.

**Dependency routing:**

| FC-390 | `src/valuation/measurement/mod.rs` | 4 | 27 | FC-389, FC-391 |  | Compile checks resolve each child once and reject private imports |

**Completion evidence:** source and consumer inventory, compiled Rust interfaces, positive and negative regression results, edition and fixture digests, reviewer admission. Pending.

## FC-391 — `src/valuation/measurement/recoverable.rs`

- **Responsibility:** Compare qualified recoverable amount candidates under supplied policy
- **Inputs:** Value in use, fair value less disposal costs, policy edition
- **Outputs:** Selected amount and basis
- **Invariant:** No accounting impairment decision
- **Failure:** Incompatible currency or missing required measure
- **Semantic prerequisite:** approaches/income.rs; approaches/market.rs; Standards
- **Acceptance:** Under max rule 80 and 90 select 90

**Inherited interface:**

```rust
pub fn recoverable_amount(inputs: &RecoverabilityInputs, context: &ValuationContext, budget: &mut WorkBudget) -> Result<MeasurementResult, ValuationError>;
```
Compare qualified measurement bases; no automatic impairment posting.
Acceptance: positive and negative cases for stated invariant; deterministic replay and explicit budget exhaustion.

**Implementation change:** Compare qualified measurement bases; no automatic impairment posting. Bind effective and knowledge cutoffs for observations, explicit source authority and immutable model editions where applicable; reject missing or conflicting evidence, preserve original quote and residual, and qualify valuation uncertainty. Add regression for the canonical counterexample and verify no partial result on failure.

**Dependency routing:**

| FC-391 | `src/valuation/measurement/recoverable.rs` | 3 | 26 | FC-382, FC-383 | FC-229 | Under max rule 80 and 90 select 90 |

**Completion evidence:** source and consumer inventory, compiled Rust interfaces, positive and negative regression results, edition and fixture digests, reviewer admission. Pending.

## FC-392 — `src/valuation/methods/mod.rs`

- **Responsibility:** Declare and curate valuation/methods module
- **Inputs:** Qualified child declarations: src/valuation/methods/registry.rs
- **Outputs:** Reviewed module namespace
- **Invariant:** No independent algorithms or blanket exports
- **Failure:** Missing or duplicate child declaration
- **Semantic prerequisite:** src/valuation/methods/registry.rs
- **Acceptance:** Compile checks resolve each child once and reject private imports

**Inherited interface:**

Assembly only: registry.rs. Verify visibility and no duplicate implementations.

**Implementation change:** Declare qualified direct children src/valuation/methods/registry.rs. Compile intended exports and reject private imports; no duplicated algorithms or types.

**Dependency routing:**

| FC-392 | `src/valuation/methods/mod.rs` | 2 | 14 | FC-393 |  | Compile checks resolve each child once and reject private imports |

**Completion evidence:** source and consumer inventory, compiled Rust interfaces, positive and negative regression results, edition and fixture digests, reviewer admission. Pending.

## FC-393 — `src/valuation/methods/registry.rs`

- **Responsibility:** Resolve versioned measurement method definitions
- **Inputs:** Method ID, edition, applicability evidence
- **Outputs:** Qualified method descriptor
- **Invariant:** No automatic substitution of method
- **Failure:** Unknown edition or incompatible scope
- **Semantic prerequisite:** Common identifiers and versions; Standards
- **Acceptance:** Unknown method fails explicitly

**Inherited interface:**

```rust
pub fn resolve_method(id: &MethodEditionId, registry: &MethodRegistry, budget: &mut WorkBudget) -> Result<MethodDescriptor, ValuationError>;
```
Reject unsupported edition; no implicit fallback.
Acceptance: positive and negative cases for stated invariant; deterministic replay and explicit budget exhaustion.

**Implementation change:** Reject unsupported edition; no implicit fallback. Bind effective and knowledge cutoffs for observations, explicit source authority and immutable model editions where applicable; reject missing or conflicting evidence, preserve original quote and residual, and qualify valuation uncertainty. Add regression for the canonical counterexample and verify no partial result on failure.

**Dependency routing:**

| FC-393 | `src/valuation/methods/registry.rs` | 1 | 13 |  | FC-135, FC-140, FC-229 | Unknown method fails explicitly |

**Completion evidence:** source and consumer inventory, compiled Rust interfaces, positive and negative regression results, edition and fixture digests, reviewer admission. Pending.

## FC-394 — `src/valuation/mod.rs`

- **Responsibility:** Declare and curate valuation module
- **Inputs:** Qualified child declarations: src/valuation/approaches/mod.rs, src/valuation/history/mod.rs, src/valuation/inputs/mod.rs, src/valuation/measurement/mod.rs, src/valuation/methods/mod.rs, src/valuation/pricing/mod.rs, src/valuation/results/mod.rs, src/valuation/uncertainty/mod.rs
- **Outputs:** Reviewed module namespace
- **Invariant:** No independent algorithms or blanket exports
- **Failure:** Missing or duplicate child declaration
- **Semantic prerequisite:** src/valuation/approaches/mod.rs; src/valuation/history/mod.rs; src/valuation/inputs/mod.rs; src/valuation/measurement/mod.rs; src/valuation/methods/mod.rs; src/valuation/pricing/mod.rs; src/valuation/results/mod.rs; src/valuation/uncertainty/mod.rs
- **Acceptance:** Compile checks resolve each child once and reject private imports

**Inherited interface:**

Assembly only: approaches, history, inputs, measurement, methods, pricing, results, uncertainty. Verify visibility and no duplicate implementations.

**Implementation change:** Declare qualified direct children src/valuation/approaches/mod.rs, src/valuation/history/mod.rs, src/valuation/inputs/mod.rs, src/valuation/measurement/mod.rs, src/valuation/methods/mod.rs, src/valuation/pricing/mod.rs, src/valuation/results/mod.rs, src/valuation/uncertainty/mod.rs. Compile intended exports and reject private imports; no duplicated algorithms or types.

**Dependency routing:**

| FC-394 | `src/valuation/mod.rs` | 5 | 28 | FC-384, FC-385, FC-388, FC-390, FC-392, FC-395, FC-397, FC-399 |  | Compile checks resolve each child once and reject private imports |

**Completion evidence:** source and consumer inventory, compiled Rust interfaces, positive and negative regression results, edition and fixture digests, reviewer admission. Pending.

## FC-395 — `src/valuation/pricing/mod.rs`

- **Responsibility:** Declare and curate valuation/pricing module
- **Inputs:** Qualified child declarations: src/valuation/pricing/options.rs
- **Outputs:** Reviewed module namespace
- **Invariant:** No independent algorithms or blanket exports
- **Failure:** Missing or duplicate child declaration
- **Semantic prerequisite:** src/valuation/pricing/options.rs
- **Acceptance:** Compile checks resolve each child once and reject private imports

**Inherited interface:**

Assembly only: options.rs. Verify visibility and no duplicate implementations.

**Implementation change:** Declare qualified direct children src/valuation/pricing/options.rs. Compile intended exports and reject private imports; no duplicated algorithms or types.

**Dependency routing:**

| FC-395 | `src/valuation/pricing/mod.rs` | 3 | 26 | FC-396 |  | Compile checks resolve each child once and reject private imports |

**Completion evidence:** source and consumer inventory, compiled Rust interfaces, positive and negative regression results, edition and fixture digests, reviewer admission. Pending.

## FC-396 — `src/valuation/pricing/options.rs`

- **Responsibility:** Evaluate qualified option pricing model
- **Inputs:** Instrument terms, market inputs, model edition, precision
- **Outputs:** Price or certified bounds
- **Invariant:** Payoff distinct from model price
- **Failure:** Invalid model domain or missing volatility
- **Semantic prerequisite:** Financial Instruments; Financial Mathematics; Statistics; inputs/evidence.rs
- **Acceptance:** At expiry call payoff equals max(spot-strike,0)

**Inherited interface:**

```rust
pub fn price_option(terms: &DerivativeTerms, inputs: &OptionInputs, context: &ValuationContext, budget: &mut WorkBudget) -> Result<MeasurementResult, ValuationError>;
```
Validate domains, explicit zero maturity and volatility limits; delegate distributions.
Acceptance: positive and negative cases for stated invariant; deterministic replay and explicit budget exhaustion.

**Implementation change:** Validate domains, explicit zero maturity and volatility limits; delegate distributions. Bind effective and knowledge cutoffs for observations, explicit source authority and immutable model editions where applicable; reject missing or conflicting evidence, preserve original quote and residual, and qualify valuation uncertainty. Add regression for the canonical counterexample and verify no partial result on failure.

**Dependency routing:**

| FC-396 | `src/valuation/pricing/options.rs` | 2 | 25 | FC-387 | FC-286, FC-337 | At expiry call payoff equals max(spot-strike,0) |

**Completion evidence:** source and consumer inventory, compiled Rust interfaces, positive and negative regression results, edition and fixture digests, reviewer admission. Pending.

## FC-397 — `src/valuation/results/mod.rs`

- **Responsibility:** Declare and curate valuation/results module
- **Inputs:** Qualified child declarations: src/valuation/results/quantisation.rs
- **Outputs:** Reviewed module namespace
- **Invariant:** No independent algorithms or blanket exports
- **Failure:** Missing or duplicate child declaration
- **Semantic prerequisite:** src/valuation/results/quantisation.rs
- **Acceptance:** Compile checks resolve each child once and reject private imports

**Inherited interface:**

Assembly only: quantisation.rs. Verify visibility and no duplicate implementations.

**Implementation change:** Declare qualified direct children src/valuation/results/quantisation.rs. Compile intended exports and reject private imports; no duplicated algorithms or types.

**Dependency routing:**

| FC-397 | `src/valuation/results/mod.rs` | 2 | 11 | FC-398 |  | Compile checks resolve each child once and reject private imports |

**Completion evidence:** source and consumer inventory, compiled Rust interfaces, positive and negative regression results, edition and fixture digests, reviewer admission. Pending.

## FC-398 — `src/valuation/results/quantisation.rs`

- **Responsibility:** Apply explicit result quantisation through shared arithmetic
- **Inputs:** Measurement interval, quantum, rounding rule
- **Outputs:** Rounded result and residual or unresolved
- **Invariant:** No hidden rounding
- **Failure:** Bounds span different rounded values
- **Semantic prerequisite:** Common monetary and rounding
- **Acceptance:** Interval straddling rounding boundary remains unresolved

**Inherited interface:**

```rust
pub fn quantise_measurement(result: &MeasurementResult, policy: &QuantizationPolicy, budget: &mut WorkBudget) -> Result<Quantized<Money>, ValuationError>;
```
Reject enclosure crossing rounding boundary; retain residual.
Acceptance: positive and negative cases for stated invariant; deterministic replay and explicit budget exhaustion.

**Implementation change:** Reject enclosure crossing rounding boundary; retain residual. Bind effective and knowledge cutoffs for observations, explicit source authority and immutable model editions where applicable; reject missing or conflicting evidence, preserve original quote and residual, and qualify valuation uncertainty. Add regression for the canonical counterexample and verify no partial result on failure.

**Dependency routing:**

| FC-398 | `src/valuation/results/quantisation.rs` | 1 | 10 |  | FC-125, FC-134 | Interval straddling rounding boundary remains unresolved |

**Completion evidence:** source and consumer inventory, compiled Rust interfaces, positive and negative regression results, edition and fixture digests, reviewer admission. Pending.

## FC-399 — `src/valuation/uncertainty/mod.rs`

- **Responsibility:** Declare and curate valuation/uncertainty module
- **Inputs:** Qualified child declarations: src/valuation/uncertainty/sensitivity.rs
- **Outputs:** Reviewed module namespace
- **Invariant:** No independent algorithms or blanket exports
- **Failure:** Missing or duplicate child declaration
- **Semantic prerequisite:** src/valuation/uncertainty/sensitivity.rs
- **Acceptance:** Compile checks resolve each child once and reject private imports

**Inherited interface:**

Assembly only: sensitivity.rs. Verify visibility and no duplicate implementations.

**Implementation change:** Declare qualified direct children src/valuation/uncertainty/sensitivity.rs. Compile intended exports and reject private imports; no duplicated algorithms or types.

**Dependency routing:**

| FC-399 | `src/valuation/uncertainty/mod.rs` | 3 | 16 | FC-400 |  | Compile checks resolve each child once and reject private imports |

**Completion evidence:** source and consumer inventory, compiled Rust interfaces, positive and negative regression results, edition and fixture digests, reviewer admission. Pending.

## FC-400 — `src/valuation/uncertainty/sensitivity.rs`

- **Responsibility:** Evaluate measurement sensitivity under named perturbations
- **Inputs:** Model, base inputs, parameter changes, uncertainty method
- **Outputs:** Scenario results and sensitivity evidence
- **Invariant:** Numerical error distinct from model uncertainty
- **Failure:** Invalid perturbation or nonconvergence
- **Semantic prerequisite:** Financial Mathematics; Statistics; methods/registry.rs
- **Acceptance:** Linear model slope reproduces exact coefficient

**Inherited interface:**

```rust
pub fn measure_sensitivity(model: &QualifiedValuationModel, scenario: &ParameterScenario, context: &ValuationContext, budget: &mut WorkBudget) -> Result<SensitivityResult, ValuationError>;
```
Delegate generic differentiation; preserve units and nondifferentiability.
Acceptance: positive and negative cases for stated invariant; deterministic replay and explicit budget exhaustion.

**Implementation change:** Delegate generic differentiation; preserve units and nondifferentiability. Bind effective and knowledge cutoffs for observations, explicit source authority and immutable model editions where applicable; reject missing or conflicting evidence, preserve original quote and residual, and qualify valuation uncertainty. Add regression for the canonical counterexample and verify no partial result on failure.

**Dependency routing:**

| FC-400 | `src/valuation/uncertainty/sensitivity.rs` | 2 | 15 | FC-393 | FC-337 | Linear model slope reproduces exact coefficient |

**Completion evidence:** source and consumer inventory, compiled Rust interfaces, positive and negative regression results, edition and fixture digests, reviewer admission. Pending.
