> **Second half of the design, not a rival to it.** [VALUATION-DESIGN.md](RECONCILED-REQUIREMENTS.md) governs the scope, file paths and module layout. This file adds the reconciled requirements, interfaces and acceptance cases. Any "authoritative", "replacement" or "candidate" wording below describes an earlier proposal. Paths beginning `common/rust/crates/common/` were moved; see [where each file went](../docs/MOVED-FILES.md).

# Valuation — authoritative reconciliation draft (B362)

Status: archive consolidation; original feature confirmation pending. Not frozen, not D4, no implementation admission. Pinned target 20489782b237c1f0b01303cb5a7a3be3f03eb7d7; original blob 3b1e0352940bf0e44552fb998ffdd1cf564eca36 awaits fresh confirmation.

## Controlling requirements
Preserve FC-381–400, FC-467–469, XO-53, OVL-050/151 and all existing graph and gate statuses. Root-internal module default under ADR-003/R1. No new package or edge. Valuation owns measurement composition, method applicability, assumptions and evidence-bearing results. Market Data owns observations, Financial Mathematics discounting and generic solvers, Statistics estimation, Actuarial life-contingent models, Accounting recognition and measurement policy. Ledger Core untouched. No consumer registration, mandatory provider, network, clock, persistence, authorisation or posting. Safe Rust, exact Common Money, rational arithmetic where applicable, explicit bounded approximations; no new floating-point arithmetic under controlling Common policy. Missing input is not zero. Method editions, effective and knowledge cutoffs, input revisions, currency, unit, assumptions and precision must be explicit. Distinguish numerical enclosure, input uncertainty and model uncertainty. No unique quantised amount if certified enclosure spans different rounding outcomes. No automatic fair value from a quote, no automatic impairment posting, no universal default weights or model parameters. Historical evidence below is not a current status override. All candidate signatures and prerequisites remain unadmitted.

## Canonical Valuation signatures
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



## Existing work packages (Valuation only)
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


---

## Retained evidence: specifications/valuation/MEASUREMENT-MODELS.md

# Valuation measurement models

Status: proposed normative design; not source verification or approved API. Governing Common ownership and exact numerical specifications apply.

## Measurement contract
Bind measurement purpose, asset or liability identity, method edition, currency, unit, effective and as-known dates, input evidence, assumptions, precision and resource context. Return measurement, basis, uncertainty, limitations and reproducibility references; never a journal entry or regulatory certification. Missing inputs are unresolved, not zero. Historical replay uses pinned evidence, not latest quotes.

## Approaches
Market approach uses qualified comparable observations and explicit adjustments; preserve exclusions. Cost approach uses supplied replacement or reproduction cost and evidenced adjustments, without inventing depreciation policy. Income approach delegates discounting and cash-flow present value to Financial Mathematics; terminal assumptions and extrapolation must be explicit. For qualified cash flows C_i and factors d_i, value is sum(C_i*d_i), with compatible currency or explicit conversion. Option pricing consumes instrument payoff semantics, statistical models and financial mathematics; at expiry a call payoff is max(S-K,0). Before expiry a payoff is not a price.

## Measurement policy and uncertainty
Hierarchy classification uses the applicable standards edition and supplied significance policy; a significant unobservable input cannot be concealed by observable inputs. Recoverable amount under a policy requiring the maximum of value in use and fair value less disposal costs is max of those qualified amounts; this does not decide recognition or impairment posting. Distinguish numerical approximation error, input uncertainty and model uncertainty. Sensitivities bind parameter units, perturbation, method and base result. Quantization delegates to Common; an interval spanning multiple rounding outcomes remains unresolved until sufficient evidence exists.

## Acceptance and failure
Test 100 discounted by 4/5 equals 80, cost 100 minus qualified adjustment 20 equals 80, recoverable max(80,90)=90 under the stated policy, expired option payoff, incompatible currencies, missing rate, stale observation, unsupported method, rounding ambiguity and historical replay after market revisions. Nonconvergence, unavailable evidence and exhausted resources cannot yield a fabricated successful measurement. No floating-point arithmetic, automatic accounting recognition or competing ledger authority.

## Batch 46 refinement
See [MEASUREMENT-REPRODUCIBILITY-CONTRACT](docs/specifications/MEASUREMENT-REPRODUCIBILITY-CONTRACT.md) for the proposed interface and qualification obligations.


## Batch 109 — Market Data and Valuation

Design-only. Pinned repository commit a8b5ac33941a5a008718c45c6771f0d78de503d3; complete common/src/fx.rs blob dfbb3fe43bbfae3bdb6e67eb42d1edc1b658b18 freshly inspected. Rate fields from/to/rate/day/source lack recorded time and immutable revision identity. Constructor normalizes strings but does not validate rates. dated checks syntax only. in_force chooses max effective day, ties depend on order; latest has no freshness policy. gap fixes 5% and two decimals, checks zero not negative. Rates::for_item embeds accounting policy. Translated::balances subtracts its own computed residual, so cannot independently validate completeness. Preserve exact Money arithmetic and signed differences. Historical-cost versus fair-value translation policy belongs to Accounting; no universal official-rate rule.


See `common/rust/crates/common/assurance/MARKET-VALUATION-INTERFACE-CLOSURE.md` for individual dispositions and 948 reference checks. No status promotion.

| FC-367 | `src/market_data/exchange_rates/authority.rs` | Require explicit source eligibility and authority policy; source labels alone do not prove authority. |
| FC-370 | `src/market_data/observations/identity.rs` | Bind observation identity to immutable content and namespace; changed content under same revision conflicts. |
| FC-372 | `src/market_data/observations/time.rs` | Require valid effective and recorded instants and explicit cutoff. |
| FC-373 | `src/market_data/quality/eligibility.rs` | Return stale, unavailable, invalid or eligible distinctly; never default to parity. |
| FC-376 | `src/market_data/quotes/normalisation.rs` | Normalize quote direction and unit using exact rational arithmetic; reject incompatible denominations. |
| FC-377 | `src/market_data/selection/evidence.rs` | Return selected revision, rejected candidates and policy edition; equal-ranked conflicting values are ambiguous. |
| FC-380 | `src/market_data/series/revisions.rs` | Append revisions; preserve prior observations and replay cutoff. |
| FC-381 | `src/valuation/approaches/cost.rs` | Require evidenced replacement cost and depreciation assumptions; no default zero. |
| FC-382 | `src/valuation/approaches/income.rs` | Use Financial Mathematics discounting and signed cash flows; missing assumptions unavailable. |
| FC-383 | `src/valuation/approaches/market.rs` | Require comparable instrument, unit, market and date evidence. |
| FC-386 | `src/valuation/history/reproduction.rs` | Replay pinned inputs, model and precision editions; missing edition unavailable. |
| FC-387 | `src/valuation/inputs/evidence.rs` | Bind every material input to observation or explicit assumption evidence. |
| FC-389 | `src/valuation/measurement/hierarchy.rs` | Expose input observability and method evidence; Accounting decides applicable hierarchy policy. |
| FC-391 | `src/valuation/measurement/recoverable.rs` | Compute recoverable amount only under supplied measurement policy; missing inputs not zero. |
| FC-393 | `src/valuation/methods/registry.rs` | Version method identity and supported input domains; unknown method rejected. |
| FC-396 | `src/valuation/pricing/options.rs` | Validate option domains; delegate distributions to Statistics; handle expiry and zero volatility explicitly. |
| FC-398 | `src/valuation/results/quantisation.rs` | Use shared quantisation and residual contract; preserve unrounded result. |
| FC-400 | `src/valuation/uncertainty/sensitivity.rs` | Report sensitivity method, perturbation units, uncertainty and numerical enclosure. |


---

## Retained evidence: specifications/valuation/MEASUREMENT-REPRODUCIBILITY-CONTRACT.md

# Measurement Reproducibility Contract

Batch 46 — proposed normative design; not implemented or D4-qualified.

## Evidence and scope
Repository `Benwellonedge28/Vimbai`, commit `a8b5ac33941a5a008718c45c6771f0d78de503d3`, original `rust/crates/common/valuation/VALUATION-DESIGN.md`, blob `3b1e0352940bf0e44552fb998ffdd1cf564eca36`. Opening sections inspected; complete semantic comparison pending. This extends `MEASUREMENT-MODELS.md` without replacing its requirements or renumbering the original registers.

## Interface and authority
Measurement request binds purpose, method edition, subject, effective date, knowledge cutoff, observation IDs, currency and assumptions. Resolve observations through Market Data; delegate discount factors to Financial Mathematics and probability estimates to Statistics or Actuarial. Return value interval, method, exclusions and evidence. Do not select accounting recognition policy.

## Execution and failure semantics
Use Safe Rust and explicit caller-supplied resource and precision contexts. Canonical input evidence must include algorithm edition and dependency editions. Reject incompatible units and currencies unless explicit conversion evidence is supplied. Distinguish missing input, invalid input, unsupported method, nonconvergence, cancellation and exhausted resources. Never convert failure into zero. Persist no authoritative financial records; orchestration and storage remain external. Historical replay must not consult mutable latest data.

## Acceptance obligations
A cash flow of 100 with certified factor [0.79,0.81] yields [79,81]; do not publish a unique rounded amount when endpoints round differently. Revised quotes must not change a replay with pinned observations. Missing comparable evidence returns unresolved.

Test cancellation, resource exhaustion, invalid evidence, numerical ambiguity and deterministic replay. Qualification requires independent reference vectors, cross-platform tests and recorded evidence; these tests are specified, not executed.


---

## Retained evidence: assurance/VALUATION-ORIGINAL-CLOSURE-REVIEW.md

# Valuation original closure review — Batch 89

Proposed design, not D4 approval. Fresh repository retrieval: Benwellonedge28/Vimbai at a8b5ac33941a5a008718c45c6771f0d78de503d3, rust/crates/common/valuation/VALUATION-DESIGN.md, blob 3b1e0352940bf0e44552fb998ffdd1cf564eca36. Reviewed opening 15,000 characters only. The historical source findings in that document are not freshly verified consumer code. Its older commit inventory must not be treated as current workspace evidence.

## Ownership and migration
Valuation owns measurement basis, method applicability, model composition, assumptions and evidence-bearing results. Financial Mathematics owns generic discounting, root solving and curve construction; Statistics owns estimation and probability; Actuarial owns life-contingent models; Market Data owns observations; Accounting selects recognition and applicable measurement policy; Ledger Core remains unchanged. Capital Valuation retains corporate finance workflows and consumes approved reusable models; no duplicate DCF or option pricing engines. Existing common Money is authoritative; no floating-point monetary conversion without explicit qualified boundary. No new Cargo edges admitted.

