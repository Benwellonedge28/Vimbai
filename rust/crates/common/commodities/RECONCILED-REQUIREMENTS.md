> **Second half of the design, not a rival to it.** [COMMODITIES-DESIGN.md](RECONCILED-REQUIREMENTS.md) governs the scope, file paths and module layout. This file adds the reconciled requirements, interfaces and acceptance cases. Any "authoritative", "replacement" or "candidate" wording below describes an earlier proposal. Paths beginning `common/rust/crates/common/` were moved; see [where each file went](../docs/MOVED-FILES.md).

# Commodities — consolidated authoritative design candidate

Batch 300. Design only; collective freeze and implementation admission pending. Existing FC-253–267 and FC-449–451 remain controlling. Root-internal packaging preferred under ADR-003/R1; no new dependency edges. Original repository confirmation is incomplete; retained source evidence is not a full original document.

## Ownership and normative precedence

Commodity definitions, grades, specifications, contextual measurement bases, quality evidence and delivery/quotation reference semantics belong here. Catalogue owns commercial products; Inventory owns holdings; Units and root numeric contracts own arithmetic; Classification owns taxonomy; Market Data owns observations; Valuation owns measurement models; Contracts owns obligations; Accounting owns recognition; Ledger Core owns authoritative recording. No hardcoded consumers, reverse imports, storage, network, authorization, laboratory execution or logistics execution. Generic opaque references do not imply existence, authorization or fulfilment. Preserve XO-47 and OVL-055/107. Canonical file contracts take precedence over proposed historical directory layouts. No standalone package admission.

## Deterministic semantic rules

Stable namespaced identity and immutable revision are distinct from aliases, grade, lot and instrument. Grade constraints specify property, unit, basis, method, tolerance and inclusive/exclusive endpoints. Missing required evidence is unresolved; measured failure is distinct; uncertainty crossing a threshold is indeterminate. Conflicting origin or assay claims remain attributable. No assumed density, moisture or purity. Quote references bind specification, currency, denominator unit, delivery basis, location and time; no price acquisition or valuation. Delivery reference is not proof of fulfilment. Historical mapping is directional and evidence-backed; labels alone never establish equivalence. No implicit current time or network. Immutable snapshots and explicit cutoffs support replay; missing editions return typed failures. External infrastructure owns acquisition, authentication, activation, persistence and synchronization. Use Safe Rust, exact arithmetic, caller-supplied work budgets, deterministic ordering and explicit incompleteness. No arbitrary business count limits. Existing six-decimal journal wire boundary is not a commodity quantity precision limit.

## Contextual measurement algorithm and acceptance

For wet mass M and wet-basis moisture fraction w in [0,1], dry mass D=M(1-w). Inverse M=D/(1-w) requires w<1. Dry-basis moisture is a different ratio; conversion requires explicit basis. Target moisture t<1 gives equivalent wet mass D/(1-t) only under unchanged dry matter assumption. Delegate arithmetic to approved Units/numeric providers. 1000 kg at 12% wet-basis moisture gives 880 kg dry; at 10% target moisture equivalent mass is 880/0.9 kg, exact rational before explicit quantization. No stock movement or commercial settlement implied. Purity denominator, assay method, sample representativeness, observation time and uncertainty must be explicit. Gross/net requires compatible tare evidence. Reject invalid fractions, missing evidence, incompatible dimensions, inverse at 100%, unsupported quote basis, unauthorized updates and exhausted budgets. Preserve conflicting grades, stale assays and unavailable historical specifications as distinct outcomes. Retained Batch 114 evidence reports 2020 exact Fraction reference cases passed; not Rust or laboratory tests.

## Canonical public and assembly contracts

### FC-253 — `src/commodities/delivery/mod.rs`

Assembly only. Registered direct children: reference.rs.
Acceptance: compile visibility and reexport checks; no duplicated types or algorithms; no reverse domain dependencies.

### FC-254 — `src/commodities/delivery/reference.rs`

```rust
pub fn delivery_reference(id: &DeliveryReferenceId, snapshot: &CommoditySnapshot) -> Result<DeliveryReference, CommodityError>;
```
Reference terms only; no logistics execution.
Acceptance: positive and negative vectors, deterministic snapshot selection where relevant, no implicit defaults.

### FC-255 — `src/commodities/grades/mod.rs`

Assembly only. Registered direct children: specifications.rs.
Acceptance: compile visibility and reexport checks; no duplicated types or algorithms; no reverse domain dependencies.

### FC-256 — `src/commodities/grades/specifications.rs`

```rust
pub fn grade_spec(id: &GradeId, snapshot: &CommoditySnapshot) -> Result<GradeSpecification, CommodityError>;
```
Versioned grade and test methods; no fabricated quality.
Acceptance: positive and negative vectors, deterministic snapshot selection where relevant, no implicit defaults.

### FC-257 — `src/commodities/history/mapping.rs`

```rust
pub fn historical_mapping(id: &CommodityId, cutoff: &ReferenceCutoff, snapshot: &CommoditySnapshot) -> Result<Vec<CommodityMapping>, CommodityError>;
```
Preserve historical identities and directional mappings.
Acceptance: positive and negative vectors, deterministic snapshot selection where relevant, no implicit defaults.

### FC-258 — `src/commodities/history/mod.rs`

Assembly only. Registered direct children: mapping.rs.
Acceptance: compile visibility and reexport checks; no duplicated types or algorithms; no reverse domain dependencies.

### FC-259 — `src/commodities/identity/mod.rs`

Assembly only. Registered direct children: registry.rs.
Acceptance: compile visibility and reexport checks; no duplicated types or algorithms; no reverse domain dependencies.

### FC-260 — `src/commodities/identity/registry.rs`

```rust
pub fn resolve_commodity(id: &CommodityId, snapshot: &CommoditySnapshot) -> Result<CommodityDefinition, CommodityError>;
```
Reject unknown or ambiguous identity.
Acceptance: positive and negative vectors, deterministic snapshot selection where relevant, no implicit defaults.

### FC-261 — `src/commodities/mod.rs`

Assembly only. Registered direct children: delivery, grades, history, identity, pricing, quality, quantity.
Acceptance: compile visibility and reexport checks; no duplicated types or algorithms; no reverse domain dependencies.

### FC-262 — `src/commodities/pricing/mod.rs`

Assembly only. Registered direct children: reference.rs.
Acceptance: compile visibility and reexport checks; no duplicated types or algorithms; no reverse domain dependencies.

### FC-263 — `src/commodities/pricing/reference.rs`

```rust
pub fn pricing_reference(id: &PricingReferenceId, snapshot: &CommoditySnapshot) -> Result<PricingReference, CommodityError>;
```
Reference basis only; Market Data owns observations.
Acceptance: positive and negative vectors, deterministic snapshot selection where relevant, no implicit defaults.

### FC-264 — `src/commodities/quality/evidence.rs`

```rust
pub fn validate_quality(evidence: &QualityEvidence, grade: &GradeSpecification, budget: &mut WorkBudget) -> Result<QualityAssessment, CommodityError>;
```
Distinguish missing evidence from failed grade; external authenticity.
Acceptance: positive and negative vectors, deterministic snapshot selection where relevant, no implicit defaults.

### FC-265 — `src/commodities/quality/mod.rs`

Assembly only. Registered direct children: evidence.rs.
Acceptance: compile visibility and reexport checks; no duplicated types or algorithms; no reverse domain dependencies.

### FC-266 — `src/commodities/quantity/basis.rs`

```rust
pub fn convert_basis(quantity: &Quantity, evidence: &BasisEvidence, budget: &mut WorkBudget) -> Result<Quantity, CommodityError>;
```
Delegate arithmetic to Units; require density/moisture evidence; reject invalid basis.
Acceptance: positive and negative vectors, deterministic snapshot selection where relevant, no implicit defaults.

### FC-267 — `src/commodities/quantity/mod.rs`

Assembly only. Registered direct children: basis.rs.
Acceptance: compile visibility and reexport checks; no duplicated types or algorithms; no reverse domain dependencies.


## Individual implementation work packages (retained)

## FC-253 — `src/commodities/delivery/mod.rs`

- **Responsibility:** Declare and curate commodities/delivery module
- **Inputs:** Qualified child declarations: src/commodities/delivery/reference.rs
- **Outputs:** Reviewed module namespace
- **Invariant:** No independent algorithms or blanket exports
- **Failure:** Missing or duplicate child declaration
- **Semantic prerequisite:** src/commodities/delivery/reference.rs
- **Acceptance:** Compile checks resolve each child once and reject private imports

