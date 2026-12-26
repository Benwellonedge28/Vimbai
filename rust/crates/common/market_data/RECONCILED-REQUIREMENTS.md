> **Second half of the design, not a rival to it.** [MARKET-DATA-DESIGN.md](RECONCILED-REQUIREMENTS.md) governs the scope, file paths and module layout. This file adds the reconciled requirements, interfaces and acceptance cases. Any "authoritative", "replacement" or "candidate" wording below describes an earlier proposal. Paths beginning `common/rust/crates/common/` were moved; see [where each file went](../docs/MOVED-FILES.md).

# Market Data — authoritative reconciliation draft (B352)

Status: consolidated archive baseline; original feature confirmation pending. Not frozen, not D4, no implementation admission. Repository target 20489782b237c1f0b01303cb5a7a3be3f03eb7d7; original blob bae53cddb130fea9e866167b79fc828ba6ac73ac awaits fresh confirmation.

## Controlling requirements
CO-18 / DA-33; OVL-050/052/066/105/151/200; XO-52. Preserve FC-363–380 and all existing graph and gate statuses. Root-internal semantic module by default under ADR-003/R1; no new package or edge. Consumer-independent pure contracts: no registrations, book lists, acquisition, persistence, authentication, posting or commercial policy. Market Data owns observation identity, provenance, revision, quote semantics, eligibility and selection. Currency owns conversion, Calendar time, Units measurement, Financial Mathematics fitted curves, Statistics estimation, Valuation measurement; Banking approval under ADR-012 and Accounting translation policy are external. Runtime supplies budgets; no implicit clock or network. Safe Rust, exact Money, rational conversions, explicit bounded approximations and no new floating-point arithmetic under controlling Common policy. No implicit parity, zero, interpolation, freshness threshold or arrival-order winner. Preserve original source precision and immutable evidence; digest is not authentication. Explicit unavailable, stale, ambiguous, invalid and incomplete outcomes. Negative prices only under valid quote convention; FX strictly positive. Historical cutoff filters effective and knowledge times independently. No consumer migration prerequisite for independent provider readiness. Legacy evidence below is historical, not a current status override. All candidate signatures and prerequisites remain unadmitted.

## Canonical Market Data signatures (retained B131 extract)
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


## Existing work package details (Market Data only)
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



---

## Retained evidence: specifications/market_data/MARKET-OBSERVATION-SELECTION-CONTRACT.md

# Market Observation Selection Contract

Batch 45 — proposed design contract; not implemented or D4-qualified.

## Traceability
CO-18 / DA-33; OVL-050, OVL-052, OVL-066, OVL-105, OVL-151, OVL-200. Existing register identifiers retained. Repository baseline a8b5ac33941a5a008718c45c6771f0d78de503d3; original specialist design blob bae53cddb130fea9e866167b79fc828ba6ac73ac; opening sections inspected only.

## Inputs
Immutable observation ID, subject, quote kind, currency and unit references, source, observed/published/acquired times, revision lineage and selection policy. All references resolve against explicitly supplied immutable snapshots.

## Operation and output
Return selected observation with evidence or explicit ambiguity/unavailability. Filter by knowledge cutoff before applying versioned priority. Preserve conflicting quotes. Canonical result includes snapshot identifiers, policy edition, provenance and typed status. No network, database writes or implicit wall-clock access.

## Failure contract
Reject invalid pair orientation, nonpositive FX rate, missing required timestamps or incompatible units. No implicit zero, parity, freshness threshold or interpolation. Resource exhaustion returns explicit failure without partial authoritative results; caller supplies resource policy.

## Dependency and ownership
Currency and Units own identities; Calendar owns time; Financial Mathematics owns interpolation; Banking approval remains separate under ADR-012. No reverse dependency from root into specialist implementation. No new candidate file identifiers allocated by this supplement.

## Acceptance and verification
Test late correction, stale quote, equal-priority conflict, reciprocal direction, grade mismatch and input permutation. Verify canonical bytes across locales and supported platforms, checked resource bounds, and unchanged historical results after snapshot update. Tests are required, not executed.

## Migration gate
Inventory actual consumers, compare complete original specialist design, approve interface and dependency graph, then implement and run conformance tests before retiring any compatibility path.


## Batch 66 — Temporal and historical qualification

TC-02/07 require observation and publication cutoffs, deterministic tie-break and immutable revisions. Missing publication cannot be inferred.


---

## Retained evidence: specifications/market_data/OBSERVATION-PROVENANCE.md

# Market observation provenance

Status: proposed normative design; not source verification or approved API. Governing Common ownership and exact numerical specifications apply.

## Identity and temporal model
An observation binds provider namespace, source record identity, revision, instrument or commodity identity, quote basis, effective instant, publication instant, receipt instant and original evidence digest. Equal numeric values are not identity equivalence. Corrections append revision lineage; conflicting revisions remain unresolved. As-known queries exclude records published or received after the specified cutoff according to the declared policy. Effective time alone is insufficient.

## Quote semantics
Retain bid and ask separately, currency, quantity basis, settlement convention and original representation. Midpoint is a derived value (bid+ask)/2 only under an explicit policy; it is not an observed trade. Directed FX rates bind numerator and denominator currencies; inversion requires nonzero rate and exact rational or bounded decimal evidence. Negative prices are permitted when the instrument and quote convention allow them. Curve observations are not fitted curves: fitting belongs to Financial Mathematics. Missing values are not zero.

## Eligibility and selection
Caller supplies freshness, source priority, permitted observation kinds, cutoff and tie policy. Return candidate references, exclusions and reasons. Unresolved conflicting equal-priority observations cannot silently become selected. An observation is not an approved accounting exchange rate; Banking and Accounting retain their respective approval and recognition responsibilities. No network is required to evaluate a supplied dataset.

## Portability and acceptance
Portable datasets bind schema edition, record identities, original evidence and manifest digests. Streaming verification must distinguish partial from complete. Test conflicting revisions, late publication, inverted currency pairs, missing quote basis, bid 99 and ask 101, stale observations under supplied policy, truncated datasets and deterministic selection. Resource exhaustion returns incomplete or failed status. No hardcoded market freshness limits or floating-point arithmetic.


## Batch 67 — Reference lifecycle reconciliation

Observation revisions preserve original source and knowledge cutoff; catalogue activation does not overwrite observations.

See `assurance/REFERENCE-DATA-LIFECYCLE-QUALIFICATION.md` under Common for RD-01–12 and release gates.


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

## Retained evidence: assurance/MARKET-DATA-ORIGINAL-CLOSURE-REVIEW.md

# Market Data — original closure review (Batch 88)

Proposed design, not D4. Fresh retrieval: rust/crates/common/market_data/MARKET-DATA-DESIGN.md at a8b5ac33941a5a008718c45c6771f0d78de503d3, blob bae53cddb130fea9e866167b79fc828ba6ac73ac. Opening 15,000 characters reviewed; embedded historical commit 5dee2ba5ac2c3365464422ec540243aaed6d05e4 is not fresh consumer evidence. Original design reports fixed eleven-currency USD-base table, missing timestamps and provenance, zero fallback, fixed rounding and 2,000-record portfolio retrieval. Reinspect consumers before migration.

## Ownership and traceability
Traceability is CO-18 / DA-33 and OVL-050/052/066/105/151/200 from MARKET-OBSERVATION-SELECTION-CONTRACT. No status changes. Market Data owns immutable observation identity, quote kind, source, revision, quality and deterministic selection; Currency, Units, Calendar and instrument/commodity foundations own referenced semantics. Financial Mathematics owns curve construction; Valuation owns measurement; Accounting owns rate purpose; Banking approval under ADR-012 remains separate. Integrations acquires, Platform Events delivers, Database persists, Sync replicates, Security authenticates. No network client, ledger or accounting engine in pure foundation.

## Selection contract
Inputs include subject, base/quote orientation, unit, venue, source, observation/publication/acquisition times, revision lineage, snapshot, knowledge cutoff and versioned selection policy. Filter eligible observations before applying policy. Equal-priority conflicting values return ambiguity; no arrival-order tie-break. Preserve raw precision and source licensing; do not imply manual entry is independently verified. Distinguish published curve from constructed curve and observed price from model estimate. No implicit clock, rate, interpolation or freshness threshold. Streaming transport handles sequence gaps and backpressure; semantic validation handles duplicates and conflicting revisions. Offline selection uses pinned snapshots and explicit staleness status. Historical reproduction records policy and selected observation IDs, not merely numerical result.

## Acceptance vectors (proposed, not executed)
| Case | Expected result |
|---|---|
| EUR/USD 1.25 | Reciprocal USD/EUR 0.8 with derived provenance |
| Zero or negative FX rate | Reject |
| Missing quote | Unavailable, never parity or zero |
| Equal-priority conflicting quotes | Ambiguous |
| Input permutation | Identical selection result |
| Correction published after cutoff | Excluded from historical selection |
| Offline stale quote | Explicit stale status under declared policy |
| Price per tonne versus kilogram | Require validated conversion |
| Different commodity grades | No implicit substitution |
| Published versus fitted curve | Distinct provenance and type |
| Duplicate stream message with altered payload | Conflict, not overwrite |
| Resource budget exhausted | Typed incomplete/failure, no authoritative partial result |

## Migration gates
Reinspect treasury FX, investment monitoring and Common FX consumers; quarantine hardcoded rates from authoritative posting, preserve legacy historical evidence, migrate to sourced snapshots and approved policy. Verify source licensing, canonical decoding, deterministic selection, independent replay, dependency admission and all existing candidate file prerequisites before D4. No tests executed; no new FC or dependency edges. Ledger Core unchanged.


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

## Retained evidence: assurance/INDIVIDUAL-MARKET-DATA-PREREQUISITES.md

# Batch 160 — Market data prerequisites

Archive-based assessment; no fresh source. All anchors remain open.

## FC-366 — Common encoding

Original: | FC-366 `src/market_data/datasets/portability.rs` | Common encoding → provider candidate: FC-118 src/encoding/mod.rs | None | Bind exact export of FC-118 `src/encoding/mod.rs`; prove Common encoding semantics with valid and invalid input; compile consumer with declared features. |

Candidate FC-092 `src/encoding/canonical/decimal.rs`. Canonical decimal encoding is one constituent; require edition, framing, ordering and text contracts before portable dataset bytes are qualified. Acceptance: typed failures, explicit resource budget, independent vectors and consumer compilation; original facade remains subject to qualification.

## FC-366 — digests

Original: | FC-366 `src/market_data/datasets/portability.rs` | digests → provider candidate: FC-113 src/cryptography/digest/mod.rs | None | Bind exact export of FC-113 `src/cryptography/digest/mod.rs`; prove digests semantics with valid and invalid input; compile consumer with declared features. |

Candidate FC-089 `src/cryptography/hashing/verification.rs`. Verify digest over exact edition-bound bytes; mismatch fails; matching digest is not source authentication. Acceptance: typed failures, explicit resource budget, independent vectors and consumer compilation; original facade remains subject to qualification.

## FC-367 — Currency

Original: | FC-367 `src/market_data/exchange_rates/authority.rs` | Currency → provider candidate: FC-167 src/currency/mod.rs | 109 | Bind exact export of FC-167 `src/currency/mod.rs`; prove Currency semantics with valid and invalid input; compile consumer with declared features. |

Candidate FC-160 `src/currency/conversion/rates.rs`. Require validated directional positive rate; market observation selection remains Market Data; no assumed unity for missing pairs. Acceptance: typed failures, explicit resource budget, independent vectors and consumer compilation; original facade remains subject to qualification.

## FC-370 — Common identifiers

Original: | FC-370 `src/market_data/observations/identity.rs` | Common identifiers → provider candidate: FC-135 src/primitives/identifiers/mod.rs | 103, 109 | Bind exact export of FC-135 `src/primitives/identifiers/mod.rs`; prove Common identifiers semantics with valid and invalid input; compile consumer with declared features. |

Candidate FC-053 `src/primitives/identifiers/representation.rs`. Separate observation, source and revision identities; conflicting content under one revision fails. Acceptance: typed failures, explicit resource budget, independent vectors and consumer compilation; original facade remains subject to qualification.

## FC-370 — Financial Instruments

Original: | FC-370 `src/market_data/observations/identity.rs` | Financial Instruments → provider candidate: FC-286 src/financial_instruments/mod.rs | 103, 109 | Bind exact export of FC-286 `src/financial_instruments/mod.rs`; prove Financial Instruments semantics with valid and invalid input; compile consumer with declared features. |