Historical design reports default EV/EBITDA 10, P/E 15, dividend discount required return 12% and growth 5%, composite weights 40/40/20, fixed 85–115% range, empty results zero, invalid rates zero, DCF f64, unknown option type treated as put, and theta unit issues. Reinspect actual consumers before migration; remove silent assumptions only with compatibility plan and explicit policy. Missing methods require explicit rejection or approved renormalisation, never implicit zero.

## Existing candidate bindings
FC-381 cost, FC-382 income, FC-383 market, FC-386 reproduction, FC-387 evidence, FC-389 hierarchy, FC-391 recoverable amount, FC-393 registry, FC-396 options, FC-398 quantisation, FC-400 sensitivity, FC-467 specification, FC-468 portable vectors, FC-469 executable tests. These are existing anchors, not new contracts or verified dependency edges. All 23 candidate contracts require individual qualification.

## Proposed independent acceptance vectors
| ID | Input | Expected |
|---|---|---|
| V89-01 | Cash flow 100, discount factor 4/5 | 80 exactly |
| V89-02 | Cash flow 100, certified factor interval [0.79,0.81] | [79,81], no unique rounded amount |
| V89-03 | Missing comparable multiple | Unavailable, no default 10 or 15 |
| V89-04 | Dividend 5, required return 0.10, growth 0.10 | Invalid Gordon model domain |
| V89-05 | Values 100 and 200, weights 0.4 and 0.4, third missing | Reject unless explicit renormalisation; if approved result 150 |
| V89-06 | Empty model results | Unavailable, not zero |
| V89-07 | Unknown option type | Invalid input, not put |
| V89-08 | Cash flows in different currencies without conversion evidence | Reject |
| V89-09 | Revised quote after knowledge cutoff | Pinned replay unchanged |
| V89-10 | Linear model y=3x+2, x changes 4 to 5 | Change 3, sensitivity 3 |
| V89-11 | Unsupported model or nonconvergence | Distinct typed outcomes |
| V89-12 | Cancellation or resource exhaustion | No authoritative result or posting |

## Reproduction and failure
Bind subject, purpose, effective date, knowledge cutoff, method edition, input evidence, currency, unit, assumptions, algorithm and dependency editions, precision context and rounding policy. Separate numerical enclosure from model uncertainty and scenario ranges. Preserve historical results and corrections. No implicit latest observations. No persistence or posting authority. Caller supplies resource budget; no arbitrary fixed limit. Safe Rust. Independent oracle and cross-platform verification pending; no executable tests run. Full clause comparison, consumer inspection, package allocation and individual prerequisite qualification remain open.


---

## Retained evidence: assurance/MARKET-VALUATION-INTERFACE-CLOSURE.md

# Batch 109 — Market Data and Valuation interface closure

Design-only. Pinned repository commit a8b5ac33941a5a008718c45c6771f0d78de503d3; complete common/src/fx.rs blob dfbb3fe43bbfae3bdb6e67eb42d1edc1b658b18 freshly inspected. Rate fields from/to/rate/day/source lack recorded time and immutable revision identity. Constructor normalizes strings but does not validate rates. dated checks syntax only. in_force chooses max effective day, ties depend on order; latest has no freshness policy. gap fixes 5% and two decimals, checks zero not negative. Rates::for_item embeds accounting policy. Translated::balances subtracts its own computed residual, so cannot independently validate completeness. Preserve exact Money arithmetic and signed differences. Historical-cost versus fair-value translation policy belongs to Accounting; no universal official-rate rule.

## Contract dispositions (proposed, not implemented)
| ID | Registered path | Required behavior |
|---|---|---|
| FC-367 | `src/market_data/exchange_rates/authority.rs` | Require explicit source eligibility and authority policy; source labels alone do not prove authority. |
| FC-370 | `src/market_data/observations/identity.rs` | Bind observation identity to immutable content and namespace; changed content under same revision conflicts. |
| FC-372 | `src/market_data/observations/time.rs` | Require valid effective and recorded instants and explicit cutoff. |
| FC-373 | `src/market_data/quality/eligibility.rs` | Return stale, unavailable, invalid or eligible distinctly; never default to parity. |
| FC-376 | `src/market_data/quotes/normalisation.rs` | Normalize quote direction and unit using exact rational arithmetic; reject incompatible denominations. |
| FC-377 | `src/market_data/selection/evidence.rs` | Return selected revision, rejected candidates and policy edition; equal-ranked conflicting values are ambiguous. |
| FC-380 | `src/market_data/series/revisions.rs` | Append revisions; preserve prior observations and replay cutoff. |
| FC-381 | `src/valuation/approaches/cost.rs` | Require evidenced replacement cost and depreciation assumptions; no default zero. |
| FC-382 | `src/valuation/approaches/income.rs` | Use Financial Mathematics discounting and signed cash flows; missing assumptions unavailable. |
| FC-383 | `src/valuation/approaches/market.rs` | Require comparable instrument, unit, market and date evidence. |
| FC-386 | `src/valuation/history/reproduction.rs` | Replay pinned inputs, model and precision editions; missing edition unavailable. |
| FC-387 | `src/valuation/inputs/evidence.rs` | Bind every material input to observation or explicit assumption evidence. |
| FC-389 | `src/valuation/measurement/hierarchy.rs` | Expose input observability and method evidence; Accounting decides applicable hierarchy policy. |
| FC-391 | `src/valuation/measurement/recoverable.rs` | Compute recoverable amount only under supplied measurement policy; missing inputs not zero. |
| FC-393 | `src/valuation/methods/registry.rs` | Version method identity and supported input domains; unknown method rejected. |
| FC-396 | `src/valuation/pricing/options.rs` | Validate option domains; delegate distributions to Statistics; handle expiry and zero volatility explicitly. |
| FC-398 | `src/valuation/results/quantisation.rs` | Use shared quantisation and residual contract; preserve unrounded result. |
| FC-400 | `src/valuation/uncertainty/sensitivity.rs` | Report sensitivity method, perturbation units, uncertainty and numerical enclosure. |

## Selection and measurement protocol
Validate identity, currency, unit, effective and recorded times, provenance and authority before selection. Pin immutable dataset and policy edition. Apply effective and knowledge cutoffs independently. Rank eligible observations by explicit policy; conflicting equal-ranked observations return ambiguity, not insertion-order preference. Missing offline edition returns unavailable; stale observation may be used only under explicit policy and marked stale. Never overwrite a historical revision. Valuation receives selected evidence and assumptions, returns method edition, unrounded result, uncertainty, residual and provenance; Accounting selects recognition policy; Ledger Core commits only validated instructions. Market Data owns published observations, Financial Mathematics owns constructed curves, Currency owns conversion, Statistics owns estimation. Storage owns durable snapshots, Runtime budgets, Security authority, integrations acquisition. No new dependency edges admitted.

## Reference checks executed
24 permutations of four synthetic observations × six cutoff cases = 144 checks, including unavailable, historical correction and ambiguous ties. Reference ranking is illustrative (effective, recorded, rank), not a universal market policy. 201 signed amounts × four positive rational rates = 804 exact round-trip checks. Total 948 passed. Python Fraction only; no Rust tests or consumer migration. Additional pending vectors: invalid date, stale offline, missing model edition, fair-value versus historical cost, expiry and zero volatility, incompatible units, nonconvergence and exhaustion without partial commitment. Preserve 300 OVL, 20 CO, 36 DA, 487 FC, 573 provisional edges and 187 incomplete prerequisite contracts; no D4 promotion.


---

## Retained evidence: assurance/INDIVIDUAL-VALUATION-PREREQUISITES.md

# Batch 161 — Valuation prerequisites

Archive-based assessment; no fresh source. All anchors remain open.

## FC-381 — Common Money

Original: | FC-381 `src/valuation/approaches/cost.rs` | Common Money → provider candidate: FC-125 src/monetary/mod.rs | 109 | Bind exact export of FC-125 `src/monetary/mod.rs`; prove Common Money semantics with valid and invalid input; compile consumer with declared features. |

Candidate FC-024 `src/monetary/representation/amount.rs`. Cost components retain currency identity and exact signed amounts; no implicit conversion. Acceptance: typed failures, explicit budget, independent vectors and consumer compilation; original facade remains subject to qualification.

## FC-381 — Units

Original: | FC-381 `src/valuation/approaches/cost.rs` | Units → provider candidate: FC-176 src/units/mod.rs | 109 | Bind exact export of FC-176 `src/units/mod.rs`; prove Units semantics with valid and invalid input; compile consumer with declared features. |

Candidate FC-172 `src/units/dimensions/algebra.rs`. Validate dimensional compatibility before multiplying replacement quantities by unit costs. Acceptance: typed failures, explicit budget, independent vectors and consumer compilation; original facade remains subject to qualification.

## FC-382 — Financial Mathematics

Original: | FC-382 `src/valuation/approaches/income.rs` | Financial Mathematics → owner review: Exact interface or artifact binding required | 109 | Approve owner and exact interface for Financial Mathematics; reject duplicate implementations; demonstrate boundary and failure semantics before binding. |

Candidate FC-310 `src/financial_math/cash_flows/present_value.rs`. Delegate dated cash-flow present value; valuation selects assumptions and method, not a duplicate discount engine. Acceptance: typed failures, explicit budget, independent vectors and consumer compilation; original facade remains subject to qualification.

## FC-383 — Market Data

Original: | FC-383 `src/valuation/approaches/market.rs` | Market Data → provider candidate: FC-369 src/market_data/mod.rs | 109 | Bind exact export of FC-369 `src/market_data/mod.rs`; prove Market Data semantics with valid and invalid input; compile consumer with declared features. |

Candidate FC-377 `src/market_data/selection/evidence.rs`. Require comparable observation selection evidence; adjustments and comparability remain valuation responsibilities. Acceptance: typed failures, explicit budget, independent vectors and consumer compilation; original facade remains subject to qualification.

## FC-386 — Common encoding

Original: | FC-386 `src/valuation/history/reproduction.rs` | Common encoding → provider candidate: FC-118 src/encoding/mod.rs | 109 | Bind exact export of FC-118 `src/encoding/mod.rs`; prove Common encoding semantics with valid and invalid input; compile consumer with declared features. |

Candidate FC-092 `src/encoding/canonical/decimal.rs`. Decimal encoding is only one constituent; require canonical framing, ordering, text and edition binding for reproducibility. Acceptance: typed failures, explicit budget, independent vectors and consumer compilation; original facade remains subject to qualification.

## FC-387 — Market Data

Original: | FC-387 `src/valuation/inputs/evidence.rs` | Market Data → provider candidate: FC-369 src/market_data/mod.rs | 103, 109 | Bind exact export of FC-369 `src/market_data/mod.rs`; prove Market Data semantics with valid and invalid input; compile consumer with declared features. |

Candidate FC-377 `src/market_data/selection/evidence.rs`. Preserve selection evidence and rejected candidates; missing evidence is not zero. Acceptance: typed failures, explicit budget, independent vectors and consumer compilation; original facade remains subject to qualification.