**Inherited interface:**

Assembly only. Registered direct children: reference.rs.
Acceptance: compile visibility and reexport checks; no duplicated types or algorithms; no reverse domain dependencies.

**Implementation change:** Declare qualified direct children src/commodities/delivery/reference.rs. Compile intended exports and reject private imports; no duplicated algorithms or types.

**Dependency routing:**

| FC-253 | `src/commodities/delivery/mod.rs` | 2 | 9 | FC-254 |  | Compile checks resolve each child once and reject private imports |

**Completion evidence:** source and consumer inventory, compiled Rust interfaces, positive and negative regression results, edition and fixture digests, reviewer admission. Pending.

## FC-254 — `src/commodities/delivery/reference.rs`

- **Responsibility:** Describe delivery basis
- **Inputs:** Location, period, delivery convention edition
- **Outputs:** Qualified delivery reference
- **Invariant:** No assertion of delivery completion
- **Failure:** Missing location or invalid interval
- **Semantic prerequisite:** Common identifiers and temporal
- **Acceptance:** Different delivery locations remain distinct

**Inherited interface:**

```rust
pub fn delivery_reference(id: &DeliveryReferenceId, snapshot: &CommoditySnapshot) -> Result<DeliveryReference, CommodityError>;
```
Reference terms only; no logistics execution.
Acceptance: positive and negative vectors, deterministic snapshot selection where relevant, no implicit defaults.

**Implementation change:** Reference terms only; no logistics execution. Bind supplied immutable edition and cutoff where applicable; reject ambiguous or missing evidence. Add regression for the canonical counterexample and verify no partial result on failure.

**Dependency routing:**

| FC-254 | `src/commodities/delivery/reference.rs` | 1 | 8 |  | FC-135, FC-142 | Different delivery locations remain distinct |

**Completion evidence:** source and consumer inventory, compiled Rust interfaces, positive and negative regression results, edition and fixture digests, reviewer admission. Pending.

## FC-255 — `src/commodities/grades/mod.rs`

- **Responsibility:** Declare and curate commodities/grades module
- **Inputs:** Qualified child declarations: src/commodities/grades/specifications.rs
- **Outputs:** Reviewed module namespace
- **Invariant:** No independent algorithms or blanket exports
- **Failure:** Missing or duplicate child declaration
- **Semantic prerequisite:** src/commodities/grades/specifications.rs
- **Acceptance:** Compile checks resolve each child once and reject private imports

**Inherited interface:**

Assembly only. Registered direct children: specifications.rs.
Acceptance: compile visibility and reexport checks; no duplicated types or algorithms; no reverse domain dependencies.

**Implementation change:** Declare qualified direct children src/commodities/grades/specifications.rs. Compile intended exports and reject private imports; no duplicated algorithms or types.

**Dependency routing:**

| FC-255 | `src/commodities/grades/mod.rs` | 3 | 14 | FC-256 |  | Compile checks resolve each child once and reject private imports |

**Completion evidence:** source and consumer inventory, compiled Rust interfaces, positive and negative regression results, edition and fixture digests, reviewer admission. Pending.

## FC-256 — `src/commodities/grades/specifications.rs`

- **Responsibility:** Define versioned grade requirements
- **Inputs:** Commodity ID, grade edition, measurable predicates
- **Outputs:** Grade specification
- **Invariant:** No inferred grade from price
- **Failure:** Invalid predicate or unit
- **Semantic prerequisite:** identity/registry.rs; Units
- **Acceptance:** Changed grade thresholds retain old edition

**Inherited interface:**

```rust
pub fn grade_spec(id: &GradeId, snapshot: &CommoditySnapshot) -> Result<GradeSpecification, CommodityError>;
```
Versioned grade and test methods; no fabricated quality.
Acceptance: positive and negative vectors, deterministic snapshot selection where relevant, no implicit defaults.

**Implementation change:** Versioned grade and test methods; no fabricated quality. Bind supplied immutable edition and cutoff where applicable; reject ambiguous or missing evidence. Add regression for the canonical counterexample and verify no partial result on failure.

**Dependency routing:**

| FC-256 | `src/commodities/grades/specifications.rs` | 2 | 13 | FC-260 | FC-176 | Changed grade thresholds retain old edition |

**Completion evidence:** source and consumer inventory, compiled Rust interfaces, positive and negative regression results, edition and fixture digests, reviewer admission. Pending.

## FC-257 — `src/commodities/history/mapping.rs`

- **Responsibility:** Resolve historical commodity aliases
- **Inputs:** Code, namespace, date, edition
- **Outputs:** Identity candidates
- **Invariant:** No silent alias selection
- **Failure:** Ambiguous or absent mapping
- **Semantic prerequisite:** identity/registry.rs
- **Acceptance:** Reused code resolves only with evidence

**Inherited interface:**

```rust
pub fn historical_mapping(id: &CommodityId, cutoff: &ReferenceCutoff, snapshot: &CommoditySnapshot) -> Result<Vec<CommodityMapping>, CommodityError>;
```
Preserve historical identities and directional mappings.
Acceptance: positive and negative vectors, deterministic snapshot selection where relevant, no implicit defaults.

**Implementation change:** Preserve historical identities and directional mappings. Bind supplied immutable edition and cutoff where applicable; reject ambiguous or missing evidence. Add regression for the canonical counterexample and verify no partial result on failure.

**Dependency routing:**

| FC-257 | `src/commodities/history/mapping.rs` | 2 | 6 | FC-260 |  | Reused code resolves only with evidence |

**Completion evidence:** source and consumer inventory, compiled Rust interfaces, positive and negative regression results, edition and fixture digests, reviewer admission. Pending.

## FC-258 — `src/commodities/history/mod.rs`

- **Responsibility:** Declare and curate commodities/history module
- **Inputs:** Qualified child declarations: src/commodities/history/mapping.rs
- **Outputs:** Reviewed module namespace
- **Invariant:** No independent algorithms or blanket exports
- **Failure:** Missing or duplicate child declaration
- **Semantic prerequisite:** src/commodities/history/mapping.rs
- **Acceptance:** Compile checks resolve each child once and reject private imports

**Inherited interface:**

Assembly only. Registered direct children: mapping.rs.
Acceptance: compile visibility and reexport checks; no duplicated types or algorithms; no reverse domain dependencies.

**Implementation change:** Declare qualified direct children src/commodities/history/mapping.rs. Compile intended exports and reject private imports; no duplicated algorithms or types.

**Dependency routing:**

| FC-258 | `src/commodities/history/mod.rs` | 3 | 7 | FC-257 |  | Compile checks resolve each child once and reject private imports |

**Completion evidence:** source and consumer inventory, compiled Rust interfaces, positive and negative regression results, edition and fixture digests, reviewer admission. Pending.

## FC-259 — `src/commodities/identity/mod.rs`

- **Responsibility:** Declare and curate commodities/identity module
- **Inputs:** Qualified child declarations: src/commodities/identity/registry.rs
- **Outputs:** Reviewed module namespace
- **Invariant:** No independent algorithms or blanket exports
- **Failure:** Missing or duplicate child declaration
- **Semantic prerequisite:** src/commodities/identity/registry.rs
- **Acceptance:** Compile checks resolve each child once and reject private imports

**Inherited interface:**

Assembly only. Registered direct children: registry.rs.
Acceptance: compile visibility and reexport checks; no duplicated types or algorithms; no reverse domain dependencies.

**Implementation change:** Declare qualified direct children src/commodities/identity/registry.rs. Compile intended exports and reject private imports; no duplicated algorithms or types.

**Dependency routing:**

| FC-259 | `src/commodities/identity/mod.rs` | 2 | 6 | FC-260 |  | Compile checks resolve each child once and reject private imports |

**Completion evidence:** source and consumer inventory, compiled Rust interfaces, positive and negative regression results, edition and fixture digests, reviewer admission. Pending.

## FC-260 — `src/commodities/identity/registry.rs`

- **Responsibility:** Validate commodity identities
- **Inputs:** Issuer, commodity ID, edition, provenance
- **Outputs:** Immutable registry
- **Invariant:** Names not identity
- **Failure:** Conflicting definition
- **Semantic prerequisite:** Common identifiers
- **Acceptance:** Same name different grades not merged

