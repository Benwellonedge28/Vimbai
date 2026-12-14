# Batch 182 — Reference foundation implementation work packages

Design only. Inherited pinned repository evidence from Batch 127 and earlier assessments; no fresh source or Rust execution. No new paths or dependency admission.

## FC-157 — `src/currency/compatibility/legacy.rs`

- **Responsibility:** Legacy currency lookup and conversion facade
- **Inputs:** Legacy code, date, rate evidence
- **Outputs:** Resolved identity or conversion result
- **Invariant:** Delegate to registry and conversion; preserve legacy errors
- **Failure:** Ambiguous code or unsupported format
- **Semantic prerequisite:** identity/registry.rs; conversion/rates.rs
- **Acceptance:** Reused code without date fails

**Inherited interface:**

```rust
pub fn adapt_currency(code: &str, snapshot: &CurrencySnapshot) -> Result<CurrencyId, CurrencyError>;
```

Reject unknown codes; do not infer denomination. Inputs are borrowed; result owns required evidence or uses qualified immutable handles. No partial authoritative result on failure.

**Implementation change:** Reject unknown codes; do not infer denomination. Bind supplied immutable edition and cutoff where applicable; reject ambiguous or missing evidence. Add regression for the canonical counterexample and verify no partial result on failure.

**Dependency routing:**

| FC-157 | `src/currency/compatibility/legacy.rs` | 3 | 10 | FC-160, FC-166 |  | Reused code without date fails |

**Completion evidence:** source and consumer inventory, compiled Rust interfaces, positive and negative regression results, edition and fixture digests, reviewer admission. Pending.

## FC-158 — `src/currency/compatibility/mod.rs`

- **Responsibility:** Declare and curate currency/compatibility module
- **Inputs:** Qualified child declarations: src/currency/compatibility/legacy.rs
- **Outputs:** Reviewed module namespace
- **Invariant:** No independent algorithms or blanket exports
- **Failure:** Missing or duplicate child declaration
- **Semantic prerequisite:** src/currency/compatibility/legacy.rs
- **Acceptance:** Compile checks resolve each child once and reject private imports

**Inherited interface:**

Assembly only. Registered direct children: `src/currency/compatibility/legacy.rs`. Expose qualified interfaces selectively; no duplicate types or algorithms. Compile and visibility checks required.

**Implementation change:** Declare qualified direct children src/currency/compatibility/legacy.rs. Compile intended exports and reject private imports; no duplicated algorithms or types.

**Dependency routing:**

| FC-158 | `src/currency/compatibility/mod.rs` | 4 | 11 | FC-157 |  | Compile checks resolve each child once and reject private imports |

**Completion evidence:** source and consumer inventory, compiled Rust interfaces, positive and negative regression results, edition and fixture digests, reviewer admission. Pending.

## FC-159 — `src/currency/conversion/mod.rs`

- **Responsibility:** Declare and curate currency/conversion module
- **Inputs:** Qualified child declarations: src/currency/conversion/rates.rs, src/currency/conversion/redenomination.rs, src/currency/conversion/rounding.rs
- **Outputs:** Reviewed module namespace
- **Invariant:** No independent algorithms or blanket exports
- **Failure:** Missing or duplicate child declaration
- **Semantic prerequisite:** src/currency/conversion/rates.rs; src/currency/conversion/redenomination.rs; src/currency/conversion/rounding.rs
- **Acceptance:** Compile checks resolve each child once and reject private imports

**Inherited interface:**

Assembly only. Registered direct children: `src/currency/conversion/rates.rs`, `src/currency/conversion/redenomination.rs`, `src/currency/conversion/rounding.rs`. Expose qualified interfaces selectively; no duplicate types or algorithms. Compile and visibility checks required.

**Implementation change:** Declare qualified direct children src/currency/conversion/rates.rs, src/currency/conversion/redenomination.rs, src/currency/conversion/rounding.rs. Compile intended exports and reject private imports; no duplicated algorithms or types.

**Dependency routing:**

| FC-159 | `src/currency/conversion/mod.rs` | 3 | 10 | FC-160, FC-161, FC-162 |  | Compile checks resolve each child once and reject private imports |

**Completion evidence:** source and consumer inventory, compiled Rust interfaces, positive and negative regression results, edition and fixture digests, reviewer admission. Pending.

## FC-160 — `src/currency/conversion/rates.rs`

- **Responsibility:** Directed rate evidence
- **Inputs:** Source and target IDs, positive rational rate, effective and observation times, provenance
- **Outputs:** Validated directed rate
- **Invariant:** No automatic rate selection or inversion
- **Failure:** Zero rate, missing evidence, wrong pair
- **Semantic prerequisite:** numeric/fractions; currency/identity/registry.rs
- **Acceptance:** 2 target per source converts 3 to 6, inverse only explicitly

**Inherited interface:**

```rust
pub fn convert(amount: &CurrencyAmount, quote: &QualifiedRate, budget: &mut WorkBudget) -> Result<CurrencyAmount, CurrencyError>;
```

Validate quote direction, currency identities and positivity; no implicit rounding. Inputs are borrowed; result owns required evidence or uses qualified immutable handles. No partial authoritative result on failure.

**Implementation change:** Validate quote direction, currency identities and positivity; no implicit rounding. Bind supplied immutable edition and cutoff where applicable; reject ambiguous or missing evidence. Add regression for the canonical counterexample and verify no partial result on failure.

**Dependency routing:**

| FC-160 | `src/currency/conversion/rates.rs` | 2 | 9 | FC-166 | FC-130 | 2 target per source converts 3 to 6, inverse only explicitly |

**Completion evidence:** source and consumer inventory, compiled Rust interfaces, positive and negative regression results, edition and fixture digests, reviewer admission. Pending.

## FC-161 — `src/currency/conversion/redenomination.rs`

- **Responsibility:** Historical legal denomination transition
- **Inputs:** Old and new IDs, positive ratio, effective interval, legal reference
- **Outputs:** Versioned transition evidence
- **Invariant:** Never rewrite original balances
- **Failure:** Missing authority or ambiguous transition
- **Semantic prerequisite:** currency/identity/registry.rs; numeric/fractions
- **Acceptance:** 1000 old to 1 new preserves original 1000 record

**Inherited interface:**

```rust
pub fn redenominate(amount: &CurrencyAmount, rule: &RedenominationRule, budget: &mut WorkBudget) -> Result<CurrencyAmount, CurrencyError>;
```

Require historical authority and effective date; never rewrite committed records. Inputs are borrowed; result owns required evidence or uses qualified immutable handles. No partial authoritative result on failure.

**Implementation change:** Require historical authority and effective date; never rewrite committed records. Bind supplied immutable edition and cutoff where applicable; reject ambiguous or missing evidence. Add regression for the canonical counterexample and verify no partial result on failure.

**Dependency routing:**

| FC-161 | `src/currency/conversion/redenomination.rs` | 2 | 9 | FC-166 | FC-130 | 1000 old to 1 new preserves original 1000 record |

**Completion evidence:** source and consumer inventory, compiled Rust interfaces, positive and negative regression results, edition and fixture digests, reviewer admission. Pending.

## FC-162 — `src/currency/conversion/rounding.rs`

- **Responsibility:** Currency-specific conversion boundary policy
- **Inputs:** Exact rational result, quantum, mode, policy version
- **Outputs:** Quantized amount and exact residual
- **Invariant:** Delegate rounding to Common numeric; no implicit scale
- **Failure:** Missing policy or forbidden loss
- **Semantic prerequisite:** numeric/rounding; monetary/conversion
- **Acceptance:** 1/3 at quantum 0.01 yields 0.33 and residual 1/300 under nearest

**Inherited interface:**

```rust
pub fn quantize_currency(amount: &CurrencyAmount, policy: &SettlementPolicy, budget: &mut WorkBudget) -> Result<Quantized<Money>, CurrencyError>;
```

Return residual and policy identity; no default two decimals. Inputs are borrowed; result owns required evidence or uses qualified immutable handles. No partial authoritative result on failure.

**Implementation change:** Return residual and policy identity; no default two decimals. Bind supplied immutable edition and cutoff where applicable; reject ambiguous or missing evidence. Add regression for the canonical counterexample and verify no partial result on failure.

**Dependency routing:**

| FC-162 | `src/currency/conversion/rounding.rs` | 1 | 9 |  | FC-124, FC-134 | 1/3 at quantum 0.01 yields 0.33 and residual 1/300 under nearest |

**Completion evidence:** source and consumer inventory, compiled Rust interfaces, positive and negative regression results, edition and fixture digests, reviewer admission. Pending.

## FC-163 — `src/currency/denomination/mod.rs`

