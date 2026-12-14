# Batch 183 — Classification, standards, locale and commodities implementation work packages

Design only. Inherited pinned repository evidence from Batch 128 and earlier assessments; no fresh source or Rust execution. No new paths or dependency admission.

## FC-208 — `src/classification/codes/mod.rs`

- **Responsibility:** Declare and curate classification/codes module
- **Inputs:** Qualified child declarations: src/classification/codes/validation.rs
- **Outputs:** Reviewed module namespace
- **Invariant:** No independent algorithms or blanket exports
- **Failure:** Missing or duplicate child declaration
- **Semantic prerequisite:** src/classification/codes/validation.rs
- **Acceptance:** Compile checks resolve each child once and reject private imports

**Inherited interface:**

Assembly only. Registered direct children: validation.rs.
Acceptance: compile visibility and reexport checks; no duplicated types or algorithms; no reverse domain dependencies.

**Implementation change:** Declare qualified direct children src/classification/codes/validation.rs. Compile intended exports and reject private imports; no duplicated algorithms or types.

**Dependency routing:**

| FC-208 | `src/classification/codes/mod.rs` | 4 | 8 | FC-209 |  | Compile checks resolve each child once and reject private imports |

**Completion evidence:** source and consumer inventory, compiled Rust interfaces, positive and negative regression results, edition and fixture digests, reviewer admission. Pending.

## FC-209 — `src/classification/codes/validation.rs`

- **Responsibility:** Validate code against scheme edition
- **Inputs:** Scheme ID, edition, code, effective date
- **Outputs:** Validated concept reference
- **Invariant:** Codes are opaque strings
- **Failure:** Unknown or retired code at date
- **Semantic prerequisite:** schemes/identity.rs; history/retirement.rs
- **Acceptance:** Leading zeros preserved

**Inherited interface:**

```rust
pub fn validate_code(code: &str, scheme: &SchemeEdition, budget: &mut WorkBudget) -> Result<ConceptId, ClassificationError>;
```
Preserve leading zeros; reject unknown codes and ambiguous aliases.
Acceptance: positive and negative vectors, deterministic snapshot selection where relevant, no implicit defaults.

**Implementation change:** Preserve leading zeros; reject unknown codes and ambiguous aliases. Bind supplied immutable edition and cutoff where applicable; reject ambiguous or missing evidence. Add regression for the canonical counterexample and verify no partial result on failure.

**Dependency routing:**

| FC-209 | `src/classification/codes/validation.rs` | 3 | 7 | FC-215, FC-221 |  | Leading zeros preserved |

**Completion evidence:** source and consumer inventory, compiled Rust interfaces, positive and negative regression results, edition and fixture digests, reviewer admission. Pending.

## FC-210 — `src/classification/concepts/hierarchy.rs`

- **Responsibility:** Validate typed concept hierarchy
- **Inputs:** Concept IDs, typed edges, edition
- **Outputs:** Validated graph
- **Invariant:** Reject cycles in hierarchical edges; allow multiple parents
- **Failure:** Dangling edge or cycle
- **Semantic prerequisite:** schemes/identity.rs
- **Acceptance:** Diamond hierarchy valid; self-parent rejected

**Inherited interface:**

```rust
pub fn ancestors(id: &ConceptId, graph: &HierarchySnapshot, budget: &mut WorkBudget) -> Result<Vec<ConceptId>, ClassificationError>;
```
Multi-parent DAG; reject cycles; deduplicate ancestors.
Acceptance: positive and negative vectors, deterministic snapshot selection where relevant, no implicit defaults.

**Implementation change:** Multi-parent DAG; reject cycles; deduplicate ancestors. Bind supplied immutable edition and cutoff where applicable; reject ambiguous or missing evidence. Add regression for the canonical counterexample and verify no partial result on failure.

**Dependency routing:**

| FC-210 | `src/classification/concepts/hierarchy.rs` | 2 | 6 | FC-221 |  | Diamond hierarchy valid; self-parent rejected |

**Completion evidence:** source and consumer inventory, compiled Rust interfaces, positive and negative regression results, edition and fixture digests, reviewer admission. Pending.

## FC-211 — `src/classification/concepts/mod.rs`

- **Responsibility:** Declare and curate classification/concepts module
- **Inputs:** Qualified child declarations: src/classification/concepts/hierarchy.rs
- **Outputs:** Reviewed module namespace
- **Invariant:** No independent algorithms or blanket exports
- **Failure:** Missing or duplicate child declaration
- **Semantic prerequisite:** src/classification/concepts/hierarchy.rs
- **Acceptance:** Compile checks resolve each child once and reject private imports

**Inherited interface:**

Assembly only. Registered direct children: hierarchy.rs.
Acceptance: compile visibility and reexport checks; no duplicated types or algorithms; no reverse domain dependencies.

**Implementation change:** Declare qualified direct children src/classification/concepts/hierarchy.rs. Compile intended exports and reject private imports; no duplicated algorithms or types.

**Dependency routing:**

| FC-211 | `src/classification/concepts/mod.rs` | 3 | 7 | FC-210 |  | Compile checks resolve each child once and reject private imports |

**Completion evidence:** source and consumer inventory, compiled Rust interfaces, positive and negative regression results, edition and fixture digests, reviewer admission. Pending.

## FC-212 — `src/classification/extensions/mod.rs`

- **Responsibility:** Declare and curate classification/extensions module
- **Inputs:** Qualified child declarations: src/classification/extensions/namespaces.rs
- **Outputs:** Reviewed module namespace
- **Invariant:** No independent algorithms or blanket exports
- **Failure:** Missing or duplicate child declaration
- **Semantic prerequisite:** src/classification/extensions/namespaces.rs
- **Acceptance:** Compile checks resolve each child once and reject private imports

**Inherited interface:**

Assembly only. Registered direct children: namespaces.rs.
Acceptance: compile visibility and reexport checks; no duplicated types or algorithms; no reverse domain dependencies.

**Implementation change:** Declare qualified direct children src/classification/extensions/namespaces.rs. Compile intended exports and reject private imports; no duplicated algorithms or types.

**Dependency routing:**

| FC-212 | `src/classification/extensions/mod.rs` | 3 | 7 | FC-213 |  | Compile checks resolve each child once and reject private imports |

**Completion evidence:** source and consumer inventory, compiled Rust interfaces, positive and negative regression results, edition and fixture digests, reviewer admission. Pending.

## FC-213 — `src/classification/extensions/namespaces.rs`

- **Responsibility:** Qualify local extensions
- **Inputs:** Owner namespace, scheme edition, extension code
- **Outputs:** Namespaced extension reference
- **Invariant:** No collision with standard codes
- **Failure:** Unqualified or conflicting namespace
- **Semantic prerequisite:** schemes/identity.rs
- **Acceptance:** Two owners may reuse local code without collision

**Inherited interface:**

```rust
pub fn validate_namespace(ns: &NamespaceClaim, snapshot: &SchemeSnapshot) -> Result<(), ClassificationError>;
```
Reject namespace collisions; authority authentication external.
Acceptance: positive and negative vectors, deterministic snapshot selection where relevant, no implicit defaults.

**Implementation change:** Reject namespace collisions; authority authentication external. Bind supplied immutable edition and cutoff where applicable; reject ambiguous or missing evidence. Add regression for the canonical counterexample and verify no partial result on failure.

**Dependency routing:**