**Inherited interface:**

```rust
pub fn resolve_commodity(id: &CommodityId, snapshot: &CommoditySnapshot) -> Result<CommodityDefinition, CommodityError>;
```
Reject unknown or ambiguous identity.
Acceptance: positive and negative vectors, deterministic snapshot selection where relevant, no implicit defaults.

**Implementation change:** Reject unknown or ambiguous identity. Bind supplied immutable edition and cutoff where applicable; reject ambiguous or missing evidence. Add regression for the canonical counterexample and verify no partial result on failure.

**Dependency routing:**

| FC-260 | `src/commodities/identity/registry.rs` | 1 | 5 |  | FC-135 | Same name different grades not merged |

**Completion evidence:** source and consumer inventory, compiled Rust interfaces, positive and negative regression results, edition and fixture digests, reviewer admission. Pending.

## FC-261 — `src/commodities/mod.rs`

- **Responsibility:** Declare and curate commodities module
- **Inputs:** Qualified child declarations: src/commodities/delivery/mod.rs, src/commodities/grades/mod.rs, src/commodities/history/mod.rs, src/commodities/identity/mod.rs, src/commodities/pricing/mod.rs, src/commodities/quality/mod.rs, src/commodities/quantity/mod.rs
- **Outputs:** Reviewed module namespace
- **Invariant:** No independent algorithms or blanket exports
- **Failure:** Missing or duplicate child declaration
- **Semantic prerequisite:** src/commodities/delivery/mod.rs; src/commodities/grades/mod.rs; src/commodities/history/mod.rs; src/commodities/identity/mod.rs; src/commodities/pricing/mod.rs; src/commodities/quality/mod.rs; src/commodities/quantity/mod.rs
- **Acceptance:** Compile checks resolve each child once and reject private imports

**Inherited interface:**

Assembly only. Registered direct children: delivery, grades, history, identity, pricing, quality, quantity.
Acceptance: compile visibility and reexport checks; no duplicated types or algorithms; no reverse domain dependencies.

**Implementation change:** Declare qualified direct children src/commodities/delivery/mod.rs, src/commodities/grades/mod.rs, src/commodities/history/mod.rs, src/commodities/identity/mod.rs, src/commodities/pricing/mod.rs, src/commodities/quality/mod.rs, src/commodities/quantity/mod.rs. Compile intended exports and reject private imports; no duplicated algorithms or types.

**Dependency routing:**

| FC-261 | `src/commodities/mod.rs` | 5 | 16 | FC-253, FC-255, FC-258, FC-259, FC-262, FC-265, FC-267 |  | Compile checks resolve each child once and reject private imports |

**Completion evidence:** source and consumer inventory, compiled Rust interfaces, positive and negative regression results, edition and fixture digests, reviewer admission. Pending.

## FC-262 — `src/commodities/pricing/mod.rs`

- **Responsibility:** Declare and curate commodities/pricing module
- **Inputs:** Qualified child declarations: src/commodities/pricing/reference.rs
- **Outputs:** Reviewed module namespace
- **Invariant:** No independent algorithms or blanket exports
- **Failure:** Missing or duplicate child declaration
- **Semantic prerequisite:** src/commodities/pricing/reference.rs
- **Acceptance:** Compile checks resolve each child once and reject private imports

**Inherited interface:**

Assembly only. Registered direct children: reference.rs.
Acceptance: compile visibility and reexport checks; no duplicated types or algorithms; no reverse domain dependencies.

**Implementation change:** Declare qualified direct children src/commodities/pricing/reference.rs. Compile intended exports and reject private imports; no duplicated algorithms or types.

**Dependency routing:**

| FC-262 | `src/commodities/pricing/mod.rs` | 4 | 15 | FC-263 |  | Compile checks resolve each child once and reject private imports |

**Completion evidence:** source and consumer inventory, compiled Rust interfaces, positive and negative regression results, edition and fixture digests, reviewer admission. Pending.

## FC-263 — `src/commodities/pricing/reference.rs`

- **Responsibility:** Describe quotation basis
- **Inputs:** Commodity grade, delivery, currency, quantity unit
- **Outputs:** Qualified quote reference
- **Invariant:** No market observation fabrication
- **Failure:** Missing basis or incompatible unit
- **Semantic prerequisite:** grades/specifications.rs; delivery/reference.rs; quantity/basis.rs
- **Acceptance:** Price per tonne not price per kilogram

**Inherited interface:**

```rust
pub fn pricing_reference(id: &PricingReferenceId, snapshot: &CommoditySnapshot) -> Result<PricingReference, CommodityError>;
```
Reference basis only; Market Data owns observations.
Acceptance: positive and negative vectors, deterministic snapshot selection where relevant, no implicit defaults.

**Implementation change:** Reference basis only; Market Data owns observations. Bind supplied immutable edition and cutoff where applicable; reject ambiguous or missing evidence. Add regression for the canonical counterexample and verify no partial result on failure.

**Dependency routing:**

| FC-263 | `src/commodities/pricing/reference.rs` | 3 | 14 | FC-254, FC-256, FC-266 |  | Price per tonne not price per kilogram |

**Completion evidence:** source and consumer inventory, compiled Rust interfaces, positive and negative regression results, edition and fixture digests, reviewer admission. Pending.

## FC-264 — `src/commodities/quality/evidence.rs`

- **Responsibility:** Bind measured quality to grade
- **Inputs:** Measurement, method, uncertainty, grade edition
- **Outputs:** Evidence with predicate outcomes
- **Invariant:** Unknown measurement not pass
- **Failure:** Incompatible units or missing evidence
- **Semantic prerequisite:** grades/specifications.rs; Units
- **Acceptance:** Missing moisture measurement remains unresolved

**Inherited interface:**

```rust
pub fn validate_quality(evidence: &QualityEvidence, grade: &GradeSpecification, budget: &mut WorkBudget) -> Result<QualityAssessment, CommodityError>;
```
Distinguish missing evidence from failed grade; external authenticity.
Acceptance: positive and negative vectors, deterministic snapshot selection where relevant, no implicit defaults.

**Implementation change:** Distinguish missing evidence from failed grade; external authenticity. Bind supplied immutable edition and cutoff where applicable; reject ambiguous or missing evidence. Add regression for the canonical counterexample and verify no partial result on failure.

**Dependency routing:**

| FC-264 | `src/commodities/quality/evidence.rs` | 3 | 14 | FC-256 | FC-176 | Missing moisture measurement remains unresolved |

**Completion evidence:** source and consumer inventory, compiled Rust interfaces, positive and negative regression results, edition and fixture digests, reviewer admission. Pending.

## FC-265 — `src/commodities/quality/mod.rs`

- **Responsibility:** Declare and curate commodities/quality module
- **Inputs:** Qualified child declarations: src/commodities/quality/evidence.rs
- **Outputs:** Reviewed module namespace
- **Invariant:** No independent algorithms or blanket exports
- **Failure:** Missing or duplicate child declaration
- **Semantic prerequisite:** src/commodities/quality/evidence.rs
- **Acceptance:** Compile checks resolve each child once and reject private imports

**Inherited interface:**

Assembly only. Registered direct children: evidence.rs.
Acceptance: compile visibility and reexport checks; no duplicated types or algorithms; no reverse domain dependencies.

**Implementation change:** Declare qualified direct children src/commodities/quality/evidence.rs. Compile intended exports and reject private imports; no duplicated algorithms or types.

**Dependency routing:**

| FC-265 | `src/commodities/quality/mod.rs` | 4 | 15 | FC-264 |  | Compile checks resolve each child once and reject private imports |

**Completion evidence:** source and consumer inventory, compiled Rust interfaces, positive and negative regression results, edition and fixture digests, reviewer admission. Pending.

## FC-266 — `src/commodities/quantity/basis.rs`

- **Responsibility:** Represent gross net and dry quantity basis
- **Inputs:** Quantity, unit, basis, contextual evidence
- **Outputs:** Qualified quantity
- **Invariant:** No implicit moisture or density assumption
- **Failure:** Missing conversion evidence
- **Semantic prerequisite:** Units; Common numeric
- **Acceptance:** Wet mass cannot silently become dry mass

**Inherited interface:**