- **Responsibility:** Declare and curate currency/denomination module
- **Inputs:** Qualified child declarations: src/currency/denomination/subdivision.rs
- **Outputs:** Reviewed module namespace
- **Invariant:** No independent algorithms or blanket exports
- **Failure:** Missing or duplicate child declaration
- **Semantic prerequisite:** src/currency/denomination/subdivision.rs
- **Acceptance:** Compile checks resolve each child once and reject private imports

**Inherited interface:**

Assembly only. Registered direct children: `src/currency/denomination/subdivision.rs`. Expose qualified interfaces selectively; no duplicate types or algorithms. Compile and visibility checks required.

**Implementation change:** Declare qualified direct children src/currency/denomination/subdivision.rs. Compile intended exports and reject private imports; no duplicated algorithms or types.

**Dependency routing:**

| FC-163 | `src/currency/denomination/mod.rs` | 3 | 10 | FC-164 |  | Compile checks resolve each child once and reject private imports |

**Completion evidence:** source and consumer inventory, compiled Rust interfaces, positive and negative regression results, edition and fixture digests, reviewer admission. Pending.

## FC-164 — `src/currency/denomination/subdivision.rs`

- **Responsibility:** Versioned denomination relationships
- **Inputs:** Currency ID, rational subdivision, validity, source
- **Outputs:** Validated denomination graph
- **Invariant:** Positive ratios; consistent cycles; no decimal-only assumption
- **Failure:** Contradictory ratio or unknown identity
- **Semantic prerequisite:** numeric/fractions; currency/identity/registry.rs
- **Acceptance:** 1 major = 12 minor is valid

**Inherited interface:**

```rust
pub fn subdivision(id: &CurrencyId, snapshot: &CurrencySnapshot) -> Result<Subdivision, CurrencyError>;
```

Distinguish cash quantum from decimal subdivision. Inputs are borrowed; result owns required evidence or uses qualified immutable handles. No partial authoritative result on failure.

**Implementation change:** Distinguish cash quantum from decimal subdivision. Bind supplied immutable edition and cutoff where applicable; reject ambiguous or missing evidence. Add regression for the canonical counterexample and verify no partial result on failure.

**Dependency routing:**

| FC-164 | `src/currency/denomination/subdivision.rs` | 2 | 9 | FC-166 | FC-130 | 1 major = 12 minor is valid |

**Completion evidence:** source and consumer inventory, compiled Rust interfaces, positive and negative regression results, edition and fixture digests, reviewer admission. Pending.

## FC-165 — `src/currency/identity/mod.rs`

- **Responsibility:** Declare and curate currency/identity module
- **Inputs:** Qualified child declarations: src/currency/identity/registry.rs
- **Outputs:** Reviewed module namespace
- **Invariant:** No independent algorithms or blanket exports
- **Failure:** Missing or duplicate child declaration
- **Semantic prerequisite:** src/currency/identity/registry.rs
- **Acceptance:** Compile checks resolve each child once and reject private imports

**Inherited interface:**

Assembly only. Registered direct children: `src/currency/identity/registry.rs`. Expose qualified interfaces selectively; no duplicate types or algorithms. Compile and visibility checks required.

**Implementation change:** Declare qualified direct children src/currency/identity/registry.rs. Compile intended exports and reject private imports; no duplicated algorithms or types.

**Dependency routing:**

| FC-165 | `src/currency/identity/mod.rs` | 2 | 9 | FC-166 |  | Compile checks resolve each child once and reject private imports |

**Completion evidence:** source and consumer inventory, compiled Rust interfaces, positive and negative regression results, edition and fixture digests, reviewer admission. Pending.

## FC-166 — `src/currency/identity/registry.rs`

- **Responsibility:** Stable currency identity resolution
- **Inputs:** Opaque ID or alias, effective date, edition and provenance
- **Outputs:** Unique identity or explicit unresolved result
- **Invariant:** Code reuse never merges identities
- **Failure:** Ambiguous alias, conflicting edition
- **Semantic prerequisite:** primitives/identifiers; temporal
- **Acceptance:** Two historical currencies sharing code remain distinct

**Inherited interface:**

```rust
pub fn resolve_currency(code: &str, at: &ReferenceCutoff, snapshot: &CurrencySnapshot) -> Result<CurrencyId, CurrencyError>;
```

Distinguish absent, ambiguous and retired identities. Inputs are borrowed; result owns required evidence or uses qualified immutable handles. No partial authoritative result on failure.

**Implementation change:** Distinguish absent, ambiguous and retired identities. Bind supplied immutable edition and cutoff where applicable; reject ambiguous or missing evidence. Add regression for the canonical counterexample and verify no partial result on failure.

**Dependency routing:**

| FC-166 | `src/currency/identity/registry.rs` | 1 | 8 |  | FC-135, FC-142 | Two historical currencies sharing code remain distinct |

**Completion evidence:** source and consumer inventory, compiled Rust interfaces, positive and negative regression results, edition and fixture digests, reviewer admission. Pending.

## FC-167 — `src/currency/mod.rs`

- **Responsibility:** Declare and curate currency module
- **Inputs:** Qualified child declarations: src/currency/compatibility/mod.rs, src/currency/conversion/mod.rs, src/currency/denomination/mod.rs, src/currency/identity/mod.rs
- **Outputs:** Reviewed module namespace
- **Invariant:** No independent algorithms or blanket exports
- **Failure:** Missing or duplicate child declaration
- **Semantic prerequisite:** src/currency/compatibility/mod.rs; src/currency/conversion/mod.rs; src/currency/denomination/mod.rs; src/currency/identity/mod.rs
- **Acceptance:** Compile checks resolve each child once and reject private imports

**Inherited interface:**

Assembly only. Registered direct children: `src/currency/compatibility/mod.rs`, `src/currency/conversion/mod.rs`, `src/currency/denomination/mod.rs`, `src/currency/identity/mod.rs`. Expose qualified interfaces selectively; no duplicate types or algorithms. Compile and visibility checks required.

**Implementation change:** Declare qualified direct children src/currency/compatibility/mod.rs, src/currency/conversion/mod.rs, src/currency/denomination/mod.rs, src/currency/identity/mod.rs. Compile intended exports and reject private imports; no duplicated algorithms or types.

**Dependency routing:**

| FC-167 | `src/currency/mod.rs` | 5 | 12 | FC-158, FC-159, FC-163, FC-165 |  | Compile checks resolve each child once and reject private imports |

**Completion evidence:** source and consumer inventory, compiled Rust interfaces, positive and negative regression results, edition and fixture digests, reviewer admission. Pending.

## FC-168 — `src/units/conversion/affine.rs`

- **Responsibility:** Affine absolute quantity conversion
- **Inputs:** Value, source/target unit, exact scale and offset, quantity kind
- **Outputs:** Exact rational result
- **Invariant:** Offset applies only to absolute values
- **Failure:** Incompatible kinds or zero scale
- **Semantic prerequisite:** units/identity/registry.rs; numeric/fractions
- **Acceptance:** 0 Celsius maps to 273.15 kelvin; difference 1 maps to 1

**Inherited interface:**

```rust
pub fn convert_affine(q: &Quantity, rule: &AffineRule, budget: &mut WorkBudget) -> Result<Quantity, UnitError>;
```

Distinguish absolute quantities from differences; reject incompatible dimensions. Inputs are borrowed; result owns required evidence or uses qualified immutable handles. No partial authoritative result on failure.

**Implementation change:** Distinguish absolute quantities from differences; reject incompatible dimensions. Bind supplied immutable edition and cutoff where applicable; reject ambiguous or missing evidence. Add regression for the canonical counterexample and verify no partial result on failure.

**Dependency routing:**

| FC-168 | `src/units/conversion/affine.rs` | 3 | 10 | FC-175 | FC-130 | 0 Celsius maps to 273.15 kelvin; difference 1 maps to 1 |

**Completion evidence:** source and consumer inventory, compiled Rust interfaces, positive and negative regression results, edition and fixture digests, reviewer admission. Pending.

## FC-169 — `src/units/conversion/contextual.rs`

- **Responsibility:** Evidence-dependent cross-dimension conversion
- **Inputs:** Quantity, contextual relation, validity, provenance
- **Outputs:** Exact or bounded result with evidence
- **Invariant:** Never infer density or time from unit symbols
- **Failure:** Missing or expired evidence
- **Semantic prerequisite:** units/dimensions/algebra.rs; numeric/fractions
- **Acceptance:** Litres to kilograms fails without density

**Inherited interface:**

```rust
pub fn convert_contextual(q: &Quantity, evidence: &ConversionEvidence, budget: &mut WorkBudget) -> Result<Quantity, UnitError>;
```