## FC-387 — Currency

Original: | FC-387 `src/valuation/inputs/evidence.rs` | Currency → provider candidate: FC-167 src/currency/mod.rs | 103, 109 | Bind exact export of FC-167 `src/currency/mod.rs`; prove Currency semantics with valid and invalid input; compile consumer with declared features. |

Candidate FC-166 `src/currency/identity/registry.rs`. Resolve quotation currency against explicit registry edition; conversion requires separate qualified rate. Acceptance: typed failures, explicit budget, independent vectors and consumer compilation; original facade remains subject to qualification.

## FC-387 — Units

Original: | FC-387 `src/valuation/inputs/evidence.rs` | Units → provider candidate: FC-176 src/units/mod.rs | 103, 109 | Bind exact export of FC-176 `src/units/mod.rs`; prove Units semantics with valid and invalid input; compile consumer with declared features. |

Candidate FC-175 `src/units/identity/registry.rs`. Resolve units against registry edition; dimensional and contextual conversion require additional contracts. Acceptance: typed failures, explicit budget, independent vectors and consumer compilation; original facade remains subject to qualification.

## FC-387 — Calendar

Original: | FC-387 `src/valuation/inputs/evidence.rs` | Calendar → provider candidate: FC-190 src/calendar/mod.rs | 103, 109 | Bind exact export of FC-190 `src/calendar/mod.rs`; prove Calendar semantics with valid and invalid input; compile consumer with declared features. |

Candidate FC-076 `src/temporal/instant.rs`. Preserve observation, effective and knowledge instants separately; calendar conventions remain companion prerequisites. Acceptance: typed failures, explicit budget, independent vectors and consumer compilation; original facade remains subject to qualification.

## FC-389 — Standards

Original: | FC-389 `src/valuation/measurement/hierarchy.rs` | Standards → provider candidate: FC-229 src/standards/mod.rs | 109 | Bind exact export of FC-229 `src/standards/mod.rs`; prove Standards semantics with valid and invalid input; compile consumer with declared features. |

Candidate FC-230 `src/standards/policy/evidence.rs`. Require qualified policy evidence for hierarchy; do not infer classification from method name. Acceptance: typed failures, explicit budget, independent vectors and consumer compilation; original facade remains subject to qualification.

## FC-391 — Standards

Original: | FC-391 `src/valuation/measurement/recoverable.rs` | Standards → provider candidate: FC-229 src/standards/mod.rs | 109 | Bind exact export of FC-229 `src/standards/mod.rs`; prove Standards semantics with valid and invalid input; compile consumer with declared features. |

Candidate FC-230 `src/standards/policy/evidence.rs`. Recoverable amount comparison requires applicable policy and comparable measurement bases; no universal max rule outside qualified context. Acceptance: typed failures, explicit budget, independent vectors and consumer compilation; original facade remains subject to qualification.

## FC-393 — Common identifiers

Original: | FC-393 `src/valuation/methods/registry.rs` | Common identifiers → provider candidate: FC-135 src/primitives/identifiers/mod.rs | 109 | Bind exact export of FC-135 `src/primitives/identifiers/mod.rs`; prove Common identifiers semantics with valid and invalid input; compile consumer with declared features. |

Candidate FC-053 `src/primitives/identifiers/representation.rs`. Stable method identity independent of display name. Acceptance: typed failures, explicit budget, independent vectors and consumer compilation; original facade remains subject to qualification.

## FC-393 — versions

Original: | FC-393 `src/valuation/methods/registry.rs` | versions → provider candidate: FC-140 src/primitives/versions/mod.rs | 109 | Bind exact export of FC-140 `src/primitives/versions/mod.rs`; prove versions semantics with valid and invalid input; compile consumer with declared features. |

Candidate FC-058 `src/primitives/versions/representation.rs`. Immutable method edition; conflicting content under same edition fails. Acceptance: typed failures, explicit budget, independent vectors and consumer compilation; original facade remains subject to qualification.

## FC-393 — Standards

Original: | FC-393 `src/valuation/methods/registry.rs` | Standards → provider candidate: FC-229 src/standards/mod.rs | 109 | Bind exact export of FC-229 `src/standards/mod.rs`; prove Standards semantics with valid and invalid input; compile consumer with declared features. |

Candidate FC-230 `src/standards/policy/evidence.rs`. Bind applicability evidence separately from method identity. Acceptance: typed failures, explicit budget, independent vectors and consumer compilation; original facade remains subject to qualification.

## FC-396 — Financial Instruments

Original: | FC-396 `src/valuation/pricing/options.rs` | Financial Instruments → provider candidate: FC-286 src/financial_instruments/mod.rs | 109 | Bind exact export of FC-286 `src/financial_instruments/mod.rs`; prove Financial Instruments semantics with valid and invalid input; compile consumer with declared features. |

Candidate FC-291 `src/financial_instruments/terms/derivatives.rs`. Use qualified derivative payoff terms; do not infer exercise or settlement conventions. Acceptance: typed failures, explicit budget, independent vectors and consumer compilation; original facade remains subject to qualification.

## FC-396 — Financial Mathematics

Original: | FC-396 `src/valuation/pricing/options.rs` | Financial Mathematics → owner review: Exact interface or artifact binding required | 109 | Approve owner and exact interface for Financial Mathematics; reject duplicate implementations; demonstrate boundary and failure semantics before binding. |

Candidate FC-324 `src/financial_math/time_value/discounting.rs`. Delegate discounting; pricing model assumptions remain explicit. Acceptance: typed failures, explicit budget, independent vectors and consumer compilation; original facade remains subject to qualification.

## FC-396 — Statistics

Original: | FC-396 `src/valuation/pricing/options.rs` | Statistics → provider candidate: FC-337 src/statistics/mod.rs | 109 | Bind exact export of FC-337 `src/statistics/mod.rs`; prove Statistics semantics with valid and invalid input; compile consumer with declared features. |

Candidate FC-330 `src/statistics/distributions/continuous.rs`. Require qualified distribution approximation and tail error bounds. Acceptance: typed failures, explicit budget, independent vectors and consumer compilation; original facade remains subject to qualification.

## FC-398 — Common monetary

Original: | FC-398 `src/valuation/results/quantisation.rs` | Common monetary → provider candidate: FC-125 src/monetary/mod.rs | 101, 109 | Bind exact export of FC-125 `src/monetary/mod.rs`; prove Common monetary semantics with valid and invalid input; compile consumer with declared features. |

Candidate FC-034 `src/monetary/conversion/quantized.rs`. Preserve unrounded result and monetary residual. Acceptance: typed failures, explicit budget, independent vectors and consumer compilation; original facade remains subject to qualification.

## FC-398 — rounding

Original: | FC-398 `src/valuation/results/quantisation.rs` | rounding → provider candidate: FC-134 src/numeric/rounding/mod.rs | 101, 109 | Bind exact export of FC-134 `src/numeric/rounding/mod.rs`; prove rounding semantics with valid and invalid input; compile consumer with declared features. |

Candidate FC-016 `src/numeric/rounding/quantization.rs`. Explicit quantum and rounding policy; no intermediate silent rounding. Acceptance: typed failures, explicit budget, independent vectors and consumer compilation; original facade remains subject to qualification.

## FC-400 — Financial Mathematics

Original: | FC-400 `src/valuation/uncertainty/sensitivity.rs` | Financial Mathematics → owner review: Exact interface or artifact binding required | 109 | Approve owner and exact interface for Financial Mathematics; reject duplicate implementations; demonstrate boundary and failure semantics before binding. |

Candidate FC-320 `src/financial_math/sensitivity/derivatives.rs`. Delegate qualified sensitivity calculations; differentiation extension remains conditional. Acceptance: typed failures, explicit budget, independent vectors and consumer compilation; original facade remains subject to qualification.

## FC-400 — Statistics

Original: | FC-400 `src/valuation/uncertainty/sensitivity.rs` | Statistics → provider candidate: FC-337 src/statistics/mod.rs | 109 | Bind exact export of FC-337 `src/statistics/mod.rs`; prove Statistics semantics with valid and invalid input; compile consumer with declared features. |

Candidate FC-329 `src/statistics/descriptive/moments.rs`. Statistical moments only when uncertainty model supports them; do not equate sensitivity with probability. Acceptance: typed failures, explicit budget, independent vectors and consumer compilation; original facade remains subject to qualification.

## Reference verification

3528 assertions across 1764 signed two-period cash-flow combinations and four rates (441 amount pairs × four rates). Exact rational discounted sum compared with common-denominator identity and sum expression. Second assertion is definitional, not independent implementation. No Rust, market valuation or accounting conformance tested. Cumulative 122/312 assessed; all open.


---

## Retained evidence: valuation/RECONCILIATION-WORKING.md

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


## B363 — Original feature confirmation: characters 1–15000

Source: pinned repository 20489782b237c1f0b01303cb5a7a3be3f03eb7d7, rust/crates/common/valuation/VALUATION-DESIGN.md, blob 3b1e0352940bf0e44552fb998ffdd1cf564eca36, 131076 characters. Historical audit commit 2d4283792939acf402b082a0fed00fa8eceb96db. Original section 1 through partial section 4.1. Historical findings are not fresh implementation audits. Existing FC381–400 and FC467–469 control; no new contracts or edges. ADR-003/R1 controls packaging, not the original proposed vimbai_valuation package. Consumer-independent readiness is separate from migration.

### Existing capability preservation
Historical capital_valuation package depends on vimbai_common, serde and serde_json. Its sixteen files are acquisition_financing, allocation, appraisal, capital_budgeting, capital_returns, corporate_events, dcf, growth, irr, lib, merger, payback, queued, risk_return, time_value and valuation (all .rs). Preserve reusable measurement semantics while leaving business financing, capital allocation, workflow and corporate decisions external. DCF discounting, IRR and time value use Financial Mathematics; options compose qualified mathematics and statistical primitives. Other original evidence includes market_risk/options.rs and credit.rs; ifrs/instruments.rs, provisions.rs, lease_accounting.rs, share_based.rs; finance/discounting.rs, net_present_value.rs, internal_rate_return.rs, investment_monitoring.rs; common/money.rs and kernel/ledger-core/src/lib.rs. These are migration evidence, not required consumers or new edges.

### Historical findings and controlling safeguards
1. EV/EBITDA default 10: require explicit qualified comparable evidence or assumption.
2. P/E default 15: no silent default multiple.
3. DDM required return 12%: explicit validated rate convention.
4. DDM growth 5%: explicit growth and convergence domain.
5. Composite 40/40/20 weights: explicit justified weights and compatible measurement bases.
6. Missing methods without renormalisation: explicit reject, partial or authorised reweight policy; preserve excluded methods and effective weights.
7. Range 85/115%: evidence-based uncertainty; distinguish scenario range from statistical confidence and numerical enclosure.
8. Empty result zero range: unavailable, not zero.
9. Invalid float rate conversion zero: typed invalid input; no new floating arithmetic under controlling Common policy.
10. Zero denominator zero multiple: undefined or invalid, never fabricated zero.
11. DCF f64 monetary amounts: authoritative Money, explicit exactness and quantisation.
12. Non-call treated as put: validated option kind, unknown unsupported.
13. Theta time-unit issue: explicit Calendar time basis, sign convention and unit; verify reference models.

