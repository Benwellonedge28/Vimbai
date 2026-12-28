# Batch 128 — Classification, Standards, Internationalisation and Commodities signatures

Fresh evidence: complete common/src/numbers.rs at a8b5ac33941a5a008718c45c6771f0d78de503d3, blob 527a3822d8574b88cd0b90a815371336839bcd29. round_dp passes nonfinite values through and falls back to original on parse failure; money hardcodes two places; python_float is legacy presentation. Other specialists rely on B112–114 recorded evidence. Proposed signatures are not verified exports. Types are provisional bindings, not new canonical IDs. All resource failures must propagate; owned results unless explicitly borrowed. No I/O or domain posting.

### FC-208 — `src/classification/codes/mod.rs`

Assembly only. Registered direct children: validation.rs.
Acceptance: compile visibility and reexport checks; no duplicated types or algorithms; no reverse domain dependencies.

### FC-209 — `src/classification/codes/validation.rs`

```rust
pub fn validate_code(code: &str, scheme: &SchemeEdition, budget: &mut WorkBudget) -> Result<ConceptId, ClassificationError>;
```
Preserve leading zeros; reject unknown codes and ambiguous aliases.
Acceptance: positive and negative vectors, deterministic snapshot selection where relevant, no implicit defaults.

### FC-210 — `src/classification/concepts/hierarchy.rs`

```rust
pub fn ancestors(id: &ConceptId, graph: &HierarchySnapshot, budget: &mut WorkBudget) -> Result<Vec<ConceptId>, ClassificationError>;
```
Multi-parent DAG; reject cycles; deduplicate ancestors.
Acceptance: positive and negative vectors, deterministic snapshot selection where relevant, no implicit defaults.

### FC-211 — `src/classification/concepts/mod.rs`

Assembly only. Registered direct children: hierarchy.rs.
Acceptance: compile visibility and reexport checks; no duplicated types or algorithms; no reverse domain dependencies.

### FC-212 — `src/classification/extensions/mod.rs`

Assembly only. Registered direct children: namespaces.rs.
Acceptance: compile visibility and reexport checks; no duplicated types or algorithms; no reverse domain dependencies.

### FC-213 — `src/classification/extensions/namespaces.rs`

```rust
pub fn validate_namespace(ns: &NamespaceClaim, snapshot: &SchemeSnapshot) -> Result<(), ClassificationError>;
```
Reject namespace collisions; authority authentication external.
Acceptance: positive and negative vectors, deterministic snapshot selection where relevant, no implicit defaults.

### FC-214 — `src/classification/history/mod.rs`

Assembly only. Registered direct children: retirement.rs.
Acceptance: compile visibility and reexport checks; no duplicated types or algorithms; no reverse domain dependencies.

### FC-215 — `src/classification/history/retirement.rs`

```rust
pub fn retirement(id: &ConceptId, cutoff: &ReferenceCutoff, snapshot: &SchemeSnapshot) -> Result<RetirementEvidence, ClassificationError>;
```
Preserve many-to-many replacements; no automatic equivalence.
Acceptance: positive and negative vectors, deterministic snapshot selection where relevant, no implicit defaults.

### FC-216 — `src/classification/labels/localisation.rs`

```rust
pub fn label(id: &ConceptId, locale: &LocaleId, snapshot: &SchemeSnapshot) -> Result<LabelEvidence, ClassificationError>;
```
Return selected language and fallback evidence.
Acceptance: positive and negative vectors, deterministic snapshot selection where relevant, no implicit defaults.

### FC-217 — `src/classification/labels/mod.rs`

Assembly only. Registered direct children: localisation.rs.
Acceptance: compile visibility and reexport checks; no duplicated types or algorithms; no reverse domain dependencies.

### FC-218 — `src/classification/mappings/crosswalk.rs`

```rust
pub fn crosswalk(source: &ConceptId, target: &SchemeEditionId, snapshot: &CrosswalkSnapshot, budget: &mut WorkBudget) -> Result<Vec<MappingClaim>, ClassificationError>;
```
Directional typed mappings; no inferred transitive equivalence.
Acceptance: positive and negative vectors, deterministic snapshot selection where relevant, no implicit defaults.

### FC-219 — `src/classification/mappings/mod.rs`

