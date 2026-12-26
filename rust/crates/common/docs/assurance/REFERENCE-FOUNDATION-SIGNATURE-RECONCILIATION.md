# Batch 127 — Specialist reference interface reconciliation

Design only. Pinned commit a8b5ac33941a5a008718c45c6771f0d78de503d3; freshly inspected complete common/src/currencies.rs blob 13388348dddf5744e8a45cab3c223aea784210bc. decimal_places defaults unknown codes to 2; written inherits this; same compares unvalidated codes; converted validates positive rates and known codes, bypasses rounding for same currency and rounds other conversions to target minor units. Preserve exact Money multiplication; separate settlement policy. Other specialist evidence is inherited from earlier batches, not freshly fetched.

All names below are proposed, not compiled. Snapshot and cutoff types require shared identity/temporal binding; error types must preserve resource failure. No new FC IDs or dependency edges.

## FC-157 — `src/currency/compatibility/legacy.rs`

```rust
pub fn adapt_currency(code: &str, snapshot: &CurrencySnapshot) -> Result<CurrencyId, CurrencyError>;
```

Reject unknown codes; do not infer denomination. Inputs are borrowed; result owns required evidence or uses qualified immutable handles. No partial authoritative result on failure.

## FC-158 — `src/currency/compatibility/mod.rs`

Assembly only. Registered direct children: `src/currency/compatibility/legacy.rs`. Expose qualified interfaces selectively; no duplicate types or algorithms. Compile and visibility checks required.

## FC-159 — `src/currency/conversion/mod.rs`

Assembly only. Registered direct children: `src/currency/conversion/rates.rs`, `src/currency/conversion/redenomination.rs`, `src/currency/conversion/rounding.rs`. Expose qualified interfaces selectively; no duplicate types or algorithms. Compile and visibility checks required.

## FC-160 — `src/currency/conversion/rates.rs`

```rust
pub fn convert(amount: &CurrencyAmount, quote: &QualifiedRate, budget: &mut WorkBudget) -> Result<CurrencyAmount, CurrencyError>;
```

Validate quote direction, currency identities and positivity; no implicit rounding. Inputs are borrowed; result owns required evidence or uses qualified immutable handles. No partial authoritative result on failure.

## FC-161 — `src/currency/conversion/redenomination.rs`

```rust
pub fn redenominate(amount: &CurrencyAmount, rule: &RedenominationRule, budget: &mut WorkBudget) -> Result<CurrencyAmount, CurrencyError>;
```

Require historical authority and effective date; never rewrite committed records. Inputs are borrowed; result owns required evidence or uses qualified immutable handles. No partial authoritative result on failure.

## FC-162 — `src/currency/conversion/rounding.rs`

```rust
pub fn quantize_currency(amount: &CurrencyAmount, policy: &SettlementPolicy, budget: &mut WorkBudget) -> Result<Quantized<Money>, CurrencyError>;
```

Return residual and policy identity; no default two decimals. Inputs are borrowed; result owns required evidence or uses qualified immutable handles. No partial authoritative result on failure.

## FC-163 — `src/currency/denomination/mod.rs`

Assembly only. Registered direct children: `src/currency/denomination/subdivision.rs`. Expose qualified interfaces selectively; no duplicate types or algorithms. Compile and visibility checks required.

## FC-164 — `src/currency/denomination/subdivision.rs`

```rust
pub fn subdivision(id: &CurrencyId, snapshot: &CurrencySnapshot) -> Result<Subdivision, CurrencyError>;
```

Distinguish cash quantum from decimal subdivision. Inputs are borrowed; result owns required evidence or uses qualified immutable handles. No partial authoritative result on failure.

## FC-165 — `src/currency/identity/mod.rs`

Assembly only. Registered direct children: `src/currency/identity/registry.rs`. Expose qualified interfaces selectively; no duplicate types or algorithms. Compile and visibility checks required.

## FC-166 — `src/currency/identity/registry.rs`

```rust
pub fn resolve_currency(code: &str, at: &ReferenceCutoff, snapshot: &CurrencySnapshot) -> Result<CurrencyId, CurrencyError>;
```