```rust
pub fn convert_basis(quantity: &Quantity, evidence: &BasisEvidence, budget: &mut WorkBudget) -> Result<Quantity, CommodityError>;
```
Delegate arithmetic to Units; require density/moisture evidence; reject invalid basis.
Acceptance: positive and negative vectors, deterministic snapshot selection where relevant, no implicit defaults.

**Implementation change:** Delegate arithmetic to Units; require density/moisture evidence; reject invalid basis. Bind supplied immutable edition and cutoff where applicable; reject ambiguous or missing evidence. Add regression for the canonical counterexample and verify no partial result on failure.

**Dependency routing:**

| FC-266 | `src/commodities/quantity/basis.rs` | 1 | 13 |  | FC-132, FC-176 | Wet mass cannot silently become dry mass |

**Completion evidence:** source and consumer inventory, compiled Rust interfaces, positive and negative regression results, edition and fixture digests, reviewer admission. Pending.

## FC-267 — `src/commodities/quantity/mod.rs`

- **Responsibility:** Declare and curate commodities/quantity module
- **Inputs:** Qualified child declarations: src/commodities/quantity/basis.rs
- **Outputs:** Reviewed module namespace
- **Invariant:** No independent algorithms or blanket exports
- **Failure:** Missing or duplicate child declaration
- **Semantic prerequisite:** src/commodities/quantity/basis.rs
- **Acceptance:** Compile checks resolve each child once and reject private imports

**Inherited interface:**

Assembly only. Registered direct children: basis.rs.
Acceptance: compile visibility and reexport checks; no duplicated types or algorithms; no reverse domain dependencies.

## Provider prerequisites (retained; not admitted)

## FC-254 — Common identifiers

Original: | FC-254 `src/commodities/delivery/reference.rs` | Common identifiers → provider candidate: FC-135 src/primitives/identifiers/mod.rs | 114 | Bind exact export of FC-135 `src/primitives/identifiers/mod.rs`; prove Common identifiers semantics with valid and invalid input; compile consumer with declared features. |

Candidate leaf FC-053 `src/primitives/identifiers/representation.rs`. Delivery reference uses stable namespaced identity, not location label. Acceptance: exercise valid and invalid inputs, preserve original evidence, propagate typed failures and resource budget, compile consumer and qualify dependency before admission.

## FC-254 — temporal

Original: | FC-254 `src/commodities/delivery/reference.rs` | temporal → provider candidate: FC-142 src/temporal/mod.rs | 114 | Bind exact export of FC-142 `src/temporal/mod.rs`; prove temporal semantics with valid and invalid input; compile consumer with declared features. |

Candidate leaf FC-079 `src/temporal/interval.rs`. Delivery validity uses explicit interval and qualified instant FC-076; no inferred timezone. Acceptance: exercise valid and invalid inputs, preserve original evidence, propagate typed failures and resource budget, compile consumer and qualify dependency before admission.

## FC-256 — Units

Original: | FC-256 `src/commodities/grades/specifications.rs` | Units → provider candidate: FC-176 src/units/mod.rs | 114 | Bind exact export of FC-176 `src/units/mod.rs`; prove Units semantics with valid and invalid input; compile consumer with declared features. |

Candidate leaf FC-172 `src/units/dimensions/algebra.rs`. Grade thresholds require compatible dimensions and registry FC-175; reject incompatible units. Acceptance: exercise valid and invalid inputs, preserve original evidence, propagate typed failures and resource budget, compile consumer and qualify dependency before admission.

## FC-260 — Common identifiers

Original: | FC-260 `src/commodities/identity/registry.rs` | Common identifiers → provider candidate: FC-135 src/primitives/identifiers/mod.rs | 114 | Bind exact export of FC-135 `src/primitives/identifiers/mod.rs`; prove Common identifiers semantics with valid and invalid input; compile consumer with declared features. |

Candidate leaf FC-053 `src/primitives/identifiers/representation.rs`. Commodity identity is distinct from grade and trading symbol; require namespace FC-054. Acceptance: exercise valid and invalid inputs, preserve original evidence, propagate typed failures and resource budget, compile consumer and qualify dependency before admission.

## FC-264 — Units

Original: | FC-264 `src/commodities/quality/evidence.rs` | Units → provider candidate: FC-176 src/units/mod.rs | 114 | Bind exact export of FC-176 `src/units/mod.rs`; prove Units semantics with valid and invalid input; compile consumer with declared features. |

Candidate leaf FC-175 `src/units/identity/registry.rs`. Quality evidence binds validated unit identity and dimension; retain source and method, no fabricated measurement. Acceptance: exercise valid and invalid inputs, preserve original evidence, propagate typed failures and resource budget, compile consumer and qualify dependency before admission.

## FC-266 — Units

Original: | FC-266 `src/commodities/quantity/basis.rs` | Units → provider candidate: FC-176 src/units/mod.rs | 101, 114 | Bind exact export of FC-176 `src/units/mod.rs`; prove Units semantics with valid and invalid input; compile consumer with declared features. |

Candidate leaf FC-169 `src/units/conversion/contextual.rs`. Contextual conversion requires explicit wet/dry basis and evidence; no generic mass conversion assumption. Acceptance: exercise valid and invalid inputs, preserve original evidence, propagate typed failures and resource budget, compile consumer and qualify dependency before admission.

## FC-266 — Common numeric

Original: | FC-266 `src/commodities/quantity/basis.rs` | Common numeric → provider candidate: FC-132 src/numeric/mod.rs | 101, 114 | Bind exact export of FC-132 `src/numeric/mod.rs`; prove Common numeric semantics with valid and invalid input; compile consumer with declared features. |

Candidate leaf FC-008 `src/numeric/fractions/rational.rs`. Use exact rational mass fractions; reject moisture outside [0,1] and inverse at 1. Acceptance: exercise valid and invalid inputs, preserve original evidence, propagate typed failures and resource budget, compile consumer and qualify dependency before admission.

## Reference verification

20200 exact Fraction assertions across 10,100 synthetic wet-mass and moisture pairs; conservation and inverse passed. This assumes wet-basis moisture, not a certified commodity conversion. No Rust tests. Cumulative 39/312 assessed, all open.

## Original closure evidence

# Batch 83 — Commodities original closure review

Status: proposed dispositions, not formal closure. Source: rust/crates/common/commodities/COMMODITIES-DESIGN.md at a8b5ac33941a5a008718c45c6771f0d78de503d3, blob bac9922ef3e7a2ba951c4ace305a9728e8c6d32f. Opening sections 1–4 and part of 5 reviewed. Original document cites inventory f64 quantities and prices; consumer source not freshly retrieved in this batch. No claim of full clause coverage.

## Baseline dispositions

- OVL-055: Commodities owns commodity identity, grade and specification; Units owns quantities; Catalogue owns commercial products; Inventory owns stock and Costing owns cost assignment. XO-47 retained. Pending consumer migration and executable verification.
- OVL-107: platform Reference Data owns acquisition, distribution and caching; Commodities owns semantic validation of immutable commodity definitions. Pending registry integration and independent qualification.

## Proposed semantic contracts and acceptance

| Contract | Required behavior | Acceptance vector |
|---|---|---|
| Identity | Stable namespace and revision; labels are aliases | Two grades sharing a name never merge |
| Grade | Typed predicates, methods, tolerances | Missing mandatory assay is unresolved, not pure |
| Quantity basis | Explicit wet/dry/gross/net basis, Units arithmetic | 100 kg wet at 10% moisture by wet mass gives 90 kg dry; missing moisture fails |
| Equivalence | Context-specific criteria and evidence | Same commodity with incompatible grade cannot substitute automatically |
| Origin | Source claims distinct from verified origin | Conflicting origin claims remain explicit |
| Classification | Reference versioned scheme, no duplicate taxonomy engine | Retired code resolves against original edition |
| Quote basis | Bind grade, delivery, unit and currency; Market Data owns observations | Per tonne quote never interpreted as per kg |
| Financial instruments | Reference physical definition, Contracts owns obligations | Futures contract is not inventory stock |
| Registry | Immutable editions and explicit offline availability | Missing historical edition returns unavailable |
| Ledger | Preserve original reference evidence; no journal logic | Grade revision never changes committed transaction |

## Prerequisites and gates