Assembly only. Registered direct children: crosswalk.rs.
Acceptance: compile visibility and reexport checks; no duplicated types or algorithms; no reverse domain dependencies.

### FC-220 — `src/classification/mod.rs`

Assembly only. Registered direct children: codes, concepts, extensions, history, labels, mappings, schemes.
Acceptance: compile visibility and reexport checks; no duplicated types or algorithms; no reverse domain dependencies.

### FC-221 — `src/classification/schemes/identity.rs`

```rust
pub fn resolve_scheme(id: &SchemeEditionId, snapshot: &SchemeSnapshot) -> Result<SchemeEdition, ClassificationError>;
```
Edition and issuer qualified; reject ambiguity.
Acceptance: positive and negative vectors, deterministic snapshot selection where relevant, no implicit defaults.

### FC-222 — `src/classification/schemes/mod.rs`

Assembly only. Registered direct children: identity.rs.
Acceptance: compile visibility and reexport checks; no duplicated types or algorithms; no reverse domain dependencies.

### FC-223 — `src/standards/adoption/jurisdiction.rs`

```rust
pub fn adoption(context: &ApplicabilityContext, cutoff: &ReferenceCutoff, snapshot: &StandardsSnapshot, budget: &mut WorkBudget) -> Result<Vec<AdoptionClaim>, StandardsError>;
```
Preserve competing claims; no legal compliance verdict.
Acceptance: positive and negative vectors, deterministic snapshot selection where relevant, no implicit defaults.

### FC-224 — `src/standards/adoption/mod.rs`

Assembly only. Registered direct children: jurisdiction.rs.
Acceptance: compile visibility and reexport checks; no duplicated types or algorithms; no reverse domain dependencies.

### FC-225 — `src/standards/editions/mod.rs`

Assembly only. Registered direct children: validity.rs.
Acceptance: compile visibility and reexport checks; no duplicated types or algorithms; no reverse domain dependencies.

### FC-226 — `src/standards/editions/validity.rs`

```rust
pub fn validity(edition: &StandardEdition, cutoff: &ReferenceCutoff) -> Result<ValidityEvidence, StandardsError>;
```
Separate publication, effective and recorded dates.
Acceptance: positive and negative vectors, deterministic snapshot selection where relevant, no implicit defaults.

### FC-227 — `src/standards/identity/issuers.rs`

```rust
pub fn resolve_issuer(id: &IssuerId, snapshot: &StandardsSnapshot) -> Result<IssuerReference, StandardsError>;
```
Issuer reference is not authenticated identity.
Acceptance: positive and negative vectors, deterministic snapshot selection where relevant, no implicit defaults.

### FC-228 — `src/standards/identity/mod.rs`

Assembly only. Registered direct children: issuers.rs.
Acceptance: compile visibility and reexport checks; no duplicated types or algorithms; no reverse domain dependencies.

### FC-229 — `src/standards/mod.rs`

Assembly only. Registered direct children: adoption, editions, identity, policy, provisions, registry, relationships.
Acceptance: compile visibility and reexport checks; no duplicated types or algorithms; no reverse domain dependencies.

### FC-230 — `src/standards/policy/evidence.rs`

```rust
pub fn policy_evidence(requirement: &ProvisionRef, context: &ApplicabilityContext, snapshot: &StandardsSnapshot) -> Result<PolicyEvidence, StandardsError>;
```
Bind requirement revision and scope; no default pass.
Acceptance: positive and negative vectors, deterministic snapshot selection where relevant, no implicit defaults.

### FC-231 — `src/standards/policy/mod.rs`

Assembly only. Registered direct children: evidence.rs.
Acceptance: compile visibility and reexport checks; no duplicated types or algorithms; no reverse domain dependencies.

### FC-232 — `src/standards/provisions/mod.rs`

Assembly only. Registered direct children: references.rs.
Acceptance: compile visibility and reexport checks; no duplicated types or algorithms; no reverse domain dependencies.

### FC-233 — `src/standards/provisions/references.rs`

```rust
pub fn resolve_provision(reference: &ProvisionRef, snapshot: &StandardsSnapshot) -> Result<Provision, StandardsError>;
```
Edition-specific references; no silent latest substitution.
Acceptance: positive and negative vectors, deterministic snapshot selection where relevant, no implicit defaults.