Distinguish absent, ambiguous and retired identities. Inputs are borrowed; result owns required evidence or uses qualified immutable handles. No partial authoritative result on failure.

## FC-167 — `src/currency/mod.rs`

Assembly only. Registered direct children: `src/currency/compatibility/mod.rs`, `src/currency/conversion/mod.rs`, `src/currency/denomination/mod.rs`, `src/currency/identity/mod.rs`. Expose qualified interfaces selectively; no duplicate types or algorithms. Compile and visibility checks required.

## FC-168 — `src/units/conversion/affine.rs`

```rust
pub fn convert_affine(q: &Quantity, rule: &AffineRule, budget: &mut WorkBudget) -> Result<Quantity, UnitError>;
```

Distinguish absolute quantities from differences; reject incompatible dimensions. Inputs are borrowed; result owns required evidence or uses qualified immutable handles. No partial authoritative result on failure.

## FC-169 — `src/units/conversion/contextual.rs`

```rust
pub fn convert_contextual(q: &Quantity, evidence: &ConversionEvidence, budget: &mut WorkBudget) -> Result<Quantity, UnitError>;
```

Require contextual evidence and validity; no inferred density. Inputs are borrowed; result owns required evidence or uses qualified immutable handles. No partial authoritative result on failure.

## FC-170 — `src/units/conversion/linear.rs`

```rust
pub fn convert_linear(q: &Quantity, rule: &LinearRule, budget: &mut WorkBudget) -> Result<Quantity, UnitError>;
```

Use exact rational factors; preserve dimensions. Inputs are borrowed; result owns required evidence or uses qualified immutable handles. No partial authoritative result on failure.

## FC-171 — `src/units/conversion/mod.rs`

Assembly only. Registered direct children: `src/units/conversion/affine.rs`, `src/units/conversion/contextual.rs`, `src/units/conversion/linear.rs`. Expose qualified interfaces selectively; no duplicate types or algorithms. Compile and visibility checks required.

## FC-172 — `src/units/dimensions/algebra.rs`

```rust
pub fn multiply_dimensions(a: &Dimension, b: &Dimension, budget: &mut WorkBudget) -> Result<Dimension, UnitError>;
```

Checked exponent arithmetic; reject budget exhaustion. Inputs are borrowed; result owns required evidence or uses qualified immutable handles. No partial authoritative result on failure.

## FC-173 — `src/units/dimensions/mod.rs`

Assembly only. Registered direct children: `src/units/dimensions/algebra.rs`. Expose qualified interfaces selectively; no duplicate types or algorithms. Compile and visibility checks required.

## FC-174 — `src/units/identity/mod.rs`

Assembly only. Registered direct children: `src/units/identity/registry.rs`. Expose qualified interfaces selectively; no duplicate types or algorithms. Compile and visibility checks required.

## FC-175 — `src/units/identity/registry.rs`

```rust
pub fn resolve_unit(id: &UnitId, snapshot: &UnitSnapshot) -> Result<UnitDefinition, UnitError>;
```

Versioned unit identity, not display symbol. Inputs are borrowed; result owns required evidence or uses qualified immutable handles. No partial authoritative result on failure.

## FC-176 — `src/units/mod.rs`

Assembly only. Registered direct children: `src/units/conversion/mod.rs`, `src/units/dimensions/mod.rs`, `src/units/identity/mod.rs`, `src/units/quantities/mod.rs`. Expose qualified interfaces selectively; no duplicate types or algorithms. Compile and visibility checks required.

## FC-177 — `src/units/quantities/allocation.rs`

```rust
pub fn allocate_quantity(q: &Quantity, weights: &[WeightedShare], policy: &AllocationPolicy, budget: &mut WorkBudget) -> Result<QuantityAllocation, UnitError>;
```

Conserve signed quantity at declared quantum; reuse generic allocation mechanism. Inputs are borrowed; result owns required evidence or uses qualified immutable handles. No partial authoritative result on failure.

## FC-178 — `src/units/quantities/mod.rs`

Assembly only. Registered direct children: `src/units/quantities/allocation.rs`. Expose qualified interfaces selectively; no duplicate types or algorithms. Compile and visibility checks required.