Existing FC identifiers and semantic dependencies remain unchanged. Bind identity, revision, typed quantity, exact arithmetic, provenance, classification and temporal references to approved providers before implementation. Root primitive layer cannot depend on specialists. Original proposed standalone package is not approved under ADR-003/R1; root-internal modules remain preferred pending collective decision. No new Cargo edges or physical file contracts admitted. Verify inventory consumers, quote and valuation integration, historical replay, registry authentication, resource bounds and independent conformance. All acceptance vectors are unexecuted. D4 remains unverified.

## Reference semantics and contextual measurement evidence

# Commodity reference semantics

Status: proposed normative design; not source verification or approved API. Governing Common ownership and exact numerical specifications apply.

A commodity reference binds issuer namespace, stable identity and immutable edition. Grade specifications contain typed measurable predicates, method and unit; unknown quality is unresolved. Delivery basis binds location and period, not proof of fulfillment. Gross, net, wet and dry quantities remain distinct; conversion requires measured contextual evidence. A quote basis binds grade, delivery, quantity unit and currency; Market Data owns observations and Valuation owns measurement. Historical aliases return candidates rather than first-match selection. Offline snapshots retain provenance and validity. Acceptance: reused code, revised grade, missing moisture, incompatible quantity basis and differing delivery locations. Inventory and Accounting retain operational and recognition authority.


## Batch 67 — Reference lifecycle reconciliation

Commodity grades and measurement conventions retain issuer, edition and applicability.

See `assurance/REFERENCE-DATA-LIFECYCLE-QUALIFICATION.md` under Common for RD-01–12 and release gates.

## Batch 114 — Commodities and contextual measurement interface closure

Fresh evidence: `rust/crates/common/commodities/COMMODITIES-DESIGN.md`, blob `bac9922ef3e7a2ba951c4ace305a9728e8c6d32f`, pinned commit `a8b5ac33941a5a008718c45c6771f0d78de503d3`, opening 16,000 characters. Original design reports historical inventory Purchase/Sale f64 quantities and prices without independent commodity, grade or unit fields, at historical commit `f54657152668fa897240979147a642a45b78ade8`. No fresh inventory implementation inspection. Preserve inventory ownership and use typed references.

| ID | Registered path | Proposed acceptance contract |
|---|---|---|
| FC-253 | `src/commodities/delivery/mod.rs` | Expose delivery reference types only; no logistics execution. |
| FC-254 | `src/commodities/delivery/reference.rs` | Bind location, delivery window, specification and terms revision; distinguish location from jurisdiction. |
| FC-255 | `src/commodities/grades/mod.rs` | Expose grade and specification references without fixed grade enumeration. |
| FC-256 | `src/commodities/grades/specifications.rs` | Validate typed property constraints, measurement basis and inclusive/exclusive boundaries; missing required property is unknown. |
| FC-257 | `src/commodities/history/mapping.rs` | Map historical specifications directionally with evidence; never infer equivalence from labels. |
| FC-258 | `src/commodities/history/mod.rs` | Expose immutable revision and mapping contracts. |
| FC-259 | `src/commodities/identity/mod.rs` | Expose namespaced commodity identity independent of grade, lot and instrument. |
| FC-260 | `src/commodities/identity/registry.rs` | Validate registry identity collisions and immutable revisions; no storage ownership. |
| FC-261 | `src/commodities/mod.rs` | Facade exposes reference semantics, not holdings, prices or valuation. |
| FC-262 | `src/commodities/pricing/mod.rs` | Expose quotation compatibility contracts, not market acquisition. |
| FC-263 | `src/commodities/pricing/reference.rs` | Bind quote reference to grade, delivery basis, currency and denominator unit; reject incompatible references. |
| FC-264 | `src/commodities/quality/evidence.rs` | Bind assay evidence to lot, sample, method, uncertainty and recorded cutoff; distinguish missing from failed quality. |
| FC-265 | `src/commodities/quality/mod.rs` | Expose quality evidence and assessment types; no laboratory execution. |
| FC-266 | `src/commodities/quantity/basis.rs` | Define wet/dry and purity bases with typed contextual evidence; delegate arithmetic to Units/numerical foundation. |
| FC-267 | `src/commodities/quantity/mod.rs` | Expose quantity basis contracts without duplicating Units conversions. |

### Contextual measurement contract

Commodity identity is distinct from lot identity, grade, specification revision, quantity, quote and valuation. For wet-basis moisture fraction w in [0,1], dry mass = wet mass × (1-w). Inverse requires w < 1; dry-basis moisture is a different ratio and must not be substituted. Purity requires a specified denominator and assay method. For 1000 kg wet at 12% wet-basis moisture, dry mass is 880 kg; at 10% target moisture, equivalent wet mass is 880/0.9 kg assuming unchanged dry matter. This is a measurement equivalence, not an inventory movement or commercial settlement. No assumed density, moisture, purity or grade. Preserve uncertainty, sample representativeness, time and source; uncertain grade boundary returns indeterminate. Quote compatibility requires commodity/specification, unit, currency, delivery basis, location and time; conversion requires qualified evidence. Classification owns generic taxonomy; Units owns quantity arithmetic; Market Data owns observations; Valuation owns measurement models; Inventory owns holdings; Accounting owns recognition; Ledger Core commits records. No new dependency edges.

### Verification and pending acceptance

Executed 2,020 exact Fraction reference cases: 101 nonnegative integer wet masses (0–100), 20 moisture fractions (0–95% in steps of 5%). Each verifies conservation and inverse recovery. All passed; not Rust tests, assay validation or commercial equivalence verification. Pending acceptance: reject invalid fractions, inverse at 100%, missing basis, incompatible dimensions, conflicting grades, uncertain boundary, stale assay, missing historical specification, unsupported quote basis, unauthorized update, resource exhaustion. Preserve all 187 incomplete prerequisite statuses. FC-449–451 remain registered specification/vector/test anchors, not executed production tests.

## Handoff

Original feature confirmation, collective provider binding, exact exported types, physical package approval, licensing, independent review and all implementation gates remain pending. No consumer migration required for independent design qualification; compatibility obligations remain. FC-449–451 remain specification/vector/test anchors.

## Batch 301 — original source confirmation
Pinned commit 20489782b237c1f0b01303cb5a7a3be3f03eb7d7, blob bac9922ef3e7a2ba951c4ace305a9728e8c6d32f, characters 1–15000 of 101925. Original historical baseline f54657152668fa897240979147a642a45b78ade8; absent-directory statements are historical. Standalone package remains unapproved.
FC-260 supports eleven extensible families: agriculture, livestock and animal products, mining and minerals, energy including electricity, forestry, marine resources, industrial materials, recycled materials, water resources, physical environmental resources and environmental instrument references, custom/local/traditional commodities. Data categories, not closed enum. Physical resources are not financial claims. Preserve regional names, language, origin and physical characteristics. Classification owns generic taxonomy; commodity-specific associations belong here. Commercial equivalence requires scoped evidence (FC-256/257), not legal substitutability or settlement eligibility.
Preserve original objectives: universal coverage, extensibility, neutrality, correctness, interoperability, historical integrity, offline-first, sovereignty, scalability, determinism, security, modularity, localisation, traceability, accessibility and longevity. Basic recognition independent of subscription; licensing separate. No geographical exclusion or fixed commodity count. New commodity and grade ordinarily require validated data, not code. Independent registries use explicit namespace and snapshot; no consumer registration. Origin claim is not proof. Existing FC signatures remain controlling; additional query interfaces are candidates only.
Historical inventory evidence: Purchase {date:String, quantity:f64, unit_cost:f64}; Sale {quantity:f64, unit_price:f64}. Original source reports missing independent commodity/grade/unit identity. Not a fresh inventory audit. Preserve legacy input and unresolved identity/unit; never infer grade from price or commodity from unit. Inventory valuation remains external. No exchanges, brokerage, execution, payments, holdings, warehouse management, forecasting, production scheduling, insurance, customs clearance or delivery execution. Money and Units own arithmetic.
Proposed regression vectors: register local commodity without code change; identical names in distinct namespaces; physical gold versus financial claim; preserve historical grade revision; local-language alias without identity merge; reject name-only equivalence; missing legacy unit unresolved; basic recognition independent of entitlement. Not executed tests. No new FCs or edges. Next source offset 15001.

## Batch 302 — specialist material feature confirmation
Pinned commit 20489782b237c1f0b01303cb5a7a3be3f03eb7d7; blob bac9922ef3e7a2ba951c4ace305a9728e8c6d32f; source characters 15001–30000 of 101925. The original category tree is a logical coverage inventory, not an approved physical file tree. Preserve existing FC-253–267. No standalone package or dependency admission.