### FC-234 — `src/standards/registry/mod.rs`

Assembly only. Registered direct children: validation.rs.
Acceptance: compile visibility and reexport checks; no duplicated types or algorithms; no reverse domain dependencies.

### FC-235 — `src/standards/registry/validation.rs`

```rust
pub fn validate_registry(snapshot: &StandardsSnapshot, budget: &mut WorkBudget) -> Result<(), StandardsError>;
```
Check references, intervals and conflicts; no partial acceptance.
Acceptance: positive and negative vectors, deterministic snapshot selection where relevant, no implicit defaults.

### FC-236 — `src/standards/relationships/mod.rs`

Assembly only. Registered direct children: supersession.rs.
Acceptance: compile visibility and reexport checks; no duplicated types or algorithms; no reverse domain dependencies.

### FC-237 — `src/standards/relationships/supersession.rs`

```rust
pub fn supersession(reference: &ProvisionRef, snapshot: &StandardsSnapshot, budget: &mut WorkBudget) -> Result<Vec<SupersessionClaim>, StandardsError>;
```
Support partial replacement; reject cycles.
Acceptance: positive and negative vectors, deterministic snapshot selection where relevant, no implicit defaults.

### FC-238 — `src/internationalisation/compatibility/mod.rs`

Assembly only. Registered direct children: versions.rs.
Acceptance: compile visibility and reexport checks; no duplicated types or algorithms; no reverse domain dependencies.

### FC-239 — `src/internationalisation/compatibility/versions.rs`

```rust
pub fn locale_compatibility(from: &LocaleEditionId, to: &LocaleEditionId, snapshot: &LocaleSnapshot) -> Result<CompatibilityEvidence, LocaleError>;
```
Explicit differences; no silent fallback.
Acceptance: positive and negative vectors, deterministic snapshot selection where relevant, no implicit defaults.

### FC-240 — `src/internationalisation/currency/mod.rs`

Assembly only. Registered direct children: presentation.rs.
Acceptance: compile visibility and reexport checks; no duplicated types or algorithms; no reverse domain dependencies.

### FC-241 — `src/internationalisation/currency/presentation.rs`

```rust
pub fn format_currency(amount: &CurrencyAmount, policy: &PresentationPolicy, locale: &LocaleEdition, budget: &mut WorkBudget) -> Result<String, LocaleError>;
```
Display only; never change authoritative amount.
Acceptance: positive and negative vectors, deterministic snapshot selection where relevant, no implicit defaults.

### FC-242 — `src/internationalisation/dates/mod.rs`

Assembly only. Registered direct children: presentation.rs.
Acceptance: compile visibility and reexport checks; no duplicated types or algorithms; no reverse domain dependencies.

### FC-243 — `src/internationalisation/dates/presentation.rs`

```rust
pub fn format_date(date: &CivilDate, locale: &LocaleEdition, budget: &mut WorkBudget) -> Result<String, LocaleError>;
```
Calendar validates date; locale controls rendering.
Acceptance: positive and negative vectors, deterministic snapshot selection where relevant, no implicit defaults.

### FC-244 — `src/internationalisation/locale/identity.rs`

```rust
pub fn resolve_locale(id: &LocaleEditionId, snapshot: &LocaleSnapshot) -> Result<LocaleEdition, LocaleError>;
```
Versioned locale; explicit fallback.
Acceptance: positive and negative vectors, deterministic snapshot selection where relevant, no implicit defaults.

### FC-245 — `src/internationalisation/locale/mod.rs`

Assembly only. Registered direct children: identity.rs.
Acceptance: compile visibility and reexport checks; no duplicated types or algorithms; no reverse domain dependencies.

### FC-246 — `src/internationalisation/mod.rs`

Assembly only. Registered direct children: compatibility, currency, dates, locale, numbers, text.
Acceptance: compile visibility and reexport checks; no duplicated types or algorithms; no reverse domain dependencies.

### FC-247 — `src/internationalisation/numbers/formatting.rs`

```rust
pub fn format_decimal(value: &Decimal, policy: &PresentationPolicy, locale: &LocaleEdition, budget: &mut WorkBudget) -> Result<String, LocaleError>;
```
No binary float; explicit rounding and grouping.
Acceptance: positive and negative vectors, deterministic snapshot selection where relevant, no implicit defaults.