## FC-179 — `src/calendar/business/adjustment.rs`

```rust
pub fn adjust_business_day(date: &CivilDate, rule: &AdjustmentRule, calendar: &CalendarEdition, budget: &mut WorkBudget) -> Result<CivilDate, CalendarError>;
```

Bound search by budget; missing calendar coverage fails. Inputs are borrowed; result owns required evidence or uses qualified immutable handles. No partial authoritative result on failure.

## FC-180 — `src/calendar/business/editions.rs`

```rust
pub fn select_calendar(id: &CalendarId, cutoff: &ReferenceCutoff, snapshot: &CalendarSnapshot) -> Result<CalendarEdition, CalendarError>;
```

Separate effective and knowledge cutoffs. Inputs are borrowed; result owns required evidence or uses qualified immutable handles. No partial authoritative result on failure.

## FC-181 — `src/calendar/business/mod.rs`

Assembly only. Registered direct children: `src/calendar/business/adjustment.rs`, `src/calendar/business/editions.rs`. Expose qualified interfaces selectively; no duplicate types or algorithms. Compile and visibility checks required.

## FC-182 — `src/calendar/civil/mod.rs`

Assembly only. Registered direct children: `src/calendar/civil/validation.rs`. Expose qualified interfaces selectively; no duplicate types or algorithms. Compile and visibility checks required.

## FC-183 — `src/calendar/civil/validation.rs`

```rust
pub fn validate_date(parts: &DateParts, edition: &CalendarEdition) -> Result<CivilDate, CalendarError>;
```

Reject impossible dates, including invalid leap days. Inputs are borrowed; result owns required evidence or uses qualified immutable handles. No partial authoritative result on failure.

## FC-184 — `src/calendar/compatibility/legacy.rs`

```rust
pub fn adapt_legacy_date(text: &str, edition: &CalendarEdition) -> Result<CivilDate, CalendarError>;
```

No malformed-to-zero coercion. Inputs are borrowed; result owns required evidence or uses qualified immutable handles. No partial authoritative result on failure.

## FC-185 — `src/calendar/compatibility/mod.rs`

Assembly only. Registered direct children: `src/calendar/compatibility/legacy.rs`. Expose qualified interfaces selectively; no duplicate types or algorithms. Compile and visibility checks required.

## FC-186 — `src/calendar/day_count/conventions.rs`

```rust
pub fn year_fraction(interval: &DateInterval, convention: &DayCountConvention, budget: &mut WorkBudget) -> Result<Rational, CalendarError>;
```

Explicit endpoint and convention; no universal 365-day basis. Inputs are borrowed; result owns required evidence or uses qualified immutable handles. No partial authoritative result on failure.

## FC-187 — `src/calendar/day_count/mod.rs`

Assembly only. Registered direct children: `src/calendar/day_count/conventions.rs`. Expose qualified interfaces selectively; no duplicate types or algorithms. Compile and visibility checks required.

## FC-188 — `src/calendar/intervals/boundaries.rs`

```rust
pub fn validate_interval(start: &CivilDate, end: &CivilDate) -> Result<DateInterval, CalendarError>;
```

Half-open interval proposal; reject reversed endpoints. Inputs are borrowed; result owns required evidence or uses qualified immutable handles. No partial authoritative result on failure.

## FC-189 — `src/calendar/intervals/mod.rs`

Assembly only. Registered direct children: `src/calendar/intervals/boundaries.rs`. Expose qualified interfaces selectively; no duplicate types or algorithms. Compile and visibility checks required.

## FC-190 — `src/calendar/mod.rs`

Assembly only. Registered direct children: `src/calendar/business/mod.rs`, `src/calendar/civil/mod.rs`, `src/calendar/compatibility/mod.rs`, `src/calendar/day_count/mod.rs`, `src/calendar/intervals/mod.rs`, `src/calendar/temporal/mod.rs`. Expose qualified interfaces selectively; no duplicate types or algorithms. Compile and visibility checks required.

## FC-191 — `src/calendar/temporal/mod.rs`