FC-260 reference-data coverage: cereals including teff and fonio; oilseeds and vegetable oils; pulses and legumes; commercial crops; roots, tubers, horticulture, spices and herbs; agricultural inputs and processed materials. Livestock includes regional species, meat, dairy, eggs, fibres, hides, by-products and apiculture. Metals include precious and platinum-group, base, ferrous, nonferrous, alloys, rare earths and technology materials. Minerals include ores, concentrates, industrial minerals, battery materials, gemstones and regulated specialist materials. Energy includes crude and refined petroleum, pipeline gas/LNG/CNG, LPG, coal, biomass, biofuels, hydrogen, electricity and thermal energy. Forestry includes timber, pulp, bamboo and resins; marine includes fish, seafood, aquaculture, fishmeal, oils and algae. Industrial includes construction, chemicals, polymers, textiles, paper, glass, rubber, pharmaceutical bulk ingredients, electronic feedstocks and packaging materials. Recycled includes scrap, recovered plastics/paper/glass/textiles/battery materials, reclaimed construction, reprocessed feedstocks, organic waste and compost. Water includes potable, industrial, irrigation, reclaimed and bulk supplies. Categories and regional examples are extensible data, not closed enums or a claim of dataset completeness.

FC-256/264 preserve crop variety, harvest attributes, livestock species/class/grade, metal form/purity/fineness, mineral composition, gemstone treatment/origin/certification references, petroleum API gravity reference and sulfur specification, energy content/production attributes, timber species/moisture/dimensions/treatment/strength, marine species/size/processing/preservation/origin, recovered content/contamination/processing state, water mineral content/salinity/purity. Each property has typed quantity or categorical value, specification revision, applicable method and provenance; evidence is separate from definition. Missing attributes remain unknown. FC-266 delegates numeric conversions to approved Units contracts; FC-254 preserves delivery conditions without executing delivery. Generic classification graph belongs to Classification, commodity-specific associations remain here. No category-specific source modules admitted merely because the original tree proposes them.

Physical CO2 mass differs from CO2-equivalent measurement and from carbon-credit identity. Physical water and biomass are commodity references; emissions calculations, allowances, credits, renewable certificates, ownership and valuation are external. Electricity is physical energy; delivery contracts and derivatives are separate instruments. Commodity-grade materials differ from branded products and unique assets. Catalogue recognition of regulated material does not authorize possession, purchase, transport or trade. Actual animals, herds, veterinary records, production, recycling operations, waste treatment and appraisal remain external.

Proposed regression obligations (not executed): distinguish paddy and milled rice; preserve gemstone treatment evidence; distinguish physical metal from monetary or financial reference; distinguish electricity from delivery contract; reject inferred permission from regulated material recognition; distinguish CO2 mass from credit and CO2e; preserve recycled contamination unknown; reject incompatible timber strength specification; distinguish water quality revisions; preserve marine processing state. No new canonical contracts or edges. Next source offset 30001.


## B303 — original feature confirmation and recovery (30001–60000)

Source: pinned commit 20489782b237c1f0b01303cb5a7a3be3f03eb7d7, blob bac9922ef3e7a2ba951c4ace305a9728e8c6d32f. The interrupted B303 logical hierarchy findings are recovered here together with the newly read 45001–60000 range. Original proposed paths are a feature inventory, not admitted files. Existing FC-253–267 and provider prerequisites remain controlling.

### Characteristics, specifications and evidence
FC-256 retains typed versioned characteristic identities, schemas, values and constraints: physical state, density, particle size, dimensions, hardness, viscosity, colour; chemical composition, concentration, purity, impurities, acidity, contaminants; biological species, variety, maturity, condition; thermal calorific value, melting/boiling points, temperature; commercial processing state, form and shelf-life references. Required, optional, conditional, unavailable and not applicable are distinct; unknown is never zero. Specification constraints include minimum/maximum, ranges, permitted variation, conditional requirements, physical form, processing methods and certification references. Restricted declarative constraints only; no arbitrary executable imports. Shared predicate provider qualification remains pending. Grade systems, thresholds, hierarchy, assignments, comparison, equivalence and mappings preserve grading-system and revision identity. FC-264 validates observations, moisture, dry matter, foreign matter, defects, contamination, sampling, laboratory, assay, inspection, issuer, scope and validity evidence; it neither conducts tests nor issues certificates. Outcomes: Conforms, Does not conform, Indeterminate, Not applicable, Conflicting evidence. Conforms requires all applicable constraints satisfied with adequate evidence; missing observations cannot pass. Uncertainty crossing a threshold remains indeterminate unless explicit justified decision policy applies.

### Composition and reference semantics
FC-256/266 preserve pure materials, alloys, mixtures, blends, concentrates and composite feedstocks, constituent fractions and known/unknown completeness. Mass, volume and mole fractions cannot be summed across bases without authorised conversion context. Complete same-basis fractions conserve total; partial composition remains partial, not normalized silently. Actual blending and yield remain external. Varieties/cultivars/subtypes, raw/refined/processed/concentrated/bulk/packaged forms, production/extraction/processing/mixed/unknown origin, geographical indication and evidence, feedstock/derived/by-product/co-product/recovered material relationships are commodity semantics. Identity, specification, grade, functional and commercial equivalence are distinct; substitution is directional and scoped, not automatic. FC-254/263 retain delivery location, benchmark, market grade, deliverable specification, commercial quantity basis and contract specification references without executing delivery or pricing. Sustainability references cover production method, organic, recycled content, renewable origin, responsible sourcing and claim evidence. Regulatory references cover jurisdiction, restriction, hazardous/controlled materials, customs classification and effective status; no enforcement or certification workflow.

### Identity and definitions
FC-260 preserves nine original identity concepts: CommodityId, CommodityDefinitionId, CommodityCategoryId, CommodityGradeId, CommoditySpecificationId, CommodityVarietyId, CharacteristicId, RegistrySnapshotId, ClassificationMappingId. These are semantic concepts, not approval of duplicate types; shared canonical IDs, classification and snapshot contracts control. Stable identity independent of name, language, external code and price; immutable definition revision. Extensible authority-governed global, international, national, regional, traditional, industry, organisation, private, custom and historical namespaces; no private overwrite of authoritative definitions. Original CommodityDefinition fields: commodity_id, definition_id, names, description, classifications, external_identifiers, characteristics, specifications, grades, varieties, applicable_units, relationships, origin_attributes, certification_schemes, effective_period, status, provenance, extensions. Validated construction rather than unrestricted public mutation. Original GradeDefinition fields: grade_id, commodity_id, grading_system, specification, requirements, effective_period, provenance; revision must be unambiguous. Original CommoditySpecification fields: specification_id, commodity, constraints, evidence_requirements, effective_period, provenance; pin revision. These candidate representations do not replace canonical signatures. No prices, holdings, ownership, costs, journals, warehouse quantities or valuation in definitions. Lot/batch IDs, measured lot quality, locations and stock histories remain external; opaque evidence references only.

### Standards and classification
Fourteen original source families: HS, SITC, CPC, UNSPSC, GS1 GPC, FAOSTAT, Codex Alimentarius, ISO, ASTM, UNECE, OIML, national authorities, commodity exchanges and industry associations. Preserve source, edition, jurisdiction, effective period and mapping confidence or relationship type; rights checked before redistribution. HS category is not precise grade or variety. Multiple simultaneous classifications supported through Classification-owned graph; preserve external hierarchies, exact/broader/narrower/overlapping/unresolved mappings; prevent cycles only where relation semantics require acyclicity. Standards owns publication references; no duplicate catalogues or taxonomy engine.

### Measurement
FC-266 supplies commodity-specific context to shared Units and exact arithmetic. Preferred/compatible units are not default conversion assumptions: gold gram/kg/troy ounce; maize kg/tonne/contextual bag; crude oil barrel/litre/m3; gas m3/energy; electricity kWh/MWh; diamond carat; timber volume/mass/length; milk litre/kg; coal mass/energy; ore mass/concentration; water litre/m3. Density and conditions for volume-to-mass; calorific value for mass-to-energy; moisture and basis for wet-to-dry; purity for contained metal; concentration for ore; composition and conditions for standard gas volume. No implicit conversion when context absent. Reference vectors: 1000 g at 99.5% purity gives 995 g contained metal; 10000 kg at 14% wet-basis moisture gives 8600 kg dry matter. These are design vectors, not executed tests. Commercial settlement adjustments remain external.