| FC-213 | `src/classification/extensions/namespaces.rs` | 2 | 6 | FC-221 |  | Two owners may reuse local code without collision |

**Completion evidence:** source and consumer inventory, compiled Rust interfaces, positive and negative regression results, edition and fixture digests, reviewer admission. Pending.

## FC-214 — `src/classification/history/mod.rs`

- **Responsibility:** Declare and curate classification/history module
- **Inputs:** Qualified child declarations: src/classification/history/retirement.rs
- **Outputs:** Reviewed module namespace
- **Invariant:** No independent algorithms or blanket exports
- **Failure:** Missing or duplicate child declaration
- **Semantic prerequisite:** src/classification/history/retirement.rs
- **Acceptance:** Compile checks resolve each child once and reject private imports

**Inherited interface:**

Assembly only. Registered direct children: retirement.rs.
Acceptance: compile visibility and reexport checks; no duplicated types or algorithms; no reverse domain dependencies.

**Implementation change:** Declare qualified direct children src/classification/history/retirement.rs. Compile intended exports and reject private imports; no duplicated algorithms or types.

**Dependency routing:**

| FC-214 | `src/classification/history/mod.rs` | 3 | 7 | FC-215 |  | Compile checks resolve each child once and reject private imports |

**Completion evidence:** source and consumer inventory, compiled Rust interfaces, positive and negative regression results, edition and fixture digests, reviewer admission. Pending.

## FC-215 — `src/classification/history/retirement.rs`

- **Responsibility:** Represent concept retirement and succession
- **Inputs:** Concept ID, effective date, successor references
- **Outputs:** Versioned lifecycle evidence
- **Invariant:** Never rewrite historical classifications
- **Failure:** Invalid dates or unknown successor
- **Semantic prerequisite:** schemes/identity.rs
- **Acceptance:** Split successor requires explicit mapping

**Inherited interface:**

```rust
pub fn retirement(id: &ConceptId, cutoff: &ReferenceCutoff, snapshot: &SchemeSnapshot) -> Result<RetirementEvidence, ClassificationError>;
```
Preserve many-to-many replacements; no automatic equivalence.
Acceptance: positive and negative vectors, deterministic snapshot selection where relevant, no implicit defaults.

**Implementation change:** Preserve many-to-many replacements; no automatic equivalence. Bind supplied immutable edition and cutoff where applicable; reject ambiguous or missing evidence. Add regression for the canonical counterexample and verify no partial result on failure.

**Dependency routing:**

| FC-215 | `src/classification/history/retirement.rs` | 2 | 6 | FC-221 |  | Split successor requires explicit mapping |

**Completion evidence:** source and consumer inventory, compiled Rust interfaces, positive and negative regression results, edition and fixture digests, reviewer admission. Pending.

## FC-216 — `src/classification/labels/localisation.rs`

- **Responsibility:** Resolve concept display labels
- **Inputs:** Concept reference, locale, label edition, fallback policy
- **Outputs:** Label with actual locale
- **Invariant:** Labels never identify concepts
- **Failure:** Missing label without allowed fallback
- **Semantic prerequisite:** schemes/identity.rs; internationalisation/locale/identity.rs
- **Acceptance:** Two concepts may share label

**Inherited interface:**

```rust
pub fn label(id: &ConceptId, locale: &LocaleId, snapshot: &SchemeSnapshot) -> Result<LabelEvidence, ClassificationError>;
```
Return selected language and fallback evidence.
Acceptance: positive and negative vectors, deterministic snapshot selection where relevant, no implicit defaults.

**Implementation change:** Return selected language and fallback evidence. Bind supplied immutable edition and cutoff where applicable; reject ambiguous or missing evidence. Add regression for the canonical counterexample and verify no partial result on failure.

**Dependency routing:**

| FC-216 | `src/classification/labels/localisation.rs` | 2 | 6 | FC-221, FC-244 |  | Two concepts may share label |

**Completion evidence:** source and consumer inventory, compiled Rust interfaces, positive and negative regression results, edition and fixture digests, reviewer admission. Pending.

## FC-217 — `src/classification/labels/mod.rs`

- **Responsibility:** Declare and curate classification/labels module
- **Inputs:** Qualified child declarations: src/classification/labels/localisation.rs
- **Outputs:** Reviewed module namespace
- **Invariant:** No independent algorithms or blanket exports
- **Failure:** Missing or duplicate child declaration
- **Semantic prerequisite:** src/classification/labels/localisation.rs
- **Acceptance:** Compile checks resolve each child once and reject private imports

**Inherited interface:**

Assembly only. Registered direct children: localisation.rs.
Acceptance: compile visibility and reexport checks; no duplicated types or algorithms; no reverse domain dependencies.

**Implementation change:** Declare qualified direct children src/classification/labels/localisation.rs. Compile intended exports and reject private imports; no duplicated algorithms or types.

**Dependency routing:**

| FC-217 | `src/classification/labels/mod.rs` | 3 | 7 | FC-216 |  | Compile checks resolve each child once and reject private imports |

**Completion evidence:** source and consumer inventory, compiled Rust interfaces, positive and negative regression results, edition and fixture digests, reviewer admission. Pending.

## FC-218 — `src/classification/mappings/crosswalk.rs`

- **Responsibility:** Represent cross-scheme mapping
- **Inputs:** Source and target edition references, relation type, evidence
- **Outputs:** Typed mapping candidates
- **Invariant:** No assumption of bijection or equivalence
- **Failure:** Unknown endpoint or ambiguous required exact mapping
- **Semantic prerequisite:** schemes/identity.rs
- **Acceptance:** One-to-many mapping cannot silently choose first

**Inherited interface:**

```rust
pub fn crosswalk(source: &ConceptId, target: &SchemeEditionId, snapshot: &CrosswalkSnapshot, budget: &mut WorkBudget) -> Result<Vec<MappingClaim>, ClassificationError>;
```
Directional typed mappings; no inferred transitive equivalence.
Acceptance: positive and negative vectors, deterministic snapshot selection where relevant, no implicit defaults.

**Implementation change:** Directional typed mappings; no inferred transitive equivalence. Bind supplied immutable edition and cutoff where applicable; reject ambiguous or missing evidence. Add regression for the canonical counterexample and verify no partial result on failure.

**Dependency routing:**

| FC-218 | `src/classification/mappings/crosswalk.rs` | 2 | 6 | FC-221 |  | One-to-many mapping cannot silently choose first |

**Completion evidence:** source and consumer inventory, compiled Rust interfaces, positive and negative regression results, edition and fixture digests, reviewer admission. Pending.

## FC-219 — `src/classification/mappings/mod.rs`

- **Responsibility:** Declare and curate classification/mappings module
- **Inputs:** Qualified child declarations: src/classification/mappings/crosswalk.rs
- **Outputs:** Reviewed module namespace
- **Invariant:** No independent algorithms or blanket exports
- **Failure:** Missing or duplicate child declaration
- **Semantic prerequisite:** src/classification/mappings/crosswalk.rs
- **Acceptance:** Compile checks resolve each child once and reject private imports

**Inherited interface:**

Assembly only. Registered direct children: crosswalk.rs.
Acceptance: compile visibility and reexport checks; no duplicated types or algorithms; no reverse domain dependencies.

**Implementation change:** Declare qualified direct children src/classification/mappings/crosswalk.rs. Compile intended exports and reject private imports; no duplicated algorithms or types.