Assembly only. Registered direct children: `src/calendar/temporal/zones.rs`. Expose qualified interfaces selectively; no duplicate types or algorithms. Compile and visibility checks required.

## FC-192 — `src/calendar/temporal/zones.rs`

```rust
pub fn resolve_local(local: &LocalDateTime, zone: &ZoneEdition) -> Result<LocalResolution, CalendarError>;
```

Represent gaps and overlaps explicitly; no silent DST choice. Inputs are borrowed; result owns required evidence or uses qualified immutable handles. No partial authoritative result on failure.

## FC-193 — `src/jurisdiction/applicability/context.rs`

```rust
pub fn applicability_candidates(context: &ApplicabilityContext, snapshot: &JurisdictionSnapshot, budget: &mut WorkBudget) -> Result<ApplicabilityCandidates, JurisdictionError>;
```

Return candidates, not legal conclusions. Inputs are borrowed; result owns required evidence or uses qualified immutable handles. No partial authoritative result on failure.

## FC-194 — `src/jurisdiction/applicability/mod.rs`

Assembly only. Registered direct children: `src/jurisdiction/applicability/context.rs`. Expose qualified interfaces selectively; no duplicate types or algorithms. Compile and visibility checks required.

## FC-195 — `src/jurisdiction/authority/instruments.rs`

```rust
pub fn resolve_instrument(id: &InstrumentId, cutoff: &ReferenceCutoff, snapshot: &JurisdictionSnapshot) -> Result<AuthorityInstrument, JurisdictionError>;
```

Preserve issuer, edition and provenance. Inputs are borrowed; result owns required evidence or uses qualified immutable handles. No partial authoritative result on failure.

## FC-196 — `src/jurisdiction/authority/mod.rs`

Assembly only. Registered direct children: `src/jurisdiction/authority/instruments.rs`. Expose qualified interfaces selectively; no duplicate types or algorithms. Compile and visibility checks required.

## FC-197 — `src/jurisdiction/compatibility/mapping.rs`

```rust
pub fn map_legacy_jurisdiction(code: &str, snapshot: &JurisdictionSnapshot) -> Result<MappingEvidence, JurisdictionError>;
```

Mapping ambiguity is explicit; no inferred equivalence. Inputs are borrowed; result owns required evidence or uses qualified immutable handles. No partial authoritative result on failure.

## FC-198 — `src/jurisdiction/compatibility/mod.rs`

Assembly only. Registered direct children: `src/jurisdiction/compatibility/mapping.rs`. Expose qualified interfaces selectively; no duplicate types or algorithms. Compile and visibility checks required.

## FC-199 — `src/jurisdiction/identity/authority.rs`

```rust
pub fn resolve_authority(id: &AuthorityId, snapshot: &JurisdictionSnapshot) -> Result<AuthorityIdentity, JurisdictionError>;
```

Identity does not authenticate authority. Inputs are borrowed; result owns required evidence or uses qualified immutable handles. No partial authoritative result on failure.

## FC-200 — `src/jurisdiction/identity/mod.rs`

Assembly only. Registered direct children: `src/jurisdiction/identity/authority.rs`. Expose qualified interfaces selectively; no duplicate types or algorithms. Compile and visibility checks required.

## FC-201 — `src/jurisdiction/mod.rs`

Assembly only. Registered direct children: `src/jurisdiction/applicability/mod.rs`, `src/jurisdiction/authority/mod.rs`, `src/jurisdiction/compatibility/mod.rs`, `src/jurisdiction/identity/mod.rs`, `src/jurisdiction/registry/mod.rs`, `src/jurisdiction/territory/mod.rs`, `src/jurisdiction/validity/mod.rs`. Expose qualified interfaces selectively; no duplicate types or algorithms. Compile and visibility checks required.

## FC-202 — `src/jurisdiction/registry/mod.rs`

Assembly only. Registered direct children: `src/jurisdiction/registry/validation.rs`. Expose qualified interfaces selectively; no duplicate types or algorithms. Compile and visibility checks required.

## FC-203 — `src/jurisdiction/registry/validation.rs`