### Institutional purpose and objectives
Preserve nine distinct measurement questions: original cost, current worth, potential selling value, replacement cost, present value of future benefits, fulfilment cost, contractual instrument value, prospective scenario value and historically determinable value. Original cost is supplied evidence, not a new authoritative transaction record. Measurement basis, purpose, market, jurisdiction, effective date, knowledge cutoff and assumptions determine comparability. Prospective scenario is not observed fact. No accounting treatment or transaction creation.

Nineteen original objectives: universality, correctness, exactness, determinism, explainability, independence, offline-first, sovereignty, historical integrity, extensibility, scalability, security, uncertainty, resilience, interoperability, modularity, portability, longevity, Safe Rust. Universality means extensible coverage, not guaranteed measurement of every subject. Exactness preserves input precision and distinguishes bounded approximation from exact result. Offline operation requires retained qualified evidence. No mandatory provider, network, consumer registration or arbitrary business ceilings. Explicit budgets, typed exhaustion and deterministic replay. Shared Money, Currency, Financial Instruments, Commodities, Units, Jurisdiction, Calendar, Classification and Standards retain authority; remaining original ownership table continues in next batch. No duplicate engines or recognition/posting policy.

### Proposed regression obligations (not executed)
Test absent comparable multiple; explicit multiple; missing return; missing growth; nonconvergent perpetual growth; missing composite method; explicit reweight; incompatible measurement bases; empty composite; zero denominator; invalid numeric input; precision beyond binary floating point; unknown option kind; theta day/year convention; historical cutoff; offline retained evidence; scenario versus observation; uncertainty versus rounding enclosure; resource exhaustion. These nineteen obligations refine existing verification anchors, not new admitted interfaces.


## B364 — Original feature confirmation: characters 15001–30000

Pinned commit 20489782b237c1f0b01303cb5a7a3be3f03eb7d7; blob 3b1e0352940bf0e44552fb998ffdd1cf564eca36. Sections 4.1 remainder through partial 6. Existing FC381–400 and FC467–469 control. Original tree is proposed, not admitted files or Cargo edges; ADR-003/R1 controls packaging.

### Ownership and coverage
Standards owns references; Market Data observed prices/rates; Valuation methods, input requirements, execution semantics and results; Financial Mathematics present value and financial curves; approved numerical foundation solvers; Statistics distributions; Actuarial mortality/longevity; Assets ownership/lifecycle; Liabilities outstanding obligations; Contracts rights/obligations; Investment portfolio management; Risk exposure/stress; Treasury operations; Accounting measurement selection and recognition; depreciation schedules Accounting/owning asset components; Taxation tax obligations; Ledger Core/Services recording; Security authorisation; adapters persistence; Runtime jobs; application UI. No direct Accounting or Ledger Core dependency. Conceptual relationships are not approved edges. Calibration composes approved solvers; no independent numerical engine.

Original 29 subject profiles: cash monetary measurement (Currency owns conversion); bonds market/cash-flow/yield; shares market/dividend/earnings/cash-flow; loans contractual PV; deposits principal/cash-flow; derivatives forwards/futures/options/swaps; funds underlying assets/published NAV; property comparable/income/cost; machinery market/DRC; vehicles comparable/condition; infrastructure replacement/economic benefits; inventory cost/market/NRV; agriculture market/income; biological assets observed/model; precious metals quantity/purity/price; natural resources quantity/benefits; IP royalty/excess earnings/cost; software cost/income/market; businesses enterprise/equity; goodwill recoverable amount support; contractual rights expected benefits; liabilities transfer/settlement/fulfilment; insurance and pension obligations actuarial-supported (two profiles); environmental rights market/model; digital assets observed/model; public-sector assets operational value/service potential; heritage defensible methods; custom resources extensible contracts. These are open profiles, not closed routing. No mandatory monetary measurement; distinguish unavailable, inappropriate and prohibited. No fabricated zero. Accounting determines recognition and unit of account; supplied basis is validated, not selected on behalf of a consumer.

### Original directory feature inventory (partial)
Names below are original proposed file stems, not new admitted paths. Preserve responsibilities through existing canonical contracts; reconcile duplicate facades and shared primitives at collective qualification.
- identity: valuation_id, valuation_request_id, valuation_result_id, valuation_revision_id, subject_reference, model_id, model_version, assumption_set_id, scenario_id, evidence_id, snapshot_id, namespace. Reuse shared scoped identity; identity is not proof or authorisation.
- foundation: valuation, valuation_request, valuation_result, valuation_context, valuation_subject, valuation_purpose, valuation_status, valuation_scope, valuation_date, valuation_currency, unit_of_account, aggregation_basis, valuation_constraints, valuation_limitations. Distinguish subject, scope, unit of account and aggregation basis; no implicit portfolio or book.
- measurement: measurement_basis, measurement_context, measurement_policy, measurement_result, measurement_comparison, measurement_uncertainty, historical_cost, current_cost, amortised_cost, fair_value, market_value, replacement_cost, reproduction_cost, net_realisable_value, present_value, value_in_use, fulfilment_value, settlement_value, transfer_value, liquidation_value, recoverable_amount, current_operational_value, service_potential, custom_basis. Preserve basis distinctions; historical cost supplied, amortised cost arithmetic shared, policy external. FC389/391 control.
- inputs: input_contract, input_requirement, input_set, input_reference, input_snapshot, input_resolution, market_observation, financial_information, contractual_information, physical_information, operational_information, actuarial_information, historical_information, forecast_information, manual_input, external_appraisal, missing_input, input_validation. FC387 evidence; no acquisition or appraisal certification. Forecast/manual/observed distinct.
- assumptions: assumption, assumption_set, assumption_reference, assumption_source, assumption_version, assumption_validity, assumption_approval, assumption_override, assumption_conflict, assumption_validation, growth_assumption, inflation_assumption, discount_assumption, liquidity_assumption, residual_value_assumption, useful_life_assumption, market_participant_assumption, assumption_lineage. Approval evidence opaque and externally verified; override creates explicit version; no silent defaults.
- models: valuation_model, model_definition, model_contract, model_registry, model_reference, model_capabilities, model_parameters, model_constraints, model_selection, model_compatibility, model_validation, model_lifecycle, model_versioning, model_deprecation, model_explanation. FC393; preserve historical editions and method applicability, no executable untrusted registry code.
- approaches root: approach, approach_selection, approach_comparison. market: market_approach, quoted_price, comparable_selection, comparable_validation, comparable_adjustment, comparable_weighting, transaction_comparables, trading_comparables, market_multiple, price_to_earnings, price_to_book, enterprise_value_multiple, marketability_adjustment, market_approach_result. FC383; require comparable scope, units, dates and justified adjustments.
- approaches/income: income_approach, cash_flow_definition, cash_flow_projection, cash_flow_validation, discounted_cash_flow, direct_capitalisation, yield_capitalisation, dividend_discount, residual_income, excess_earnings, relief_from_royalty, terminal_value, perpetuity_growth, exit_multiple, income_approach_result. FC382; explicit assumptions and signed flows, Financial Mathematics arithmetic, no forecast fabrication.
- approaches/cost: cost_approach, replacement_cost, reproduction_cost, modern_equivalent_asset, depreciated_replacement_cost, physical_deterioration, functional_obsolescence, economic_obsolescence, installation_cost, disposal_cost, cost_approach_result. FC381; avoid double counting deterioration and obsolescence; no asset register or accounting depreciation.
- approaches/composite: composite_valuation, method_weight, weighting_policy, missing_method_policy, method_reconciliation, valuation_range, composite_result. Compatible bases, explicit weights and missing-method disposition; range not confidence interval by default.
- discounting: discount_context, discount_rate_reference, discount_rate_selection, nominal_real_consistency, pre_post_tax_consistency, currency_consistency, risk_adjustment, term_structure_reference, cost_of_equity, cost_of_debt, weighted_average_cost_of_capital, discounting_evidence. Validate supplied conventions and assumptions; shared arithmetic, no Treasury or tax policy; avoid double-counting risk in flows and rates.
- curves: curve_definition, curve_reference, curve_input, curve_builder, yield_curve, discount_curve, forward_curve, credit_curve, inflation_curve, commodity_forward_curve, curve_calibration, curve_interpolation_policy, curve_extrapolation_policy, curve_validation, curve_snapshot. Published observations Market Data; financial curve construction/interpolation Financial Mathematics; Valuation model composition/calibration evidence. No implicit extrapolation.
- financial_instruments root: instrument_valuation, instrument_valuation_context, instrument_cash_flow_reference. debt: bond_valuation, fixed_rate_bond, floating_rate_bond, zero_coupon_bond, inflation_linked_bond, callable_bond, puttable_bond, convertible_bond, perpetual_bond, treasury_bill, clean_dirty_reconciliation, yield_based_valuation, distressed_debt. equity: listed_equity, unlisted_equity, ordinary_share, preference_share, dividend_based, earnings_based, equity_interest. credit: loan_valuation, mortgage_valuation, receivable_valuation, credit_facility, deposit_valuation. derivatives root derivative_valuation; forwards: currency_forward, commodity_forward, equity_forward, forward_rate_agreement. Futures subtree continues next batch. Instrument terms remain Financial Instruments; cash-flow calculations shared; no trading or holdings ownership.

### Proposed regression obligations (not executed)
Distinct measurement bases; prohibited measurement; missing subject evidence; scope mismatch; unit of account mismatch; incompatible aggregation; assumption version replay; conflicting assumptions; unverified approval; explicit override lineage; deprecated model replay; incompatible model; incomparable market multiples; missing cash flows; nonconvergent terminal value; double-counted obsolescence; missing composite method; nominal/real mismatch; pre/post-tax mismatch; currency mismatch; double-counted risk; unsupported extrapolation; published versus constructed curve; clean/dirty mismatch; unknown instrument terms. Twenty-five proposed obligations refine existing verification anchors. No new canonical contracts, dependency edges or implementation admission.

## B365 — Original feature confirmation: specialised measurement and execution inventory

Source: repository Benwellonedge28/Vimbai, commit 20489782b237c1f0b01303cb5a7a3be3f03eb7d7, blob 3b1e0352940bf0e44552fb998ffdd1cf564eca36, characters 30001–45000 of 131076, section 6 continuation. This is a logical capability inventory, not admission of additional files or dependencies. Existing FC381–400 and FC467–469 control.