**Dependency routing:**

| FC-219 | `src/classification/mappings/mod.rs` | 3 | 7 | FC-218 |  | Compile checks resolve each child once and reject private imports |

**Completion evidence:** source and consumer inventory, compiled Rust interfaces, positive and negative regression results, edition and fixture digests, reviewer admission. Pending.

## FC-220 — `src/classification/mod.rs`

- **Responsibility:** Declare and curate classification module
- **Inputs:** Qualified child declarations: src/classification/codes/mod.rs, src/classification/concepts/mod.rs, src/classification/extensions/mod.rs, src/classification/history/mod.rs, src/classification/labels/mod.rs, src/classification/mappings/mod.rs, src/classification/schemes/mod.rs
- **Outputs:** Reviewed module namespace
- **Invariant:** No independent algorithms or blanket exports
- **Failure:** Missing or duplicate child declaration
- **Semantic prerequisite:** src/classification/codes/mod.rs; src/classification/concepts/mod.rs; src/classification/extensions/mod.rs; src/classification/history/mod.rs; src/classification/labels/mod.rs; src/classification/mappings/mod.rs; src/classification/schemes/mod.rs
- **Acceptance:** Compile checks resolve each child once and reject private imports

**Inherited interface:**

Assembly only. Registered direct children: codes, concepts, extensions, history, labels, mappings, schemes.
Acceptance: compile visibility and reexport checks; no duplicated types or algorithms; no reverse domain dependencies.

**Implementation change:** Declare qualified direct children src/classification/codes/mod.rs, src/classification/concepts/mod.rs, src/classification/extensions/mod.rs, src/classification/history/mod.rs, src/classification/labels/mod.rs, src/classification/mappings/mod.rs, src/classification/schemes/mod.rs. Compile intended exports and reject private imports; no duplicated algorithms or types.

**Dependency routing:**

| FC-220 | `src/classification/mod.rs` | 5 | 9 | FC-208, FC-211, FC-212, FC-214, FC-217, FC-219, FC-222 |  | Compile checks resolve each child once and reject private imports |

**Completion evidence:** source and consumer inventory, compiled Rust interfaces, positive and negative regression results, edition and fixture digests, reviewer admission. Pending.

## FC-221 — `src/classification/schemes/identity.rs`

- **Responsibility:** Identify scheme and immutable edition
- **Inputs:** Issuer namespace, scheme ID, edition, validity
- **Outputs:** Scheme reference
- **Invariant:** Edition is part of meaning
- **Failure:** Conflicting edition identity
- **Semantic prerequisite:** Common identifiers and versions
- **Acceptance:** Same code in two editions may differ

**Inherited interface:**

```rust
pub fn resolve_scheme(id: &SchemeEditionId, snapshot: &SchemeSnapshot) -> Result<SchemeEdition, ClassificationError>;
```
Edition and issuer qualified; reject ambiguity.
Acceptance: positive and negative vectors, deterministic snapshot selection where relevant, no implicit defaults.

**Implementation change:** Edition and issuer qualified; reject ambiguity. Bind supplied immutable edition and cutoff where applicable; reject ambiguous or missing evidence. Add regression for the canonical counterexample and verify no partial result on failure.

**Dependency routing:**

| FC-221 | `src/classification/schemes/identity.rs` | 1 | 5 |  | FC-135, FC-140 | Same code in two editions may differ |

**Completion evidence:** source and consumer inventory, compiled Rust interfaces, positive and negative regression results, edition and fixture digests, reviewer admission. Pending.

## FC-222 — `src/classification/schemes/mod.rs`

- **Responsibility:** Declare and curate classification/schemes module
- **Inputs:** Qualified child declarations: src/classification/schemes/identity.rs
- **Outputs:** Reviewed module namespace
- **Invariant:** No independent algorithms or blanket exports
- **Failure:** Missing or duplicate child declaration
- **Semantic prerequisite:** src/classification/schemes/identity.rs
- **Acceptance:** Compile checks resolve each child once and reject private imports

**Inherited interface:**

Assembly only. Registered direct children: identity.rs.
Acceptance: compile visibility and reexport checks; no duplicated types or algorithms; no reverse domain dependencies.

**Implementation change:** Declare qualified direct children src/classification/schemes/identity.rs. Compile intended exports and reject private imports; no duplicated algorithms or types.

**Dependency routing:**

| FC-222 | `src/classification/schemes/mod.rs` | 2 | 6 | FC-221 |  | Compile checks resolve each child once and reject private imports |

**Completion evidence:** source and consumer inventory, compiled Rust interfaces, positive and negative regression results, edition and fixture digests, reviewer admission. Pending.

## FC-223 — `src/standards/adoption/jurisdiction.rs`

- **Responsibility:** Represent jurisdictional adoption evidence
- **Inputs:** Standard edition, authority reference, effective dates, scope
- **Outputs:** Adoption record
- **Invariant:** Publication is not adoption
- **Failure:** Missing authority or ambiguous scope
- **Semantic prerequisite:** editions/validity.rs; jurisdiction/identity/authority.rs
- **Acceptance:** Different jurisdictions adopt on different dates

**Inherited interface:**

```rust
pub fn adoption(context: &ApplicabilityContext, cutoff: &ReferenceCutoff, snapshot: &StandardsSnapshot, budget: &mut WorkBudget) -> Result<Vec<AdoptionClaim>, StandardsError>;
```
Preserve competing claims; no legal compliance verdict.
Acceptance: positive and negative vectors, deterministic snapshot selection where relevant, no implicit defaults.

**Implementation change:** Preserve competing claims; no legal compliance verdict. Bind supplied immutable edition and cutoff where applicable; reject ambiguous or missing evidence. Add regression for the canonical counterexample and verify no partial result on failure.

**Dependency routing:**

| FC-223 | `src/standards/adoption/jurisdiction.rs` | 3 | 9 | FC-199, FC-226 |  | Different jurisdictions adopt on different dates |

**Completion evidence:** source and consumer inventory, compiled Rust interfaces, positive and negative regression results, edition and fixture digests, reviewer admission. Pending.

## FC-224 — `src/standards/adoption/mod.rs`

- **Responsibility:** Declare and curate standards/adoption module
- **Inputs:** Qualified child declarations: src/standards/adoption/jurisdiction.rs
- **Outputs:** Reviewed module namespace
- **Invariant:** No independent algorithms or blanket exports
- **Failure:** Missing or duplicate child declaration
- **Semantic prerequisite:** src/standards/adoption/jurisdiction.rs
- **Acceptance:** Compile checks resolve each child once and reject private imports

**Inherited interface:**

Assembly only. Registered direct children: jurisdiction.rs.
Acceptance: compile visibility and reexport checks; no duplicated types or algorithms; no reverse domain dependencies.

**Implementation change:** Declare qualified direct children src/standards/adoption/jurisdiction.rs. Compile intended exports and reject private imports; no duplicated algorithms or types.

**Dependency routing:**

| FC-224 | `src/standards/adoption/mod.rs` | 4 | 10 | FC-223 |  | Compile checks resolve each child once and reject private imports |

**Completion evidence:** source and consumer inventory, compiled Rust interfaces, positive and negative regression results, edition and fixture digests, reviewer admission. Pending.

## FC-225 — `src/standards/editions/mod.rs`