### Registry and data governance
FC-260/257 preserve indexed identity/name/classification/grade/origin/characteristic/external-code/temporal lookup, immutable snapshots, federation and namespace overlays, lifecycle introduction/activation/amendment/deprecation/withdrawal/replacement/split/merge, historical lookup, custom registration, multilingual names/aliases/transliteration, discovery and ambiguity, provenance and licensing. Shared registry, Wire, crypto, storage and activation providers retain authority; no new dependency edges. Logical data families: commodities, geographical indexes (references not copies), standards references, classifications, specifications, grades, characteristics, varieties, composition, equivalence, relationships, certification schemes, historical, localisation, schemas, snapshots, manifests, licenses. Physical package placement remains unapproved. Preserve compatibility mappings, diagnostics, staged updates and recovery. Six benchmark families: commodity lookup, classification search, specification matching, grade evaluation, registry loading, concurrent readers; measure workload, memory, latency and explicit budget, not arbitrary catalogue caps.

### Regression obligations (not executed)
1. Missing required characteristic cannot conform. 2. Same grade label across systems is not equivalence. 3. Boundary uncertainty is not silently rounded to pass. 4. Mixed fraction bases reject absent context. 5. Partial composition is not normalized. 6. Lot observations do not mutate definitions. 7. Multiple classification memberships preserve identity. 8. Broad HS mapping cannot resolve precise grade. 9. Private namespace cannot overwrite global identity. 10. Historical revision remains reproducible after split/merge. 11. Untrusted executable constraint rejected. 12. Missing density/moisture/purity context remains unresolved. 13. Certification evidence is not regulatory permission. 14. Exact reference vectors above preserve mass. 15. Concurrent readers see pinned snapshots. 16. Geographic indexes do not duplicate identities.

Confirmation through character 60000 of 101925; next 60001. No Rust tests, implementation admission, package approval, new canonical files or edges. Accounting and Ledger Core unchanged.


## B304 — Original feature confirmation: equivalence, origin and commercial references

Source: pinned commit 20489782b237c1f0b01303cb5a7a3be3f03eb7d7, blob bac9922ef3e7a2ba951c4ace305a9728e8c6d32f, characters 60001–75000. Original sections 26–40. Existing canonical contracts govern; no new files, edges or consumer registration.

### Equivalence and transformation references
FC-256/257/260: preserve identity, specification, grade, functional, commercial equivalence and contractual deliverability as distinct relations. Identity requires canonical identity; translated labels alone do not prove it. Grade comparison requires pinned requirements and scope. Functional and commercial equivalence are contextual; contractual acceptance remains external. Direction, evidence, conditions, revision and unresolved status must survive mapping. Do not assume symmetry or transitivity for contextual substitution. White/yellow maize, different gold purity, diesel standards, wheat protein grades, coal grades and primary/recycled aluminium are not automatically interchangeable. Same deliverable specification is only potential equivalence. Preserve raw, processed, feedstock, concentrate, refined, coproduct, byproduct and recovered relationships without executing recipes or physical transformations. Classification graph authority remains Classification.

### Origin and evidence
FC-264/256: distinguish production, extraction, processing, packaging, trading and legally determined customs origin; represent country, territory, region, mixed and unknown origin. Use opaque location/jurisdiction references; no inference of legal origin from last processing. Nine evidence families: assay, laboratory, inspection, origin certificate, organic, sustainability, material conformity, recycled content and veterinary. Preserve reference, issuer, scope, effective dates and verification status. Claimed certificate identifier is not authenticity. Signature verification, storage, issuance and inspection workflows external. Hazardous/controlled material, food, customs and trade restriction references are not authorization. No enforcement or legal determination here.

### Commercial reference semantics
FC-254/263/256: retain deliverable grade, physical form, measurement basis, delivery location, standard specification, benchmark identity and effective period. Brent, WTI, deliverable gold, copper cathodes and grain grades are illustrative reference families, not hardcoded lists. Benchmark identity does not include current price or price history. No pricing feed, execution or settlement. Physical commodity is distinct from futures, options, forwards, ETFs, bonds, securities and commodity-backed tokens. XAU monetary reference, troy ounce measurement, USD denomination, physical gold, financial claim and actual holding are distinct. No automatic accounting classification. External financial instrument may reference commodity identity; no reverse dependency is admitted.

### Consumer independence and migration evidence
Original sections 34–40 are illustrative integration evidence only. Inventory-owned lot example fields: lot_id, commodity definition, specification, quantity, quality observation reference, origin. No stock ownership, movement, location, valuation layer or lot persistence here. Costing owns standard material costs, usage/price variances, joint costs, equivalent units, overhead absorption and cost of goods manufactured. Accounting owns recognition and measurement policy; IAS 2, IAS 41, IFRS 9, IFRS 13, IPSAS and national standards are illustrative references, not encoded rules. Ledger Core untouched; no journal, balances, hash chain, reversal or transaction coordinator. Original 10 tonnes × USD 300 = USD 3000 illustration is external exact Money and business orchestration, not a posting contract. Continuous reporting is external; stable references must not require period closure. No consumer-specific modules or registration. Preserve deterministic validation outputs for unknown/ambiguous commodity, grade inconsistency, unit incompatibility, specification mismatch, purity inconsistency, origin conflict, historical inconsistency, duplicate definition, certificate scope mismatch and substitution inconsistency. Intelligence interpretation external. OCR candidate example white maize, 50 bags × 50 kg, moisture 12.5%, grade A, Zimbabwe: resolve only supplied evidence, bag size explicit, grade system unresolved if absent. Extraction confidence, measurement uncertainty, quality and certificate verification are separate. No OCR engine.

### Proposed regression obligations (not executed)
1. Same name with different grades does not imply substitution. 2. Translation alias requires canonical identity evidence. 3. Contextual equivalence cannot be chained without proof. 4. Last processing location does not establish customs origin. 5. Mixed and unknown origin remain distinct. 6. Certificate identifier without verification remains unverified. 7. Out-of-scope certificate cannot satisfy a requirement. 8. Regulated material recognition grants no permission. 9. Benchmark reference resolves without price. 10. XAU and physical gold remain distinct. 11. Financial instrument and physical commodity remain distinct. 12. OCR confidence cannot satisfy quality conformity. 13. Explicit bag size resolves quantity via approved Units provider; missing size unresolved. 14. Historical references resolve without accounting period closure. 15. No consumer-specific dependency or registration. 16. No monetary posting or stock mutation from commodity validation.

Source confirmation through 75000/101925; next offset 75001. Collective provider qualification, physical package placement, dataset rights, independent review and freeze remain open. No Rust tests executed.