Candidate FC-285 `src/financial_instruments/identity/registry.rs`. Resolve instrument identity against explicit registry edition; ticker alone is insufficient. Acceptance: typed failures, explicit resource budget, independent vectors and consumer compilation; original facade remains subject to qualification.

## FC-372 — Common temporal

Original: | FC-372 `src/market_data/observations/time.rs` | Common temporal → provider candidate: FC-142 src/temporal/mod.rs | 109 | Bind exact export of FC-142 `src/temporal/mod.rs`; prove Common temporal semantics with valid and invalid input; compile consumer with declared features. |

Candidate FC-076 `src/temporal/instant.rs`. Preserve observation and receipt instants independently; reject invalid or missing required timestamps. Acceptance: typed failures, explicit resource budget, independent vectors and consumer compilation; original facade remains subject to qualification.

## FC-372 — Calendar

Original: | FC-372 `src/market_data/observations/time.rs` | Calendar → provider candidate: FC-190 src/calendar/mod.rs | 109 | Bind exact export of FC-190 `src/calendar/mod.rs`; prove Calendar semantics with valid and invalid input; compile consumer with declared features. |

Candidate FC-188 `src/calendar/intervals/boundaries.rs`. Explicit interval boundaries and market session context; no implicit timezone or holiday assumptions. Acceptance: typed failures, explicit resource budget, independent vectors and consumer compilation; original facade remains subject to qualification.

## FC-376 — Currency

Original: | FC-376 `src/market_data/quotes/normalisation.rs` | Currency → provider candidate: FC-167 src/currency/mod.rs | 101, 109 | Bind exact export of FC-167 `src/currency/mod.rs`; prove Currency semantics with valid and invalid input; compile consumer with declared features. |

Candidate FC-166 `src/currency/identity/registry.rs`. Resolve both quotation currency identities before normalisation; unknown currency fails. Acceptance: typed failures, explicit resource budget, independent vectors and consumer compilation; original facade remains subject to qualification.

## FC-376 — Units

Original: | FC-376 `src/market_data/quotes/normalisation.rs` | Units → provider candidate: FC-176 src/units/mod.rs | 101, 109 | Bind exact export of FC-176 `src/units/mod.rs`; prove Units semantics with valid and invalid input; compile consumer with declared features. |

Candidate FC-170 `src/units/conversion/linear.rs`. Linear conversion only for compatible dimensions; contextual or affine cases require separate qualified providers. Acceptance: typed failures, explicit resource budget, independent vectors and consumer compilation; original facade remains subject to qualification.

## FC-376 — Common numeric

Original: | FC-376 `src/market_data/quotes/normalisation.rs` | Common numeric → provider candidate: FC-132 src/numeric/mod.rs | 101, 109 | Bind exact export of FC-132 `src/numeric/mod.rs`; prove Common numeric semantics with valid and invalid input; compile consumer with declared features. |

Candidate FC-008 `src/numeric/fractions/rational.rs`. Use exact rational scaling and preserve original quotation; nonterminating decimal conversion requires explicit precision and residual. Acceptance: typed failures, explicit resource budget, independent vectors and consumer compilation; original facade remains subject to qualification.

## Reference verification

1920 synthetic eligibility comparisons: six permutations, eight effective cutoffs, eight knowledge cutoffs, five freshness windows. Inclusive freshness boundary; all eligible claims retained, no precedence inferred. This checks equivalent predicates, not actual Rust selection or authenticity. Cumulative 101/312 assessed; all open.


---

## Retained evidence: market_data/RECONCILIATION-WORKING.md

# Market Data — collective reconciliation working specification

Status: initial boundary supplement, not replacement of the original specialist design. Original specialist Markdown bytes and exact filename are not available in the retained local archives. Preserve and merge them before replacement approval.

## Ownership

Sourced observations, timestamps and revisions. Integrations ingestion; Banking approved rates.

## Ledger integration

| Contract | Component | Master anchors | Invariants | Owner | Ledger responsibility | Boundary and acceptance |
|---|---|---|---|---|---|---|
| XO-52 | Market data | OVL-050, OVL-052, OVL-200 | LC-019, LC-021, LC-034 | Own sourced observations, timestamps and revisions; Banking owns approved exchange rates. | Bind selected observation provenance when required; no feed ingestion or price fallback. | Revised market quote cannot silently replace committed valuation evidence. |

## Acceptance counterexample

Revised quote must not replace committed evidence silently.

## Collective controlling requirements

- One Common Money representation; arbitrary-precision decimal, exact integers and rationals as appropriate. No floating-point arithmetic in new Common implementations. Approximation requires explicit precision, error bounds and convergence/failure outcomes. No implicit rounding, missing-to-zero conversion or fixed internal monetary scale.
- Historical, current and future currency identities must remain distinct; preserve denomination, validity and provenance. Six-decimal journal interchange remains a separate existing contract pending formal amendment.
- Safe Rust, deterministic offline operation, explicit resource budgets, no arbitrary business caps, no placeholders. No ledger commitment, domain lifecycle, persistence, scheduling or authorization engine in Common.
- ADR-003 and the retained R1 Common dependency restriction control packaging. Specialist directories are proposed semantic components, not approved independent Cargo packages. Prefer root-internal modules until package allocation and dependency rules are explicitly approved. Semantic prerequisites are not Cargo edges.
- Shared primitive algorithms have one owner; specialist model allocation with Calculations requires approval before moving code. Existing interfaces remain until verified consumer migration. Historical evidence is immutable.
- D4 requires executable evidence, not document coverage. No repository rescan or implementation is authorized by this batch.

## Direct master evidence (verbatim retained findings)

### OVL-050 — Option valuation

- Priority: P1 (provisional).
- Evidence: Treasury FX and Market Risk options: overlapping Black–Scholes; full comparison pending.
- Proposed reconciliation and destination: Valuation pricing; Statistics probability; Market Data observations; Risk exposure.
- Design rewrite keys: `common/valuation`, `common/statistics`, `common/market_data`, `treasury`, `risk`, `calculations/treasury_fx`, `calculations/market_risk`.
- Future implementation acceptance: Canonical pricing and Greeks with verified formulas and units.
- Status: design pending; implementation deferred.


### OVL-052 — FX and currency

- Priority: P1 (provisional).
- Evidence: common/src/fx.rs: translation policy mixed with conversion.
- Proposed reconciliation and destination: Currency identity and conversion; Market Data rates; Accounting IAS 21 policy.
- Design rewrite keys: `common/currency`, `common/market_data`, `accounting`, `treasury`, `risk`.
- Future implementation acceptance: Historical and fair-value dates distinguished; provenance retained.
- Status: design pending; implementation deferred.


### OVL-066 — Fixed FX table

- Priority: P0 (provisional).
- Evidence: performance_measures/src/fx.rs: fixed rates despite rate date.
- Proposed reconciliation and destination: Market Data versioned observations; Currency conversion.
- Design rewrite keys: `common/market_data`, `common/currency`, `calculations/performance_measures`.
- Future implementation acceptance: Unavailable rate explicitly reported; no fabricated historical rate.
- Status: design pending; implementation deferred.


### OVL-105 — GraphQL facade

- Priority: P0 (provisional).
- Evidence: platform/integrations/src/graphql.rs: fixed rows, ignored filters, nonpersistent mutations, unknown FX at 1.
- Proposed reconciliation and destination: Integrations interface; Application commands; domains and database authoritative results.
- Design rewrite keys: `platform/integrations`, `application`, `accounting`, `common/market_data`.
- Future implementation acceptance: Real queries and persistence; unknown rates refused; no false success.
- Status: design pending; implementation deferred.


### OVL-107 — Reference Data semantics

- Priority: P2 (provisional).
- Evidence: platform/reference-data/REFERENCE-DATA-DESIGN.md introduction.
- Proposed reconciliation and destination: Reference Data dataset acquisition/version/distribution; Common semantic authorities.
- Design rewrite keys: `platform/reference-data`, `common/currency`, `common/units`, `common/commodities`, `common/jurisdiction`, `common/calendar`, `common/standards`, `common/classification`, `common/market_data`, `common/internationalisation`.
- Future implementation acceptance: Preserve appropriate design separation; no competing semantic registry.
- Status: design pending; implementation deferred.


### OVL-151 — Financial instrument fair value and interest

- Priority: P0 (provisional).
- Evidence: calculations/ifrs/src/instruments.rs opening documents flat 2% fair value movement and interest applied once without date basis.
- Proposed reconciliation and destination: Valuation owns measurement methods, Market Data observations, Financial Math effective-interest schedules, Accounting classification and recognition; Investment supplies holdings.
- Design rewrite keys: `accounting`, `investment`, `common/valuation`, `common/market_data`, `common/financial_math`, `calculations/ifrs`.
- Future implementation acceptance: No fabricated price changes; use dated valuation evidence and effective-interest schedule with applicable day count; reconcile amortised cost, OCI and profit or loss movements.
- Status: design pending; implementation deferred.


### OVL-200 — Exchange rate authority and market observations

- Priority: P0 (provisional).
- Evidence: ADR-012 assigns dated sourced rate rows to Banking and shared currency and FX primitives to Common. It distinguishes realised, unrealised and translation differences.
- Proposed reconciliation and destination: Preserve Banking rate authority under current ADR; Common Market Data supplies observations, Currency supplies exact primitives, Accounting selects policy and recognises differences. Any relocation requires an approved ADR amendment. Extends OVL-052/065/066.
- Design rewrite keys: `banking`, `accounting`, `common/currency`, `common/market_data`, `treasury`, `reporting`.
- Future implementation acceptance: Historical rate revisions remain traceable; no silent fallback; settlement, revaluation and translation reconcile independently.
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

### market_data — proposed module responsibilities

- **B6-MARKET_DATA-01**: `observations/identity/` — Immutable observation identity binds instrument or commodity, venue, quote kind, source and edition; distinguish bid, ask, trade, indicative and fixing. Acceptance: Two venues at the same instant remain distinct; missing quote is not zero. Master anchors: OVL-050, OVL-151.
- **B6-MARKET_DATA-02**: `observations/time/` — Record observation, publication and acquisition times separately with Calendar semantics; as-of selection uses only information available at the declared cutoff. Acceptance: A late correction cannot leak into an earlier knowledge-time valuation. Master anchors: OVL-052, OVL-066.
- **B6-MARKET_DATA-03**: `quotes/normalisation/` — Exact decimal quote, currency pair orientation, unit, lot and price basis; retain original representation and conversion evidence. Acceptance: Inverse FX quote uses exact rational or bounded decimal result; reject zero denominator. Master anchors: OVL-052, OVL-200.
- **B6-MARKET_DATA-04**: `series/revisions/` — Append revisions and cancellation evidence with stable lineage; preserve original observations and immutable dataset edition references. Acceptance: Revised quote does not change a pinned historical result. Master anchors: OVL-107, OVL-200.
- **B6-MARKET_DATA-05**: `quality/eligibility/` — Represent freshness, gaps, conflicts, source quality and indicative status; supplied selection policy is versioned, never invented. Acceptance: Stale or conflicting quotes return explicit status; no universal freshness threshold. Master anchors: OVL-066, OVL-105.
- **B6-MARKET_DATA-06**: `curves/observations/` — Represent dated curve knots and tenor conventions; Financial Math owns interpolation and discount arithmetic. Acceptance: Reject incompatible day-count or duplicate ambiguous knots; no hidden extrapolation. Master anchors: OVL-050, OVL-151.
- **B6-MARKET_DATA-07**: `selection/evidence/` — Pure deterministic selection from supplied snapshots with explicit ordering, tie policy and provenance; no network access. Acceptance: Permutation of input preserves selection or explicit ambiguity. Master anchors: OVL-066, OVL-200.
- **B6-MARKET_DATA-08**: `exchange_rates/authority/` — Distinguish external market observations from Banking-approved exchange-rate evidence; Currency owns conversion. Acceptance: A market quote cannot impersonate an approved posting rate. Master anchors: OVL-052, OVL-200.
- **B6-MARKET_DATA-09**: `datasets/portability/` — Versioned portable observation envelopes with canonical encoding, source identifiers and integrity references; Reference Data and Integrations own acquisition and distribution. Acceptance: Offline replay of the same edition produces identical selection; absent edition fails explicitly. Master anchors: OVL-107, OVL-105.


## Collective reconciliation batch 7 — Indirect master findings, tranche 1

40 of 240 indirect findings individually assessed. These are proposed consumer contracts, not source verification or new direct rewrite destinations. Original master evidence and acceptance remain controlling pending approval. No repository rescan or ledger amendment.