- **Responsibility:** Declare and curate standards/editions module
- **Inputs:** Qualified child declarations: src/standards/editions/validity.rs
- **Outputs:** Reviewed module namespace
- **Invariant:** No independent algorithms or blanket exports
- **Failure:** Missing or duplicate child declaration
- **Semantic prerequisite:** src/standards/editions/validity.rs
- **Acceptance:** Compile checks resolve each child once and reject private imports

**Inherited interface:**

Assembly only. Registered direct children: validity.rs.
Acceptance: compile visibility and reexport checks; no duplicated types or algorithms; no reverse domain dependencies.

**Implementation change:** Declare qualified direct children src/standards/editions/validity.rs. Compile intended exports and reject private imports; no duplicated algorithms or types.

**Dependency routing:**

| FC-225 | `src/standards/editions/mod.rs` | 3 | 9 | FC-226 |  | Compile checks resolve each child once and reject private imports |

**Completion evidence:** source and consumer inventory, compiled Rust interfaces, positive and negative regression results, edition and fixture digests, reviewer admission. Pending.

## FC-226 — `src/standards/editions/validity.rs`

- **Responsibility:** Resolve standard edition validity
- **Inputs:** Edition ID, publication and effective intervals
- **Outputs:** Edition evidence
- **Invariant:** Preserve historical editions
- **Failure:** Conflicting dates or unknown edition
- **Semantic prerequisite:** identity/issuers.rs; Common temporal
- **Acceptance:** Published future edition not yet effective

**Inherited interface:**

```rust
pub fn validity(edition: &StandardEdition, cutoff: &ReferenceCutoff) -> Result<ValidityEvidence, StandardsError>;
```
Separate publication, effective and recorded dates.
Acceptance: positive and negative vectors, deterministic snapshot selection where relevant, no implicit defaults.

**Implementation change:** Separate publication, effective and recorded dates. Bind supplied immutable edition and cutoff where applicable; reject ambiguous or missing evidence. Add regression for the canonical counterexample and verify no partial result on failure.

**Dependency routing:**

| FC-226 | `src/standards/editions/validity.rs` | 2 | 8 | FC-227 | FC-142 | Published future edition not yet effective |

**Completion evidence:** source and consumer inventory, compiled Rust interfaces, positive and negative regression results, edition and fixture digests, reviewer admission. Pending.

## FC-227 — `src/standards/identity/issuers.rs`

- **Responsibility:** Identify standards issuer
- **Inputs:** Namespace, issuer ID, provenance
- **Outputs:** Stable issuer reference
- **Invariant:** Names are not identities
- **Failure:** Conflicting ID
- **Semantic prerequisite:** Common identifiers
- **Acceptance:** Renamed issuer retains ID

**Inherited interface:**

```rust
pub fn resolve_issuer(id: &IssuerId, snapshot: &StandardsSnapshot) -> Result<IssuerReference, StandardsError>;
```
Issuer reference is not authenticated identity.
Acceptance: positive and negative vectors, deterministic snapshot selection where relevant, no implicit defaults.

**Implementation change:** Issuer reference is not authenticated identity. Bind supplied immutable edition and cutoff where applicable; reject ambiguous or missing evidence. Add regression for the canonical counterexample and verify no partial result on failure.

**Dependency routing:**

| FC-227 | `src/standards/identity/issuers.rs` | 1 | 5 |  | FC-135 | Renamed issuer retains ID |

**Completion evidence:** source and consumer inventory, compiled Rust interfaces, positive and negative regression results, edition and fixture digests, reviewer admission. Pending.

## FC-228 — `src/standards/identity/mod.rs`

- **Responsibility:** Declare and curate standards/identity module
- **Inputs:** Qualified child declarations: src/standards/identity/issuers.rs
- **Outputs:** Reviewed module namespace
- **Invariant:** No independent algorithms or blanket exports
- **Failure:** Missing or duplicate child declaration
- **Semantic prerequisite:** src/standards/identity/issuers.rs
- **Acceptance:** Compile checks resolve each child once and reject private imports

**Inherited interface:**

Assembly only. Registered direct children: issuers.rs.
Acceptance: compile visibility and reexport checks; no duplicated types or algorithms; no reverse domain dependencies.

**Implementation change:** Declare qualified direct children src/standards/identity/issuers.rs. Compile intended exports and reject private imports; no duplicated algorithms or types.

**Dependency routing:**

| FC-228 | `src/standards/identity/mod.rs` | 2 | 6 | FC-227 |  | Compile checks resolve each child once and reject private imports |

**Completion evidence:** source and consumer inventory, compiled Rust interfaces, positive and negative regression results, edition and fixture digests, reviewer admission. Pending.

## FC-229 — `src/standards/mod.rs`

- **Responsibility:** Declare and curate standards module
- **Inputs:** Qualified child declarations: src/standards/adoption/mod.rs, src/standards/editions/mod.rs, src/standards/identity/mod.rs, src/standards/policy/mod.rs, src/standards/provisions/mod.rs, src/standards/registry/mod.rs, src/standards/relationships/mod.rs
- **Outputs:** Reviewed module namespace
- **Invariant:** No independent algorithms or blanket exports
- **Failure:** Missing or duplicate child declaration
- **Semantic prerequisite:** src/standards/adoption/mod.rs; src/standards/editions/mod.rs; src/standards/identity/mod.rs; src/standards/policy/mod.rs; src/standards/provisions/mod.rs; src/standards/registry/mod.rs; src/standards/relationships/mod.rs
- **Acceptance:** Compile checks resolve each child once and reject private imports

**Inherited interface:**

Assembly only. Registered direct children: adoption, editions, identity, policy, provisions, registry, relationships.
Acceptance: compile visibility and reexport checks; no duplicated types or algorithms; no reverse domain dependencies.

**Implementation change:** Declare qualified direct children src/standards/adoption/mod.rs, src/standards/editions/mod.rs, src/standards/identity/mod.rs, src/standards/policy/mod.rs, src/standards/provisions/mod.rs, src/standards/registry/mod.rs, src/standards/relationships/mod.rs. Compile intended exports and reject private imports; no duplicated algorithms or types.

**Dependency routing:**

| FC-229 | `src/standards/mod.rs` | 6 | 12 | FC-224, FC-225, FC-228, FC-231, FC-232, FC-234, FC-236 |  | Compile checks resolve each child once and reject private imports |

**Completion evidence:** source and consumer inventory, compiled Rust interfaces, positive and negative regression results, edition and fixture digests, reviewer admission. Pending.

## FC-230 — `src/standards/policy/evidence.rs`

- **Responsibility:** Bind policy references to provisions
- **Inputs:** Policy ID, provision refs, adoption evidence
- **Outputs:** Traceable policy evidence
- **Invariant:** No accounting policy execution or compliance verdict
- **Failure:** Missing or incompatible reference
- **Semantic prerequisite:** provisions/references.rs; adoption/jurisdiction.rs
- **Acceptance:** Reference alone cannot certify compliance

**Inherited interface:**

```rust
pub fn policy_evidence(requirement: &ProvisionRef, context: &ApplicabilityContext, snapshot: &StandardsSnapshot) -> Result<PolicyEvidence, StandardsError>;
```
Bind requirement revision and scope; no default pass.
Acceptance: positive and negative vectors, deterministic snapshot selection where relevant, no implicit defaults.