### Specialised model coverage
- Futures: commodity, currency, index; options: European, American, Bermudan, barrier, Asian, digital; Black-Scholes, Black-76, Bachelier, binomial, trinomial, Monte Carlo and implied volatility. Preserve exercise style, payoff, settlement, underlying and time convention. Generic distributions, simulation and solvers remain shared; no default put or volatility.
- Swaps: interest rate, currency, commodity, inflation, credit default, total return. Preserve leg identity, payment direction, currency and collateral assumptions. Funds: NAV, unit and underlying asset valuation; published NAV remains observation, computed NAV measurement. Structured: ABS, MBS, tranche, structured note, embedded derivative; supplied waterfall and contractual rights, no invented priority.
- Islamic finance: sukuk, murabaha, ijara, mudarabah, musharakah; use supplied contractual economics, no automatic interest-bearing equivalence or religious compliance claim. Digital: cryptoasset, stablecoin, tokenised security, digital right; no implicit peg or custody. Adjustments: credit, debit, funding, collateral, liquidity and consistency; prevent overlapping risk adjustments.
- Business: enterprise/equity, FCFF/FCFE, earnings normalisation, working capital, capex, net debt, non-operating assets, minority interest, control, marketability, adjusted NAV, going concern/liquidation, sum of parts, per share. Match cash-flow and discount basis; explicit bridge, no duplicate holdings or assumed control premium.
- Tangible: condition, location, capacity, remaining service potential; land, residential, commercial, industrial, agricultural, rental income, development and comparable property; machinery, vehicles, aircraft, vessels, computing and industrial equipment; transport, energy, water, communications and public infrastructure; household property, jewellery, collectibles, artwork. No asset register or lifecycle ownership.
- Intangible: intellectual property, patents, trademarks, copyrights, software, licences, customer relationships, contractual rights, databases, technology, brand, royalty, contributory asset charge, economic life. No ownership determination or invented legal rights.
- Commodities: quantity basis, quality, purity, location, delivery, precious metals, energy, agriculture, industrial materials. Reuse Units and Commodities; no implicit purity or grade conversion. Biological: livestock, crops, forestry, aquaculture, transformation, maturity, expected yield, costs to sell. Natural resources: mineral, petroleum, water, forestry, reserves, extraction cash flows, depletion and restoration inputs. No reserve certification or physical resource ownership.
- Environmental: carbon credit, emission allowance, renewable certificate, ecosystem service, natural capital and limitations. Public sector: current operational value, service potential, non-cash-generating and specialised public assets, heritage, infrastructure and limitations. Explicit nonmonetisable outcomes.
- Obligations: contractual, provision, restoration, decommissioning, guarantee, contingent payment, settlement, fulfilment, transfer. Actuarial bridge: input/result references, pension, insurance, annuity, employee benefit and evidence; no mortality engine. Recoverability: recoverable amount, value in use, fair value less disposal costs, NRV, comparison, CGU reference and evidence; NRV is distinct from recoverable amount. Credit: expected cash shortfall, probability-weighted measurement, PD/LGD/exposure references, recovery assumption and result; no credit risk policy or impairment recognition.
- Fair value: principal/advantageous market references, market participant assumptions, orderly transaction evidence, highest and best use, observable/unobservable inputs, hierarchy, technique consistency and result. Hierarchy is not a quality score; accounting selects applicable basis.

### Cross-cutting logical groups
| Group | Preserved capability and controlling boundary |
|---|---|
| adjustments | Basis, sequence, validation, currency, inflation, condition, location, liquidity, marketability, control, transaction and transport cost inputs, double-count detection; no duplicate conversion arithmetic |
| calibration | Request/context, target, parameter bounds, objective, solver reference, convergence policy, result/residual/failure/evidence; generic solver external |
| scenarios | Identity, inputs, assumptions, probability, valuation, weighted result, comparison; no fabricated probabilities or risk scenario generation |
| sensitivity | Perturbations, single/multiple parameters, matrix, derivative, Greeks and result; explicit units and time convention |
| uncertainty | Source, range, estimation error, numerical bound, confidence interval reference, model/input uncertainty, propagation and disclosure; distinct meanings |
| numerical | Precision, rounding, context, backend reference, solver configuration, tolerance, convergence, approximation, seed and validation; reuse Common arithmetic |
| execution | Engine semantics, request/plan/context/budget/checkpoint/status/receipt/cancellation, batch/incremental, dependency tracking, invalidation and failure; Runtime owns scheduling |
| results | Amount, range, breakdown, component, currency, comparison, difference, explanation, warning, limitation, reference and validation |
| temporal | Effective, knowledge, calculation dates, forecast horizon, validity interval, consistency and historical context; Calendar owns time |
| historical | Model/input/assumption references, revision, reconstruction, comparison and restatement reference; no rewriting original result |
| provenance | Input/model/assumption lineage, external appraisal, adjustment and verification evidence, reproducibility manifest |
| governance | Model/valuation approval references, review, independent review, validation, conflict of interest, override and status; no approval enforcement |
| registry | Registration, lookup, discovery, capability/version/basis indexes, snapshot and overlay; no consumer registry or arbitrary executable extension |
| repository | Reader/writer, model/assumption/snapshot/revision readers, query/pagination/retention contracts; no database implementation |
| offline | Context, input snapshot, model package, local appraisal, manual valuation, availability and reconciliation; no network requirement for retained inputs |
| custom | Model/basis/input/parameter schema, validation, approved extension; no untrusted executable code |
| validation (partial) | Request, subject, basis, model, parameters, assumptions, market/contractual inputs, cash flows, currency, units, temporal, discount/growth rates and scenarios |

### Proposed regression obligations (not executed)
1. Unknown exercise style rejected. 2. Incompatible option model rejected. 3. Implied volatility nonconvergence explicit. 4. Swap leg currency mismatch rejected. 5. Published NAV distinct from calculated NAV. 6. Missing tranche priority unresolved. 7. Stablecoin peg not assumed. 8. Overlapping CVA/FVA risk detected. 9. FCFF/FCFE discount basis mismatch rejected. 10. Duplicate net debt adjustment rejected. 11. Missing commodity purity unresolved. 12. Missing resource reserve evidence unresolved. 13. Nonmonetisable heritage result explicit. 14. Actuarial result edition pinned. 15. NRV not substituted for recoverable amount. 16. Credit probabilities validated. 17. Hierarchy not inferred from source authentication alone. 18. Calibration residual and termination distinguished. 19. Scenario weights explicit. 20. Greek time units explicit. 21. Numerical bounds distinct from confidence intervals. 22. Cancellation does not publish complete result. 23. Historical result immutable. 24. Approval evidence not authorisation. 25. Offline missing model explicit. 26. Untrusted custom executable rejected. 27. Pagination continuation preserves snapshot identity.

No new canonical contracts, edges, packages or implementation admission. All 21 Valuation prerequisite routes remain open. Continue original at character 45001.


## B366 — Original feature confirmation: characters 45001–60000
Source: rust/crates/common/valuation/VALUATION-DESIGN.md, commit 20489782b237c1f0b01303cb5a7a3be3f03eb7d7, blob 3b1e0352940bf0e44552fb998ffdd1cf564eca36. Cumulative 60000/131076. Sections 6–13 and partial 14. Original inventory is logical, not file admission. Existing FC381–400 and FC467–469 control; no new edge or contract.

### Remaining inventory
validation: adjustments.rs, result.rs, validation_report.rs. integrity: canonical_representation.rs, digest_reference.rs, signature_envelope.rs, manifest_validation.rs, integrity_verification.rs. interoperability: canonical_schema.rs, schema_version.rs, valuation_exchange.rs, appraisal_exchange.rs, json.rs, csv.rs, standards_reference.rs, import.rs, export.rs. compatibility: legacy_business_valuation.rs, legacy_dcf.rs, legacy_option_pricing.rs, legacy_appraisal.rs, legacy_finance_calculations.rs, legacy_ifrs_measurements.rs, legacy_result_mapping.rs, migration_plan.rs, migration_report.rs. updates: model_update_package.rs, model_update_manifest.rs, compatibility_check.rs, staging.rs, verification.rs, activation.rs, rollback.rs, recovery.rs. diagnostics: missing_inputs.rs, stale_market_data.rs, conflicting_assumptions.rs, unsupported_measurement.rs, invalid_model_parameters.rs, numerical_instability.rs, convergence_failure.rs, valuation_disagreement.rs, incomplete_valuation.rs, diagnostic.rs. Each original group includes mod.rs. Integrity uses shared canonical encoding/digest and externally verified signature evidence; digest alone does not authenticate. Deployment, durable activation and rollback belong to external infrastructure. Compatibility is not a consumer registry.

Data inventory: README, schemas/{requests,results,models,assumptions,scenarios,snapshots}, model_definitions/{market,income,cost,financial_instruments,business,tangible_assets,intangible_assets,obligations,public_sector}, measurement_basis_definitions, model_capabilities, parameter_schemas, validation_policies, numerical_policies, standards_references, reference_calculations, sample_valuations, manifests, licenses. No fabricated production evidence or private data. Documentation groups: architecture, contracts, decisions, measurement_bases, model_registry, assumptions, market_approach, income_approach, cost_approach, financial_instruments, business_valuation, tangible_assets, intangible_assets, natural_resources, biological_assets, environmental, public_sector, obligations, fair_value, recoverability, actuarial_integration, numerical_correctness, uncertainty, historical_reproduction, model_governance, security, offline, interoperability, migration, verification, file_specifications.

Test groups: identity, foundation, measurement, inputs, assumptions, models, market_approach, income_approach, cost_approach, composite, discounting, curves, debt, equity, credit, derivatives, funds, structured, islamic_finance, digital_assets, business, tangible_assets, intangible_assets, commodities, biological_assets, natural_resources, environmental, public_sector, obligations, actuarial_bridge, recoverability, credit_measurement, fair_value, adjustments, calibration, scenarios, sensitivity, uncertainty, numerical, execution, temporal, historical, provenance, governance, registry, repository, offline, integrity, interoperability, compatibility, concurrency, recovery, conformance, property, fuzz, scale, integration, fixtures. Twelve benchmark subjects: model_resolution, input_validation, discounted_cash_flow, comparable_valuation, bond_valuation, option_valuation, curve_calibration, scenario_valuation, sensitivity_analysis, batch_valuation, historical_reproduction, concurrent_valuation. No benchmark results claimed.