Require contextual evidence and validity; no inferred density. Inputs are borrowed; result owns required evidence or uses qualified immutable handles. No partial authoritative result on failure.

**Implementation change:** Require contextual evidence and validity; no inferred density. Bind supplied immutable edition and cutoff where applicable; reject ambiguous or missing evidence. Add regression for the canonical counterexample and verify no partial result on failure.

**Dependency routing:**

| FC-169 | `src/units/conversion/contextual.rs` | 2 | 9 | FC-172 | FC-130 | Litres to kilograms fails without density |

**Completion evidence:** source and consumer inventory, compiled Rust interfaces, positive and negative regression results, edition and fixture digests, reviewer admission. Pending.

## FC-170 — `src/units/conversion/linear.rs`

- **Responsibility:** Exact same-dimension scale conversion
- **Inputs:** Quantity, source and target scale
- **Outputs:** Exact rational quantity
- **Invariant:** Compose scales before rounding
- **Failure:** Zero factor or incompatible kind
- **Semantic prerequisite:** units/identity/registry.rs; numeric/fractions
- **Acceptance:** 1 metre to 100 centimetres and back is exact

**Inherited interface:**

```rust
pub fn convert_linear(q: &Quantity, rule: &LinearRule, budget: &mut WorkBudget) -> Result<Quantity, UnitError>;
```

Use exact rational factors; preserve dimensions. Inputs are borrowed; result owns required evidence or uses qualified immutable handles. No partial authoritative result on failure.

**Implementation change:** Use exact rational factors; preserve dimensions. Bind supplied immutable edition and cutoff where applicable; reject ambiguous or missing evidence. Add regression for the canonical counterexample and verify no partial result on failure.

**Dependency routing:**

| FC-170 | `src/units/conversion/linear.rs` | 3 | 10 | FC-175 | FC-130 | 1 metre to 100 centimetres and back is exact |

**Completion evidence:** source and consumer inventory, compiled Rust interfaces, positive and negative regression results, edition and fixture digests, reviewer admission. Pending.

## FC-171 — `src/units/conversion/mod.rs`

- **Responsibility:** Declare and curate units/conversion module
- **Inputs:** Qualified child declarations: src/units/conversion/affine.rs, src/units/conversion/contextual.rs, src/units/conversion/linear.rs
- **Outputs:** Reviewed module namespace
- **Invariant:** No independent algorithms or blanket exports
- **Failure:** Missing or duplicate child declaration
- **Semantic prerequisite:** src/units/conversion/affine.rs; src/units/conversion/contextual.rs; src/units/conversion/linear.rs
- **Acceptance:** Compile checks resolve each child once and reject private imports

**Inherited interface:**

Assembly only. Registered direct children: `src/units/conversion/affine.rs`, `src/units/conversion/contextual.rs`, `src/units/conversion/linear.rs`. Expose qualified interfaces selectively; no duplicate types or algorithms. Compile and visibility checks required.

**Implementation change:** Declare qualified direct children src/units/conversion/affine.rs, src/units/conversion/contextual.rs, src/units/conversion/linear.rs. Compile intended exports and reject private imports; no duplicated algorithms or types.

**Dependency routing:**

| FC-171 | `src/units/conversion/mod.rs` | 4 | 11 | FC-168, FC-169, FC-170 |  | Compile checks resolve each child once and reject private imports |

**Completion evidence:** source and consumer inventory, compiled Rust interfaces, positive and negative regression results, edition and fixture digests, reviewer admission. Pending.

## FC-172 — `src/units/dimensions/algebra.rs`

- **Responsibility:** Canonical dimensional algebra
- **Inputs:** Dimension vectors, integer exponents, semantic kind
- **Outputs:** Normalized vector and kind
- **Invariant:** Checked exponents; distinguish count and angle
- **Failure:** Incompatible addition or exponent exhaustion
- **Semantic prerequisite:** numeric/integer; primitives
- **Acceptance:** Length times length gives area; length plus time fails

**Inherited interface:**

```rust
pub fn multiply_dimensions(a: &Dimension, b: &Dimension, budget: &mut WorkBudget) -> Result<Dimension, UnitError>;
```

Checked exponent arithmetic; reject budget exhaustion. Inputs are borrowed; result owns required evidence or uses qualified immutable handles. No partial authoritative result on failure.

**Implementation change:** Checked exponent arithmetic; reject budget exhaustion. Bind supplied immutable edition and cutoff where applicable; reject ambiguous or missing evidence. Add regression for the canonical counterexample and verify no partial result on failure.

**Dependency routing:**

| FC-172 | `src/units/dimensions/algebra.rs` | 1 | 8 |  | FC-131, FC-136 | Length times length gives area; length plus time fails |

**Completion evidence:** source and consumer inventory, compiled Rust interfaces, positive and negative regression results, edition and fixture digests, reviewer admission. Pending.

## FC-173 — `src/units/dimensions/mod.rs`

- **Responsibility:** Declare and curate units/dimensions module
- **Inputs:** Qualified child declarations: src/units/dimensions/algebra.rs
- **Outputs:** Reviewed module namespace
- **Invariant:** No independent algorithms or blanket exports
- **Failure:** Missing or duplicate child declaration
- **Semantic prerequisite:** src/units/dimensions/algebra.rs
- **Acceptance:** Compile checks resolve each child once and reject private imports

**Inherited interface:**

Assembly only. Registered direct children: `src/units/dimensions/algebra.rs`. Expose qualified interfaces selectively; no duplicate types or algorithms. Compile and visibility checks required.

**Implementation change:** Declare qualified direct children src/units/dimensions/algebra.rs. Compile intended exports and reject private imports; no duplicated algorithms or types.

**Dependency routing:**

| FC-173 | `src/units/dimensions/mod.rs` | 2 | 9 | FC-172 |  | Compile checks resolve each child once and reject private imports |

**Completion evidence:** source and consumer inventory, compiled Rust interfaces, positive and negative regression results, edition and fixture digests, reviewer admission. Pending.

## FC-174 — `src/units/identity/mod.rs`

- **Responsibility:** Declare and curate units/identity module
- **Inputs:** Qualified child declarations: src/units/identity/registry.rs
- **Outputs:** Reviewed module namespace
- **Invariant:** No independent algorithms or blanket exports
- **Failure:** Missing or duplicate child declaration
- **Semantic prerequisite:** src/units/identity/registry.rs
- **Acceptance:** Compile checks resolve each child once and reject private imports

**Inherited interface:**

Assembly only. Registered direct children: `src/units/identity/registry.rs`. Expose qualified interfaces selectively; no duplicate types or algorithms. Compile and visibility checks required.

**Implementation change:** Declare qualified direct children src/units/identity/registry.rs. Compile intended exports and reject private imports; no duplicated algorithms or types.

**Dependency routing:**

| FC-174 | `src/units/identity/mod.rs` | 3 | 10 | FC-175 |  | Compile checks resolve each child once and reject private imports |

**Completion evidence:** source and consumer inventory, compiled Rust interfaces, positive and negative regression results, edition and fixture digests, reviewer admission. Pending.

## FC-175 — `src/units/identity/registry.rs`

- **Responsibility:** Versioned unit identity
- **Inputs:** ID or alias, system, edition, validity
- **Outputs:** Unique unit definition
- **Invariant:** Symbols alone not globally unique
- **Failure:** Ambiguous symbol or conflicting definition
- **Semantic prerequisite:** primitives/identifiers; units/dimensions/algebra.rs
- **Acceptance:** US and imperial gallon resolve separately

**Inherited interface:**

```rust
pub fn resolve_unit(id: &UnitId, snapshot: &UnitSnapshot) -> Result<UnitDefinition, UnitError>;
```

Versioned unit identity, not display symbol. Inputs are borrowed; result owns required evidence or uses qualified immutable handles. No partial authoritative result on failure.

**Implementation change:** Versioned unit identity, not display symbol. Bind supplied immutable edition and cutoff where applicable; reject ambiguous or missing evidence. Add regression for the canonical counterexample and verify no partial result on failure.

**Dependency routing:**

| FC-175 | `src/units/identity/registry.rs` | 2 | 9 | FC-172 | FC-135 | US and imperial gallon resolve separately |

**Completion evidence:** source and consumer inventory, compiled Rust interfaces, positive and negative regression results, edition and fixture digests, reviewer admission. Pending.

## FC-176 — `src/units/mod.rs`