**Implementation change:** Bind requirement revision and scope; no default pass. Bind supplied immutable edition and cutoff where applicable; reject ambiguous or missing evidence. Add regression for the canonical counterexample and verify no partial result on failure.

**Dependency routing:**

| FC-230 | `src/standards/policy/evidence.rs` | 4 | 10 | FC-223, FC-233 |  | Reference alone cannot certify compliance |

**Completion evidence:** source and consumer inventory, compiled Rust interfaces, positive and negative regression results, edition and fixture digests, reviewer admission. Pending.

## FC-231 — `src/standards/policy/mod.rs`

- **Responsibility:** Declare and curate standards/policy module
- **Inputs:** Qualified child declarations: src/standards/policy/evidence.rs
- **Outputs:** Reviewed module namespace
- **Invariant:** No independent algorithms or blanket exports
- **Failure:** Missing or duplicate child declaration
- **Semantic prerequisite:** src/standards/policy/evidence.rs
- **Acceptance:** Compile checks resolve each child once and reject private imports

**Inherited interface:**

Assembly only. Registered direct children: evidence.rs.
Acceptance: compile visibility and reexport checks; no duplicated types or algorithms; no reverse domain dependencies.

**Implementation change:** Declare qualified direct children src/standards/policy/evidence.rs. Compile intended exports and reject private imports; no duplicated algorithms or types.

**Dependency routing:**

| FC-231 | `src/standards/policy/mod.rs` | 5 | 11 | FC-230 |  | Compile checks resolve each child once and reject private imports |

**Completion evidence:** source and consumer inventory, compiled Rust interfaces, positive and negative regression results, edition and fixture digests, reviewer admission. Pending.

## FC-232 — `src/standards/provisions/mod.rs`

- **Responsibility:** Declare and curate standards/provisions module
- **Inputs:** Qualified child declarations: src/standards/provisions/references.rs
- **Outputs:** Reviewed module namespace
- **Invariant:** No independent algorithms or blanket exports
- **Failure:** Missing or duplicate child declaration
- **Semantic prerequisite:** src/standards/provisions/references.rs
- **Acceptance:** Compile checks resolve each child once and reject private imports

**Inherited interface:**

Assembly only. Registered direct children: references.rs.
Acceptance: compile visibility and reexport checks; no duplicated types or algorithms; no reverse domain dependencies.

**Implementation change:** Declare qualified direct children src/standards/provisions/references.rs. Compile intended exports and reject private imports; no duplicated algorithms or types.

**Dependency routing:**

| FC-232 | `src/standards/provisions/mod.rs` | 4 | 10 | FC-233 |  | Compile checks resolve each child once and reject private imports |

**Completion evidence:** source and consumer inventory, compiled Rust interfaces, positive and negative regression results, edition and fixture digests, reviewer admission. Pending.

## FC-233 — `src/standards/provisions/references.rs`

- **Responsibility:** Identify provision within edition
- **Inputs:** Edition ID, provision locator, revision
- **Outputs:** Qualified provision reference
- **Invariant:** No invented text or cross-edition equivalence
- **Failure:** Unknown locator
- **Semantic prerequisite:** editions/validity.rs
- **Acceptance:** Same paragraph number in two editions distinct

**Inherited interface:**

```rust
pub fn resolve_provision(reference: &ProvisionRef, snapshot: &StandardsSnapshot) -> Result<Provision, StandardsError>;
```
Edition-specific references; no silent latest substitution.
Acceptance: positive and negative vectors, deterministic snapshot selection where relevant, no implicit defaults.

**Implementation change:** Edition-specific references; no silent latest substitution. Bind supplied immutable edition and cutoff where applicable; reject ambiguous or missing evidence. Add regression for the canonical counterexample and verify no partial result on failure.

**Dependency routing:**

| FC-233 | `src/standards/provisions/references.rs` | 3 | 9 | FC-226 |  | Same paragraph number in two editions distinct |

**Completion evidence:** source and consumer inventory, compiled Rust interfaces, positive and negative regression results, edition and fixture digests, reviewer admission. Pending.

## FC-234 — `src/standards/registry/mod.rs`

- **Responsibility:** Declare and curate standards/registry module
- **Inputs:** Qualified child declarations: src/standards/registry/validation.rs
- **Outputs:** Reviewed module namespace
- **Invariant:** No independent algorithms or blanket exports
- **Failure:** Missing or duplicate child declaration
- **Semantic prerequisite:** src/standards/registry/validation.rs
- **Acceptance:** Compile checks resolve each child once and reject private imports

**Inherited interface:**

Assembly only. Registered direct children: validation.rs.
Acceptance: compile visibility and reexport checks; no duplicated types or algorithms; no reverse domain dependencies.

**Implementation change:** Declare qualified direct children src/standards/registry/validation.rs. Compile intended exports and reject private imports; no duplicated algorithms or types.

**Dependency routing:**

| FC-234 | `src/standards/registry/mod.rs` | 5 | 11 | FC-235 |  | Compile checks resolve each child once and reject private imports |

**Completion evidence:** source and consumer inventory, compiled Rust interfaces, positive and negative regression results, edition and fixture digests, reviewer admission. Pending.

## FC-235 — `src/standards/registry/validation.rs`

- **Responsibility:** Validate standards snapshot
- **Inputs:** Issuers, editions, provisions, adoption links
- **Outputs:** Immutable validated registry
- **Invariant:** Referential integrity and unique edition IDs
- **Failure:** Dangling or conflicting record
- **Semantic prerequisite:** identity/issuers.rs; provisions/references.rs
- **Acceptance:** Unknown issuer rejected

**Inherited interface:**

```rust
pub fn validate_registry(snapshot: &StandardsSnapshot, budget: &mut WorkBudget) -> Result<(), StandardsError>;
```
Check references, intervals and conflicts; no partial acceptance.
Acceptance: positive and negative vectors, deterministic snapshot selection where relevant, no implicit defaults.

**Implementation change:** Check references, intervals and conflicts; no partial acceptance. Bind supplied immutable edition and cutoff where applicable; reject ambiguous or missing evidence. Add regression for the canonical counterexample and verify no partial result on failure.

**Dependency routing:**

| FC-235 | `src/standards/registry/validation.rs` | 4 | 10 | FC-227, FC-233 |  | Unknown issuer rejected |

**Completion evidence:** source and consumer inventory, compiled Rust interfaces, positive and negative regression results, edition and fixture digests, reviewer admission. Pending.

## FC-236 — `src/standards/relationships/mod.rs`

- **Responsibility:** Declare and curate standards/relationships module
- **Inputs:** Qualified child declarations: src/standards/relationships/supersession.rs
- **Outputs:** Reviewed module namespace
- **Invariant:** No independent algorithms or blanket exports
- **Failure:** Missing or duplicate child declaration
- **Semantic prerequisite:** src/standards/relationships/supersession.rs
- **Acceptance:** Compile checks resolve each child once and reject private imports

**Inherited interface:**

Assembly only. Registered direct children: supersession.rs.
Acceptance: compile visibility and reexport checks; no duplicated types or algorithms; no reverse domain dependencies.

**Implementation change:** Declare qualified direct children src/standards/relationships/supersession.rs. Compile intended exports and reject private imports; no duplicated algorithms or types.

**Dependency routing:**

| FC-236 | `src/standards/relationships/mod.rs` | 4 | 10 | FC-237 |  | Compile checks resolve each child once and reject private imports |