### Identity and request/result semantics
Eleven original identifiers: ValuationId (permanent), ValuationRequestId, ValuationResultId, ValuationRevisionId (immutable), SubjectReference, ModelId, ModelVersion, AssumptionSetId, ScenarioId, EvidenceId, SnapshotId. Reuse shared primitives, scoped identity and revision semantics; no generic ID generator. Original illustrative ValuationRequest fields identity, subject, purpose, basis, context, inputs, assumptions, model_policy, numerical_policy. ValuationContext fields effective_at, known_at, currency, unit_of_account, optional jurisdiction, standards. ValuationModel illustrative definition/validate/evaluate methods; evaluate accepts ValidatedValuationRequest and CalculationContext. Result fields identity, request, model, basis, outcome, breakdown, uncertainty, evidence, limitations, reproducibility. These are not admitted Rust signatures. Explicit caller budget and pinned immutable inputs required; no implicit clock/network or changing market reads. Eight outcome meanings determined, estimated, range, conditional, partial, indeterminate, unsupported, failed; may be orthogonal to exactness and uncertainty, not necessarily a closed enum. Partial results identify omissions and must not masquerade as totals.

### Measurement bases
Seventeen original bases: historical cost, amortised cost, fair value, market value, current cost, replacement cost, reproduction cost, net realisable value, present value, value in use, fulfilment value, settlement value, transfer value, liquidation value, recoverable amount, current operational value, custom basis. Accounting selects applicable accounting basis; generic callers supply purpose and basis. Historical cost requires transaction evidence. Original hypothetical machine USD: historical cost 100000, carrying amount 65000 (external Accounting), market estimate 72000, value in use 85000, replacement cost 120000, liquidation estimate 45000. Distinct values coexist; no overwrite or automatic posting. Measurement basis contract and technique are distinct; no duplicate replacement cost algorithms.

### Market, income and cost approaches
Market V=M*X, with M compatible multiple and X corresponding measure (notation clarified because original variable labels missing). EV/EBITDA cannot be applied to net income as P/E. Comparables qualify industry, size, geography, financial condition, economic characteristics, transaction date, market conditions and ownership rights. Missing comparables do not justify 10x/15x defaults. Explicit adjustments and evidence, no arbitrary weights.
Income techniques: DCF, dividend discount, direct capitalisation, residual income, excess earnings, relief from royalty and extensible approved techniques. Periodic DCF sum CF_t/(1+r)^t plus TV_n/(1+r)^n, with explicit compatible time basis and valid discount factors. Financial Mathematics owns arithmetic; Valuation owns cash-flow/model applicability. Original educational output USD142857.14, forecast 40026, terminal 102831.14, rate 10%, growth 3%, five years; first-year cash flow absent in retrieved text. A first-year 10000 is consistent with perpetuity formula, not recovered input. Do not treat browser arithmetic as verified vector. Support irregular dates, negative cash flows, changing rates, multiple currencies with qualified conversion, finite resources and alternative terminal methods. Perpetuity convergence and no double counting terminal cash flows required. Cost approach starts V=RC-Dp-Df-De (replacement cost less physical deterioration, functional and economic obsolescence; final definition continues next batch). Compatible monetary basis, evidence and non-overlap required; no arbitrary floor or accounting depreciation substitution. Further original cost semantics pending.

### Proposed regression obligations (not executed)
1. Scoped identity collision rejected. 2. Distinct revision retained. 3. Model version pinned. 4. Missing input remains missing. 5. No live read during replay. 6. Knowledge cutoff excludes later evidence. 7. Missing jurisdiction not invented. 8. Unsupported method typed. 9. Indeterminate not zero. 10. Partial not complete. 11. Range not forced to midpoint. 12. Conditional assumptions retained. 13. Historical cost requires evidence. 14. Six machine measurements coexist. 15. Carrying amount not overwritten. 16. EV/EBITDA versus P/E mismatch rejected. 17. Missing comparables no defaults. 18. Comparable rights mismatch flagged. 19. DCF irregular dates use qualified Calendar. 20. Negative cash flows preserved. 21. Invalid perpetuity convergence rejected. 22. Terminal flow double count rejected. 23. Currency mismatch requires conversion evidence. 24. Overlapping deterioration adjustments rejected. 25. Digest not signature verification. 26. Untrusted model update not activated. 27. Budget exhaustion typed without publishing incomplete result.
All 21 Valuation prerequisite routes remain open. No Rust implementation, tests, benchmarks, consumer migration or D4 assessment performed. Accounting and Ledger Core untouched. Next offset 60001.


## B367 — Original feature confirmation: characters 60001–75000
Source: pinned commit 20489782b237c1f0b01303cb5a7a3be3f03eb7d7, blob 3b1e0352940bf0e44552fb998ffdd1cf564eca36. Sections 14 continuation, 15–30 and beginning of 31. Controlling canonical contracts and ownership decisions prevail.

### Cost, composite and discounting
Physical deterioration, functional and economic obsolescence must not overlap; valuation adjustments are not accounting depreciation. Asset lifecycle and depreciation schedules remain external. Composite example 120000*0.4 + 100000*0.4 + 90000*0.2 = 106000 USD. Explicit renormalisation only if permitted and remaining methods adequate; otherwise partial, conditional or indeterminate. Require compatible basis, date, currency and subject; no universal weights. Nine discount concepts: risk-free, equity, debt, WACC, credit spread, liquidity, inflation, currency and term structure. WACC = E/(D+E)*Re + D/(D+E)*Rd*(1-T); nonzero denominator, qualified tax treatment and capital structure, consistent rate and flow basis. No universal rates. Financial Mathematics owns arithmetic.
Six curve families: yield, discount, forward, inflation, credit, commodity forward. Published curves Market Data; reusable curve construction/interpolation Financial Mathematics; Valuation owns calibration applicability and composition. Pin objective, parameters, residuals, convergence, tolerances and model version. Failed calibration cannot be successful measurement.

### Instruments
Debt: fixed, floating, zero coupon, inflation linked, callable, puttable, convertible, perpetual and extensible registered instruments. P=sum(C/(1+y)^t)+F/(1+y)^n for conventional annual fixed coupons; settlement, accrued interest, day count, options and irregular flows explicit. Original illustrative 5% coupon, 7% yield, five years, displayed 918 USD omits face value; not a verified vector. Nine equity methods: observed price, dividend discount, DCF, residual income, P/E, P/B, adjusted NAV, sum of parts, liquidation. Rights and corporate actions external. Ten derivative families: currency forwards (parity/curves), commodity forwards (carry/curves), futures, European options (Black-Scholes/Black-76), American (lattice/numerical), Bermudan (discrete exercise), interest swaps, currency swaps, credit derivatives, structured derivatives. One authoritative pricing implementation per method; Risk consumes sensitivities. No duplicate distribution or solver algorithms.

### Business and resource profiles
Enterprise-to-equity example USD 1000000+150000+50000-300000-50000=850000. Adjustments depend on enterprise definition and claims; avoid duplicate cash/debt or minority interests. Merger execution, allocation, financing and restructuring external. Ten tangible profiles: land, buildings, machinery, vehicles, aircraft, ships, computers, household possessions, jewellery, artwork; market/income/cost/condition/appraisal evidence as applicable. No asset register. Intangible subjects patents, copyrights, trademarks, licences, software, databases, technology, brands, contractual rights. Seven techniques: relief from royalty, excess earnings, with-and-without, replacement, reproduction, comparables, income. Measurement does not establish accounting recognition.
Commodity V=Q*P*A with compatible quantity, unit price and justified adjustment. Preserve quality, purity, location, currency, delivery and market context. Original gold example 91.6% purity, 91.600g pure content and 7362.52 USD displayed; gross mass and price inputs omitted, so not a verified vector. Units owns conversion, Commodities characteristics, Market Data prices. No fabricated purity or price.
Biological profiles livestock, crops, forests, aquaculture; maturity, quantity, quality, yield, prices, transformation, harvest timing and selling costs supplied; no production or growth prediction engine. Natural resources mineral, petroleum, water, forests; supplied reserve evidence, extraction forecasts, costs, prices, restoration and economic life. No geological reserve estimation or fabricated reserves. Environmental carbon credits, allowances, renewable certificates, natural capital, ecosystem services: distinguish tradable rights from broader social/economic estimates; no automatic recognition.
Nine public profiles roads, bridges, hospitals, schools, water infrastructure, public transport, heritage, government land, utilities. Support current operational value, cost, service potential and applicable income/market methods; no forced profit-generating basis. Accounting selects applicable IPSAS/national requirements with Standards references. Obligations: loans, guarantees, contractual payments, restoration, decommissioning, provisions, contingent payments. Authoritative obligation lifecycle external; measurement only, no recognition/classification/presentation.
Actuarial supplies mortality, survival, longevity, claims distributions, projections and probability-weighted estimates; Valuation composes qualified results, not mortality tables, insurance risk or pension administration. Recoverability section begins RA=max(VIU,FVLCD) for applicable IAS 36; remaining requirements next batch. Do not treat missing component as zero or assume a complete comparison from incomplete evidence.

### Proposed regression obligations (not executed)
Composite exact example; missing method permitted renormalisation; mandatory missing method rejected; all methods missing; incompatible bases; negative/invalid weights per policy; zero WACC denominator; tax applicability missing; nominal-real mismatch; currency mismatch; calibration nonconvergence; historical curve edition; bond missing face value; irregular coupon; clean/dirty distinction; unknown exercise style; duplicate option pricing prevention; enterprise bridge exact example; duplicate debt adjustment; intangible recognition separation; commodity missing purity; incompatible unit price; unverified reserve; ecosystem estimate not financial asset; noncash public service potential; missing obligation evidence; actuarial result edition mismatch; deterioration double count. All 28 are design obligations only. No new contract, edge or admission.


## B368 — Original feature confirmation: recoverability through continuous measurement

Source: pinned commit 20489782b237c1f0b01303cb5a7a3be3f03eb7d7, blob 3b1e0352940bf0e44552fb998ffdd1cf564eca36, characters 75001–90000 of 131076. Sections 31 remainder, 32–45 and partial 46. The following preserves source capabilities subject to existing canonical contracts; refinements are proposed, not new admissions.

### Measurement composition
Recoverable amount under applicable IAS 36 requirements is max(VIU,FVLCD); original example 85000 and 78000 yields 85000. Carrying amount 100000 implies potential impairment 15000, with recognition, allocation, reversal and posting external. Require compatible subject, basis, currency and date; missing component is not zero; any permitted single-component conclusion needs explicit applicable policy and evidence. NRV = estimated selling price minus applicable completion and selling costs. Inventory costing FIFO/weighted average and movements external. Credit measurement composes supplied probability-weighted cash shortfalls and discounting; Risk owns PD, LGD and exposure modelling; Accounting owns ECL staging and recognition. No second IFRS 9 engine.

Fair-value input hierarchy: Level 1 applicable unadjusted active-market identical-item quotes; Level 2 other applicable observable inputs; Level 3 significant unobservable inputs. Assess significant inputs under applicable rules, not method name. Preserve market identity, participant assumptions, orderly transaction evidence, observable/unobservable inputs, significant adjustments, technique, hierarchy assessment, uncertainty and limitations. Reporting/disclosure external.