### Finding-specific dispositions

#### OVL-010 — Finance investment monitoring

- Common interfaces: financial_instruments, market_data, common.
- Proposed obligation: Supply instrument identity and dated observations without holdings state.
- External ownership and acceptance: Investment owns holdings; test quote update does not create a holding.
- Original master acceptance: Single holdings authority; Finance consumes it.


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
| CO-03 | currency | root market_data valuation internationalisation | Currency identity and denomination | Root holds opaque identity references without importing specialist registry; display symbols are not identity. | Reused code across two historical editions must not compare equal by code alone. |
| CO-06 | calendar | jurisdiction standards contracts financial_math actuarial market_data | Civil dates, intervals and day-count | Other components supply effective dates and convention references, not duplicate date engines. | Leap-day and adjacent half-open intervals preserve exact day counts. |
| CO-11 | commodities | units market_data valuation | Commodity identity and quality specifications | Units owns conversions; Market Data owns observed prices; inventory owns holdings. | Grade mismatch prevents treating two quotes as interchangeable. |
| CO-13 | financial_instruments | contracts market_data valuation actuarial | Instrument-specific terms and identity | Contract primitives reused; no holdings, SPPI decision or pricing engine. | Two instruments with same label but distinct terms remain distinct. |
| CO-18 | market_data | currency valuation financial_instruments commodities | Observed quotes and market provenance | Currency owns identity; Banking approves rates; Valuation computes estimates. | Missing rate cannot become one; conflicting quotes retain provenance. |
| CO-19 | valuation | market_data financial_math statistics actuarial | Reusable valuation methods and result evidence | Consume observations and math; Accounting selects recognition policy; no authoritative posting. | Same pinned inputs and method reproduce result and error evidence. |
| CO-20 | root | currency units calendar jurisdiction classification standards internationalisation commodities financial_instruments contracts economic_events financial_math statistics actuarial market_data valuation | Canonical encoding, digest, identifiers and typed errors | Specialists define semantic payloads; root owns generic encoding and digest primitives; ledger owns commitment schema. | Locale change or map insertion order cannot alter canonical bytes; digest alone proves no authorization. |

### Qualification

For each applicable contract, locate existing definitions and consumers before implementation; compare semantics and historical encodings; select one implementation; retain compatibility adapters only when necessary; test the counterexample and consumer equivalence before removing duplicates. Unresolved package placement, original specialist clauses and actual source ownership remain blockers. Six-decimal journal interchange remains unchanged pending formal amendment. No ledger-core, Accounting, Database, Runtime or domain authority is transferred.


## Batch 14 — Semantic duplication and alias disposition register

Each DA entry identifies a potential overlapping responsibility, not a verified existing file or symbol. Destination labels are proposed module families relative to the named owner, not approved physical paths. Preserve all existing contracts, historical bytes and public interfaces until source discovery, equivalence tests and migration approval. Semantic consumption does not authorize Cargo imports; root remains independent of specialists.

| ID | Owner | Consumers | Potential duplicate | Canonical family | Preservation boundary | Acceptance counterexample |
|---|---|---|---|---|---|---|
| DA-09 | currency | market_data internationalisation valuation | Currency code registries | identity/registry | Codes and symbols are aliases, not stable identity. | Reused historical code resolves only with edition/context. |
| DA-10 | currency | market_data valuation | Exchange pair orientation | conversion/rates | Market Data retains observation provenance; Banking approval remains external. | Reciprocal rate requires explicit precision and direction. |
| DA-15 | calendar | jurisdiction standards contracts market_data | Date interval predicates | intervals/boundaries | Each specialist owns meaning of effective interval. | Adjacent half-open intervals never overlap. |
| DA-16 | calendar | internationalisation market_data | Timezone resolution | temporal/zones | Presentation remains Internationalisation; observed instant stays immutable. | Ambiguous local time requires explicit resolution. |
| DA-21 | commodities | market_data valuation units | Commodity grade definitions | grades/specifications | Market observations retain grade reference; Units handles conversion. | Different purity grades cannot be substituted silently. |
| DA-24 | financial_instruments | market_data valuation actuarial | Instrument terms and payoff descriptors | terms/cash_flows | Valuation evaluates payoff; Accounting classifies; no competing instrument identity. | Same ticker with distinct terms remains distinct. |
| DA-27 | financial_math | valuation market_data | Curve interpolation | curves/interpolation | Market Data owns observed nodes, not interpolation authority. | Extrapolation without declared policy fails. |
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
| `src/market_data/curves/mod.rs` | Module declaration; no independent semantic implementation. |
| `src/market_data/curves/observations.rs` | B6-MARKET_DATA-06 — Represent dated curve knots and tenor conventions; Financial Math owns interpolation and discount arithmetic. |
| `src/market_data/datasets/mod.rs` | Module declaration; no independent semantic implementation. |
| `src/market_data/datasets/portability.rs` | B6-MARKET_DATA-09 — Versioned portable observation envelopes with canonical encoding, source identifiers and integrity references; Reference Data and Integrations own acquisition and distribution. |
| `src/market_data/exchange_rates/authority.rs` | B6-MARKET_DATA-08 — Distinguish external market observations from Banking-approved exchange-rate evidence; Currency owns conversion. |
| `src/market_data/exchange_rates/mod.rs` | Module declaration; no independent semantic implementation. |
| `src/market_data/mod.rs` | Module declaration; no independent semantic implementation. |
| `src/market_data/observations/identity.rs` | B6-MARKET_DATA-01 — Immutable observation identity binds instrument or commodity, venue, quote kind, source and edition; distinguish bid, ask, trade, indicative and fixing. |
| `src/market_data/observations/mod.rs` | Module declaration; no independent semantic implementation. |
| `src/market_data/observations/time.rs` | B6-MARKET_DATA-02 — Record observation, publication and acquisition times separately with Calendar semantics; as-of selection uses only information available at the declared cutoff. |
| `src/market_data/quality/eligibility.rs` | B6-MARKET_DATA-05 — Represent freshness, gaps, conflicts, source quality and indicative status; supplied selection policy is versioned, never invented. |
| `src/market_data/quality/mod.rs` | Module declaration; no independent semantic implementation. |
| `src/market_data/quotes/mod.rs` | Module declaration; no independent semantic implementation. |
| `src/market_data/quotes/normalisation.rs` | B6-MARKET_DATA-03 — Exact decimal quote, currency pair orientation, unit, lot and price basis; retain original representation and conversion evidence. |
| `src/market_data/selection/evidence.rs` | B6-MARKET_DATA-07 — Pure deterministic selection from supplied snapshots with explicit ordering, tie policy and provenance; no network access. |
| `src/market_data/selection/mod.rs` | Module declaration; no independent semantic implementation. |
| `src/market_data/series/mod.rs` | Module declaration; no independent semantic implementation. |
| `src/market_data/series/revisions.rs` | B6-MARKET_DATA-04 — Append revisions and cancellation evidence with stable lineage; preserve original observations and immutable dataset edition references. |
| `test_vectors/market_data/vectors.json` | Portable versioned input/output and typed failure vectors for specialist contracts. |
| `tests/market_data/contracts.rs` | Positive, negative and boundary cases for B6-MARKET_DATA-01, B6-MARKET_DATA-02, B6-MARKET_DATA-03, B6-MARKET_DATA-04, B6-MARKET_DATA-05, B6-MARKET_DATA-06, B6-MARKET_DATA-07, B6-MARKET_DATA-08, B6-MARKET_DATA-09. |

All source candidates require specific necessity, visibility, prerequisites and counterexamples before approval. Nested test modules must be wired into the root conformance harness; no empty module or duplicate algorithm is authorized.


## Batch 16 — physical inventory corrections and supporting contracts

This register supersedes candidate paths only, not prior semantic obligations. All paths remain relative to rust/crates/common; no physical files are created or deleted.

| Prior candidate | Canonical candidate | Preservation rule |
|---|---|---|

| New candidate | Required content and acceptance boundary |
|---|---|
| `specifications/market_data/OBSERVATION-PROVENANCE.md` | Specify quote orientation, source revisions and observation eligibility without official rate approval. |

All new specifications are planned files, not completed standalone specifications. Nested test paths must be explicitly declared by their harness; root conformance and specialist harnesses must not execute the same cases twice. Bench and example candidates require executable assertions and approved dependency configuration.

### Current canonical candidate paths

- `specifications/market_data/OBSERVATION-PROVENANCE.md`
- `src/market_data/curves/mod.rs`
- `src/market_data/curves/observations.rs`
- `src/market_data/datasets/mod.rs`
- `src/market_data/datasets/portability.rs`
- `src/market_data/exchange_rates/authority.rs`
- `src/market_data/exchange_rates/mod.rs`
- `src/market_data/mod.rs`
- `src/market_data/observations/identity.rs`
- `src/market_data/observations/mod.rs`
- `src/market_data/observations/time.rs`
- `src/market_data/quality/eligibility.rs`
- `src/market_data/quality/mod.rs`
- `src/market_data/quotes/mod.rs`
- `src/market_data/quotes/normalisation.rs`
- `src/market_data/selection/evidence.rs`
- `src/market_data/selection/mod.rs`
- `src/market_data/series/mod.rs`
- `src/market_data/series/revisions.rs`
- `test_vectors/market_data/vectors.json`
- `tests/market_data/contracts.rs`


## Batch 25 — individual specialist source contracts

### FC-363 — `src/market_data/curves/mod.rs`

- **Responsibility:** Declare and curate market_data/curves module
- **Inputs:** Qualified child declarations: src/market_data/curves/observations.rs
- **Outputs:** Reviewed module namespace
- **Invariant:** No independent algorithms or blanket exports
- **Failure:** Missing or duplicate child declaration
- **Semantic prerequisite:** src/market_data/curves/observations.rs
- **Acceptance:** Compile checks resolve each child once and reject private imports

### FC-364 — `src/market_data/curves/observations.rs`

- **Responsibility:** Represent observed curve knots without fitting
- **Inputs:** Instrument, maturity, quote basis, observations
- **Outputs:** Versioned observed curve
- **Invariant:** Unique qualified knots; no inferred prices
- **Failure:** Conflicting knots or missing basis
- **Semantic prerequisite:** observations/identity.rs; quotes/normalisation.rs
- **Acceptance:** Duplicate maturity with conflicting values is unresolved

### FC-365 — `src/market_data/datasets/mod.rs`

- **Responsibility:** Declare and curate market_data/datasets module
- **Inputs:** Qualified child declarations: src/market_data/datasets/portability.rs
- **Outputs:** Reviewed module namespace
- **Invariant:** No independent algorithms or blanket exports
- **Failure:** Missing or duplicate child declaration
- **Semantic prerequisite:** src/market_data/datasets/portability.rs
- **Acceptance:** Compile checks resolve each child once and reject private imports

### FC-366 — `src/market_data/datasets/portability.rs`

- **Responsibility:** Export and verify portable observation datasets
- **Inputs:** Records, schema edition, manifest and digest
- **Outputs:** Verified dataset or explicit incomplete status
- **Invariant:** Original evidence bytes retained
- **Failure:** Digest mismatch or missing record
- **Semantic prerequisite:** Common encoding and digests; series/revisions.rs
- **Acceptance:** Truncated dataset cannot verify

### FC-367 — `src/market_data/exchange_rates/authority.rs`

- **Responsibility:** Represent rate source and approval evidence separately
- **Inputs:** Directed rate, source, effective time, external approval reference
- **Outputs:** Qualified observation with authority reference
- **Invariant:** Observation never grants posting authority
- **Failure:** Missing source or inconsistent orientation
- **Semantic prerequisite:** Currency; observations/time.rs
- **Acceptance:** Market quote alone cannot become approved posting rate

### FC-368 — `src/market_data/exchange_rates/mod.rs`

- **Responsibility:** Declare and curate market_data/exchange_rates module
- **Inputs:** Qualified child declarations: src/market_data/exchange_rates/authority.rs
- **Outputs:** Reviewed module namespace
- **Invariant:** No independent algorithms or blanket exports
- **Failure:** Missing or duplicate child declaration
- **Semantic prerequisite:** src/market_data/exchange_rates/authority.rs
- **Acceptance:** Compile checks resolve each child once and reject private imports

### FC-369 — `src/market_data/mod.rs`