- **Responsibility:** Declare and curate units module
- **Inputs:** Qualified child declarations: src/units/conversion/mod.rs, src/units/dimensions/mod.rs, src/units/identity/mod.rs, src/units/quantities/mod.rs
- **Outputs:** Reviewed module namespace
- **Invariant:** No independent algorithms or blanket exports
- **Failure:** Missing or duplicate child declaration
- **Semantic prerequisite:** src/units/conversion/mod.rs; src/units/dimensions/mod.rs; src/units/identity/mod.rs; src/units/quantities/mod.rs
- **Acceptance:** Compile checks resolve each child once and reject private imports

**Inherited interface:**

Assembly only. Registered direct children: `src/units/conversion/mod.rs`, `src/units/dimensions/mod.rs`, `src/units/identity/mod.rs`, `src/units/quantities/mod.rs`. Expose qualified interfaces selectively; no duplicate types or algorithms. Compile and visibility checks required.

**Implementation change:** Declare qualified direct children src/units/conversion/mod.rs, src/units/dimensions/mod.rs, src/units/identity/mod.rs, src/units/quantities/mod.rs. Compile intended exports and reject private imports; no duplicated algorithms or types.

**Dependency routing:**

| FC-176 | `src/units/mod.rs` | 5 | 12 | FC-171, FC-173, FC-174, FC-178 |  | Compile checks resolve each child once and reject private imports |

**Completion evidence:** source and consumer inventory, compiled Rust interfaces, positive and negative regression results, edition and fixture digests, reviewer admission. Pending.

## FC-177 — `src/units/quantities/allocation.rs`

- **Responsibility:** Dimension-aware quantity allocation
- **Inputs:** Quantity, compatible weights, explicit quantum and tie order
- **Outputs:** Shares and residual evidence
- **Invariant:** Delegate exact allocation; conserve quantity
- **Failure:** Invalid weights or incompatible dimensions
- **Semantic prerequisite:** monetary/allocation or shared numeric allocation after qualification; units/dimensions/algebra.rs
- **Acceptance:** Three shares of 1 metre sum to exactly 1 metre

**Inherited interface:**

```rust
pub fn allocate_quantity(q: &Quantity, weights: &[WeightedShare], policy: &AllocationPolicy, budget: &mut WorkBudget) -> Result<QuantityAllocation, UnitError>;
```

Conserve signed quantity at declared quantum; reuse generic allocation mechanism. Inputs are borrowed; result owns required evidence or uses qualified immutable handles. No partial authoritative result on failure.

**Implementation change:** Conserve signed quantity at declared quantum; reuse generic allocation mechanism. Bind supplied immutable edition and cutoff where applicable; reject ambiguous or missing evidence. Add regression for the canonical counterexample and verify no partial result on failure.

**Dependency routing:**

| FC-177 | `src/units/quantities/allocation.rs` | 2 | 9 | FC-172 |  | Three shares of 1 metre sum to exactly 1 metre |

**Completion evidence:** source and consumer inventory, compiled Rust interfaces, positive and negative regression results, edition and fixture digests, reviewer admission. Pending.

## FC-178 — `src/units/quantities/mod.rs`

- **Responsibility:** Declare and curate units/quantities module
- **Inputs:** Qualified child declarations: src/units/quantities/allocation.rs
- **Outputs:** Reviewed module namespace
- **Invariant:** No independent algorithms or blanket exports
- **Failure:** Missing or duplicate child declaration
- **Semantic prerequisite:** src/units/quantities/allocation.rs
- **Acceptance:** Compile checks resolve each child once and reject private imports

**Inherited interface:**

Assembly only. Registered direct children: `src/units/quantities/allocation.rs`. Expose qualified interfaces selectively; no duplicate types or algorithms. Compile and visibility checks required.

**Implementation change:** Declare qualified direct children src/units/quantities/allocation.rs. Compile intended exports and reject private imports; no duplicated algorithms or types.

**Dependency routing:**

| FC-178 | `src/units/quantities/mod.rs` | 3 | 10 | FC-177 |  | Compile checks resolve each child once and reject private imports |

**Completion evidence:** source and consumer inventory, compiled Rust interfaces, positive and negative regression results, edition and fixture digests, reviewer admission. Pending.

## FC-179 — `src/calendar/business/adjustment.rs`

- **Responsibility:** Business-day convention application
- **Inputs:** Date, edition, convention, search budget
- **Outputs:** Adjusted date and evidence
- **Invariant:** Modified following respects original month
- **Failure:** No eligible date within budget
- **Semantic prerequisite:** calendar/business/editions.rs; calendar/civil/validation.rs
- **Acceptance:** Month-end holiday with next business day next month uses preceding under modified following

**Inherited interface:**

```rust
pub fn adjust_business_day(date: &CivilDate, rule: &AdjustmentRule, calendar: &CalendarEdition, budget: &mut WorkBudget) -> Result<CivilDate, CalendarError>;
```

Bound search by budget; missing calendar coverage fails. Inputs are borrowed; result owns required evidence or uses qualified immutable handles. No partial authoritative result on failure.

**Implementation change:** Bound search by budget; missing calendar coverage fails. Bind supplied immutable edition and cutoff where applicable; reject ambiguous or missing evidence. Add regression for the canonical counterexample and verify no partial result on failure.

**Dependency routing:**

| FC-179 | `src/calendar/business/adjustment.rs` | 4 | 9 | FC-180, FC-183 |  | Month-end holiday with next business day next month uses preceding under modified following |

**Completion evidence:** source and consumer inventory, compiled Rust interfaces, positive and negative regression results, edition and fixture digests, reviewer admission. Pending.

## FC-180 — `src/calendar/business/editions.rs`

- **Responsibility:** Versioned business calendar definition
- **Inputs:** Calendar ID, jurisdiction reference, holidays, weekend rules, validity
- **Outputs:** Immutable edition
- **Invariant:** No universal weekend assumption
- **Failure:** Conflicting rules or missing coverage
- **Semantic prerequisite:** primitives/identifiers; temporal
- **Acceptance:** Friday can be nonworking in one edition and working in another

**Inherited interface:**

```rust
pub fn select_calendar(id: &CalendarId, cutoff: &ReferenceCutoff, snapshot: &CalendarSnapshot) -> Result<CalendarEdition, CalendarError>;
```

Separate effective and knowledge cutoffs. Inputs are borrowed; result owns required evidence or uses qualified immutable handles. No partial authoritative result on failure.

**Implementation change:** Separate effective and knowledge cutoffs. Bind supplied immutable edition and cutoff where applicable; reject ambiguous or missing evidence. Add regression for the canonical counterexample and verify no partial result on failure.

**Dependency routing:**

| FC-180 | `src/calendar/business/editions.rs` | 1 | 8 |  | FC-135, FC-142 | Friday can be nonworking in one edition and working in another |

**Completion evidence:** source and consumer inventory, compiled Rust interfaces, positive and negative regression results, edition and fixture digests, reviewer admission. Pending.

## FC-181 — `src/calendar/business/mod.rs`

- **Responsibility:** Declare and curate calendar/business module
- **Inputs:** Qualified child declarations: src/calendar/business/adjustment.rs, src/calendar/business/editions.rs
- **Outputs:** Reviewed module namespace
- **Invariant:** No independent algorithms or blanket exports
- **Failure:** Missing or duplicate child declaration
- **Semantic prerequisite:** src/calendar/business/adjustment.rs; src/calendar/business/editions.rs
- **Acceptance:** Compile checks resolve each child once and reject private imports

**Inherited interface:**

Assembly only. Registered direct children: `src/calendar/business/adjustment.rs`, `src/calendar/business/editions.rs`. Expose qualified interfaces selectively; no duplicate types or algorithms. Compile and visibility checks required.

**Implementation change:** Declare qualified direct children src/calendar/business/adjustment.rs, src/calendar/business/editions.rs. Compile intended exports and reject private imports; no duplicated algorithms or types.

**Dependency routing:**

| FC-181 | `src/calendar/business/mod.rs` | 5 | 10 | FC-179, FC-180 |  | Compile checks resolve each child once and reject private imports |

**Completion evidence:** source and consumer inventory, compiled Rust interfaces, positive and negative regression results, edition and fixture digests, reviewer admission. Pending.

## FC-182 — `src/calendar/civil/mod.rs`

- **Responsibility:** Declare and curate calendar/civil module
- **Inputs:** Qualified child declarations: src/calendar/civil/validation.rs
- **Outputs:** Reviewed module namespace
- **Invariant:** No independent algorithms or blanket exports
- **Failure:** Missing or duplicate child declaration
- **Semantic prerequisite:** src/calendar/civil/validation.rs
- **Acceptance:** Compile checks resolve each child once and reject private imports

**Inherited interface:**

Assembly only. Registered direct children: `src/calendar/civil/validation.rs`. Expose qualified interfaces selectively; no duplicate types or algorithms. Compile and visibility checks required.