```rust
pub fn validate_registry(snapshot: &JurisdictionSnapshot, budget: &mut WorkBudget) -> Result<(), JurisdictionError>;
```

Check scoped uniqueness, references and relationship constraints. Inputs are borrowed; result owns required evidence or uses qualified immutable handles. No partial authoritative result on failure.

## FC-204 — `src/jurisdiction/territory/mod.rs`

Assembly only. Registered direct children: `src/jurisdiction/territory/relationships.rs`. Expose qualified interfaces selectively; no duplicate types or algorithms. Compile and visibility checks required.

## FC-205 — `src/jurisdiction/territory/relationships.rs`

```rust
pub fn territorial_relationships(id: &TerritoryId, cutoff: &ReferenceCutoff, snapshot: &JurisdictionSnapshot, budget: &mut WorkBudget) -> Result<Vec<TerritorialRelationship>, JurisdictionError>;
```

Preserve relationship type and competing claims; no universal hierarchy assumption. Inputs are borrowed; result owns required evidence or uses qualified immutable handles. No partial authoritative result on failure.

## FC-206 — `src/jurisdiction/validity/bitemporal.rs`

```rust
pub fn select_claims(cutoff: &ReferenceCutoff, snapshot: &JurisdictionSnapshot, budget: &mut WorkBudget) -> Result<ClaimSelection, JurisdictionError>;
```

Separate effective and recorded time; competing claims remain explicit. Inputs are borrowed; result owns required evidence or uses qualified immutable handles. No partial authoritative result on failure.

## FC-207 — `src/jurisdiction/validity/mod.rs`

Assembly only. Registered direct children: `src/jurisdiction/validity/bitemporal.rs`. Expose qualified interfaces selectively; no duplicate types or algorithms. Compile and visibility checks required.

## Admission
All 51 contracts require Rust compilation, dependency qualification, historical snapshot replay and consumer tests. Currency owns denomination, not market observations or accounting recognition; Units owns dimensional arithmetic, not commodity quality; Calendar owns conventions, not scheduling; Jurisdiction owns reference claims, not legal compliance decisions. No gate closed.


## Batch 182 — Reference foundation enrichment

See `common/rust/crates/common/assurance/REFERENCE-FOUNDATION-IMPLEMENTATION-WORK-PACKAGES.md` for FC-157–207, 51 contracts (25 assembly, 26 functional). Cumulative 207/487 enriched. No fresh source or Rust execution; all admissions pending.


## B411 — FC-157 amendment candidate

`pub fn adapt_currency(code: &str, at: &ReferenceCutoff, snapshot: &CurrencySnapshot, budget: &mut WorkBudget) -> Result<CurrencyId, CurrencyError>;`

Delegate historical identity selection to FC-166, whose existing representative signature already accepts ReferenceCutoff and snapshot but lacks explicit budget. Qualify FC-166 budget propagation before admitting FC-157; do not create another registry. Effective and knowledge cutoffs must both be bound to immutable evidence; reject incompatible snapshot coverage, reused codes without sufficient context, ambiguity and missing editions. No current-date fallback. FC-160 exchange-rate authority is an existing work-package provider candidate, not necessary merely to resolve denomination; review rather than silently delete the existing edge. FC-158 selectively exports admitted adapter. Acceptance: historical code reuse resolves only with sufficient evidence; later correction is invisible before its knowledge cutoff; exhaustion produces typed failure.


## B412 — FC-166 proposed replacement (pending AM402-06)
```rust
pub fn resolve_currency(code: &str, at: &ReferenceCutoff, snapshot: &CurrencySnapshot, budget: &mut WorkBudget) -> Result<CurrencyId, CurrencyError>;
```
FC-157 forwards the same mutable budget; FC-165 and FC-158 selectively expose admitted interfaces. Charge lookup, candidate enumeration, edition comparison and evidence construction; distinguish exhaustion from absent, ambiguous and retired identity. Reject insufficient snapshot coverage. FC-160 is not invoked solely for denomination identity. Existing provider routes remain unchanged pending G3. No unbudgeted compatibility wrapper may silently allocate a fresh budget. Legacy signature migration requires explicit compatibility review, not Rust overloading.