- **Responsibility:** Declare and curate market_data module
- **Inputs:** Qualified child declarations: src/market_data/curves/mod.rs, src/market_data/datasets/mod.rs, src/market_data/exchange_rates/mod.rs, src/market_data/observations/mod.rs, src/market_data/quality/mod.rs, src/market_data/quotes/mod.rs, src/market_data/selection/mod.rs, src/market_data/series/mod.rs
- **Outputs:** Reviewed module namespace
- **Invariant:** No independent algorithms or blanket exports
- **Failure:** Missing or duplicate child declaration
- **Semantic prerequisite:** src/market_data/curves/mod.rs; src/market_data/datasets/mod.rs; src/market_data/exchange_rates/mod.rs; src/market_data/observations/mod.rs; src/market_data/quality/mod.rs; src/market_data/quotes/mod.rs; src/market_data/selection/mod.rs; src/market_data/series/mod.rs
- **Acceptance:** Compile checks resolve each child once and reject private imports

### FC-370 — `src/market_data/observations/identity.rs`

- **Responsibility:** Identify immutable observations
- **Inputs:** Provider namespace, instrument, source record, revision
- **Outputs:** Scoped observation identity
- **Invariant:** Equal prices do not imply equal observations
- **Failure:** Conflicting identity payload
- **Semantic prerequisite:** Common identifiers; Financial Instruments
- **Acceptance:** Two providers quoting same price remain distinct

### FC-371 — `src/market_data/observations/mod.rs`

- **Responsibility:** Declare and curate market_data/observations module
- **Inputs:** Qualified child declarations: src/market_data/observations/identity.rs, src/market_data/observations/time.rs
- **Outputs:** Reviewed module namespace
- **Invariant:** No independent algorithms or blanket exports
- **Failure:** Missing or duplicate child declaration
- **Semantic prerequisite:** src/market_data/observations/identity.rs; src/market_data/observations/time.rs
- **Acceptance:** Compile checks resolve each child once and reject private imports

### FC-372 — `src/market_data/observations/time.rs`

- **Responsibility:** Represent observation and receipt times
- **Inputs:** Effective time, publication time, receipt time, precision
- **Outputs:** Qualified temporal evidence
- **Invariant:** No look-ahead in as-known selection
- **Failure:** Missing required time or ambiguous timezone
- **Semantic prerequisite:** Common temporal; Calendar
- **Acceptance:** Late publication excluded from earlier as-known query

### FC-373 — `src/market_data/quality/eligibility.rs`

- **Responsibility:** Evaluate supplied observation eligibility policy
- **Inputs:** Observation, freshness policy, cutoff, quality evidence
- **Outputs:** Eligible, ineligible or unresolved with reasons
- **Invariant:** No universal hardcoded staleness threshold
- **Failure:** Missing policy or timestamp
- **Semantic prerequisite:** observations/time.rs; quotes/normalisation.rs
- **Acceptance:** Expired quote rejected under supplied policy

### FC-374 — `src/market_data/quality/mod.rs`

- **Responsibility:** Declare and curate market_data/quality module
- **Inputs:** Qualified child declarations: src/market_data/quality/eligibility.rs
- **Outputs:** Reviewed module namespace
- **Invariant:** No independent algorithms or blanket exports
- **Failure:** Missing or duplicate child declaration
- **Semantic prerequisite:** src/market_data/quality/eligibility.rs
- **Acceptance:** Compile checks resolve each child once and reject private imports

### FC-375 — `src/market_data/quotes/mod.rs`

- **Responsibility:** Declare and curate market_data/quotes module
- **Inputs:** Qualified child declarations: src/market_data/quotes/normalisation.rs
- **Outputs:** Reviewed module namespace
- **Invariant:** No independent algorithms or blanket exports
- **Failure:** Missing or duplicate child declaration
- **Semantic prerequisite:** src/market_data/quotes/normalisation.rs
- **Acceptance:** Compile checks resolve each child once and reject private imports

### FC-376 — `src/market_data/quotes/normalisation.rs`

- **Responsibility:** Normalize quote units and basis losslessly
- **Inputs:** Bid, ask, currency, quantity basis, quote convention
- **Outputs:** Qualified quote and original representation
- **Invariant:** No silent midpoint or inversion
- **Failure:** Incompatible units or invalid spread under declared convention
- **Semantic prerequisite:** Currency; Units; Common numeric
- **Acceptance:** Bid 99 ask 101 preserved separately

### FC-377 — `src/market_data/selection/evidence.rs`

- **Responsibility:** Select observations under explicit policy
- **Inputs:** Eligible candidates, ranking rule, cutoff
- **Outputs:** Selected observation references and rejected alternatives
- **Invariant:** No silent tie resolution
- **Failure:** Unresolved tie or missing eligible observation
- **Semantic prerequisite:** quality/eligibility.rs; series/revisions.rs
- **Acceptance:** Equal priority conflicting quotes remain unresolved

### FC-378 — `src/market_data/selection/mod.rs`

- **Responsibility:** Declare and curate market_data/selection module
- **Inputs:** Qualified child declarations: src/market_data/selection/evidence.rs
- **Outputs:** Reviewed module namespace
- **Invariant:** No independent algorithms or blanket exports
- **Failure:** Missing or duplicate child declaration
- **Semantic prerequisite:** src/market_data/selection/evidence.rs
- **Acceptance:** Compile checks resolve each child once and reject private imports

### FC-379 — `src/market_data/series/mod.rs`

- **Responsibility:** Declare and curate market_data/series module
- **Inputs:** Qualified child declarations: src/market_data/series/revisions.rs
- **Outputs:** Reviewed module namespace
- **Invariant:** No independent algorithms or blanket exports
- **Failure:** Missing or duplicate child declaration
- **Semantic prerequisite:** src/market_data/series/revisions.rs
- **Acceptance:** Compile checks resolve each child once and reject private imports

### FC-380 — `src/market_data/series/revisions.rs`

- **Responsibility:** Maintain immutable observation revision semantics
- **Inputs:** Original identity, revision, correction reason, recorded time
- **Outputs:** Revision lineage
- **Invariant:** No overwrite of historical evidence
- **Failure:** Cycle or conflicting revision
- **Semantic prerequisite:** observations/identity.rs; observations/time.rs
- **Acceptance:** Earlier as-known query returns earlier revision


## Batch 26 — Supporting file contracts

### FC-464 — `specifications/market_data/OBSERVATION-PROVENANCE.md`

- **Responsibility:** Maintain normative design for OBSERVATION-PROVENANCE.md
- **Inputs:** Controlling Common contracts, retained historical requirements and reviewed amendments
- **Outputs:** Versioned specification with Identity and temporal model; Quote semantics; Eligibility and selection; Portability and acceptance
- **Invariant:** No silent loss of earlier requirements; no implementation claim
- **Failure:** Unresolved conflict or missing original evidence blocks replacement
- **Semantic prerequisite:** Common ownership register; applicable FC contracts
- **Acceptance:** Document exists in archive; SHA-256 verified; normative changes traceable; bid 99 ask 101 remain distinct; late observation excluded from earlier as-known view

### FC-465 — `test_vectors/market_data/vectors.json`

- **Responsibility:** Portable independent oracle dataset for market_data
- **Inputs:** Pinned convention edition, exact inputs and independent expected outcomes
- **Outputs:** Versioned JSON cases with stable IDs and typed expected results
- **Invariant:** No float values for numerical quantities; no self-generated oracle
- **Failure:** Unknown edition, missing expected outcome or digest mismatch
- **Semantic prerequisite:** conformance/PORTABLE-CONFORMANCE.md; test_vectors/manifest.json
- **Acceptance:** bid 99 ask 101 remain distinct; late observation excluded from earlier as-known view

### FC-466 — `tests/market_data/contracts.rs`

- **Responsibility:** Execute market_data positive, negative and boundary contracts
- **Inputs:** Pinned vectors and public qualified interfaces
- **Outputs:** Per-case assertions and explicit failure evidence
- **Invariant:** No skipped required case or duplicate registration
- **Failure:** Mismatch, missing case or unsupported required capability
- **Semantic prerequisite:** conformance/PORTABLE-CONFORMANCE.md; tests/specialists.rs
- **Acceptance:** bid 99 ask 101 remain distinct; late observation excluded from earlier as-known view


## Batch 27 — Initial requirement traceability

See `assurance/REQUIREMENT-TRACEABILITY.md` in the Common archive root. Component `market_data` has 21 candidate file contracts in the reverse index. Links are review scopes, not proof of individual requirement satisfaction. Original acceptance and ownership remain controlling.


## Batch 28 — Semantic traceability supplement

Component-qualified identifiers disambiguate earlier local contract IDs from collective ownership IDs. Exact candidate path matches are proposed implementation anchors, not evidence of source equivalence. Original requirements and counterexamples remain controlling.

| Contract | Candidate path | FC | Original responsibility | Acceptance obligation |
|---|---|---|---|---|
| market_data:B6-MARKET_DATA-06 | `src/market_data/curves/observations.rs` | FC-364 | Represent dated curve knots and tenor conventions; Financial Math owns interpolation and discount arithmetic. | Verify supplied evidence and reject missing or incompatible required inputs; detailed independent oracle pending. |
| market_data:B6-MARKET_DATA-09 | `src/market_data/datasets/portability.rs` | FC-366 | Versioned portable observation envelopes with canonical encoding, source identifiers and integrity references; Reference Data and Integrations own acquisition and distribution. | Verify supplied evidence and reject missing or incompatible required inputs; detailed independent oracle pending. |
| market_data:B6-MARKET_DATA-08 | `src/market_data/exchange_rates/authority.rs` | FC-367 | Distinguish external market observations from Banking-approved exchange-rate evidence; Currency owns conversion. | Verify supplied evidence and reject missing or incompatible required inputs; detailed independent oracle pending. |
| market_data:B6-MARKET_DATA-01 | `src/market_data/observations/identity.rs` | FC-370 | Immutable observation identity binds instrument or commodity, venue, quote kind, source and edition; distinguish bid, ask, trade, indicative and fixing. | Verify supplied evidence and reject missing or incompatible required inputs; detailed independent oracle pending. |
| market_data:B6-MARKET_DATA-02 | `src/market_data/observations/time.rs` | FC-372 | Record observation, publication and acquisition times separately with Calendar semantics; as-of selection uses only information available at the declared cutoff. | Verify supplied evidence and reject missing or incompatible required inputs; detailed independent oracle pending. |
| market_data:B6-MARKET_DATA-05 | `src/market_data/quality/eligibility.rs` | FC-373 | Represent freshness, gaps, conflicts, source quality and indicative status; supplied selection policy is versioned, never invented. | Verify supplied evidence and reject missing or incompatible required inputs; detailed independent oracle pending. |
| market_data:B6-MARKET_DATA-03 | `src/market_data/quotes/normalisation.rs` | FC-376 | Exact decimal quote, currency pair orientation, unit, lot and price basis; retain original representation and conversion evidence. | Verify supplied evidence and reject missing or incompatible required inputs; detailed independent oracle pending. |
| market_data:B6-MARKET_DATA-07 | `src/market_data/selection/evidence.rs` | FC-377 | Pure deterministic selection from supplied snapshots with explicit ordering, tie policy and provenance; no network access. | Verify supplied evidence and reject missing or incompatible required inputs; detailed independent oracle pending. |
| market_data:B6-MARKET_DATA-04 | `src/market_data/series/revisions.rs` | FC-380 | Append revisions and cancellation evidence with stable lineage; preserve original observations and immutable dataset edition references. | Verify supplied evidence and reject missing or incompatible required inputs; detailed independent oracle pending. |

## Batch 38 — Source reconciliation

Batch 38: SRC-007–009 require validated immutable observations and explicit selection; see ../assurance/SOURCE-RECONCILIATION.md.


## Batch 45
See `../specifications/market_data/MARKET-OBSERVATION-SELECTION-CONTRACT.md` for proposed boundary contract linked to CO-18 / DA-33; OVL-050, OVL-052, OVL-066, OVL-105, OVL-151, OVL-200. Full original design comparison pending.


## Batch 88 — Market Data initial closure review

See `assurance/MARKET-DATA-ORIGINAL-CLOSURE-REVIEW.md` under Common. Original blob bae53cddb130fea9e866167b79fc828ba6ac73ac; opening 15,000 characters reviewed. CO-18 / DA-33 and six OVL anchors retained; twelve proposed acceptance vectors; separate observation selection from accounting policy and transport. No new FC or edges, no executable qualification. Initial specialist reviews 12/16; next Valuation.