**Implementation change:** Declare qualified direct children src/calendar/civil/validation.rs. Compile intended exports and reject private imports; no duplicated algorithms or types.

**Dependency routing:**

| FC-182 | `src/calendar/civil/mod.rs` | 4 | 4 | FC-183 |  | Compile checks resolve each child once and reject private imports |

**Completion evidence:** source and consumer inventory, compiled Rust interfaces, positive and negative regression results, edition and fixture digests, reviewer admission. Pending.

## FC-183 — `src/calendar/civil/validation.rs`

- **Responsibility:** Calendar-specific civil date validation
- **Inputs:** Calendar system and year/month/day
- **Outputs:** Validated date
- **Invariant:** Apply explicit calendar leap rules
- **Failure:** Invalid date or unsupported system
- **Semantic prerequisite:** temporal/civil_date.rs
- **Acceptance:** Gregorian 1900-02-29 fails; 2000-02-29 succeeds

**Inherited interface:**

```rust
pub fn validate_date(parts: &DateParts, edition: &CalendarEdition) -> Result<CivilDate, CalendarError>;
```

Reject impossible dates, including invalid leap days. Inputs are borrowed; result owns required evidence or uses qualified immutable handles. No partial authoritative result on failure.

**Implementation change:** Reject impossible dates, including invalid leap days. Bind supplied immutable edition and cutoff where applicable; reject ambiguous or missing evidence. Add regression for the canonical counterexample and verify no partial result on failure.

**Dependency routing:**

| FC-183 | `src/calendar/civil/validation.rs` | 3 | 3 | FC-075 |  | Gregorian 1900-02-29 fails; 2000-02-29 succeeds |

**Completion evidence:** source and consumer inventory, compiled Rust interfaces, positive and negative regression results, edition and fixture digests, reviewer admission. Pending.

## FC-184 — `src/calendar/compatibility/legacy.rs`

- **Responsibility:** Legacy date facade
- **Inputs:** Historical date text and explicit convention
- **Outputs:** Validated date or preserved failure
- **Invariant:** No silent repair
- **Failure:** Malformed or ambiguous date
- **Semantic prerequisite:** calendar/civil/validation.rs; temporal/parsing.rs
- **Acceptance:** 2025-02-30 rejected without rewriting input

**Inherited interface:**

```rust
pub fn adapt_legacy_date(text: &str, edition: &CalendarEdition) -> Result<CivilDate, CalendarError>;
```

No malformed-to-zero coercion. Inputs are borrowed; result owns required evidence or uses qualified immutable handles. No partial authoritative result on failure.

**Implementation change:** No malformed-to-zero coercion. Bind supplied immutable edition and cutoff where applicable; reject ambiguous or missing evidence. Add regression for the canonical counterexample and verify no partial result on failure.

**Dependency routing:**

| FC-184 | `src/calendar/compatibility/legacy.rs` | 4 | 4 | FC-080, FC-183 |  | 2025-02-30 rejected without rewriting input |

**Completion evidence:** source and consumer inventory, compiled Rust interfaces, positive and negative regression results, edition and fixture digests, reviewer admission. Pending.

## FC-185 — `src/calendar/compatibility/mod.rs`

- **Responsibility:** Declare and curate calendar/compatibility module
- **Inputs:** Qualified child declarations: src/calendar/compatibility/legacy.rs
- **Outputs:** Reviewed module namespace
- **Invariant:** No independent algorithms or blanket exports
- **Failure:** Missing or duplicate child declaration
- **Semantic prerequisite:** src/calendar/compatibility/legacy.rs
- **Acceptance:** Compile checks resolve each child once and reject private imports

**Inherited interface:**

Assembly only. Registered direct children: `src/calendar/compatibility/legacy.rs`. Expose qualified interfaces selectively; no duplicate types or algorithms. Compile and visibility checks required.

**Implementation change:** Declare qualified direct children src/calendar/compatibility/legacy.rs. Compile intended exports and reject private imports; no duplicated algorithms or types.

**Dependency routing:**

| FC-185 | `src/calendar/compatibility/mod.rs` | 5 | 5 | FC-184 |  | Compile checks resolve each child once and reject private imports |

**Completion evidence:** source and consumer inventory, compiled Rust interfaces, positive and negative regression results, edition and fixture digests, reviewer admission. Pending.

## FC-186 — `src/calendar/day_count/conventions.rs`

- **Responsibility:** Exact day-count convention
- **Inputs:** Dates, convention edition, schedule evidence
- **Outputs:** Rational year fraction
- **Invariant:** Endpoint and denominator rules explicit
- **Failure:** Missing schedule or invalid ordering
- **Semantic prerequisite:** calendar/civil/validation.rs; numeric/fractions
- **Acceptance:** ACT/365F for one day returns 1/365

**Inherited interface:**

```rust
pub fn year_fraction(interval: &DateInterval, convention: &DayCountConvention, budget: &mut WorkBudget) -> Result<Rational, CalendarError>;
```

Explicit endpoint and convention; no universal 365-day basis. Inputs are borrowed; result owns required evidence or uses qualified immutable handles. No partial authoritative result on failure.

**Implementation change:** Explicit endpoint and convention; no universal 365-day basis. Bind supplied immutable edition and cutoff where applicable; reject ambiguous or missing evidence. Add regression for the canonical counterexample and verify no partial result on failure.

**Dependency routing:**

| FC-186 | `src/calendar/day_count/conventions.rs` | 4 | 6 | FC-183 | FC-130 | ACT/365F for one day returns 1/365 |

**Completion evidence:** source and consumer inventory, compiled Rust interfaces, positive and negative regression results, edition and fixture digests, reviewer admission. Pending.

## FC-187 — `src/calendar/day_count/mod.rs`

- **Responsibility:** Declare and curate calendar/day_count module
- **Inputs:** Qualified child declarations: src/calendar/day_count/conventions.rs
- **Outputs:** Reviewed module namespace
- **Invariant:** No independent algorithms or blanket exports
- **Failure:** Missing or duplicate child declaration
- **Semantic prerequisite:** src/calendar/day_count/conventions.rs
- **Acceptance:** Compile checks resolve each child once and reject private imports

**Inherited interface:**

Assembly only. Registered direct children: `src/calendar/day_count/conventions.rs`. Expose qualified interfaces selectively; no duplicate types or algorithms. Compile and visibility checks required.

**Implementation change:** Declare qualified direct children src/calendar/day_count/conventions.rs. Compile intended exports and reject private imports; no duplicated algorithms or types.

**Dependency routing:**

| FC-187 | `src/calendar/day_count/mod.rs` | 5 | 7 | FC-186 |  | Compile checks resolve each child once and reject private imports |

**Completion evidence:** source and consumer inventory, compiled Rust interfaces, positive and negative regression results, edition and fixture digests, reviewer admission. Pending.

## FC-188 — `src/calendar/intervals/boundaries.rs`

- **Responsibility:** Calendar-aware interval boundaries
- **Inputs:** Validated endpoints and inclusion policy
- **Outputs:** Interval or intersection
- **Invariant:** Delegate generic interval predicates; no period closure authority
- **Failure:** Inverted endpoints or incompatible calendars
- **Semantic prerequisite:** temporal/interval.rs; calendar/civil/validation.rs
- **Acceptance:** Adjacent half-open intervals share no day

**Inherited interface:**

```rust
pub fn validate_interval(start: &CivilDate, end: &CivilDate) -> Result<DateInterval, CalendarError>;
```

Half-open interval proposal; reject reversed endpoints. Inputs are borrowed; result owns required evidence or uses qualified immutable handles. No partial authoritative result on failure.

**Implementation change:** Half-open interval proposal; reject reversed endpoints. Bind supplied immutable edition and cutoff where applicable; reject ambiguous or missing evidence. Add regression for the canonical counterexample and verify no partial result on failure.

**Dependency routing:**

| FC-188 | `src/calendar/intervals/boundaries.rs` | 5 | 5 | FC-079, FC-183 |  | Adjacent half-open intervals share no day |

**Completion evidence:** source and consumer inventory, compiled Rust interfaces, positive and negative regression results, edition and fixture digests, reviewer admission. Pending.

## FC-189 — `src/calendar/intervals/mod.rs`

- **Responsibility:** Declare and curate calendar/intervals module
- **Inputs:** Qualified child declarations: src/calendar/intervals/boundaries.rs
- **Outputs:** Reviewed module namespace
- **Invariant:** No independent algorithms or blanket exports
- **Failure:** Missing or duplicate child declaration
- **Semantic prerequisite:** src/calendar/intervals/boundaries.rs
- **Acceptance:** Compile checks resolve each child once and reject private imports