**Completion evidence:** source and consumer inventory, compiled Rust interfaces, positive and negative regression results, edition and fixture digests, reviewer admission. Pending.

## FC-237 — `src/standards/relationships/supersession.rs`

- **Responsibility:** Represent edition replacement relationships
- **Inputs:** Prior and successor IDs, effective date, scope
- **Outputs:** Typed supersession evidence
- **Invariant:** Partial replacement not whole-edition repeal
- **Failure:** Cycle or missing scope
- **Semantic prerequisite:** editions/validity.rs
- **Acceptance:** Partial supersession retains unaffected provisions

**Inherited interface:**

```rust
pub fn supersession(reference: &ProvisionRef, snapshot: &StandardsSnapshot, budget: &mut WorkBudget) -> Result<Vec<SupersessionClaim>, StandardsError>;
```
Support partial replacement; reject cycles.
Acceptance: positive and negative vectors, deterministic snapshot selection where relevant, no implicit defaults.

**Implementation change:** Support partial replacement; reject cycles. Bind supplied immutable edition and cutoff where applicable; reject ambiguous or missing evidence. Add regression for the canonical counterexample and verify no partial result on failure.

**Dependency routing:**

| FC-237 | `src/standards/relationships/supersession.rs` | 3 | 9 | FC-226 |  | Partial supersession retains unaffected provisions |

**Completion evidence:** source and consumer inventory, compiled Rust interfaces, positive and negative regression results, edition and fixture digests, reviewer admission. Pending.

## FC-238 — `src/internationalisation/compatibility/mod.rs`

- **Responsibility:** Declare and curate internationalisation/compatibility module
- **Inputs:** Qualified child declarations: src/internationalisation/compatibility/versions.rs
- **Outputs:** Reviewed module namespace
- **Invariant:** No independent algorithms or blanket exports
- **Failure:** Missing or duplicate child declaration
- **Semantic prerequisite:** src/internationalisation/compatibility/versions.rs
- **Acceptance:** Compile checks resolve each child once and reject private imports

**Inherited interface:**

Assembly only. Registered direct children: versions.rs.
Acceptance: compile visibility and reexport checks; no duplicated types or algorithms; no reverse domain dependencies.

**Implementation change:** Declare qualified direct children src/internationalisation/compatibility/versions.rs. Compile intended exports and reject private imports; no duplicated algorithms or types.

**Dependency routing:**

| FC-238 | `src/internationalisation/compatibility/mod.rs` | 3 | 7 | FC-239 |  | Compile checks resolve each child once and reject private imports |

**Completion evidence:** source and consumer inventory, compiled Rust interfaces, positive and negative regression results, edition and fixture digests, reviewer admission. Pending.

## FC-239 — `src/internationalisation/compatibility/versions.rs`

- **Responsibility:** Resolve historical presentation rules
- **Inputs:** Locale ID, rule edition, historical format
- **Outputs:** Pinned formatter/parser configuration
- **Invariant:** No host defaults
- **Failure:** Unavailable edition
- **Semantic prerequisite:** locale/identity.rs
- **Acceptance:** Old grouping rules reproduce original presentation

**Inherited interface:**

```rust
pub fn locale_compatibility(from: &LocaleEditionId, to: &LocaleEditionId, snapshot: &LocaleSnapshot) -> Result<CompatibilityEvidence, LocaleError>;
```
Explicit differences; no silent fallback.
Acceptance: positive and negative vectors, deterministic snapshot selection where relevant, no implicit defaults.

**Implementation change:** Explicit differences; no silent fallback. Bind supplied immutable edition and cutoff where applicable; reject ambiguous or missing evidence. Add regression for the canonical counterexample and verify no partial result on failure.

**Dependency routing:**

| FC-239 | `src/internationalisation/compatibility/versions.rs` | 2 | 6 | FC-244 |  | Old grouping rules reproduce original presentation |

**Completion evidence:** source and consumer inventory, compiled Rust interfaces, positive and negative regression results, edition and fixture digests, reviewer admission. Pending.

## FC-240 — `src/internationalisation/currency/mod.rs`

- **Responsibility:** Declare and curate internationalisation/currency module
- **Inputs:** Qualified child declarations: src/internationalisation/currency/presentation.rs
- **Outputs:** Reviewed module namespace
- **Invariant:** No independent algorithms or blanket exports
- **Failure:** Missing or duplicate child declaration
- **Semantic prerequisite:** src/internationalisation/currency/presentation.rs
- **Acceptance:** Compile checks resolve each child once and reject private imports

**Inherited interface:**

Assembly only. Registered direct children: presentation.rs.
Acceptance: compile visibility and reexport checks; no duplicated types or algorithms; no reverse domain dependencies.

**Implementation change:** Declare qualified direct children src/internationalisation/currency/presentation.rs. Compile intended exports and reject private imports; no duplicated algorithms or types.

**Dependency routing:**

| FC-240 | `src/internationalisation/currency/mod.rs` | 4 | 10 | FC-241 |  | Compile checks resolve each child once and reject private imports |

**Completion evidence:** source and consumer inventory, compiled Rust interfaces, positive and negative regression results, edition and fixture digests, reviewer admission. Pending.

## FC-241 — `src/internationalisation/currency/presentation.rs`

- **Responsibility:** Render currency-tagged amounts
- **Inputs:** Money, currency reference, locale, explicit display policy
- **Outputs:** Text and display-loss metadata
- **Invariant:** Never mutate Money or infer identity from symbol
- **Failure:** Unknown identity or forbidden rounding
- **Semantic prerequisite:** currency registry; numbers/formatting.rs
- **Acceptance:** Ambiguous dollar symbol not identity

**Inherited interface:**

```rust
pub fn format_currency(amount: &CurrencyAmount, policy: &PresentationPolicy, locale: &LocaleEdition, budget: &mut WorkBudget) -> Result<String, LocaleError>;
```
Display only; never change authoritative amount.
Acceptance: positive and negative vectors, deterministic snapshot selection where relevant, no implicit defaults.

**Implementation change:** Display only; never change authoritative amount. Bind supplied immutable edition and cutoff where applicable; reject ambiguous or missing evidence. Add regression for the canonical counterexample and verify no partial result on failure.

**Dependency routing:**

| FC-241 | `src/internationalisation/currency/presentation.rs` | 3 | 9 | FC-247 | FC-166 | Ambiguous dollar symbol not identity |

**Completion evidence:** source and consumer inventory, compiled Rust interfaces, positive and negative regression results, edition and fixture digests, reviewer admission. Pending.

## FC-242 — `src/internationalisation/dates/mod.rs`

- **Responsibility:** Declare and curate internationalisation/dates module
- **Inputs:** Qualified child declarations: src/internationalisation/dates/presentation.rs
- **Outputs:** Reviewed module namespace
- **Invariant:** No independent algorithms or blanket exports
- **Failure:** Missing or duplicate child declaration
- **Semantic prerequisite:** src/internationalisation/dates/presentation.rs
- **Acceptance:** Compile checks resolve each child once and reject private imports

**Inherited interface:**

Assembly only. Registered direct children: presentation.rs.
Acceptance: compile visibility and reexport checks; no duplicated types or algorithms; no reverse domain dependencies.

**Implementation change:** Declare qualified direct children src/internationalisation/dates/presentation.rs. Compile intended exports and reject private imports; no duplicated algorithms or types.