## B353 — Original feature confirmation, characters 1–15000 of 125483
Source: pinned commit 20489782b237c1f0b01303cb5a7a3be3f03eb7d7, blob bae53cddb130fea9e866167b79fc828ba6ac73ac. Historical audit commit 5dee2ba5ac2c3365464422ec540243aaed6d05e4; historical findings are not fresh source audits.

### Historical migration evidence
Treasury foreign_exchange.rs historical SPOT table: eleven currencies, USD-only base, fixed rates, no history, source or freshness metadata; invalid decimal helper could return zero; rate output six places and amount output two places. Replace with arbitrary registered pairs, explicit sourced observation and revision, typed errors and preserved source precision; Money/currency policies govern amount quantisation. Investment monitoring historical fixed 2000 retrieval limit belongs to storage/domain migration, not Market Data. common/src/fx.rs historical accounting closing/average/historical selection rules remain Accounting policy; ADR-012 governs FX authority. Existing exact-decimal exchange differences must be preserved. Historical workspace presence of market_risk, treasury_fx, capital_valuation, integrations, offline-sync, cache and database adapters was not a full audit. No current consumer changes.

### Twenty original engineering objectives
Universality, independence, sovereignty, offline-first, real-time support, historical integrity, exactness, determinism, traceability, extensibility, scalability, resilience, privacy, interoperability, licensing, security, modularity, portability, longevity and Safe Rust. Streaming means accepting supplied observations and preserving sequence/evidence; transport and acquisition remain external. Source authentication is supplied evidence, not an internal authentication service. Billions of observations is a scalability objective, not a verified benchmark. No provider, currency, exchange, jurisdiction or consumer allowlist embedded in algorithms.

### Observation scope and authority
Exchange rates, instrument prices, commodity prices, published central-bank rates, economic indicators including inflation, observed benchmarks and published yield curves. Support manual, delayed, estimated and independently verified observations with explicit status and evidence. Preserve what was known at decision time, subsequent corrections and original calculation references. Currency, Financial Instruments, Commodities, Units, Jurisdiction, Calendar, Classification and Standards retain their own reference semantics. Market Data owns observation identity, source metadata, quality, freshness and historical resolution; constructed curves, financial arithmetic, Money, fair value and accounting measurement remain outside. Original proposed vimbai_market_data package is conditional under ADR-003/R1. Historical directory absence is superseded by the pinned design presence, not evidence of implementation.

### Proposed regression obligations (not executed)
1. Arbitrary registered non-USD pair resolves without fixed table.
2. Missing pair yields unavailable, not parity or zero.
3. Invalid decimal rejected rather than zero.
4. Source precision beyond six decimals survives observation roundtrip.
5. Monetary rounding uses explicit authoritative policy, not universal two places.
6. Missing source evidence cannot be promoted to verified.
7. Freshness evaluated with explicit cutoff and policy.
8. Correction retains original observation and knowledge-time selection.
9. Published curve remains distinct from constructed curve.
10. Manual and estimated observations retain distinct provenance/status.
11. Provider outage does not invalidate eligible offline snapshot.
12. Licensing restrictions survive portability.
13. Unknown instrument or unit does not silently substitute identity.
14. Input ordering does not change deterministic selection.
15. New observation family requires no consumer registration.
16. Resource exhaustion returns controlled incomplete/error outcome.

Next original offset 15001. No new canonical contract, dependency edge, package admission or implementation gate closure.


## B354 — Original feature confirmation: market coverage and logical inventory

Evidence: pinned commit `20489782b237c1f0b01303cb5a7a3be3f03eb7d7`, blob `bae53cddb130fea9e866167b79fc828ba6ac73ac`, characters 15001–30000 of 125483. This supplement qualifies the original proposals against the existing canonical contracts, not a new package or dependency graph.

### Coverage
Foreign exchange (spot/bid/ask/reference/fixing/forward); money markets (interbank/short-term/deposit); fixed income (bond price/yield/spread); equities (price/bid/offer/volume); derivatives (futures/options/swaps); funds (published NAV/unit price); commodities (physical/exchange traded); precious metals; energy; agriculture; real estate (transaction/index); digital assets; environmental markets; freight/logistics; labour; macroeconomics; central banking; credit; volatility; private; local; custom. These 22 categories are extensible, not a closed enum. Manual local prices are first-class observations, not inferior by definition.

### Logical inventory and placement
- Identity: observation, series, source, provider, feed, market, venue, benchmark, dataset, revision, snapshot, namespace and external identifier. Reuse shared identity primitives; no competing instrument or currency registry.
- Observation: type, value, reference, revision, status, context, dimensions, precision, uncertainty, missing value and correction.
- Markets: type, reference, segment, status, session, location, history, local/private/custom context. Calendar and jurisdiction remain authoritative for their respective semantics.
- Venues: reference, exchange, OTC, electronic and physical venue, status, alias, history. Reuse existing authoritative venue identities where applicable.
- Sources: type, authority, registry metadata, capabilities, reliability, priority, health, conflict, history, verification. Health is supplied evidence, not a network monitor.
- Providers: reference, manifest, capabilities, schema, mapping, contract, status, entitlement evidence, registry and compatibility. No provider authentication, billing, access enforcement or network transport.
- Instruments: instrument/listing/contract/underlying references, provider symbol, mapping, history and resolution; no competing financial instrument identity authority.
- Prices: type, basis, currency, unit, bid, ask, midpoint, last, settlement, reference, indicative, executable, transaction, adjusted and validation. Executable quote is a source assertion, not authority to execute.
- FX: pair, direction, rate type, spot, forward, fixing, reference, official, commercial, cash, remittance, local, bid/ask, inverse, cross, path, observation, resolution, history, validation. ADR-012 controls conversion ownership; derived rates preserve source paths and must not masquerade as observed quotes.
- Interest rates: observation, convention, policy, deposit, lending, interbank, overnight, reference, risk-free, term, forward and fixing. No universal convention or assumption of risklessness.
- Fixed income: bond quote, clean/dirty price, quoted yield/type/spread, sovereign/corporate yield, treasury bill quote and quotation convention. Financial Mathematics owns derived financial calculations.
- Equities: quote, trade, open, close, adjusted close, auction, volume, published market cap. Preserve adjustment methodology references; no fabricated adjusted series.
- Derivatives: futures quote/settlement, forward, option quote/premium, swap, quoted volatility, open interest, contract month.
- Funds: quote, published NAV, unit/subscription/redemption price, published distribution. No fund valuation or subscription execution.
- Commodities: quote, basis, quality reference, delivery location/period, physical/wholesale/retail/agricultural/energy/metal price, history. Reuse Commodities and Units.
- Digital assets: quote, token price, stablecoin quote, pair, network reference, decentralised market quote. No wallet, blockchain execution or assumed parity.
- Environmental: carbon credit, emission allowance, renewable certificate quotes and market reference. No emissions accounting.
- Property: price, rental, transaction observation and published index. No property valuation or title register.
- Local markets: local price, retail, wholesale, community, informal observation and context.
- Economic indicators: definition, observation, frequency, publication schedule, release, revision; monetary (money supply/reserves/credit aggregate), inflation (CPI/PPI/rate/deflator), national accounts (GDP/income/consumption/investment), labour (employment/unemployment/wages/cost), trade (imports/exports/balance/balance of payments), public finance (debt/fiscal balance/revenue/expenditure). Published observations only; official compilation and statistical estimation external.
- Benchmarks: reference, administrator, methodology reference, observation, fixing, status, replacement and history. Replacement is not retroactive equivalence.
- Indices: reference, observation, price/total return/commodity/bond/equity index, constituent reference, base period and revision. No index construction duplication.
- Curves: published curve, reference/type/point/tenor, yield/discount/forward/credit spread observations and snapshot. Constructed curves external.
- Volatility: observation, convention, implied quote, published historical volatility, surface observation, index reference. Estimation and pricing external.
- Quotes: side, size, status, condition, expiry, revision.
- Trades: observed market trade, reference, price, quantity, condition, correction, cancellation. No order execution or ledger posting.
- Order books: observation, level, side, depth, snapshot, delta, sequence validation and reconstruction. Reconstruction is pure supplied-evidence processing; gaps or incompatible snapshots require explicit incomplete/conflict outcomes; transport and persistence external.

### Proposed regression obligations (not executed)
1. Non-exchange manual observations retain context. 2. Unknown custom categories remain explicit. 3. Provider aliases cannot merge unrelated instruments. 4. Historical symbol mapping uses pinned validity. 5. Missing value differs from zero. 6. Indicative and executable quotes remain distinct. 7. Expired quote is not eligible under a policy requiring validity. 8. Published midpoint differs from derived midpoint. 9. Inverse/cross rate preserves direction and source path. 10. Stablecoin parity is not assumed. 11. Commodity quality and delivery basis prevent incompatible comparisons. 12. Clean and dirty prices remain distinct. 13. Published NAV is not a calculated valuation. 14. Published indicator revisions preserve original release. 15. Index base periods remain explicit. 16. Benchmark replacement does not rewrite history. 17. Published curve differs from fitted curve. 18. Quoted volatility differs from estimated volatility. 19. Trade cancellation preserves original observation. 20. Order book gaps prevent verified reconstruction. 21. Duplicate deltas cannot be applied twice. 22. Provider entitlement evidence cannot itself grant access. 23. No consumer registration required. 24. No observed trade can directly mutate ledger records.

All 18 canonical Market Data contracts and ten open prerequisite routes remain unchanged. No new edges, contracts or implementation admission. Next source offset 30001.


## B355 — original feature confirmation: characters 30001–45000

Source: pinned commit `20489782b237c1f0b01303cb5a7a3be3f03eb7d7`, blob `bae53cddb130fea9e866167b79fc828ba6ac73ac`, original sections 6–8.1 (partial). Original directory inventory is a capability inventory, not file admission. Existing FC363–380 remain controlling.

### Remaining capability disposition

| Original group | Preserved requirements and boundary |
|---|---|
| candles | OHLC/OHLCV, interval, status, builder, revision, aggregation policy; deterministic ordered observations, explicit missing intervals and partial windows; generic arithmetic shared |
| corporate_actions | action reference, announcement, dividend, split, rights issue, merger, delisting, adjustment factor and provenance; no entitlement or corporate action execution |
| time_series | series definition/reference/point/frequency/window/revision/cursor/gap/alignment/resampling/aggregation/validation; statistical algorithms delegated |
| temporal | observation/publication/receipt/effective/knowledge time, validity interval, sequence, watermark, resolution; Calendar owns temporal primitives |
| normalisation | decimal, currency, instrument, unit, timestamp, quotation, indicator, missing-value mapping and report; retain original values and mapping edition |
| ingestion | contract, envelope, batch, receipt, idempotency key, deduplication, sequence tracking, rejection, quarantine, reconciliation and report; persistent deduplication and transaction execution external |
| streaming | contract, subscription/filter, event, sequence, cursor, checkpoint, backpressure, replay, gap detection, late observation, status, recovery; no transport or scheduler |
| quality | status, flags, policy, assessment, completeness, consistency, accuracy evidence, timeliness, outlier flag, disagreement, confidence and report; no unsupported certainty |
| freshness | policy/status, expected frequency, delayed/stale/expired, session awareness, resolution; explicit evaluation time and policy |
| resolution | query/context/policy/result, exact time, latest available, historical as-of, nearest, source selection, fallback, conflict, derived observation, evidence, unresolved; no lookahead without explicit permission |
| historical | observation, series, revision, market, symbol, source, vintage, point-in-time, reconstruction |
| registry | reader/builder, registration, lookup/query; indexes for source/provider/market/instrument/currency pair/indicator/series/time; snapshot manifest/reference/comparison/retention; public/licensed/organisation/book/local/federated overlays as generic opaque scopes, never consumer registration |
| repository | observation and series reader/writer, snapshot reader, query, pagination, partition, retention and transaction contracts; no database implementation or competing generic storage abstraction |
| offline | dataset, snapshot, manual observation/source, local import, availability, sync manifest, reconciliation; transport external |
| custom | observation type, series, indicator, source, market, schema, validation; versioned data, not arbitrary executable plugins |
| discovery | market/source/provider/series/instrument/observation/availability discovery |
| validation | identity, observation, decimal, price, FX, interest, quote, currency, instrument, unit, timestamp, series, source, provider, revision, snapshot, report |
| provenance | observation, source, publication, raw payload, acquisition, transformation, derivation, verification, correction history, resolution |
| licensing | licence, usage, redistribution, historical retention, derived data, display, entitlement reference, attribution, validation; enforcement external |
| integrity | canonical representation, digest reference, signature envelope, manifest validation, verifier; reuse shared crypto, digest alone is not authentication |
| interoperability | canonical schema/version, JSON, CSV, XML, SDMX, FIX market data, FDC3 references, columnar contracts, import/export; transport external |
| compatibility | legacy currency pair, rate, price, spot table, investment price, migration plan/report; no automatic migration execution |
| updates | package, manifest, delta, staging, verification, activation, rollback, recovery; candidate validation owned, durable activation external |
| diagnostics | missing/stale/conflicting/invalid observations, sequence gaps, unavailable providers, unresolved instruments, licensing, registry health |