**Inherited interface:**

Assembly only. Registered direct children: `src/calendar/intervals/boundaries.rs`. Expose qualified interfaces selectively; no duplicate types or algorithms. Compile and visibility checks required.

**Implementation change:** Declare qualified direct children src/calendar/intervals/boundaries.rs. Compile intended exports and reject private imports; no duplicated algorithms or types.

**Dependency routing:**

| FC-189 | `src/calendar/intervals/mod.rs` | 6 | 6 | FC-188 |  | Compile checks resolve each child once and reject private imports |

**Completion evidence:** source and consumer inventory, compiled Rust interfaces, positive and negative regression results, edition and fixture digests, reviewer admission. Pending.

## FC-190 — `src/calendar/mod.rs`

- **Responsibility:** Declare and curate calendar module
- **Inputs:** Qualified child declarations: src/calendar/business/mod.rs, src/calendar/civil/mod.rs, src/calendar/compatibility/mod.rs, src/calendar/day_count/mod.rs, src/calendar/intervals/mod.rs, src/calendar/temporal/mod.rs
- **Outputs:** Reviewed module namespace
- **Invariant:** No independent algorithms or blanket exports
- **Failure:** Missing or duplicate child declaration
- **Semantic prerequisite:** src/calendar/business/mod.rs; src/calendar/civil/mod.rs; src/calendar/compatibility/mod.rs; src/calendar/day_count/mod.rs; src/calendar/intervals/mod.rs; src/calendar/temporal/mod.rs
- **Acceptance:** Compile checks resolve each child once and reject private imports

**Inherited interface:**

Assembly only. Registered direct children: `src/calendar/business/mod.rs`, `src/calendar/civil/mod.rs`, `src/calendar/compatibility/mod.rs`, `src/calendar/day_count/mod.rs`, `src/calendar/intervals/mod.rs`, `src/calendar/temporal/mod.rs`. Expose qualified interfaces selectively; no duplicate types or algorithms. Compile and visibility checks required.

**Implementation change:** Declare qualified direct children src/calendar/business/mod.rs, src/calendar/civil/mod.rs, src/calendar/compatibility/mod.rs, src/calendar/day_count/mod.rs, src/calendar/intervals/mod.rs, src/calendar/temporal/mod.rs. Compile intended exports and reject private imports; no duplicated algorithms or types.

**Dependency routing:**

| FC-190 | `src/calendar/mod.rs` | 7 | 11 | FC-181, FC-182, FC-185, FC-187, FC-189, FC-191 |  | Compile checks resolve each child once and reject private imports |

**Completion evidence:** source and consumer inventory, compiled Rust interfaces, positive and negative regression results, edition and fixture digests, reviewer admission. Pending.

## FC-191 — `src/calendar/temporal/mod.rs`

- **Responsibility:** Declare and curate calendar/temporal module
- **Inputs:** Qualified child declarations: src/calendar/temporal/zones.rs
- **Outputs:** Reviewed module namespace
- **Invariant:** No independent algorithms or blanket exports
- **Failure:** Missing or duplicate child declaration
- **Semantic prerequisite:** src/calendar/temporal/zones.rs
- **Acceptance:** Compile checks resolve each child once and reject private imports

**Inherited interface:**

Assembly only. Registered direct children: `src/calendar/temporal/zones.rs`. Expose qualified interfaces selectively; no duplicate types or algorithms. Compile and visibility checks required.

**Implementation change:** Declare qualified direct children src/calendar/temporal/zones.rs. Compile intended exports and reject private imports; no duplicated algorithms or types.

**Dependency routing:**

| FC-191 | `src/calendar/temporal/mod.rs` | 4 | 4 | FC-192 |  | Compile checks resolve each child once and reject private imports |

**Completion evidence:** source and consumer inventory, compiled Rust interfaces, positive and negative regression results, edition and fixture digests, reviewer admission. Pending.

## FC-192 — `src/calendar/temporal/zones.rs`

- **Responsibility:** Versioned local time resolution
- **Inputs:** Local time, zone ID, rules edition, disambiguation
- **Outputs:** Instant or ambiguity/nonexistence result
- **Invariant:** No host-local default
- **Failure:** Gap, overlap without choice, missing rules
- **Semantic prerequisite:** temporal/instant.rs; temporal/offset.rs
- **Acceptance:** DST overlap requires explicit choice

**Inherited interface:**

```rust
pub fn resolve_local(local: &LocalDateTime, zone: &ZoneEdition) -> Result<LocalResolution, CalendarError>;
```

Represent gaps and overlaps explicitly; no silent DST choice. Inputs are borrowed; result owns required evidence or uses qualified immutable handles. No partial authoritative result on failure.

**Implementation change:** Represent gaps and overlaps explicitly; no silent DST choice. Bind supplied immutable edition and cutoff where applicable; reject ambiguous or missing evidence. Add regression for the canonical counterexample and verify no partial result on failure.

**Dependency routing:**

| FC-192 | `src/calendar/temporal/zones.rs` | 3 | 3 | FC-076, FC-078 |  | DST overlap requires explicit choice |

**Completion evidence:** source and consumer inventory, compiled Rust interfaces, positive and negative regression results, edition and fixture digests, reviewer admission. Pending.

## FC-193 — `src/jurisdiction/applicability/context.rs`

- **Responsibility:** Resolve candidate jurisdiction context
- **Inputs:** Territory, authority, effective date, evidence edition
- **Outputs:** Candidate jurisdiction set with reasons
- **Invariant:** Never decide legal liability
- **Failure:** Missing or contradictory evidence
- **Semantic prerequisite:** territory/relationships.rs; validity/bitemporal.rs
- **Acceptance:** Overlapping authorities remain distinct

**Inherited interface:**

```rust
pub fn applicability_candidates(context: &ApplicabilityContext, snapshot: &JurisdictionSnapshot, budget: &mut WorkBudget) -> Result<ApplicabilityCandidates, JurisdictionError>;
```

Return candidates, not legal conclusions. Inputs are borrowed; result owns required evidence or uses qualified immutable handles. No partial authoritative result on failure.

**Implementation change:** Return candidates, not legal conclusions. Bind supplied immutable edition and cutoff where applicable; reject ambiguous or missing evidence. Add regression for the canonical counterexample and verify no partial result on failure.

**Dependency routing:**

| FC-193 | `src/jurisdiction/applicability/context.rs` | 3 | 10 | FC-205, FC-206 |  | Overlapping authorities remain distinct |

**Completion evidence:** source and consumer inventory, compiled Rust interfaces, positive and negative regression results, edition and fixture digests, reviewer admission. Pending.

## FC-194 — `src/jurisdiction/applicability/mod.rs`

- **Responsibility:** Declare and curate jurisdiction/applicability module
- **Inputs:** Qualified child declarations: src/jurisdiction/applicability/context.rs
- **Outputs:** Reviewed module namespace
- **Invariant:** No independent algorithms or blanket exports
- **Failure:** Missing or duplicate child declaration
- **Semantic prerequisite:** src/jurisdiction/applicability/context.rs
- **Acceptance:** Compile checks resolve each child once and reject private imports

**Inherited interface:**

Assembly only. Registered direct children: `src/jurisdiction/applicability/context.rs`. Expose qualified interfaces selectively; no duplicate types or algorithms. Compile and visibility checks required.

**Implementation change:** Declare qualified direct children src/jurisdiction/applicability/context.rs. Compile intended exports and reject private imports; no duplicated algorithms or types.

**Dependency routing:**

| FC-194 | `src/jurisdiction/applicability/mod.rs` | 4 | 11 | FC-193 |  | Compile checks resolve each child once and reject private imports |

**Completion evidence:** source and consumer inventory, compiled Rust interfaces, positive and negative regression results, edition and fixture digests, reviewer admission. Pending.

## FC-195 — `src/jurisdiction/authority/instruments.rs`

- **Responsibility:** Represent authority instrument references
- **Inputs:** Issuer ID, instrument ID, edition, validity, provenance
- **Outputs:** Validated instrument reference
- **Invariant:** No inference of legal enforceability
- **Failure:** Unknown issuer or missing provenance
- **Semantic prerequisite:** identity/authority.rs; validity/bitemporal.rs
- **Acceptance:** Repealed instrument remains historically addressable

**Inherited interface:**

```rust
pub fn resolve_instrument(id: &InstrumentId, cutoff: &ReferenceCutoff, snapshot: &JurisdictionSnapshot) -> Result<AuthorityInstrument, JurisdictionError>;
```

Preserve issuer, edition and provenance. Inputs are borrowed; result owns required evidence or uses qualified immutable handles. No partial authoritative result on failure.