## B305 — Historical, registry and security confirmation
Source pinned commit 20489782b237c1f0b01303cb5a7a3be3f03eb7d7, blob bac9922ef3e7a2ba951c4ace305a9728e8c6d32f, characters 75001–90000, sections 41–52 partial.
FC257/260 preserve stable identity, previous aliases, immutable specifications, withdrawn grades, edition mappings, historical origins, replacement relationships and provenance. Historical resolution uses pinned revisions and cutoff, not current defaults. Custom definitions are isolated, versioned, validated; unsupported computation requires deliberate extension, never executable imported code. Nine localisation capabilities: official, scientific, local, traditional, trade, historical names, transliteration, multiple scripts and explicit ambiguous alias resolution. Maize/corn/chibage are candidate aliases, not automatic equivalence.
FC260 registry layers global, international, national, regional, industry, historical, organisation, personal, federated are generic scope examples, not consumer registration. Original trait CommodityRegistry methods resolve(&self, query:&CommodityQuery)->Result<CommodityResolution,CommodityError>; definition(&self,id:&CommodityDefinitionId)->Result<CommodityDefinitionRef,CommodityError>; specifications(&self,query:&SpecificationQuery)->Result<SpecificationSearchResult,CommodityError>; snapshot_id(&self)->&RegistrySnapshotId. Preserve semantic obligations through canonical FC260 and FC256; trait is historical proposal, not new admitted interface. Indexed bounded lookups or explicit WorkBudget, deterministic pagination and completeness. Database-neutral. Offline bundled resolution, classification search, specification validation, quality evaluation, installed history, custom registration, local imports and local integrity evidence; external acquisition requires transport or local import. No central server dependency.
Update sequence: authorized acquisition, provenance and rights, schema validation, identity/mapping resolution, classification/specification/characteristic validation, conflict detection, immutable candidate, integrity/compatibility verification, external atomic activation, retention/recovery. Failure preserves active snapshot. External crypto, authorization, storage and sync. Security threats: identity substitution, grade manipulation, forged quality, false origin, malicious packages, cross-scope contamination, classification tampering, historical manipulation, malicious expressions, resource exhaustion, numeric manipulation, downgrade, forged certification, unauthorized modification. Safe Rust. Scalability: indexed identity, normalized aliases, classification references, streaming/pagination, reusable constraints, temporal indexing, immutable concurrent readers, atomic activation, scoped overlays, incremental validation, resource-aware loading, external distribution. No arbitrary count limits; explicit representation and computational budgets.
Original CommodityError meanings (45): UnknownCommodity, UnknownDefinition, UnknownClassification, UnknownSpecification, UnknownGrade, UnknownCharacteristic, UnknownVariety, AmbiguousCommodity, AmbiguousAlias, InvalidIdentifier, IdentityCollision, NamespaceConflict, InvalidDefinition, InvalidClassification, ClassificationCycle, InvalidCharacteristic, InvalidCharacteristicValue, InvalidSpecification, InvalidGrade, InvalidQualityObservation, InvalidComposition, InvalidConstituentFraction, IncompatibleMeasurementUnit, MissingMeasurementContext, InvalidMeasurementBasis, MissingRequiredCharacteristic, InsufficientEvidence, ConflictingEvidence, InvalidOrigin, InvalidCertificationReference, InvalidRelationship, RelationshipCycle, IncompatibleCommodity, NonEquivalentSpecification, UnsupportedClassificationMapping, DefinitionNotFound, SnapshotNotFound, UnsupportedSchema, UnsupportedExtension, UntrustedSource, IntegrityFailure, SignatureVerificationFailure, RegistryUpdateRejected, ResourceBudgetExceeded, CompatibilityFailure. Preserve distinctions via shared typed localisable errors; no duplicate error authority. Unknown is not substitution; missing evidence is not pass.
Original M1–25 migration evidence: governance, consumer audit, foundation reconciliation, legacy representations, identity, classification, schemas, grades/specifications, Units, baseline registry, international datasets, national/regional datasets, history, custom registration, quality/equivalence, provenance/updates, legacy mappings, Inventory/Assets, Costing, Accounting/Invoicing, Instruments, application/persistence, Ledger nonduplication, duplicate retirement, independent verification. Consumer work external, not Common readiness prerequisite. Book examples are illustrative; recognition independent of monetisation. Ambiguous legacy names remain unresolved and original records recoverable.
Proposed regression obligations: historical grade retained; aliases ambiguous; custom namespace cannot overwrite global; imported code rejected; offline pinned resolution; missing local snapshot typed; failed activation preserves previous snapshot; conflicting evidence retained; downgrade requires authorized policy; concurrent readers consistent; budget exhaustion typed; unknown never maps silently. Not executed. Next offset 90001; collective qualification and freeze pending.


## B306 — Final original-source confirmation and handoff

Evidence: pinned commit 20489782b237c1f0b01303cb5a7a3be3f03eb7d7, blob bac9922ef3e7a2ba951c4ace305a9728e8c6d32f, characters 90001–101925, end of file. All 58 numbered sections inspected across the reconciliation history. Historical repository status in section 58 is not current audit evidence. Original standalone package proposal remains subject to ADR003/R1; no package or edge admission.

### Acceptance invariants and suites

Retain stable identity, valid classification relationships, valid constraints, explicit grading-system identity, evidence-based quality, valid composition fractions and bases, compatible Units references, justified equivalence, recoverable history, traceable provenance, namespace isolation, deterministic results and non-executable untrusted data. FC260 covers identity and definition semantics; FC256 specification/grade; FC264 evidence and quality; FC266 measurement bases; FC257 historical mapping; FC254 delivery; FC263 pricing reference. Shared providers remain subject to collective qualification, not duplicate engines.

Retain all 21 suites: identity, classification, categories, characteristics, specifications, grades, quality, composition, Units integration, equivalence, historical, localisation, registry, security, concurrency, recovery, offline, property, fuzz, scale, integration. FC449–451 remain the existing specification/vector/test anchors. No new file contracts. Integration tests are externally owned where they exercise consumer workflows; independent Common conformance uses generic fixtures.

Five 100% targets: approved category coverage, approved baseline dataset coverage, approved classification mapping coverage, historical revision preservation, authoritative provenance. Denominators must be versioned approved inventories; an empty or unknown denominator cannot establish coverage. Nine zero targets: duplicate canonical identities, unresolved conflicts in activated authoritative data, silent incompatible substitutions, silent quality failures, unsafe crate-owned Rust, duplicate Ledger Core, Units and Money engines, arbitrary commodity-count limits. Attributable competing claims may be retained as evidence without activation as resolved authoritative facts. No claim of exhaustive worldwide cataloguing.

### Original acceptance checklist disposition

The following numbering is reconciliation-local, preserving original order. I = independent design/conformance obligation (not passed); E = external or collective evidence; F = final independent decision.

| ID | Original criterion | Disposition |
|---|---|---|
| COM-A01 | Complete repository and governance reconciliation | E |
| COM-A02 | Canonical commodity identity | I |
| COM-A03 | Universal classification architecture | I |
| COM-A04 | Agricultural commodities | I |
| COM-A05 | Livestock and animal commodities | I |
| COM-A06 | Metals and minerals | I |
| COM-A07 | Energy commodities | I |
| COM-A08 | Forestry and marine commodities | I |
| COM-A09 | Industrial materials | I |
| COM-A10 | Recycled materials | I |
| COM-A11 | Water and environmental references | I |
| COM-A12 | International classification standards | I |
| COM-A13 | Commodity characteristic schemas | I |
| COM-A14 | Specification validation | I |
| COM-A15 | Grade evaluation | I |
| COM-A16 | Quality evidence | I |
| COM-A17 | Composition validation | I |
| COM-A18 | Commodity equivalence | I |
| COM-A19 | Origin references | I |
| COM-A20 | Certification references | I |
| COM-A21 | Historical definitions | I |
| COM-A22 | Custom commodity registration | I |
| COM-A23 | Localisation | I |
| COM-A24 | Units integration | E |
| COM-A25 | Currency and Money separation | I |
| COM-A26 | Financial Instruments integration | E |
| COM-A27 | Inventory integration | E |
| COM-A28 | Costing integration | E |
| COM-A29 | Accounting integration | E |
| COM-A30 | Ledger Core non-duplication | I |
| COM-A31 | Offline operation | I |
| COM-A32 | Authenticated registry updates | E |
| COM-A33 | Organisation isolation | I |
| COM-A34 | Resource-aware execution | I |
| COM-A35 | Complete file-level documentation | I |
| COM-A36 | Passing workspace and integration tests | E |
| COM-A37 | Independent readiness verification | F |

I: 28; E: 8; F: 1. Separation and non-duplication are independently inspectable boundaries, not permission to modify other crates. Original 0/37 implementation checklist is not converted into passing implementation evidence. The 14 D4 evidence categories remain: repository reconciliation, ownership, acyclic Cargo graph, identity, classification, specifications, grades, Units boundaries, registry, data governance, security, migration, verification and documentation. Consumer migration is external; no consumer registration requirement.

### Per-file documentation and handoff

Preserve all 16 headings: PURPOSE, STATUS, SCOPE, NON_SCOPE, PUBLIC_CONTRACTS, DEPENDENCIES, INVARIANTS, DATA_MODEL, ERROR_SEMANTICS, SECURITY, CONCURRENCY, RESOURCE_MANAGEMENT, COMPATIBILITY, VERIFICATION, ACCEPTANCE_CRITERIA, FREEZE_CRITERIA. Empty modules, fabricated specifications and unverified datasets cannot satisfy implementation acceptance. Existing source remains until explicitly approved migration. Approved datasets and redistribution rights, collective provider qualification, physical placement, workspace compilation/tests, independent approval and all existing gates remain outstanding. Source confirmation complete; specialist design candidate ready for collective review, not frozen or D4 certified. Next specialist: Contracts, consolidate existing ZIP evidence before targeted repository confirmation.