### Data, documentation and verification inventory

Original data groups: schemas (observations/providers/sources/series/snapshots), geographic market metadata (Africa/Asia/Europe/North America/South America/Oceania/international), source metadata (central banks/statistical authorities/exchanges/commodity markets/benchmark administrators/public datasets), conventions (FX/fixed income/derivatives/commodities/indicators), indicator definitions, benchmark references, provider templates, quality and resolution policies, historical reference data, sample datasets, manifests and licences. Geographic labels are metadata, not a closed routing table. Production archives remain in approved storage. Only legally distributable baseline/test data belongs in Git.

Original documentation groups: architecture, contracts, decisions, observation/source/provider models, FX, financial and commodity markets, economic indicators, temporal model, historical reproduction, streaming, quality, licensing, offline, security, interoperability, migration, verification, file specifications. Original test inventory covers all observation families and lifecycle groups, recovery, concurrency, property, fuzz, scale, integration and fixtures. Eleven benchmark subjects: observation validation, decimal normalisation, ingestion, FX resolution, series query, historical resolution, order book reconstruction, candle aggregation, stream replay, snapshot resolution, concurrent readers. Benchmarks require declared hardware, input size, precision, budget and method edition; no fixed business ceilings.

### Identity and observation contracts

Original eleven identities: ObservationId, SeriesId, SourceId, ProviderId, FeedId, MarketId, VenueId, BenchmarkId, DatasetId, RevisionId, SnapshotId. Distinguish original authority from distributor and feed; scope external identifiers and symbols by namespace and effective history. Permanent observation identity differs from immutable revision identity and snapshot membership. Reuse shared identity primitives; no new types admitted by this inventory.

Original illustrative MarketObservation fields: identity, revision, series, subject, value, temporal, source, quality, provenance, licensing. ObservationTemporalContext: observed_at, effective_at, optional published_at, received_at, optional sequence. ObservationReference: observation, revision, snapshot. These are conceptual fields, not approved Rust signatures. Knowledge cutoff must use available evidence and cannot be inferred from effective date alone. Constructors validate applicable invariants. Missing publication time remains missing; sequence is source scoped. Preserve original precision, raw locator and revision lineage. Adding a provider ordinarily requires metadata, mappings and external adapter only; no hardcoded provider or consumer branches.

### Proposed regression obligations (not executed)

1. Same source distributed by two providers retains original authority.
2. Same external symbol in two namespaces does not collide.
3. Historical symbol reuse resolves by explicit cutoff.
4. Revision does not overwrite original observation.
5. Snapshot reference pins revision.
6. Missing publication time is not fabricated.
7. Late arrival cannot leak into earlier knowledge cutoff.
8. Source sequence is not globally ordered.
9. Duplicate envelope with changed payload conflicts.
10. Sequence gap remains visible after checkpoint.
11. Replay does not imply durable exactly-once delivery.
12. Partial candle cannot be labelled complete.
13. Empty candle interval is not zero price.
14. Adjustment factor retains original action evidence.
15. Nearest selection cannot silently use future observations.
16. Expiry uses supplied evaluation time.
17. Conflicting equally eligible observations remain ambiguous.
18. Unknown licence does not imply redistribution rights.
19. Digest mismatch rejects candidate.
20. Failed activation does not replace prior snapshot (external transaction evidence).
21. Pagination preserves pinned snapshot and query scope.
22. Private scope cannot leak into public discovery.
23. Custom schema version mismatch is explicit.
24. Resource exhaustion yields typed incomplete/error outcome.

No new canonical files, dependency edges, implementation admission or consumer changes. Original feature confirmation now 45000/125483 characters; next offset 45001. Collective qualification remains open.


## B356 — original feature confirmation: characters 45001–60000

Pinned commit `20489782b237c1f0b01303cb5a7a3be3f03eb7d7`, blob `bae53cddb130fea9e866167b79fc828ba6ac73ac`, sections 8.1–20 partial. FC363–380 remain controlling.

### Observation dimensions and numerical semantics
Preserve subject, observation type, currency, quantity basis, market, location, quality, source, effective time, publication time, revision, quality status and licensing. Money uses authoritative Money; FX exact oriented ratio; interest and yield exact decimal with convention; price exact decimal with currency and quantity basis; volume quantity/unit; index level decimal with definition; statistical observation validated numeric representation; missing explicit. Preserve 0.000000127456, 0.0375125 and 125.875 without six-decimal wire quantisation. No independent arithmetic engine. Source precision does not establish accuracy.

### FX quotation and authority
Original illustrative CurrencyPair {base,quote} and ExchangeRateObservation {pair,rate,quotation_type,temporal,source,quality} are not admitted Rust types. BASE/QUOTE means quote units per base unit. Fifteen extensible categories: spot, bid, ask, midpoint, official, reference, fixing, forward, cash, commercial, local market, remittance, historical, manual, derived. These may describe different dimensions, not necessarily mutually exclusive. Bid/ask refer to quoting party buying/selling base. Inverse swaps sides: inverse bid=1/ask, inverse ask=1/bid for valid positive compatible quotes. Midpoint requires compatible sides. Synthetic USD/ZAR 18.5 and USD/EUR .92: 100 USD gives 1850 ZAR and 92 EUR; inverse 2/37; EUR/ZAR 925/46. Nonterminating decimal representations require explicit approximation policy; exact rational derivation where supported. Preserve path, source revisions, timing, settlement and quote compatibility. No fabricated direct quote or parity; financial amount conversion belongs to approved shared contracts. Hypothetical rates 25/27/29/31 official/commercial/cash/local coexist; no universal legal preference. Currency owns identity and redenomination; historical ZWD/ZWN/ZWR/ZWL/ZWG/USD are examples, not hardcoded catalogue or legal tender assertions. Registered currency does not imply available rate.

### Instrument and fixed-income observations
Sixteen original instrument examples: government/corporate bonds, treasury bills, ordinary/preference shares, convertible bonds, ETFs, mutual funds, futures, options, swaps, deposits, Islamic, private, digital and environmental instruments. Preserve price/yield/spread/volume, quoted discount, bid/ask/last/close, distributions, NAV/unit price, settlement/open interest, premium/implied volatility, swap and deposit rates, applicable published returns and authorised private quotations. Instrument definition external. Eight fixed-income quotation meanings: clean excluding accrued interest, dirty including, percentage of par, absolute price per quantity, quoted YTM, current yield, credit spread against benchmark, discount yield. Preserve convention; no accrued interest, bond valuation, EIR amortisation or YTM solver duplication.

### Benchmarks and curves
Policy, overnight, lending, deposit, interbank, published risk-free and other rates. SOFR, SONIA, €STR, SARON, historical LIBOR illustrative. Seven benchmark metadata groups: permanent identity/administrator; currency/market; methodology/standards; publication frequency/effective date; observations/revisions; discontinuation/replacement; licensing. Historical values survive discontinuation; contractual replacement external. Published yield, discount, forward, credit-spread curves and volatility surfaces retain methodology, timestamp, currency, tenor convention and source. Constructed/interpolated/calibrated curves belong to approved financial mathematics or valuation contracts; never relabel model as observation.

### Commodity and economic observations
Ten commodity quotation examples: gold troy ounce or declared unit/purity; silver mass; crude oil barrel/grade; gas energy or volume; electricity energy; maize kg/tonne/declared quantity; wheat quantity/grade; livestock animal or weight; timber volume or declared basis; water volume. Preserve market, delivery context and time. Commodity and Units own definitions and conversions; actual holdings external. Ten economic indicator metadata profiles: GDP geography/period/currency/price basis; inflation index basis/period/methodology; CPI base period/geography/basket; unemployment population/methodology; government debt coverage/currency/measurement basis; money supply aggregate definition; trade classification/period/currency; reserves authority/measurement basis; wages population/industry/period/unit; population geography/period/methodology. Published statistical releases and calculated estimates distinct. Statistics owns mathematical methodology, specialist compilation external. Preserve all vintages and original report cutoff; later revision cannot overwrite original evidence.

### Proposed regression obligations (unexecuted)
1. Observation dimensions distinguish equal numeric values.
2. Preserve twelve decimal places in source FX.
3. Missing observation is not zero.
4. Quote direction is explicit.
5. Non-USD pair supported.
6. Inverse bid/ask swap correctly.
7. Cross-rate path retains evidence and exact rational reference.
8. Incompatible settlement or time rejects derivation.
9. Derived rate not labelled direct.
10. Multiple rate environments coexist.
11. Registered currency without quote remains unavailable.
12. Historical currency identity retained.
13. Clean and dirty prices distinct.
14. Percentage of par not absolute amount.
15. Yield convention retained.
16. Published NAV not calculated valuation.
17. Discontinued benchmark remains historically resolvable.
18. Replacement reference not contractual amendment.
19. Published curve distinct from model curve.
20. Commodity grade and purity retained.
21. Energy and volume quotes not silently equated.
22. GDP nominal and real basis distinct.
23. CPI base period retained.
24. Original vintage reproducible after correction.

No new canonical contracts, dependency edges or consumer changes. Original confirmation 60000/125483; next offset 60001.


## Batch 357 — original feature confirmation: quotations, streaming and point-in-time resolution

Evidence: pinned commit 20489782b237c1f0b01303cb5a7a3be3f03eb7d7, original blob bae53cddb130fea9e866167b79fc828ba6ac73ac, characters 60001–75000 of 125483. Sections 21–34 and opening of 35. Supplement clarifies existing contracts; no new FC or dependency admission.

### Quotation and observational aggregation
Preserve bid, ask, last trade, indicative quote, source-identified executable quote with conditions, settlement, closing and reference price as distinct semantics. External trades do not establish user participation or journal entries. Order book snapshots and deltas require compatible venue/instrument/feed, sequence scope, completeness and gap evidence; no matching or execution. Original hypothetical best bid 99.95, ask 100.05, spread 0.10. OHLC/OHLCV retains open/high/low/close/volume, interval, completeness and revision; configurable intervals and session policy, stable ordering for ties, compatible quantity units, no invented trades in empty intervals. Shared numerical/statistical primitives remain authoritative. These tie and empty-interval rules are reconciliation clarifications. Corporate action announcements include splits, reverse splits, dividends, rights, mergers, spin-offs and delisting. Raw, split-adjusted, dividend-adjusted, total-return and historical adjusted series preserve distinct methodology, factors, input lineage and revision. Never overwrite raw observations; instrument definitions and actual entitlements external.

### Source and provider extension
Eleven illustrative source families: central banks, international institutions, statistical authorities, financial exchanges, commodity exchanges, benchmark administrators, commercial providers, financial institutions, organisations, individuals, community markets. No active connections inferred. No arbitrary provider-count ceiling; explicit physical budgets. Original illustrative MarketDataNormaliser::normalise(input: ProviderObservationEnvelope, context: &NormalisationContext) -> Result<NormalisedObservation, MarketDataError>; ObservationReader::resolve(query: &ObservationQuery, policy: &ResolutionPolicy) -> Result<ResolutionResult, MarketDataError>; neither signature admitted. Eight extension steps: register identity/capabilities, establish rights, define mappings, external adapter, normalise, validate precision/identity/time, verify conformance/failures, authorised enablement. Core remains provider and consumer independent. Authentication, networking and enablement enforcement external.

### Streaming contracts
Sequence validation, out-of-order handling, duplicate delivery, late observations, reconnection, replay, checkpoints, backpressure, gap recovery. Twelve failure dispositions: duplicate idempotency; missing sequence gap and adapter recovery; out-of-order explicit policy; disconnect checkpoint and availability; incomplete book marked incomplete; invalid observation reject/quarantine; overload configured backpressure; restart durable checkpoint; storage failure no acknowledgement before commit; correction append revision; cancellation preserve evidence; schema change reject or approved migration. Market Data defines semantics, not network/event bus/storage execution. No exactly-once network delivery promise. Same identity with different payload is conflict unless valid revision evidence; durable atomic commit/checkpoint external. Sequence scoped to source/feed/epoch as applicable; do not assume global order.