### Numerical and assumption contracts
Money(BigDecimal) remains authoritative; string-based JSON and six-decimal wire boundary do not constrain internal precision. Preserve eleven numerical categories: money, prices, interest rates, growth rates, quantities, discount factors, probabilities, transcendental functions, solvers, simulation, final monetary output. Exact decimal representation does not establish exact division, logs, exponentials, distribution evaluation or optimisation. Use approved shared arithmetic and explicit bounded approximations, no new floating-point arithmetic under controlling Common policy. Ten convergence controls: absolute/relative tolerance, iteration budget, versioned precision, verified convergence, typed nonconvergence, typed representation failure, invalid-domain rejection, instability diagnostics, approximation bounds. Runtime budgets explicit; no universal fixed solver ceiling.

Assumption evidence: identity, value, semantic type, source, effective date, scope, version, justification, approval reference where required. Ten examples: revenue growth, discount rate, inflation, useful life, residual value, credit recovery, commodity price, mortality, liquidity, royalty rate. Approval evidence is not approval authority. Forecasts and assumptions are not observations. Scenarios supplied externally, not generated as enterprise stress policy; probability weights validated and contexts compatible. No implicit normalisation. Sensitivity supports single/multiple parameters and model derivatives; preserve base model, changed assumptions, precision. Original 5x5 perpetuity matrix rates 8/10/12/14/16%, growth 0/1/2/3/4%; implies next-period cash flow 10000 (inferred, omitted input), V=CF1/(r-g), require applicable convergence and positive discount base. At 10%/3% yields 142857.142857...; not an independently recovered fixture. Distinguish input uncertainty, model uncertainty, numerical error, scenario variation and statistical confidence intervals. Original ranges 60000–140000 and 80000–120000 hypothetical, not confidence intervals. Quantisation must not claim a unique result when enclosure spans rounding boundaries.

### Registry, history and execution
Twelve model metadata groups: identity, immutable version, supported subjects, compatible bases, input schema, parameter schema, mathematical domain, approved dependencies, verification, limitations, governance status (approved/experimental/deprecated/withdrawn), compatibility. Compatibility means schema/method contracts, not a registry of named consumers. Declarative extensions compose approved operations; arbitrary executable code is not trusted. Distinguish effective, knowledge and calculation dates, model version and snapshot. December original reproduction excludes January publication; retrospective December measurement with later knowledge is a distinct result. No silent replacement.

Original reproducibility manifest has 21 fields: valuation identity, revision, subject, basis, model identity/version, effective/knowledge/calculation dates, market snapshot, contractual inputs, financial information, assumption revision, standards, numerical backend, precision, solver configuration, simulation seed where applicable, adjustment evidence, lineage, integrity references. Replay retained evidence, not latest market data; disclose lawful retention/licensing limitations. Digest is not authentication. Seed alone insufficient: preserve approved algorithm/version and stream semantics where applicable.

Nine execution stages: request, immutable input resolution, validation, model selection, planning/budget, evaluation, result verification, evidence generation, result return. Individual/batch/incremental measurement supported; scheduling, distributed jobs, durable storage and access control external. Incremental invalidation uses explicit dependency evidence, never a named consumer registry. Continuous measurement at supported minute/hour/day/month/year does not require period close, but accounting controls remain external. Market update may create new valuation without journal entry. Partial section 46 confirms journal creation, balancing, debit/credit validation, ordering, hash chains, reversal, balances, atomicity and idempotency are external financial recording responsibilities; remaining text to confirm next batch.

### Proposed regression obligations (not executed)
1. Compatible recoverability example returns 85000. 2. Missing recoverability component not zero. 3. Incompatible measurement contexts rejected. 4. NRV costs not double counted. 5. Inventory costing not duplicated. 6. Credit probability outside domain rejected. 7. Credit staging not inferred. 8. Hierarchy based on significant inputs not method name. 9. Adjusted quote not automatically Level 1. 10. Money precision retained beyond wire scale. 11. Approximation not labelled exact. 12. Budget exhaustion typed. 13. Nonconvergence not success. 14. Invalid numerical domain rejected. 15. Assumption revision pinned. 16. Forecast not observation. 17. Scenario probabilities validated. 18. Incompatible scenarios rejected. 19. Sensitivity base unchanged. 20. Perpetuity outside convergence domain rejected. 21. Hypothetical range not confidence interval. 22. Ambiguous rounding disclosed. 23. Model version immutable. 24. Untrusted executable extension rejected. 25. Future knowledge excluded from original replay. 26. Retrospective measurement distinct. 27. Retention limitation disclosed. 28. Replay never queries latest data implicitly. 29. Incremental result agrees with full evaluation under same inputs. 30. Market update does not post journal.

No new canonical contracts, dependency edges, implementation admission or migration prerequisites. All 21 Valuation routes remain open. Accounting and Ledger Core unchanged. Next source offset 90001.


## B369 — Original feature confirmation: integration and operational architecture
Source pinned commit 20489782b237c1f0b01303cb5a7a3be3f03eb7d7, blob 3b1e0352940bf0e44552fb998ffdd1cf564eca36, characters 90001–105000 of 131076. Sections 46 remainder, 47–59 and partial 60. Source relationships are semantic boundaries, not approved edges or named consumer registrations.

### Integration boundaries
Ledger recovery remains external. A measurement is evidence, not a transaction; never mutate balances. Accounting retains recognition, derecognition, classification, basis selection, journal construction, disclosures and presentation. Twelve original integration examples: initial/subsequent measurement, fair value, impairment, inventory write-down, financial instruments, leases, provisions, employee benefits, business combinations, foreign currency and public-sector measurement. Market Data supplies immutable observation references, not implicit live queries: bond price, published yield curve, volatility, property transaction, commodity quotation, inflation and FX. No provider connections, observation registry or price database. Financial Mathematics owns PV, FV, compound interest, annuities, effective interest, discount factors, rate conversion and yield-solving primitives; Valuation owns methodology, input interpretation and measurement result. Generic numerical/statistical algorithms shared under existing contracts. Historical dcf.rs, irr.rs and time_value.rs migration remains external evidence, not a fresh audit. Risk owns limits, VaR, expected shortfall, credit portfolios, liquidity policies and regulatory capital; shared pricing implementation. Investment owns holdings, portfolios, acquisition and performance; Treasury owns funding, liquidity, hedging, debt and cash management. No book-specific pricing engine.

### Standards and offline
Eighteen original references: IVS, IFRS 13/9/3, IAS 2/16/36/38/40/41/19/37, IFRS 16/17, IPSAS 41/46, AAOIFI and national frameworks. Versioned metadata from Standards; applicable policy supplied externally. No certification claim, undocumented interpretation or reproduction of entire standards. Nine offline operations: DCF, manual appraisal, bond with supplied inputs, historical replay with retained model and inputs, household estimates, local business measurement, scenarios, sensitivity and model validation. Remote observations external acquisition or offline import. Explicit stale/missing evidence; offline is not live. Intelligence examples: unusual values, unrealistic forecasts, model disagreement, wealth changes, potential impairment indicators, missing inputs, sensitivity, stale valuations, purchasing and investment analysis. Diagnostics are evidence not automatic conclusions or approvals. OCR+ candidate inputs from appraisals, property documents, asset registers, financial statements, supplier quotations, insurance reports and historical books; validate semantics and provenance, not merely extraction confidence. External appraisal retains author, date, method, qualifications, evidence and limitations; reference is not proof of authenticity. No OCR engine.

### Security, concurrency and scale
Eleven threats: manipulated inputs, fabricated prices, unauthorised assumption changes, malicious model packages, numerical denial of service, tenant leakage, historical tampering, unauthorised model replacement, hidden assumptions, biased comparables and confidential leakage. Validate evidence, pin revisions, require external authentication/approval/isolation evidence, bound execution, preserve selection and review lineage. Safe Rust forbid unsafe_code; no cryptography, key management, authentication, RBAC, ABAC or zero-trust duplication. Digest is not authentication. Governance references record approval evidence, not authority.
Ten concurrency cases: changing market data, model updates and assumption changes must not affect pinned execution; duplicate requests use scoped idempotency; worker failure external recovery; cancellation explicit; isolate failed batch item; storage unavailable never claim durable completion; budget exhaustion typed; organisation failures isolated externally. Proposed refinement: same scoped request identity and same canonical inputs may replay; different inputs conflict or explicit new revision, never overwrite. Pure evaluation does not promise durable exactly-once execution. Five deployment profiles mobile, desktop, self-hosted, enterprise, distributed; no assumption of unlimited memory, electricity or connectivity. Streaming inputs, bounded memory, incremental execution and cancellation; explicit CPU/memory/storage/network/time/concurrency budgets supplied by runtime, no universal asset/instrument/currency/model/organisation/scenario ceilings. No allocation based on untrusted counts. Physical limits typed. Deterministic partition/reduction where method supports it; no unsupported partial result promoted to complete.

### Dependency evidence
Original business example eight dependencies: financial statement snapshot, revenue assumptions, operating margin assumptions, capital expenditure assumptions, working capital assumptions, discount curve, terminal method and currency conversion references. Generic immutable dependency references and revisions, not named consumer registry. External application evaluates invalidation; recompute only affected derived results; historical approved measurements preserved. Changes in dependency evidence may produce new result revision, never mutate prior evidence. Section 60 begins database-neutral repository contracts; remainder pending. No storage implementation admitted.

### Proposed regression obligations (not executed)
1. Measurement cannot mutate balances. 2. No implicit live query. 3. Market snapshot immutable. 4. Shared pricing semantics. 5. Unknown framework edition explicit. 6. No automatic compliance claim. 7. Offline DCF with retained inputs. 8. Missing offline observation not zero. 9. Stale observation labelled. 10. OCR candidate not verified fact. 11. Appraisal provenance retained. 12. Intelligence diagnostic not approval. 13. Unauthenticated package rejected at trust boundary. 14. Digest alone not authentication. 15. Unauthorised assumption revision rejected. 16. Concurrent model update does not change execution. 17. Same request identity with different input conflicts. 18. Cancellation not complete. 19. Batch failure isolated. 20. Storage failure not durable success. 21. Budget exhaustion typed. 22. Untrusted count cannot force allocation. 23. Unrelated dependency change does not invalidate result. 24. Historical result unchanged after recomputation.

No new canonical contracts, edges or implementation admission. All 21 Valuation prerequisite routes remain open. Accounting and Ledger Core unchanged. Next offset 105001.

## B370 — Original feature confirmation: characters 105001–120000
Source: pinned commit 20489782b237c1f0b01303cb5a7a3be3f03eb7d7, blob 3b1e0352940bf0e44552fb998ffdd1cf564eca36. Sections 60–67 (partial). FC381–400 and FC467–469 remain controlling; no new edges or contracts.