**Dependency routing:**

| FC-242 | `src/internationalisation/dates/mod.rs` | 3 | 7 | FC-243 |  | Compile checks resolve each child once and reject private imports |

**Completion evidence:** source and consumer inventory, compiled Rust interfaces, positive and negative regression results, edition and fixture digests, reviewer admission. Pending.

## FC-243 — `src/internationalisation/dates/presentation.rs`

- **Responsibility:** Render validated dates
- **Inputs:** Date, calendar edition, locale, pattern
- **Outputs:** Display text
- **Invariant:** No change to instant or calendar semantics
- **Failure:** Unsupported pattern or calendar
- **Semantic prerequisite:** calendar civil validation; locale/identity.rs
- **Acceptance:** Same date displays differently without changing value

**Inherited interface:**

```rust
pub fn format_date(date: &CivilDate, locale: &LocaleEdition, budget: &mut WorkBudget) -> Result<String, LocaleError>;
```
Calendar validates date; locale controls rendering.
Acceptance: positive and negative vectors, deterministic snapshot selection where relevant, no implicit defaults.

**Implementation change:** Calendar validates date; locale controls rendering. Bind supplied immutable edition and cutoff where applicable; reject ambiguous or missing evidence. Add regression for the canonical counterexample and verify no partial result on failure.

**Dependency routing:**

| FC-243 | `src/internationalisation/dates/presentation.rs` | 2 | 6 | FC-244 | FC-183 | Same date displays differently without changing value |

**Completion evidence:** source and consumer inventory, compiled Rust interfaces, positive and negative regression results, edition and fixture digests, reviewer admission. Pending.

## FC-244 — `src/internationalisation/locale/identity.rs`

- **Responsibility:** Resolve versioned locale identity
- **Inputs:** Locale tag, edition, explicit fallback chain
- **Outputs:** Locale configuration
- **Invariant:** No implicit system locale
- **Failure:** Unknown tag or fallback cycle
- **Semantic prerequisite:** Common identifiers
- **Acceptance:** Missing locale fails absent explicit fallback

**Inherited interface:**

```rust
pub fn resolve_locale(id: &LocaleEditionId, snapshot: &LocaleSnapshot) -> Result<LocaleEdition, LocaleError>;
```
Versioned locale; explicit fallback.
Acceptance: positive and negative vectors, deterministic snapshot selection where relevant, no implicit defaults.

**Implementation change:** Versioned locale; explicit fallback. Bind supplied immutable edition and cutoff where applicable; reject ambiguous or missing evidence. Add regression for the canonical counterexample and verify no partial result on failure.

**Dependency routing:**

| FC-244 | `src/internationalisation/locale/identity.rs` | 1 | 5 |  | FC-135 | Missing locale fails absent explicit fallback |

**Completion evidence:** source and consumer inventory, compiled Rust interfaces, positive and negative regression results, edition and fixture digests, reviewer admission. Pending.

## FC-245 — `src/internationalisation/locale/mod.rs`

- **Responsibility:** Declare and curate internationalisation/locale module
- **Inputs:** Qualified child declarations: src/internationalisation/locale/identity.rs
- **Outputs:** Reviewed module namespace
- **Invariant:** No independent algorithms or blanket exports
- **Failure:** Missing or duplicate child declaration
- **Semantic prerequisite:** src/internationalisation/locale/identity.rs
- **Acceptance:** Compile checks resolve each child once and reject private imports

**Inherited interface:**

Assembly only. Registered direct children: identity.rs.
Acceptance: compile visibility and reexport checks; no duplicated types or algorithms; no reverse domain dependencies.

**Implementation change:** Declare qualified direct children src/internationalisation/locale/identity.rs. Compile intended exports and reject private imports; no duplicated algorithms or types.

**Dependency routing:**

| FC-245 | `src/internationalisation/locale/mod.rs` | 2 | 6 | FC-244 |  | Compile checks resolve each child once and reject private imports |

**Completion evidence:** source and consumer inventory, compiled Rust interfaces, positive and negative regression results, edition and fixture digests, reviewer admission. Pending.

## FC-246 — `src/internationalisation/mod.rs`

- **Responsibility:** Declare and curate internationalisation module
- **Inputs:** Qualified child declarations: src/internationalisation/compatibility/mod.rs, src/internationalisation/currency/mod.rs, src/internationalisation/dates/mod.rs, src/internationalisation/locale/mod.rs, src/internationalisation/numbers/mod.rs, src/internationalisation/text/mod.rs
- **Outputs:** Reviewed module namespace
- **Invariant:** No independent algorithms or blanket exports
- **Failure:** Missing or duplicate child declaration
- **Semantic prerequisite:** src/internationalisation/compatibility/mod.rs; src/internationalisation/currency/mod.rs; src/internationalisation/dates/mod.rs; src/internationalisation/locale/mod.rs; src/internationalisation/numbers/mod.rs; src/internationalisation/text/mod.rs
- **Acceptance:** Compile checks resolve each child once and reject private imports

**Inherited interface:**

Assembly only. Registered direct children: compatibility, currency, dates, locale, numbers, text.
Acceptance: compile visibility and reexport checks; no duplicated types or algorithms; no reverse domain dependencies.

**Implementation change:** Declare qualified direct children src/internationalisation/compatibility/mod.rs, src/internationalisation/currency/mod.rs, src/internationalisation/dates/mod.rs, src/internationalisation/locale/mod.rs, src/internationalisation/numbers/mod.rs, src/internationalisation/text/mod.rs. Compile intended exports and reject private imports; no duplicated algorithms or types.

**Dependency routing:**

| FC-246 | `src/internationalisation/mod.rs` | 5 | 11 | FC-238, FC-240, FC-242, FC-245, FC-248, FC-252 |  | Compile checks resolve each child once and reject private imports |

**Completion evidence:** source and consumer inventory, compiled Rust interfaces, positive and negative regression results, edition and fixture digests, reviewer admission. Pending.

## FC-247 — `src/internationalisation/numbers/formatting.rs`

- **Responsibility:** Format exact numeric values
- **Inputs:** Decimal, locale rules, display precision policy
- **Outputs:** Text and rounding evidence
- **Invariant:** Display rounding never changes stored value
- **Failure:** Unsupported pattern or forbidden loss
- **Semantic prerequisite:** Common numeric rounding; locale/identity.rs
- **Acceptance:** 0.0000001 retained despite shorter display

**Inherited interface:**

```rust
pub fn format_decimal(value: &Decimal, policy: &PresentationPolicy, locale: &LocaleEdition, budget: &mut WorkBudget) -> Result<String, LocaleError>;
```
No binary float; explicit rounding and grouping.
Acceptance: positive and negative vectors, deterministic snapshot selection where relevant, no implicit defaults.

**Implementation change:** No binary float; explicit rounding and grouping. Bind supplied immutable edition and cutoff where applicable; reject ambiguous or missing evidence. Add regression for the canonical counterexample and verify no partial result on failure.

**Dependency routing:**

| FC-247 | `src/internationalisation/numbers/formatting.rs` | 2 | 6 | FC-244 | FC-134 | 0.0000001 retained despite shorter display |

**Completion evidence:** source and consumer inventory, compiled Rust interfaces, positive and negative regression results, edition and fixture digests, reviewer admission. Pending.

## FC-248 — `src/internationalisation/numbers/mod.rs`