### Temporal and historical semantics
Eight times: observation, effective, publication, receipt, processing, knowledge, revision, expiration. Effective Monday published Tuesday excluded from Monday knowledge snapshot. Historical query illustrative fields series, effective_at, known_at, policy; not admitted. Preserve original economic vintages, corrected vintages and original report evidence; no future leakage. Shared Calendar and ReferenceCutoff contracts authoritative. Unknown publication time must not fabricate knowledge eligibility.

### Quality, freshness and selection
Thirteen quality meanings: verified, source authenticated, unverified, indicative, estimated, derived, manual, delayed, stale, disputed, corrected, cancelled, missing. Independent dimensions, not mutually exclusive enum or scalar score; authenticated does not mean independently verified. Freshness depends on observation type, session, source frequency, intended use and supplied policy; no universal age threshold. Market closure alone does not invalidate closing price. Compare compatible semantics before disagreement; authority, time, quotation basis, quality, licensing and intended use govern selection. No automatic averaging or substitution across markets. Preserve evidence of selected candidate, exclusions and unresolved conflicts. Nine outcome meanings: available, historical fallback, alternative source, derived, stale, conflicting, unavailable, restricted, unsupported; compatible with existing typed outcomes, not new enum admission. No silent zero price, USD currency, parity rate, today's price for history, estimate as authoritative observation, or unrelated market substitute. Explicit traceable fallback. Offline installed exchange-rate lookup requires no network, subject to snapshot availability and rights; remaining offline table pending next source segment.

### Proposed regression obligations (unexecuted)
1. External trade does not post. 2. Indicative distinct from executable. 3. Expired quote not executable. 4. Spread 100.05−99.95=0.10 exact. 5. Gap marks book incomplete. 6. Duplicate delta idempotent. 7. Conflicting same identity rejected. 8. Feed epoch change not global sequence continuation. 9. Configurable candle interval. 10. Empty interval not fabricated. 11. Stable equal-time ordering. 12. Incompatible volume units rejected. 13. Raw price preserved after split. 14. Adjusted series lineage pinned. 15. Source distinct from distributor. 16. Provider extension no core consumer registration. 17. Late arrival respects ordering policy. 18. Restart resumes durable checkpoint. 19. Failed commit not acknowledged. 20. Unsupported schema rejected. 21. Monday effective Tuesday publication excluded Monday. 22. Original vintage replay after correction. 23. Authenticated delayed indicative coexist. 24. Closed market not automatically stale. 25. Incompatible markets not averaged. 26. Equal-ranked conflicting compatible observations unresolved. 27. Restricted observation not leaked by fallback. 28. Missing price/rate/currency not defaulted. 29. Offline installed lookup without network. All proposed; no Rust tests executed.


## B358 — Original feature confirmation: offline, snapshots, rights and integration boundaries

Source: rust/crates/common/market_data/MARKET-DATA-DESIGN.md, pinned commit 20489782b237c1f0b01303cb5a7a3be3f03eb7d7, blob bae53cddb130fea9e866167b79fc828ba6ac73ac, characters 75001–90000 of 125483. Completes section 35, sections 36–47, begins 48. Existing canonical contracts and controlling precedence unchanged.

### Offline and custom observations (35–37)
Nine local capabilities: installed FX lookup, historical prices, downloaded series queries, manual prices, manual FX, local CSV import, historical reproduction where evidence retained, local validation, local export subject to rights. Newly published remote data requires connectivity or alternate import. Recording policy remains external; missing required measurement is unresolved, not fabricated. Manual observation fields: subject, value, currency/unit, market, applicable date, recorded date, author reference, source description, supporting evidence, quality, scope. Manual is not independent verification. Private/book/organisation/shared are generic opaque scope references, not consumer registrations or permission grants. Custom schemas declare dimensions, units, numerical semantics, constraints and provenance; examples service, computing, water, community FX, digital resources, private instruments and environmental markets. No arbitrary executable code.

### Storage, snapshots and corrections (38–40)
Nine storage capabilities: durable observation persistence, revision persistence, effective/knowledge lookup, indexed series lookup, paginated/streamed range queries, consistent snapshot resolution, licence-aware retention, deployment partitioning, recovery of committed observations/checkpoints. These are external adapter obligations, not a new database or mandatory dependency. Snapshot identity binds exact immutable observation revisions, policy revision, effective and knowledge contexts, provenance and integrity manifest. Content-addressed references permitted; digest alone neither authenticity nor availability. If retention rights prevent replay, disclose missing evidence and reproducibility limitation; never substitute latest values. Example original 100.25 and later correction 100.52 remain distinct revisions; correction does not change ledger entries. Accounting determines any restatement or adjustment independently.

### Provenance and licensing (41–42)
Eleven evidence groups: originating source, distributor, feed, publication, raw payload reference where permitted, acquisition time, normalisation, derivation inputs, verification, revision history, licence. Authentication does not prove economic accuracy. Seven illustrative data classes: public, open licence, delayed, subscription, real-time licensed, private, restricted institutional; not mutually exclusive. Eight rights: acquisition, display, redistribution, historical retention, derived data, internal use, export, attribution. Preserve scoped rights evidence; external authority enforces permissions. Unknown rights do not imply permission. Subscription entitlement and third-party licence independent; currency/instrument recognition not conditional on feed subscription. Derived data and snapshots must not bypass restrictions.

### External use cases (43–48 partial)
Original valuation examples: bond price, quoted yield, FX, commodity quotation, property transaction, published curve, quoted volatility, credit spread. Observations are not fair value decisions. Financial Mathematics owns compound interest, PV/FV, EIR, annuities, yield solving; bond pricing and discount factor construction follow approved calculation boundaries; Valuation owns option pricing semantics; portfolio decisions external. Market Data may normalise and derive quotations using approved arithmetic only. Original accounting flow: measurement requirement, standards reference, scoped observation request, resolution evidence, approved calculation, accounting measurement/journal, ledger validation if posting, reporting. This is migration evidence, not a mandatory dependency graph or consumer registry. Existing common/src/fx.rs translation policy remains Accounting reconciliation responsibility. Ledger exclusions: double entry, balancing, debit/credit validation, financial ordering, hash chains, reversals, balances, transaction atomicity, transaction idempotency, ledger recovery. Observation deduplication is not financial idempotency. Continuous reporting examples: current portfolio, historical statement, daily treasury, interim report, restatement, government economic report, commodity inventory, multicurrency report. Point-in-time data available independently of period close; report invalidation external; disclose stale/unavailable measurements. Investment holdings, quantities, acquisition cost, realised/unrealised gains, performance and decisions remain external. Section 48 continues next range.

### Proposed regression obligations (not executed)
1. Offline installed FX lookup without network. 2. Offline historical lookup. 3. Missing remote observation explicit. 4. Local CSV retains provenance. 5. Manual observation not independently verified. 6. Manual applicable and recorded dates distinct. 7. Scope isolation evidence. 8. Reject executable custom schema. 9. Custom units and constraints validated. 10. Pagination pinned to snapshot. 11. Recovery checkpoint external durable commit. 12. Snapshot pins policy revision. 13. Snapshot pins knowledge cutoff. 14. Missing retained payload disclosed. 15. Correction preserves original 100.25. 16. Later 100.52 excluded from earlier knowledge view. 17. Correction cannot post ledger transaction. 18. Source and distributor distinct. 19. Authentication not accuracy. 20. Derived lineage retained. 21. Restricted export denied by external authority. 22. Unknown rights not permission. 23. Derived rights preserved. 24. Subscription independent of identity recognition. 25. Quoted price not automatic fair value. 26. Reporting stale input explicit. 27. No period-close dependency in observation lookup. 28. No consumer-specific registration or reverse dependency.

No new FC IDs, graph edges, package admission, Rust tests or implementation changes. All ten Market Data prerequisite routes and collective gates remain open. Next source offset 90001.


## B359 — Original feature confirmation: characters 90001–105000
Evidence: pinned commit 20489782b237c1f0b01303cb5a7a3be3f03eb7d7, original blob bae53cddb130fea9e866167b79fc828ba6ac73ac. Sections 49–60 and partial 61. No new canonical contracts or dependency edges. Existing precedence and ten open prerequisite routes retained.

### Consumer-independent disposition
Treasury exposure, liquidity, hedging, debt, cash and reporting remain external. Risk owns VaR, expected shortfall, stress, sensitivity, scenario generation and exposure; simulated crashes cannot become observed events. Intelligence may use stale, unusual, conflicting, missing, historical, inflation, unusual-condition, forecasting, purchasing and provider-failure evidence; recommendations and forecasts are not observations. OCR candidates from statements, receipts, price lists, commodity notices, central bank publications, investment statements, reports and historical documents retain source locator, extraction confidence, mapping and confirmation evidence; confidence is not independent verification. OCR and authorisation external. The original fifteen foundation relationship rows are semantic relationships only: Currency, Financial Instruments, Units, Commodities, Jurisdiction, Calendar, Classification, Standards, Market Data, Valuation, Financial Mathematics, Actuarial, Economic Events, Contracts, Statistics. No new Cargo edges; shared interfaces require collective admission. Eleven book examples (Personal, Household, Community, Sole Trader, Company, Government, Nonprofit, Financial Institution, International Organisation, Agricultural organisation, Future Books) are migration evidence only, never a registry of consumers or monetisation logic.

### Interoperability
Preserve ISO 4217, 6166, 10962, 10383, 8601, 20022, FIX, SDMX, FDC3, JSON, CSV, XML and columnar format requirements. Pin schema and mapping editions; preserve exact decimals, unknown fields where supported, original identifiers and revision evidence. Standards owns authoritative references; adapters own transport and general parsing. No conformance claim without verification.

### Security and resource contracts
Thirteen threat dispositions: forged observations (authentication/provenance); impersonation (external trust); manipulation (comparison diagnostics, not proof); malicious payload (bounded validation); replay (scoped sequence/idempotency); tampering (immutable revisions/integrity); cross-tenant leakage (external isolation); unauthorised access (external authorisation); credential theft (external secrets); false corrections (authenticated evidence); oversized imports (budgets); unauthorised redistribution (rights evidence and external enforcement); outage (availability/recovery). Forbid unsafe code; no duplicate crypto, keys, RBAC, ABAC or zero-trust engine. Digest alone does not authenticate. Unknown rights must not grant access.
Five deployment profiles: offline mobile, desktop, self-hosted server, enterprise, distributed. Eight resource categories: bounded incremental memory, licence-aware storage, CPU validation/aggregation, selective network/resumable transfer, deployment battery refresh, concurrency budgets, paginated historical queries, external cache. No fixed business counts; checked representation and work bounds. Capacity formula N = observations_per_second * 86400 * days; raw bytes = N * bytes_per_observation. Illustrative original output 2,592,000,000 observations and 518.40 decimal GB implies 200 bytes per observation; 1000/s for 30 days is one compatible scenario, not a recovered UI input. Excludes indexes, replicas, compression and metadata. Use checked arithmetic, no allocation from untrusted count. Independent federated deployments retain namespaces, revisions, rights and trust boundaries; no global uniqueness or cross-deployment atomicity claim. Offline Sync owns transport; Market Data owns reconciliation semantics. Same scoped identity and same canonical content is replay; different content is conflict unless valid new revision. No silent last-write-wins.

### Original error meanings (52; semantic inventory, not admitted enum)
UnknownObservation, UnknownSeries, UnknownSource, UnknownProvider, UnknownMarket, UnknownVenue, UnknownInstrument, UnknownCurrency, UnknownUnit, UnknownBenchmark;
InvalidObservation, InvalidDecimal, InvalidPrice, InvalidExchangeRate, InvalidQuotationDirection, InvalidInterestRateConvention, InvalidPriceBasis, InvalidQuantity, InvalidTimestamp, InvalidSequence, InvalidRevision, InvalidSnapshot;
DuplicateObservation, ConflictingObservation, ConflictingSource, AmbiguousInstrument, AmbiguousQuotation, MissingObservation, MissingReferenceData, MissingProvenance, MissingVerificationEvidence, StaleObservation, ExpiredQuotation, IncompleteSeries, SequenceGap, ProviderUnavailable, MarketUnavailable, UnsupportedObservationType, UnsupportedProviderSchema, UnsupportedQuotationConvention, UnresolvedCurrencyPair, UnresolvedInstrument, UnresolvedRatePath, LicensingRestriction, EntitlementRequired, IntegrityFailure, SignatureVerificationFailure, ResourceBudgetExceeded, StorageFailure, SnapshotUnavailable, UpdateRejected, CompatibilityFailure.
Typed machine-readable localisable meanings; distinguish unavailable, invalid, restricted, unsupported and incomplete. External storage/authentication failures remain evidence from responsible adapters; no new engine. Avoid sensitive diagnostic payloads. No invalid/missing-to-zero substitution.