**Implementation change:** Preserve issuer, edition and provenance. Bind supplied immutable edition and cutoff where applicable; reject ambiguous or missing evidence. Add regression for the canonical counterexample and verify no partial result on failure.

**Dependency routing:**

| FC-195 | `src/jurisdiction/authority/instruments.rs` | 2 | 9 | FC-199, FC-206 |  | Repealed instrument remains historically addressable |

**Completion evidence:** source and consumer inventory, compiled Rust interfaces, positive and negative regression results, edition and fixture digests, reviewer admission. Pending.

## FC-196 — `src/jurisdiction/authority/mod.rs`

- **Responsibility:** Declare and curate jurisdiction/authority module
- **Inputs:** Qualified child declarations: src/jurisdiction/authority/instruments.rs
- **Outputs:** Reviewed module namespace
- **Invariant:** No independent algorithms or blanket exports
- **Failure:** Missing or duplicate child declaration
- **Semantic prerequisite:** src/jurisdiction/authority/instruments.rs
- **Acceptance:** Compile checks resolve each child once and reject private imports

**Inherited interface:**

Assembly only. Registered direct children: `src/jurisdiction/authority/instruments.rs`. Expose qualified interfaces selectively; no duplicate types or algorithms. Compile and visibility checks required.

**Implementation change:** Declare qualified direct children src/jurisdiction/authority/instruments.rs. Compile intended exports and reject private imports; no duplicated algorithms or types.

**Dependency routing:**

| FC-196 | `src/jurisdiction/authority/mod.rs` | 3 | 10 | FC-195 |  | Compile checks resolve each child once and reject private imports |

**Completion evidence:** source and consumer inventory, compiled Rust interfaces, positive and negative regression results, edition and fixture digests, reviewer admission. Pending.

## FC-197 — `src/jurisdiction/compatibility/mapping.rs`

- **Responsibility:** Map legacy jurisdiction aliases
- **Inputs:** Legacy code, edition and effective date
- **Outputs:** Unique ID or ambiguity
- **Invariant:** No silent country default
- **Failure:** Ambiguous or missing mapping
- **Semantic prerequisite:** registry/validation.rs
- **Acceptance:** Reused code without date fails

**Inherited interface:**

```rust
pub fn map_legacy_jurisdiction(code: &str, snapshot: &JurisdictionSnapshot) -> Result<MappingEvidence, JurisdictionError>;
```

Mapping ambiguity is explicit; no inferred equivalence. Inputs are borrowed; result owns required evidence or uses qualified immutable handles. No partial authoritative result on failure.

**Implementation change:** Mapping ambiguity is explicit; no inferred equivalence. Bind supplied immutable edition and cutoff where applicable; reject ambiguous or missing evidence. Add regression for the canonical counterexample and verify no partial result on failure.

**Dependency routing:**

| FC-197 | `src/jurisdiction/compatibility/mapping.rs` | 4 | 11 | FC-203 |  | Reused code without date fails |

**Completion evidence:** source and consumer inventory, compiled Rust interfaces, positive and negative regression results, edition and fixture digests, reviewer admission. Pending.

## FC-198 — `src/jurisdiction/compatibility/mod.rs`

- **Responsibility:** Declare and curate jurisdiction/compatibility module
- **Inputs:** Qualified child declarations: src/jurisdiction/compatibility/mapping.rs
- **Outputs:** Reviewed module namespace
- **Invariant:** No independent algorithms or blanket exports
- **Failure:** Missing or duplicate child declaration
- **Semantic prerequisite:** src/jurisdiction/compatibility/mapping.rs
- **Acceptance:** Compile checks resolve each child once and reject private imports

**Inherited interface:**

Assembly only. Registered direct children: `src/jurisdiction/compatibility/mapping.rs`. Expose qualified interfaces selectively; no duplicate types or algorithms. Compile and visibility checks required.

**Implementation change:** Declare qualified direct children src/jurisdiction/compatibility/mapping.rs. Compile intended exports and reject private imports; no duplicated algorithms or types.

**Dependency routing:**

| FC-198 | `src/jurisdiction/compatibility/mod.rs` | 5 | 12 | FC-197 |  | Compile checks resolve each child once and reject private imports |

**Completion evidence:** source and consumer inventory, compiled Rust interfaces, positive and negative regression results, edition and fixture digests, reviewer admission. Pending.

## FC-199 — `src/jurisdiction/identity/authority.rs`

- **Responsibility:** Define stable authority identity
- **Inputs:** Namespace, opaque ID, issuer evidence
- **Outputs:** Authority reference
- **Invariant:** Identity independent of display name
- **Failure:** Conflicting identity binding
- **Semantic prerequisite:** Common identifiers
- **Acceptance:** Renamed authority retains identity

**Inherited interface:**

```rust
pub fn resolve_authority(id: &AuthorityId, snapshot: &JurisdictionSnapshot) -> Result<AuthorityIdentity, JurisdictionError>;
```

Identity does not authenticate authority. Inputs are borrowed; result owns required evidence or uses qualified immutable handles. No partial authoritative result on failure.

**Implementation change:** Identity does not authenticate authority. Bind supplied immutable edition and cutoff where applicable; reject ambiguous or missing evidence. Add regression for the canonical counterexample and verify no partial result on failure.

**Dependency routing:**

| FC-199 | `src/jurisdiction/identity/authority.rs` | 1 | 5 |  | FC-135 | Renamed authority retains identity |

**Completion evidence:** source and consumer inventory, compiled Rust interfaces, positive and negative regression results, edition and fixture digests, reviewer admission. Pending.

## FC-200 — `src/jurisdiction/identity/mod.rs`

- **Responsibility:** Declare and curate jurisdiction/identity module
- **Inputs:** Qualified child declarations: src/jurisdiction/identity/authority.rs
- **Outputs:** Reviewed module namespace
- **Invariant:** No independent algorithms or blanket exports
- **Failure:** Missing or duplicate child declaration
- **Semantic prerequisite:** src/jurisdiction/identity/authority.rs
- **Acceptance:** Compile checks resolve each child once and reject private imports

**Inherited interface:**

Assembly only. Registered direct children: `src/jurisdiction/identity/authority.rs`. Expose qualified interfaces selectively; no duplicate types or algorithms. Compile and visibility checks required.

**Implementation change:** Declare qualified direct children src/jurisdiction/identity/authority.rs. Compile intended exports and reject private imports; no duplicated algorithms or types.

**Dependency routing:**

| FC-200 | `src/jurisdiction/identity/mod.rs` | 2 | 6 | FC-199 |  | Compile checks resolve each child once and reject private imports |

**Completion evidence:** source and consumer inventory, compiled Rust interfaces, positive and negative regression results, edition and fixture digests, reviewer admission. Pending.

## FC-201 — `src/jurisdiction/mod.rs`

- **Responsibility:** Declare and curate jurisdiction module
- **Inputs:** Qualified child declarations: src/jurisdiction/applicability/mod.rs, src/jurisdiction/authority/mod.rs, src/jurisdiction/compatibility/mod.rs, src/jurisdiction/identity/mod.rs, src/jurisdiction/registry/mod.rs, src/jurisdiction/territory/mod.rs, src/jurisdiction/validity/mod.rs
- **Outputs:** Reviewed module namespace
- **Invariant:** No independent algorithms or blanket exports
- **Failure:** Missing or duplicate child declaration
- **Semantic prerequisite:** src/jurisdiction/applicability/mod.rs; src/jurisdiction/authority/mod.rs; src/jurisdiction/compatibility/mod.rs; src/jurisdiction/identity/mod.rs; src/jurisdiction/registry/mod.rs; src/jurisdiction/territory/mod.rs; src/jurisdiction/validity/mod.rs
- **Acceptance:** Compile checks resolve each child once and reject private imports

**Inherited interface:**

Assembly only. Registered direct children: `src/jurisdiction/applicability/mod.rs`, `src/jurisdiction/authority/mod.rs`, `src/jurisdiction/compatibility/mod.rs`, `src/jurisdiction/identity/mod.rs`, `src/jurisdiction/registry/mod.rs`, `src/jurisdiction/territory/mod.rs`, `src/jurisdiction/validity/mod.rs`. Expose qualified interfaces selectively; no duplicate types or algorithms. Compile and visibility checks required.

**Implementation change:** Declare qualified direct children src/jurisdiction/applicability/mod.rs, src/jurisdiction/authority/mod.rs, src/jurisdiction/compatibility/mod.rs, src/jurisdiction/identity/mod.rs, src/jurisdiction/registry/mod.rs, src/jurisdiction/territory/mod.rs, src/jurisdiction/validity/mod.rs. Compile intended exports and reject private imports; no duplicated algorithms or types.