### FC-248 — `src/internationalisation/numbers/mod.rs`

Assembly only. Registered direct children: formatting.rs, parsing.rs.
Acceptance: compile visibility and reexport checks; no duplicated types or algorithms; no reverse domain dependencies.

### FC-249 — `src/internationalisation/numbers/parsing.rs`

```rust
pub fn parse_decimal_local(text: &str, locale: &LocaleEdition, budget: &mut WorkBudget) -> Result<Decimal, LocaleError>;
```
Reject ambiguous separators and malformed grouping.
Acceptance: positive and negative vectors, deterministic snapshot selection where relevant, no implicit defaults.

### FC-250 — `src/internationalisation/text/direction.rs`

```rust
pub fn text_direction(locale: &LocaleEdition) -> TextDirection;
```
Presentation only; preserve original identity and canonical bytes.
Acceptance: positive and negative vectors, deterministic snapshot selection where relevant, no implicit defaults.

### FC-251 — `src/internationalisation/text/messages.rs`

```rust
pub fn render_message(template: &MessageTemplate, args: &MessageArguments, locale: &LocaleEdition, budget: &mut WorkBudget) -> Result<String, LocaleError>;
```
Validate placeholders; no executable template expressions.
Acceptance: positive and negative vectors, deterministic snapshot selection where relevant, no implicit defaults.

### FC-252 — `src/internationalisation/text/mod.rs`

Assembly only. Registered direct children: direction.rs, messages.rs.
Acceptance: compile visibility and reexport checks; no duplicated types or algorithms; no reverse domain dependencies.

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

## Admission
29 function proposals and 31 assembly contracts. All require actual type/provider binding and compile verification; no new edges or status promotion. Classification owns taxonomy, Standards owns reference/adoption evidence, Internationalisation owns display, Commodities owns grade/basis references; Accounting, Compliance, Market Data, Units and Ledger Core retain their authority.

## Batch 183 — Classification, standards, locale and commodities enrichment

See `common/rust/crates/common/assurance/CLASSIFICATION-STANDARDS-LOCALE-COMMODITIES-IMPLEMENTATION-WORK-PACKAGES.md` for FC-208–267, 60 contracts (31 assembly, 29 functional). Cumulative 267/487 enriched. No fresh source or Rust execution; all admissions pending.


## B411 — FC-209 amendment candidate

`pub fn validate_code(code: &str, scheme: &SchemeEdition, at: &ReferenceCutoff, snapshot: &SchemeSnapshot, budget: &mut WorkBudget) -> Result<ConceptId, ClassificationError>;`

FC-221 resolves issuer-qualified scheme edition; FC-215 provides retirement evidence at cutoff. Both representative provider signatures lack explicit budget; qualify nested work before admission. Validate snapshot/edition compatibility and temporal applicability before returning identity. Preserve leading zeros, reject ambiguous aliases, unknown codes and incompatible editions. Retired code may remain historically identifiable without being eligible for current use; no automatic replacement equivalence. Acceptance: 001 distinct from 1 unless explicit qualified alias; future publication excluded by knowledge cutoff; retired code valid only in applicable historical context; exhaustion typed. FC-208 selectively exports admitted signature.


## B412 — FC-215 and FC-221 proposed replacements (pending AM402-07)
```rust
pub fn retirement(id: &ConceptId, cutoff: &ReferenceCutoff, snapshot: &SchemeSnapshot, budget: &mut WorkBudget) -> Result<RetirementEvidence, ClassificationError>;
pub fn resolve_scheme(id: &SchemeEditionId, snapshot: &SchemeSnapshot, budget: &mut WorkBudget) -> Result<SchemeEdition, ClassificationError>;
```
FC-209 forwards one budget to FC-221 and FC-215; FC-215 also has an existing FC-221 provider route. Do not resolve twice unnecessarily: reuse validated edition evidence only when snapshot identity matches. FC-221 resolves identity, not current eligibility. FC-215 preserves split/merge successors without implying equivalence. FC-208, FC-214 and FC-222 remain assembly only. Charge candidate traversal, identity comparison and evidence construction; return typed exhaustion, not unknown code or empty successors. No fresh budget in nested calls.