### Migration continuation
Original section 61.1 begins Treasury SPOT replacement: sourced observations, Currency identity, Market Data quotation semantics and resolution. Historical migration only; do not modify Treasury here. Remaining section deferred to next source range.

### Proposed regression obligations (not executed)
1. Simulated crash excluded from observed registry. 2. Forecast labelled. 3. OCR candidate retains evidence. 4. OCR confidence not verification. 5. Unknown schema rejected. 6. Decimal roundtrip exact. 7. Namespace collision isolated. 8. Historical symbol mapping pinned. 9. Forged source rejected by supplied trust evidence. 10. Digest not authentication. 11. Manipulation flag not proof. 12. Oversized payload bounded. 13. Replay idempotent. 14. Changed duplicate conflict. 15. False correction rejected. 16. Restricted export denied by external enforcement. 17. Unknown rights not permit. 18. Tenant scope not inferred. 19. Provider outage isolated. 20. Incremental memory budget exhaustion explicit. 21. Capacity arithmetic overflow typed. 22. Pagination stable snapshot. 23. Federated revision conflict retained. 24. No consumer registry needed. 25. New book no core change. 26. Storage failure not zero. 27. Error localisation preserves machine code. 28. Diagnostics redact secrets.


## B360 — Legacy migration, verification and acceptance reconciliation
Source confirmation: pinned commit 20489782b237c1f0b01303cb5a7a3be3f03eb7d7, original blob bae53cddb130fea9e866167b79fc828ba6ac73ac, characters 105001–120000. Historical findings are not a fresh implementation audit.

### Migration ownership
Treasury foreign_exchange.rs: fixed SPOT values become sourced observations only when provenance and applicable dates are established; otherwise labelled fixtures. Currency identity and conversion arithmetic remain authoritative elsewhere; hedging and API formatting external. common/src/fx.rs: accounting translation, exchange differences and item-specific selection remain Accounting and approved calculations; Market Data supplies evidence, subject to ADR-012. Finance investment_monitoring.rs: separate price observations from holdings, acquisition cost and performance history; preserve history. The historical 2000-record retrieval restriction belongs to domain/storage. No migration execution or Ledger Core modification authorised.

### Original M1–M38 sequence, reconciled
M1 governance; M2 consumer audit (external migration, not provider prerequisite); M3 collective Common reconciliation; M4 identities; M5 exact numeric/quotation contracts; M6 acyclic graph qualification; M7 temporal; M8 source/provider metadata; M9 market/venue references; M10 validation; M11 FX observations; M12 price/quote; M13 interest rates; M14 instrument observations; M15 commodity observations; M16 economic indicators; M17 benchmark/curve observations; M18 series; M19 revisions/vintages; M20 quality/freshness; M21 multi-source resolution; M22 storage-neutral contracts only, durable storage external; M23 snapshots; M24 ingestion semantics/deduplication; M25 streaming semantics, transport external; M26 offline packages; M27 manual/custom; M28 licensing/provenance evidence, enforcement external; M29 interoperability semantics; M30 external adapters; M31 Treasury migration; M32 common FX reconciliation with Accounting; M33 Finance/Investment; M34 Valuation/Financial Mathematics; M35 Accounting/Reporting; M36 Risk/Statistics. M30–36 are external integration evidence, not mandatory consumer dependencies. M37 concurrency/recovery/scale split independent pure verification and external deployment tests; M38 independent assessment. No phase is implementation admission.

### Sixteen invariants
Identity: unambiguous resolution or typed ambiguity. Precision: preserve source precision. Quotation: explicit orientation and basis. Provenance: traceable authoritative observations. Temporal: no future knowledge. Revision: preserve previous observations. Determinism: pinned identical inputs/policy produce identical result. Availability: explicit missing. Quality: distinguish estimates and observations. Freshness: explicit policy. Isolation: scoped references, external tenancy enforcement. Licensing: rights evidence, external enforcement. Idempotency: scoped replay distinct from conflict. Recovery: committed state preserved by external storage, pure contracts expose checkpoint requirements. Non-duplication: authoritative specialist calculations remain external. Financial integrity: no automatic ledger mutation.

### Verification suites (27)
Identity namespace collisions; exact numerical precision; currency direction/inverse; compatible cross-rate paths; price currency/unit/basis; fixed income clean/dirty; interest convention; commodity grade/unit/delivery; economic frequency/revision; effective and knowledge time; historical vintages; quality conflicts; session-aware freshness; ingestion duplicate/malformed; streaming replay/gaps/order; order-book snapshot/delta; snapshot consistency; licensing usage/export; provenance lineage; security forged packages/malicious input; offline; recovery; concurrency; property; fuzz; scale; integration. Integration and physical durability tests are external; provider tests use supplied evidence and fixtures. Document hardware, dataset, resource budget and measured results. No Rust tests or benchmarks executed here.

### Original acceptance targets (not achieved)
Six 100% targets: approved observation contract coverage; authoritative provenance; source precision preservation; historical revision traceability; supported provider conformance tests passing (external adapter qualification); reproducibility of retained snapshots. Twelve zero targets: silent missing substitution; unauthorised namespace overwrite; unauthorised redistribution; fabricated observations; silent historical replacement; unintended duplicates; duplicate accounting engines; duplicate Ledger Core; duplicate monetary arithmetic; unsafe crate-owned Rust; arbitrary market-count limits; mandatory commercial providers. Scope denominators to admitted contracts and retained lawful evidence; no guarantee of worldwide feed coverage. Missing historical evidence is explicit, not fabricated.

### Individual file contract headings (24)
PURPOSE, STATUS, SCOPE, NON_SCOPE, PUBLIC_CONTRACTS, DEPENDENCIES, INVARIANTS, DATA_MODEL, ALGORITHMS, NUMERICAL_SEMANTICS, QUOTATION_SEMANTICS, TEMPORAL_SEMANTICS, REVISION_SEMANTICS, ERROR_SEMANTICS, SECURITY, CONCURRENCY, RESOURCE_MANAGEMENT, PROVENANCE, LICENSING, INTEROPERABILITY, COMPATIBILITY, VERIFICATION, ACCEPTANCE_CRITERIA, FREEZE_CRITERIA. Apply to admitted canonical files; proposed logical inventory does not approve physical files. No empty modules, placeholder algorithms, fabricated observations or unverified provider integrations count as acceptance.

### Original D4 checklist (32), proposed disposition
P = independent provider design/evidence; C = collective/shared qualification; M = external migration/integration; F = final independent assessment. Not passed by classification.
1 governance C; 2 consumer audit M; 3 identity P; 4 exact decimal/quote C; 5 currency pair C; 6 source/provider P; 7 market/venue P; 8 instrument observations P; 9 commodity observations P; 10 economic indicators P; 11 benchmark/curve P; 12 series P; 13 temporal/knowledge C; 14 revisions P; 15 streaming/recovery P (semantic only); 16 quality/freshness P; 17 multi-source P; 18 offline/manual P; 19 custom schemas P; 20 snapshots P; 21 database-neutral persistence P; 22 provenance/licensing P (evidence only); 23 security/trust C; 24 Accounting integration M; 25 Ledger Core non-duplication P; 26 Treasury migration M; 27 Investment integration M; 28 Valuation/calculation reconciliation C; 29 acyclic graph C; 30 individual file specifications P; 31 verification specifications P; 32 independent D4 F. Counts P20 C7 M4 F1. All remain subject to evidence and approval; no consumer registration. Historical section 68 proposed separate Cargo packages and section 69 9/15 design coverage are historical only; ADR-003/R1 root-internal default and current 17-document review scope control.

### Proposed regression obligations (unexecuted)
Reject unsupported provenance promotion of fixed SPOT fixtures; preserve holding history across price separation; no provider-owned domain retrieval cap; reject future-knowledge revisions; distinguish same-ID conflict from replay; preserve original source decimal scale evidence; verify quote orientation; reject incompatible cross path; report missing lawful snapshot evidence; verify policy edition replay; no implicit commercial feed dependency; reject unsafe custom executable schema; no automatic ledger posting; budget exhaustion typed; verify no consumer imports; verify file contract completeness; test independent provider without domain registration; measure scale with stated budgets. These 18 obligations do not add canonical contracts or edges. All ten Market Data G3 routes remain open. Original source confirmation reaches 120000/125483; final section continuation pending.


## B361 — Final original feature confirmation and collective handoff

Source: `rust/crates/common/market_data/MARKET-DATA-DESIGN.md`, repository Benwellonedge28/Vimbai, commit `20489782b237c1f0b01303cb5a7a3be3f03eb7d7`, blob `bae53cddb130fea9e866167b79fc828ba6ac73ac`, characters 120001–125483, EOF confirmed. Sections 70–72 complete. Cumulative source confirmation B353–B361 covers 125483 characters and 72 numbered sections. This is design reconciliation, not implementation verification.

### Final responsibility and feature disposition

Section 70 distinguishes Currency denomination, Financial Instruments contractual definition, Units measurement, Commodities physical resource, Jurisdiction territorial/legal context, Calendar temporal context, Classification categorisation, Standards specification references, Market Data observed economic conditions, Valuation economic measurement, Financial Mathematics calculation, Accounting recognition, and Ledger Core authoritative recording. These are semantic boundaries, not Cargo edges or consumer registrations. Market Data exposes consumer-neutral observations and evidence; it neither selects accounting policy nor records financial transactions.

Section 71 records the original audit status: repository accessed, commit identified, Common inspected, eight preceding designs present, workspace and Ledger Core interface inspected; FX, Treasury FX, Finance investment monitoring and AGENTS partially inspected; market risk, capital valuation and treasury FX workspace membership verified but source audits outstanding; provider audit, database/streaming audit, preceding foundation reconciliation, licensing, datasets and individual file contracts outstanding; D4 not achieved; no modifications. The original statement that Market Data directory was absent is historical, not a current finding: this read confirms its design file exists at the pinned commit. Original output-budget rejection is historical. No current provider, dataset, licence, implementation or performance certification follows from this source review.

Section 72 preserves nine universal coverage objectives: registered currencies and available FX environments; instrument quotations; commodities and physical resources; rates, benchmarks and published curves; economic indicators and statistical publications; international/national/regional/local markets; public/private/commercial/community observations; historical/current/delayed/real-time observations; extensible future categories. Availability is not guaranteed merely by registration. Deployment ranges from offline mobile to distributed institutional infrastructure. Precision, provenance, privacy, licensing, reproducibility and resilience remain mandatory. No banking, brokerage, exchange operation, payment processing or custody is introduced.

### Collective qualification handoff (proposed, not admission)

Retain CO18, DA33, XO52, OVL050/052/066/105/151/200 and FC363–380. Functional contracts FC364 published curves, FC366 dataset portability, FC367 FX authority, FC370 observation identity, FC372 observation time, FC373 eligibility, FC376 quotation normalisation, FC377 selection evidence, FC380 series revisions; remaining nine assembly contracts retain existing dispositions. All ten prerequisite routes remain open. Root internal packaging under ADR-003/R1 controls; original vimbai_market_data package proposal is conditional. No new graph edge, public type or file contract admitted. Collective review must bind exact shared numeric and temporal types, opaque reference and evidence contracts, policy revision and budget semantics, verify acyclic dependencies and resolve candidate signatures. Currency conversion and ADR-012 authority, Calendar temporal primitives, Units quantity semantics, Financial Mathematics constructed curves, Statistics estimation, Valuation measurement and Accounting policy remain external. Ledger Core unchanged.

Independent provider acceptance requires deterministic fixture-driven validation, selection, revision and snapshot replay without any named consumer, live feed or network dependency. Integration tests separately demonstrate adapter persistence, rights enforcement and recovery. Migration evidence is not a prerequisite for consumer-neutral provider readiness. Preserve original 32 D4 criteria and 38 phases with B360 dispositions; no checklist item is certified by prose review. Proposed final regression obligations: unknown registered pair remains unavailable; no mandatory provider; offline retained snapshot reproduces pinned inputs; future category validates through declarative schema; observed price never implies valuation or posting; historical audit status never treated as current certification; source correction never rewrites ledger; consumer-free fixture execution. All unexecuted. Individual design consolidation complete; collective qualification, owner approval, implementation and independent D4 assessment remain open.