- **Responsibility:** Declare and curate internationalisation/numbers module
- **Inputs:** Qualified child declarations: src/internationalisation/numbers/formatting.rs, src/internationalisation/numbers/parsing.rs
- **Outputs:** Reviewed module namespace
- **Invariant:** No independent algorithms or blanket exports
- **Failure:** Missing or duplicate child declaration
- **Semantic prerequisite:** src/internationalisation/numbers/formatting.rs; src/internationalisation/numbers/parsing.rs
- **Acceptance:** Compile checks resolve each child once and reject private imports

**Inherited interface:**

Assembly only. Registered direct children: formatting.rs, parsing.rs.
Acceptance: compile visibility and reexport checks; no duplicated types or algorithms; no reverse domain dependencies.

**Implementation change:** Declare qualified direct children src/internationalisation/numbers/formatting.rs, src/internationalisation/numbers/parsing.rs. Compile intended exports and reject private imports; no duplicated algorithms or types.

**Dependency routing:**

| FC-248 | `src/internationalisation/numbers/mod.rs` | 3 | 7 | FC-247, FC-249 |  | Compile checks resolve each child once and reject private imports |

**Completion evidence:** source and consumer inventory, compiled Rust interfaces, positive and negative regression results, edition and fixture digests, reviewer admission. Pending.

## FC-249 — `src/internationalisation/numbers/parsing.rs`

- **Responsibility:** Parse locale-specific numeric text
- **Inputs:** Text, pinned locale rules, grouping policy
- **Outputs:** Exact decimal or typed failure
- **Invariant:** No guessing ambiguous separators
- **Failure:** Malformed grouping or ambiguous locale
- **Semantic prerequisite:** Common decimal parsing; locale/identity.rs
- **Acceptance:** 1,234 requires explicit locale

**Inherited interface:**

```rust
pub fn parse_decimal_local(text: &str, locale: &LocaleEdition, budget: &mut WorkBudget) -> Result<Decimal, LocaleError>;
```
Reject ambiguous separators and malformed grouping.
Acceptance: positive and negative vectors, deterministic snapshot selection where relevant, no implicit defaults.

**Implementation change:** Reject ambiguous separators and malformed grouping. Bind supplied immutable edition and cutoff where applicable; reject ambiguous or missing evidence. Add regression for the canonical counterexample and verify no partial result on failure.

**Dependency routing:**

| FC-249 | `src/internationalisation/numbers/parsing.rs` | 2 | 6 | FC-244 | FC-002 | 1,234 requires explicit locale |

**Completion evidence:** source and consumer inventory, compiled Rust interfaces, positive and negative regression results, edition and fixture digests, reviewer admission. Pending.

## FC-250 — `src/internationalisation/text/direction.rs`

- **Responsibility:** Provide safe bidirectional presentation
- **Inputs:** Text, direction policy, context
- **Outputs:** Display representation with isolation
- **Invariant:** Do not modify canonical identifier bytes
- **Failure:** Invalid control policy
- **Semantic prerequisite:** locale/identity.rs
- **Acceptance:** Mixed RTL and numeric identifier preserves logical order

**Inherited interface:**

```rust
pub fn text_direction(locale: &LocaleEdition) -> TextDirection;
```
Presentation only; preserve original identity and canonical bytes.
Acceptance: positive and negative vectors, deterministic snapshot selection where relevant, no implicit defaults.

**Implementation change:** Presentation only; preserve original identity and canonical bytes. Bind supplied immutable edition and cutoff where applicable; reject ambiguous or missing evidence. Add regression for the canonical counterexample and verify no partial result on failure.

**Dependency routing:**

| FC-250 | `src/internationalisation/text/direction.rs` | 2 | 6 | FC-244 |  | Mixed RTL and numeric identifier preserves logical order |

**Completion evidence:** source and consumer inventory, compiled Rust interfaces, positive and negative regression results, edition and fixture digests, reviewer admission. Pending.

## FC-251 — `src/internationalisation/text/messages.rs`

- **Responsibility:** Resolve typed message templates
- **Inputs:** Message ID, locale edition, typed arguments
- **Outputs:** Rendered message or missing-template error
- **Invariant:** No executable template code or sensitive default interpolation
- **Failure:** Missing argument or incompatible type
- **Semantic prerequisite:** locale/identity.rs; numbers/formatting.rs
- **Acceptance:** Missing amount argument fails rather than displaying zero

**Inherited interface:**

```rust
pub fn render_message(template: &MessageTemplate, args: &MessageArguments, locale: &LocaleEdition, budget: &mut WorkBudget) -> Result<String, LocaleError>;
```
Validate placeholders; no executable template expressions.
Acceptance: positive and negative vectors, deterministic snapshot selection where relevant, no implicit defaults.

**Implementation change:** Validate placeholders; no executable template expressions. Bind supplied immutable edition and cutoff where applicable; reject ambiguous or missing evidence. Add regression for the canonical counterexample and verify no partial result on failure.

**Dependency routing:**

| FC-251 | `src/internationalisation/text/messages.rs` | 3 | 7 | FC-244, FC-247 |  | Missing amount argument fails rather than displaying zero |

**Completion evidence:** source and consumer inventory, compiled Rust interfaces, positive and negative regression results, edition and fixture digests, reviewer admission. Pending.

## FC-252 — `src/internationalisation/text/mod.rs`

- **Responsibility:** Declare and curate internationalisation/text module
- **Inputs:** Qualified child declarations: src/internationalisation/text/direction.rs, src/internationalisation/text/messages.rs
- **Outputs:** Reviewed module namespace
- **Invariant:** No independent algorithms or blanket exports
- **Failure:** Missing or duplicate child declaration
- **Semantic prerequisite:** src/internationalisation/text/direction.rs; src/internationalisation/text/messages.rs
- **Acceptance:** Compile checks resolve each child once and reject private imports

**Inherited interface:**

Assembly only. Registered direct children: direction.rs, messages.rs.
Acceptance: compile visibility and reexport checks; no duplicated types or algorithms; no reverse domain dependencies.

**Implementation change:** Declare qualified direct children src/internationalisation/text/direction.rs, src/internationalisation/text/messages.rs. Compile intended exports and reject private imports; no duplicated algorithms or types.

**Dependency routing:**

| FC-252 | `src/internationalisation/text/mod.rs` | 4 | 8 | FC-250, FC-251 |  | Compile checks resolve each child once and reject private imports |

**Completion evidence:** source and consumer inventory, compiled Rust interfaces, positive and negative regression results, edition and fixture digests, reviewer admission. Pending.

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

## Admission
29 function proposals and 31 assembly contracts. All require actual type/provider binding and compile verification; no new edges or status promotion. Classification owns taxonomy, Standards owns reference/adoption evidence, Internationalisation owns display, Commodities owns grade/basis references; Accounting, Compliance, Market Data, Units and Ledger Core retain their authority.

**Implementation change:** Declare qualified direct children src/commodities/quantity/basis.rs. Compile intended exports and reject private imports; no duplicated algorithms or types.

**Dependency routing:**

| FC-267 | `src/commodities/quantity/mod.rs` | 2 | 14 | FC-266 |  | Compile checks resolve each child once and reject private imports |

**Completion evidence:** source and consumer inventory, compiled Rust interfaces, positive and negative regression results, edition and fixture digests, reviewer admission. Pending.