**Dependency routing:**

| FC-201 | `src/jurisdiction/mod.rs` | 6 | 13 | FC-194, FC-196, FC-198, FC-200, FC-202, FC-204, FC-207 |  | Compile checks resolve each child once and reject private imports |

**Completion evidence:** source and consumer inventory, compiled Rust interfaces, positive and negative regression results, edition and fixture digests, reviewer admission. Pending.

## FC-202 — `src/jurisdiction/registry/mod.rs`

- **Responsibility:** Declare and curate jurisdiction/registry module
- **Inputs:** Qualified child declarations: src/jurisdiction/registry/validation.rs
- **Outputs:** Reviewed module namespace
- **Invariant:** No independent algorithms or blanket exports
- **Failure:** Missing or duplicate child declaration
- **Semantic prerequisite:** src/jurisdiction/registry/validation.rs
- **Acceptance:** Compile checks resolve each child once and reject private imports

**Inherited interface:**

Assembly only. Registered direct children: `src/jurisdiction/registry/validation.rs`. Expose qualified interfaces selectively; no duplicate types or algorithms. Compile and visibility checks required.

**Implementation change:** Declare qualified direct children src/jurisdiction/registry/validation.rs. Compile intended exports and reject private imports; no duplicated algorithms or types.

**Dependency routing:**

| FC-202 | `src/jurisdiction/registry/mod.rs` | 4 | 11 | FC-203 |  | Compile checks resolve each child once and reject private imports |

**Completion evidence:** source and consumer inventory, compiled Rust interfaces, positive and negative regression results, edition and fixture digests, reviewer admission. Pending.

## FC-203 — `src/jurisdiction/registry/validation.rs`

- **Responsibility:** Validate jurisdiction snapshot
- **Inputs:** Authority and territory definitions, relationships, editions
- **Outputs:** Validated immutable snapshot
- **Invariant:** Reject contradictory duplicate definitions
- **Failure:** Missing reference or invalid interval
- **Semantic prerequisite:** identity/authority.rs; territory/relationships.rs
- **Acceptance:** Conflicting same-edition ID fails

**Inherited interface:**

```rust
pub fn validate_registry(snapshot: &JurisdictionSnapshot, budget: &mut WorkBudget) -> Result<(), JurisdictionError>;
```

Check scoped uniqueness, references and relationship constraints. Inputs are borrowed; result owns required evidence or uses qualified immutable handles. No partial authoritative result on failure.

**Implementation change:** Check scoped uniqueness, references and relationship constraints. Bind supplied immutable edition and cutoff where applicable; reject ambiguous or missing evidence. Add regression for the canonical counterexample and verify no partial result on failure.

**Dependency routing:**

| FC-203 | `src/jurisdiction/registry/validation.rs` | 3 | 10 | FC-199, FC-205 |  | Conflicting same-edition ID fails |

**Completion evidence:** source and consumer inventory, compiled Rust interfaces, positive and negative regression results, edition and fixture digests, reviewer admission. Pending.

## FC-204 — `src/jurisdiction/territory/mod.rs`

- **Responsibility:** Declare and curate jurisdiction/territory module
- **Inputs:** Qualified child declarations: src/jurisdiction/territory/relationships.rs
- **Outputs:** Reviewed module namespace
- **Invariant:** No independent algorithms or blanket exports
- **Failure:** Missing or duplicate child declaration
- **Semantic prerequisite:** src/jurisdiction/territory/relationships.rs
- **Acceptance:** Compile checks resolve each child once and reject private imports

**Inherited interface:**

Assembly only. Registered direct children: `src/jurisdiction/territory/relationships.rs`. Expose qualified interfaces selectively; no duplicate types or algorithms. Compile and visibility checks required.

**Implementation change:** Declare qualified direct children src/jurisdiction/territory/relationships.rs. Compile intended exports and reject private imports; no duplicated algorithms or types.

**Dependency routing:**

| FC-204 | `src/jurisdiction/territory/mod.rs` | 3 | 10 | FC-205 |  | Compile checks resolve each child once and reject private imports |

**Completion evidence:** source and consumer inventory, compiled Rust interfaces, positive and negative regression results, edition and fixture digests, reviewer admission. Pending.

## FC-205 — `src/jurisdiction/territory/relationships.rs`

- **Responsibility:** Represent territorial relationships
- **Inputs:** Territory IDs, relationship type, validity
- **Outputs:** Versioned relationship graph
- **Invariant:** Overlaps allowed; containment cycles forbidden
- **Failure:** Invalid endpoints or containment cycle
- **Semantic prerequisite:** Common identifiers; validity/bitemporal.rs
- **Acceptance:** Disputed territory retains competing claims

**Inherited interface:**

```rust
pub fn territorial_relationships(id: &TerritoryId, cutoff: &ReferenceCutoff, snapshot: &JurisdictionSnapshot, budget: &mut WorkBudget) -> Result<Vec<TerritorialRelationship>, JurisdictionError>;
```

Preserve relationship type and competing claims; no universal hierarchy assumption. Inputs are borrowed; result owns required evidence or uses qualified immutable handles. No partial authoritative result on failure.

**Implementation change:** Preserve relationship type and competing claims; no universal hierarchy assumption. Bind supplied immutable edition and cutoff where applicable; reject ambiguous or missing evidence. Add regression for the canonical counterexample and verify no partial result on failure.

**Dependency routing:**

| FC-205 | `src/jurisdiction/territory/relationships.rs` | 2 | 9 | FC-206 | FC-135 | Disputed territory retains competing claims |

**Completion evidence:** source and consumer inventory, compiled Rust interfaces, positive and negative regression results, edition and fixture digests, reviewer admission. Pending.

## FC-206 — `src/jurisdiction/validity/bitemporal.rs`

- **Responsibility:** Resolve effective and recorded validity
- **Inputs:** Effective interval, recording interval, query pair
- **Outputs:** Matching evidence revisions
- **Invariant:** No future knowledge leakage
- **Failure:** Inverted interval or ambiguous revision
- **Semantic prerequisite:** Common temporal
- **Acceptance:** Later correction excluded from earlier as-known query

**Inherited interface:**

```rust
pub fn select_claims(cutoff: &ReferenceCutoff, snapshot: &JurisdictionSnapshot, budget: &mut WorkBudget) -> Result<ClaimSelection, JurisdictionError>;
```

Separate effective and recorded time; competing claims remain explicit. Inputs are borrowed; result owns required evidence or uses qualified immutable handles. No partial authoritative result on failure.

**Implementation change:** Separate effective and recorded time; competing claims remain explicit. Bind supplied immutable edition and cutoff where applicable; reject ambiguous or missing evidence. Add regression for the canonical counterexample and verify no partial result on failure.

**Dependency routing:**

| FC-206 | `src/jurisdiction/validity/bitemporal.rs` | 1 | 8 |  | FC-142 | Later correction excluded from earlier as-known query |

**Completion evidence:** source and consumer inventory, compiled Rust interfaces, positive and negative regression results, edition and fixture digests, reviewer admission. Pending.

## FC-207 — `src/jurisdiction/validity/mod.rs`

- **Responsibility:** Declare and curate jurisdiction/validity module
- **Inputs:** Qualified child declarations: src/jurisdiction/validity/bitemporal.rs
- **Outputs:** Reviewed module namespace
- **Invariant:** No independent algorithms or blanket exports
- **Failure:** Missing or duplicate child declaration
- **Semantic prerequisite:** src/jurisdiction/validity/bitemporal.rs
- **Acceptance:** Compile checks resolve each child once and reject private imports

**Inherited interface:**

Assembly only. Registered direct children: `src/jurisdiction/validity/bitemporal.rs`. Expose qualified interfaces selectively; no duplicate types or algorithms. Compile and visibility checks required.

## Admission
All 51 contracts require Rust compilation, dependency qualification, historical snapshot replay and consumer tests. Currency owns denomination, not market observations or accounting recognition; Units owns dimensional arithmetic, not commodity quality; Calendar owns conventions, not scheduling; Jurisdiction owns reference claims, not legal compliance decisions. No gate closed.

**Implementation change:** Declare qualified direct children src/jurisdiction/validity/bitemporal.rs. Compile intended exports and reject private imports; no duplicated algorithms or types.

**Dependency routing:**

| FC-207 | `src/jurisdiction/validity/mod.rs` | 2 | 9 | FC-206 |  | Compile checks resolve each child once and reject private imports |

**Completion evidence:** source and consumer inventory, compiled Rust interfaces, positive and negative regression results, edition and fixture digests, reviewer admission. Pending.