Storage-neutral contracts preserve immutable results, model editions, assumptions, historical queries, snapshots, revisions, pagination and retention. Storage adapters own durability; no database, cache, event bus or sync engine. Pagination uses explicit budgets and stable snapshot cursors, never silent truncation. Retention restrictions yield explicit reproduction limitations.

Original error vocabulary (semantic inventory, not admitted enum): UnknownValuation, UnknownSubject, UnknownModel, UnknownModelVersion, UnknownMeasurementBasis, UnknownAssumptionSet, UnknownScenario, UnknownCurrency, UnsupportedSubject, UnsupportedMeasurementBasis, UnsupportedModel, IncompatibleModel, InvalidRequest, InvalidSubject, InvalidInput, InvalidParameter, InvalidAssumption, InvalidCashFlow, InvalidDiscountRate, InvalidGrowthRate, InvalidProbability, InvalidQuantity, InvalidCurrency, InvalidUnit, InvalidTimestamp, InvalidForecastHorizon, InvalidAdjustment, InvalidComparable, InvalidWeight, InvalidNumericalPolicy, MissingInput, MissingMarketObservation, MissingContractualInformation, MissingFinancialInformation, MissingAssumption, MissingEvidence, StaleMarketObservation, ConflictingInputs, ConflictingAssumptions, IncompatibleCashFlows, CurrencyMismatch, UnitMismatch, TemporalMismatch, DivisionByZero, InvalidMathematicalDomain, NumericalInstability, CalibrationFailure, ConvergenceFailure, ApproximationToleranceExceeded, IndeterminateValuation, IncompleteValuation, ResourceBudgetExceeded, ExecutionCancelled, ModelNotApproved, LicensingRestriction, IntegrityFailure, StorageFailure, SnapshotUnavailable, CompatibilityFailure. Stable machine-readable meanings, localisation external, no zero substitution; distinguish failed execution from valid indeterminate measurement and external storage failure from calculation failure.

Eleven Book examples (Personal, Household, Community, Sole Trader, Company, Government, Nonprofit, Financial Institution, International Organisation, Agricultural organisation, Future Books) are migration evidence only. No Book registration, entitlement, or reverse dependency.

Migration inventory: capital_valuation valuation.rs reusable methodology; dcf.rs split arithmetic, measurement and project decisions; appraisal.rs appraisal methods; time_value.rs and irr.rs Financial Mathematics; payback.rs arithmetic and specialist decision; capital_budgeting.rs investment decisions; capital_returns.rs performance; allocation.rs capital allocation; acquisition_financing.rs corporate finance; corporate_events.rs corporate events; growth.rs growth and forecast ownership; merger.rs merger orchestration; risk_return.rs Risk/Investment; queued.rs Runtime; lib.rs compatibility. market_risk/options.rs validated kinds, temporal semantics, precision, shared pricing. Finance discounting.rs, internal_rate_return.rs, net_present_value.rs, payback_period.rs migrate externally. IFRS instruments.rs, provisions.rs, lease_accounting.rs, share_based.rs retain accounting rules, consolidate reusable primitives only. No removal until audited replacement and compatibility established; no consumer audit prerequisite for independent provider readiness.

18 original invariants: identity, subject integrity, basis integrity, model integrity, numerical correctness, assumption integrity, temporal correctness, currency correctness, unit correctness, determinism, uncertainty, missing data, revision integrity, provenance, security, recovery, non-duplication, ledger integrity. External authorisation and durable recovery are integration qualification, not local guarantees.

27 verification suites: measurement bases, Money precision, discounting, business valuation, composite, bonds, options, derivatives, curves, property, commodities, intangibles, public sector, recoverability, assumptions, numerical, scenarios, sensitivity, historical, offline, concurrency, security, recovery, property testing, fuzz, scale, integration. Independent reference calculations, inherited regression and differential tests required; measured benchmarks only. Integration suite external; independent conformance uses generic fixtures.

Original V1–V43 disposition: V1 governance collective; V2 legacy audit and V3 consumer audit migration evidence; V4 foundation reconciliation and V5 ownership collective; V6 identity, V7 bases, V8 numerical, V9 immutable inputs, V10 registry, V11 market, V12 income, V13 cost, V14 composite, V15 discounting, V16 curves, V17 debt, V18 equity, V19 option pricing, V20 derivatives, V21 business, V22 tangible, V23 intangible, V24 commodity, V25 biological/natural resources, V26 environmental, V27 public sector, V28 obligations, V29 actuarial, V30 recoverability, V31 fair value, V32 calibration, V33 scenarios/sensitivity, V34 uncertainty, V35 historical, V36 provenance/governance, V37 offline/repository are conditional provider design work under canonical contracts, with external adapters and legacy migration separated. V38 capital valuation migration, V39 Finance/Risk migration, V40 Accounting/reporting integration external; V41 ledger isolation provider boundary plus external integration; V42 concurrency/recovery/scale split local and runtime qualification; V43 independent acceptance final. Original order is not dependency graph or implementation admission.

Partial section 67 six 100% targets: approved model contract coverage, material assumption traceability, authoritative monetary output compliance, historical model version identification, reproducibility under retained contracts, applicable reference-model tests passing. Denominators must be pinned and exclusions disclosed; no claim achieved.

Proposed regression obligations (not executed): stable snapshot pagination; unavailable snapshot; retention restriction; storage failure after computation; unknown model edition; unsupported basis; missing input versus zero; conflicting assumption; invalid probability; currency mismatch; unit mismatch; temporal mismatch; division by zero; calibration failure; tolerance exceeded; cancellation; exhausted budget; unapproved model; licensing restriction; integrity failure; compatibility failure; independent consumer fixture; legacy correct result preserved; documented correction of legacy defect; ledger mutation prohibited. All 21 prerequisite routes remain open.


## B371 — Final original-source closure and acceptance disposition

Source: pinned commit `20489782b237c1f0b01303cb5a7a3be3f03eb7d7`, blob `3b1e0352940bf0e44552fb998ffdd1cf564eca36`, characters 120001–131076, EOF confirmed. All 74 original numbered sections have now been inspected across B363–B371. This is feature confirmation, not a fresh implementation audit. The original historical 10/15 progress and proposed package/tree are superseded by the current 17-document reconciliation inventory and ADR-003/R1 internal-module default; no package or edge is admitted.

### Acceptance targets (original sections 67–68)
Seven 100% targets: approved model contract coverage; material assumption traceability; authoritative monetary output compliance; historical model version identification; reproducibility under retained execution contracts; applicable reference-model tests passing; numerical tolerance compliance for successful supported executions. Eleven zero targets: silent invalid-input substitutions; fabricated market observations; undocumented default assumptions; unauthorised model replacements; unintended historical overwrites; duplicate financial mathematics engines; duplicate accounting engines; duplicate Ledger Core implementations; unsafe crate-owned Rust; arbitrary hardcoded economic-resource limits; mandatory commercial valuation providers.

Define denominators from the approved versioned capability inventory, including unsupported and untested capabilities explicitly; an empty denominator is not a pass. Reproduction claims are conditional on retained lawful evidence and compatible execution contracts. Successful execution cannot hide nonconvergence or incomplete evidence. A defensible estimate need not equal an eventual transaction price. Measure methodology, input integrity, numerical accuracy and limitations rather than promising future prices.

Every admitted file contract retains the original 25 headings: PURPOSE, STATUS, SCOPE, NON_SCOPE, PUBLIC_CONTRACTS, DEPENDENCIES, INVARIANTS, DATA_MODEL, ALGORITHMS, FORMULAE, MODEL_ASSUMPTIONS, MODEL_APPLICABILITY, NUMERICAL_SEMANTICS, TEMPORAL_SEMANTICS, ERROR_SEMANTICS, SECURITY, CONCURRENCY, RESOURCE_MANAGEMENT, PROVENANCE, UNCERTAINTY, INTEROPERABILITY, COMPATIBILITY, VERIFICATION, ACCEPTANCE_CRITERIA, FREEZE_CRITERIA. Inapplicable headings require explicit rationale. Logical inventory does not authorise additional files beyond canonical contracts. No placeholder algorithms or fabricated success.

### Original 32 D4 criteria — controlling disposition
P = independent provider obligation; C = collective foundation qualification; M = external migration evidence; F = final independent acceptance. These are classifications, not passes.

| # | Original criterion | Route |
|---|---|---|
|1|Repository governance inspection|C|
|2|Existing valuation source audit|M|
|3|Valuation consumer audit|M|
|4|Reconcile all common foundation designs|C|
|5|Approve acyclic dependency graph|C|
|6|Canonical valuation identities|P|
|7|Measurement basis contracts|P|
|8|Exact monetary and numerical contracts|C|
|9|Input snapshot architecture|P|
|10|Assumption governance|P|
|11|Model registry and versioning|P|
|12|Market approach specifications|P|
|13|Income approach specifications|P|
|14|Cost approach specifications|P|
|15|Composite valuation specifications|P|
|16|Financial instrument model specifications|P|
|17|Business valuation specifications|P|
|18|Physical and intangible asset specifications|P|
|19|Public-sector valuation specifications|P|
|20|Obligation and actuarial integration|C|
|21|Fair-value measurement contracts|P|
|22|Recoverability contracts|P|
|23|Calibration and convergence specifications|P|
|24|Uncertainty and sensitivity contracts|P|
|25|Historical reproduction|P|
|26|Security and model governance|P|
|27|Offline and persistence contracts|P|
|28|Accounting integration|M|
|29|Ledger Core isolation|C|
|30|Existing calculation migration plan|M|
|31|Individual file design contracts|P|
|32|Independent verification and D4 assessment|F|

Totals P21 C6 M4 F1. P includes provider-side evidence validation and storage-neutral semantics, not security enforcement or adapter implementation. C includes shared monetary and numerical qualification; P still owns model-specific correctness. M cannot gate independent provider readiness solely because a named consumer has not migrated. F requires independent evidence and owner approval; checklist selection is not verification.

### Closure and remaining gates
Original sections 70–74 retain institutional purpose, historical verification limitations and future architecture. Historical partial source audits remain migration evidence, not claims of current completeness. Original proposed `vimbai_valuation` standalone package is not approved. Valuation owns economic measurement under a specified basis, not observation acquisition, generic arithmetic, statistical estimation, actuarial projection, accounting recognition or ledger recording. Support offline mobile through distributed infrastructure using explicit budgets and generic consumer-independent contracts. No consumer registry, reverse dependency, mandatory provider or entitlement check.

Individual design consolidation complete for the retained baseline and original feature inventory; collective consistency, final signature binding, canonical precedence, cross-reference verification and owner freeze approval remain outstanding. All 21 valuation prerequisite routes remain open; no Rust tests or benchmarks executed. Preserve FC001–487, OVL001–300, CO01–20, DA01–36 and 126 G3 routes unchanged. Accounting and Ledger Core unchanged. Next specialist: Actuarial, consolidate existing archive evidence before targeted original-source confirmation.
