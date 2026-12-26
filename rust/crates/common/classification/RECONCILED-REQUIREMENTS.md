> **Second half of the design, not a rival to it.** [CLASSIFICATION-DESIGN.md](RECONCILED-REQUIREMENTS.md) governs the scope, file paths and module layout. This file adds the reconciled requirements, interfaces and acceptance cases. Any "authoritative", "replacement" or "candidate" wording below describes an earlier proposal. Paths beginning `common/rust/crates/common/` were moved; see [where each file went](../docs/MOVED-FILES.md).

# CLASSIFICATION-DESIGN — consolidated candidate B288

Status: design candidate; not approved freeze or implemented. Root Common packaging and existing FC/G3 register control. Consumer-independent. Existing canonical signatures take precedence over illustrative additions. Repository confirmation: pinned commit 20489782b237c1f0b01303cb5a7a3be3f03eb7d7, blob b56c73111d55faf0e16dea4d5e64b85ee1e7723e; prior opening 16000 characters and current 16001–31000 inspected. Remaining original confirmation outstanding. No new edges or files admitted to Rust implementation.

## Feature coverage and gap disposition

Data-driven schemes for economic activities, industries, products, services, commodities, trade, occupations, skills, education, institutional sectors, government functions, consumption, nonprofit, environment, energy, transport, agriculture, construction, research, digital economy, finance, public finance, events and custom classifications. No fixed list of consumers or schemes. Standards examples: ISIC, NACE, NAICS, ANZSIC, UK SIC, JSIC, NIC, CPC, HS, SITC, BEC, CPA, UNSPSC, GS1 GPC, CPV, PRODCOM, ISCO, SOC, ESCO, ISCED, ISCED-F, COFOG, COICOP, COPNI, COPP, SNA/GFS categories, SEEA, CEPA, CReMA, SIEC, FAO, CFI, GICS, ICB and national adaptations. Licensed data only; identifiers such as GTIN are not classification codes. No full statistical/accounting methodologies or instrument-specific validation.

Original tree confirmation identified additional features not fully specified by seven canonical functions. Proposed ownership (not new admitted APIs):

| Original family | Candidate owner | Required semantics |
|---|---|---|
| identity, schemes | FC-221 | stable scheme/concept and revision IDs, issuer, scope, capabilities, coverage |
| concepts, labels | FC-216, FC-221 | preferred/alternative/hidden labels, notation, descriptions, inclusion/exclusion, residual categories, examples |
| codes | FC-209 | opaque lexical code, explicit normalization, segments, reserved and historical aliases |
| taxonomy, relationships, traversal | FC-210 | tree/DAG/polyhierarchy, ordered collections, partitions, exclusivity, exhaustiveness, parents/children/siblings/paths/reachability/common ancestors, typed inverse and transitivity |
| dimensions, classification sets | FC-221, FC-210 | facets, cardinality, compatibility, primary/secondary/multiple, unknown vs unclassified |
| assignments | FC-221 candidate | generic subject reference, evidence, method, confidence, effective revision; persistence and domain assignment decisions external |
| mappings, crosswalks | FC-218 | exact/close/broader/narrower/related/partial/unmapped, all cardinalities, conditional/chained resolution, information loss, explicit allocation evidence |
| aggregation | FC-210, FC-218 candidate | membership and rollup/drilldown plans, duplicate detection, explicit weights; no monetary aggregation engine |
| rules | unresolved candidate | declarative predicates, precedence, specificity, conflicts, explanation; no arbitrary executable code or domain policy |
| search | unresolved candidate | exact code/label, prefix, synonym, full text/fuzzy, filters, ranking, pagination; no duplicate generic search engine |

Rules and search require collective ownership decision, not silent admission. The original standalone crate proposal remains unapproved. No hardcoded scheme limits. Use explicit WorkBudget and deterministic ordering. Missing evidence never becomes a positive classification. Historical edition selection cannot silently substitute latest. Crosswalk weights do not authorize monetary allocation. Preserve source bytes and provenance; authentication, persistence and distribution external.

## Canonical signatures (inherited)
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


## Individual file work packages (inherited)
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


## Existing semantic and crosswalk requirements
# Classification scheme semantics

Status: proposed normative design; not source verification or approved API. Governing Common ownership and exact numerical specifications apply.

A concept reference is (scheme identity, edition, concept identity); codes are opaque strings, including leading zeros. Labels are presentation only. Typed hierarchical edges permit multiple parents but no cycles. Other relationship types need not be hierarchical. Local extensions require owner namespaces and must not overwrite standard definitions. Retirement preserves historical identity; succession may split or merge. Crosswalks carry source and target editions, relation type, scope and provenance; exact equivalence must be evidenced, never inferred from labels. One-to-many mappings return candidates rather than first-match selection. Accounting owns account classification decisions. Acceptance: leading zeros, diamond hierarchy, cycle, duplicate label, conflicting extension, split retirement, ambiguous mapping and offline historical lookup.


## Batch 67 — Reference lifecycle reconciliation

Crosswalks pin source and target editions; ambiguous mappings remain explicit.

See `assurance/REFERENCE-DATA-LIFECYCLE-QUALIFICATION.md` under Common for RD-01–12 and release gates.

## Batch 112 — Classification and crosswalk interface closure

Fresh repository evidence: `rust/crates/common/classification/CLASSIFICATION-DESIGN.md`, blob `b56c73111d55faf0e16dea4d5e64b85ee1e7723e`, pinned commit `a8b5ac33941a5a008718c45c6771f0d78de503d3`, opening 16,000 characters inspected. Historical consumer findings in that document refer to commit `c3c716a4e15742c6515d6124e49444ebec4bf312`; consumer source not freshly inspected. Preserve Accounting account roles and normal balances, Analytics metric semantics and domain-specific instrument and commodity meaning. The original standalone-crate proposal remains subject to collective root-module architecture approval.

### Individual contract refinements

| ID | Registered path | Proposed acceptance contract |
|---|---|---|
| FC-208 | `src/classification/codes/mod.rs` | Expose typed code validation only; no implicit integer coercion. |
| FC-209 | `src/classification/codes/validation.rs` | Validate scheme edition and lexical code; preserve leading zeros and case policy. |
| FC-210 | `src/classification/concepts/hierarchy.rs` | Validate directed acyclic broader/narrower edges; allow multiple parents; return cycle witness and bounded traversal failure. |
| FC-211 | `src/classification/concepts/mod.rs` | Expose concept identity and graph queries without domain consequences. |
| FC-212 | `src/classification/extensions/mod.rs` | Expose extension contracts without modifying published schemes. |
| FC-213 | `src/classification/extensions/namespaces.rs` | Require namespace authority and collision checks; extensions cannot impersonate official editions. |
| FC-214 | `src/classification/history/mod.rs` | Expose immutable edition history and explicit historical lookup. |
| FC-215 | `src/classification/history/retirement.rs` | Retirement preserves old identity; successor relations may be many-to-many and never silently rewrite history. |
| FC-216 | `src/classification/labels/localisation.rs` | Resolve labels by explicit locale edition; missing label is not missing concept; delegate linguistic fallback. |
| FC-217 | `src/classification/labels/mod.rs` | Expose label references, not canonical identity derived from display text. |
| FC-218 | `src/classification/mappings/crosswalk.rs` | Return directional typed exact/broader/narrower/related mappings with provenance; one-to-many remains ambiguous absent approved allocation policy. |
| FC-219 | `src/classification/mappings/mod.rs` | Expose mapping validation and lookup; no automatic transitive equivalence. |
| FC-220 | `src/classification/mod.rs` | Publish stable facade; no accounting, tax or security policy. |
| FC-221 | `src/classification/schemes/identity.rs` | Identity comprises namespace, scheme, edition and lexical code; same code across editions is not automatically equivalent. |
| FC-222 | `src/classification/schemes/mod.rs` | Expose scheme metadata and validation; no persistence or remote acquisition. |

### Crosswalk and failure contract

Mappings bind immutable source and target editions, direction, relation, evidence revision and validity. A split into two targets is not a monetary allocation. No inferred inverse or transitive exactness without explicit evidence. Distinguish missing, retired, ambiguous, invalid, unauthorized and resource-incomplete results. Historical selection uses effective time and recorded cutoff; offline missing editions remain unavailable. Security verifies authority; Storage persists snapshots; Internationalisation owns linguistic presentation; domains own consequences; Ledger Core commits records.

### Acceptance and reference verification

Executed 64 exhaustive directed graphs on three vertices: Kahn elimination compared with exhaustive topological permutation existence, all passed. This is a Python reference check, not Rust conformance. Pending vectors: leading-zero preservation; edition collision; diamond hierarchy; cycle witness; one-to-many mapping; missing translation; retired code historical replay; unauthorized extension; cutoff exclusion; bounded traversal failure. No new dependency edges or status promotions. All 187 incomplete contracts remain incomplete pending evidence.

# Classification Crosswalk Contract

Batch 45 — proposed design contract; not implemented or D4-qualified.

## Traceability
CO-08 / DA-18; OVL-081, OVL-193, OVL-197. Existing register identifiers retained. Repository baseline a8b5ac33941a5a008718c45c6771f0d78de503d3; original specialist design blob b56c73111d55faf0e16dea4d5e64b85ee1e7723e; opening sections inspected only.

## Inputs
Scheme edition, source concept, target edition, effective interval, mapping relation and evidence reference. All references resolve against explicitly supplied immutable snapshots.

## Operation and output
Return exact, broader, narrower, partial, ambiguous or unmapped relation; preserve every candidate and source. Never infer an accounting classification. Canonical result includes snapshot identifiers, policy edition, provenance and typed status. No network, database writes or implicit wall-clock access.

## Failure contract
Reject missing editions, dangling concepts and invalid intervals. A many-to-many mapping cannot silently become a single exact match. Resource exhaustion returns explicit failure without partial authoritative results; caller supplies resource policy.

## Dependency and ownership
Calendar for intervals; root for canonical encoding; specialist vocabularies remain external. No reverse dependency from root into specialist implementation. No new candidate file identifiers allocated by this supplement.

## Acceptance and verification
Test historical code reuse, ambiguous crosswalk, withdrawn concept, input permutation and offline replay. Verify canonical bytes across locales and supported platforms, checked resource bounds, and unchanged historical results after snapshot update. Tests are required, not executed.

## Migration gate
Inventory actual consumers, compare complete original specialist design, approve interface and dependency graph, then implement and run conformance tests before retiring any compatibility path.

## Batch 112 — Classification and crosswalk interface closure

Fresh repository evidence: `rust/crates/common/classification/CLASSIFICATION-DESIGN.md`, blob `b56c73111d55faf0e16dea4d5e64b85ee1e7723e`, pinned commit `a8b5ac33941a5a008718c45c6771f0d78de503d3`, opening 16,000 characters inspected. Historical consumer findings in that document refer to commit `c3c716a4e15742c6515d6124e49444ebec4bf312`; consumer source not freshly inspected. Preserve Accounting account roles and normal balances, Analytics metric semantics and domain-specific instrument and commodity meaning. The original standalone-crate proposal remains subject to collective root-module architecture approval.

### Individual contract refinements

| ID | Registered path | Proposed acceptance contract |
|---|---|---|
| FC-208 | `src/classification/codes/mod.rs` | Expose typed code validation only; no implicit integer coercion. |
| FC-209 | `src/classification/codes/validation.rs` | Validate scheme edition and lexical code; preserve leading zeros and case policy. |
| FC-210 | `src/classification/concepts/hierarchy.rs` | Validate directed acyclic broader/narrower edges; allow multiple parents; return cycle witness and bounded traversal failure. |
| FC-211 | `src/classification/concepts/mod.rs` | Expose concept identity and graph queries without domain consequences. |
| FC-212 | `src/classification/extensions/mod.rs` | Expose extension contracts without modifying published schemes. |
| FC-213 | `src/classification/extensions/namespaces.rs` | Require namespace authority and collision checks; extensions cannot impersonate official editions. |
| FC-214 | `src/classification/history/mod.rs` | Expose immutable edition history and explicit historical lookup. |
| FC-215 | `src/classification/history/retirement.rs` | Retirement preserves old identity; successor relations may be many-to-many and never silently rewrite history. |
| FC-216 | `src/classification/labels/localisation.rs` | Resolve labels by explicit locale edition; missing label is not missing concept; delegate linguistic fallback. |
| FC-217 | `src/classification/labels/mod.rs` | Expose label references, not canonical identity derived from display text. |
| FC-218 | `src/classification/mappings/crosswalk.rs` | Return directional typed exact/broader/narrower/related mappings with provenance; one-to-many remains ambiguous absent approved allocation policy. |
| FC-219 | `src/classification/mappings/mod.rs` | Expose mapping validation and lookup; no automatic transitive equivalence. |
| FC-220 | `src/classification/mod.rs` | Publish stable facade; no accounting, tax or security policy. |
| FC-221 | `src/classification/schemes/identity.rs` | Identity comprises namespace, scheme, edition and lexical code; same code across editions is not automatically equivalent. |
| FC-222 | `src/classification/schemes/mod.rs` | Expose scheme metadata and validation; no persistence or remote acquisition. |

### Crosswalk and failure contract

Mappings bind immutable source and target editions, direction, relation, evidence revision and validity. A split into two targets is not a monetary allocation. No inferred inverse or transitive exactness without explicit evidence. Distinguish missing, retired, ambiguous, invalid, unauthorized and resource-incomplete results. Historical selection uses effective time and recorded cutoff; offline missing editions remain unavailable. Security verifies authority; Storage persists snapshots; Internationalisation owns linguistic presentation; domains own consequences; Ledger Core commits records.

### Acceptance and reference verification

Executed 64 exhaustive directed graphs on three vertices: Kahn elimination compared with exhaustive topological permutation existence, all passed. This is a Python reference check, not Rust conformance. Pending vectors: leading-zero preservation; edition collision; diamond hierarchy; cycle witness; one-to-many mapping; missing translation; retired code historical replay; unauthorized extension; cutoff exclusion; bounded traversal failure. No new dependency edges or status promotions. All 187 incomplete contracts remain incomplete pending evidence.

## Historical overlap dispositions
# Batch 82 — Classification original closure review

Status: proposed dispositions, not approved closure. Pinned commit a8b5ac33941a5a008718c45c6771f0d78de503d3. Fresh original design retrieval: rust/crates/common/classification/CLASSIFICATION-DESIGN.md, blob b56c73111d55faf0e16dea4d5e64b85ee1e7723e. Reviewed opening sections through objectives; consumer claims below are historical design evidence, not fresh source inspection. Original proposes independent package; collective packaging restriction controls until approved.

| Existing finding | Proposed disposition | Acceptance obligation |
|---|---|---|
| OVL-054 | Classification owns schemes, Standards editions, Jurisdiction authority | No duplicate registries or inferred legal applicability |
| OVL-081 | Accounting owns account semantics; Ledger Services resolves purpose | Unknown account type rejected, never default credit |
| OVL-107 | Platform distributes; Classification validates semantic content | Failed update preserves active snapshot |
| OVL-193 | Book configuration cannot override ledger invariants | Rename chart labels without changing committed identity |
| OVL-197 | Accounting purpose catalogue, Ledger Services resolution, Database uniqueness | Duplicate purpose rejected; legacy fallback only for roleless accounts |

## Semantic closure proposals

- Scheme, edition and concept identity distinct; preserve lexical codes including leading zeros. Labels are not identities. Same code in different editions requires explicit mapping.
- Hierarchy supports multiple parents; reject cycles in declared acyclic relations; associative links are not hierarchical. Bound traversal by caller resource budget, return explicit incomplete status.
- Crosswalks distinguish exact, broader, narrower, partial, unmapped and ambiguous; many-to-many mappings do not authorize automatic equivalence or monetary allocation. Weights require separate explicit evidence and exact arithmetic.
- Immutable edition snapshots retain effective and recorded times, provenance, namespace and digest. Unknown, retired, unavailable and ambiguous are distinct. Local extensions cannot impersonate authoritative schemes.
- Accounting retains chart, normal balance, recognition and purpose semantics; Commodities retains grade identity; Financial Instruments retains instrument terms; Analytics retains metric interpretation. Classification never posts or changes ledger records.
- Original design reports fixed Analytics categories and string account types; fresh source confirmation and consumer migration remain pending. Do not infer that all fixed invariant vocabularies should become configurable.

## Qualification vectors (not executed)

| Input | Expected |
|---|---|
| Code 001 | Preserve leading zeros |
| Same code across editions | Distinct references unless proven equivalent |
| A broader B, B broader A | Reject in acyclic hierarchy |
| Two valid parents | Accept |
| One-to-many crosswalk | Return candidates and evidence, no automatic posting |
| Retired code in historical report | Resolve bound historical edition |
| Missing offline edition | Unavailable, no latest-edition substitution |
| Renamed account label | Unchanged committed account identity |
| Unrecognized account type | Consumer refuses, no default credit |
| Exhausted traversal budget | Explicit incomplete/error, no silent truncation |

## Remaining gates

Full original clause comparison, source verification of chart, benchmarking and Ledger Services, individual FC prerequisite binding, package approval, migration and independent executable conformance. No new FC or Cargo edges admitted. D4 unverified.

## Additional gap acceptance
Validate facets against declared cardinality; distinguish unknown from explicitly unclassified; reject invalid partition overlap only when exclusivity is declared; never infer equivalence from a shared ancestor; deduplicate rollup membership before handing a plan to a consumer; reject unsupported chained mapping semantics; preserve original lexical code even when normalization is authorized; keep fuzzy suggestions distinct from authoritative matches. All tests pending except inherited reference checks. Remaining original source confirmation, exact shared type binding, ownership of search/rules/assignments, licensing and collective approval remain open.


## B289 — Semantic gap closure candidate (normative proposal)

This section refines the inherited seven signatures without changing them. It supersedes unresolved ownership suggestions in B288 only as a proposed disposition; additional public APIs and dependency routes require collective admission. Original confirmation remains limited to characters 1–31000; no claim of exhaustive preservation.

### Assignment and facets — FC-221 / FC-210
A classification assignment is a value, not an authoritative subject record. Proposed fields: assignment identity, opaque subject reference, scheme edition, concept revision, facet, role, method, evidence references, optional confidence with method and scale, effective interval, recorded cutoff, superseded revision. Validate subject reference shape only; external authority verifies existence and permission. Distinguish unknown (insufficient evidence), unclassified (explicit decision), not applicable and assigned. Missing confidence is not zero. Validate cardinality against declared facet policy; primary uniqueness applies only where specified. Corrections append revisions, never mutate historical assignments. No domain-specific subject enum or consumer registry. FC-221 owns semantic records; FC-210 validates graph membership and facet constraints. Persistence and assignment decisions remain external.

### Rules — bounded declarative classification semantics
Classification owns rule meaning only when rules select concepts from a pinned edition. Reuse an admitted generic predicate evaluator if available; otherwise evaluator ownership remains a collective prerequisite, not a new local engine. Rule record: identity, revision, edition, typed predicate reference, target concept, explicit priority, validity, provenance. Evaluate supplied facts only; unknown propagates through negation and conjunction/disjunction using three-valued logic. Filter by edition and cutoff; evaluate applicable rules under WorkBudget; rank by explicit policy, not insertion order. Equal-priority incompatible matches return conflict with evidence; no implicit specificity heuristic. Return candidate set and explanation, not an authoritative assignment. Reject arbitrary executable expressions, unbounded recursion and external calls. Tax, accounting, compliance and access decisions remain external.

### Search — semantic matching versus retrieval infrastructure
FC-209 owns edition-specific exact lexical validation; FC-216 owns label semantics; FC-221 owns scheme metadata. Generic indexing, fuzzy ranking and full-text retrieval remain external or shared-provider candidates; no duplicate search engine is admitted. Search request binds edition, locale, filters, query, ranking policy revision, snapshot and budget. Preserve original input; normalization is explicit and edition-specific. Exact code match must not be confused with a label match. Fuzzy/prefix/synonym results are suggestions with match kind and evidence, never automatic assignments. Stable ordering uses policy score followed by canonical identity; pagination token binds snapshot, query and ordering policy. Missing index or exhausted budget yields explicit unavailable/incomplete outcome, not authoritative empty result.

### Hierarchy and aggregation — FC-210 / FC-218
Validate declared hierarchical edges with deterministic topological traversal; associative links are excluded from cycle constraints. Traverse iteratively with visited set and budget accounting for nodes, edges and result allocation. Diamond A→B,C→D must count D once for membership. Rollup plan contains pinned source/target revisions, unique membership pairs, overlap diagnostics and explicit allocation evidence where supplied. Exclusive partitions reject overlap; nonexclusive collections retain overlap and warn against additive totals. Exhaustiveness is relative to a declared universe, never inferred from a finite sample. No monetary summation or allocation execution. Crosswalk chaining retains ordered evidence, direction, conditions and loss markers; no inferred exactness, inverse or automatic weight composition. Weights are exact nonnegative values with declared basis; conservation required only for an explicitly complete allocation plan. Missing weights remain missing.

### Verification obligations (not executed)
| Vector | Expected |
|---|---|
| Missing subject facts | Unknown, not unclassified |
| Two primary assignments in exclusive facet | Reject |
| Same assignments in permissive facet | Preserve both |
| Equal priority conflicting rules | Conflict with both evidence records |
| Negation of missing fact | Unknown |
| Fuzzy label identical to another code | Suggestion only |
| Pagination after snapshot replacement | Reject stale cursor |
| Diamond hierarchy | Unique membership |
| Nonexclusive overlapping groups | Explicit overlap, no additive total claim |
| Partial crosswalk with missing weights | Preserve partial and missing evidence |
| Exhausted traversal budget | Typed failure, no authoritative partial result |
| Historical assignment corrected later | Earlier cutoff reproduces original |

No new FC identifiers, Cargo edges, implementation files or consumer registrations. Existing signatures remain authoritative. Remaining: original repository confirmation beyond 31000, collective evaluator/retrieval provider decision, exact type qualification, licensing and independent freeze. Accounting and Ledger Core unchanged.


## B290 — Original acceptance and governance confirmation

Repository confirmation at 20489782b237c1f0b01303cb5a7a3be3f03eb7d7, blob b56c73111d55faf0e16dea4d5e64b85ee1e7723e, characters 85001–98909. This is targeted confirmation, not exhaustive inspection; characters 31001–85000 remain unconfirmed. Reuse B288–289 and earlier archive contracts. No new dependency or file admission.

### Original acceptance trace (proposed classification, all open)
| Trace | Original criterion | Qualification |
|---|---|---|
| CLS-A01 | Repository governance reconciliation | Independent design/assurance |
| CLS-A02 | Classification consumer audit | External integration |
| CLS-A03 | Canonical identities | Independent design/assurance |
| CLS-A04 | Scheme and concept contracts | Independent design/assurance |
| CLS-A05 | Code representation and validation | Independent design/assurance |
| CLS-A06 | Generic taxonomy architecture | Independent design/assurance |
| CLS-A07 | Semantic relationships | Independent design/assurance |
| CLS-A08 | Hierarchy traversal | Independent design/assurance |
| CLS-A09 | Multidimensional classification | Independent design/assurance |
| CLS-A10 | Assignment contracts | Independent design/assurance |
| CLS-A11 | Mapping semantics | Independent design/assurance |
| CLS-A12 | Crosswalk infrastructure | Independent design/assurance |
| CLS-A13 | Weighted allocation contracts | Independent design/assurance |
| CLS-A14 | Aggregation and duplicate prevention | Independent design/assurance |
| CLS-A15 | International coverage plan | Independent design/assurance |
| CLS-A16 | National coverage plan | Independent design/assurance |
| CLS-A17 | Custom classifications | Independent design/assurance |
| CLS-A18 | Historical revisions | Independent design/assurance |
| CLS-A19 | Multilingual localisation | Independent design/assurance |
| CLS-A20 | Deterministic rules | Independent design/assurance |
| CLS-A21 | Registry and snapshots | Independent design/assurance |
| CLS-A22 | Reference provenance | Independent design/assurance |
| CLS-A23 | Dataset licensing | Independent design/assurance |
| CLS-A24 | Authenticated updates and recovery | Independent design/assurance |
| CLS-A25 | Offline operation | Independent design/assurance |
| CLS-A26 | Accounting integration | External integration |
| CLS-A27 | Ledger Core non-duplication | Independent design/assurance |
| CLS-A28 | Commodity integration | External integration |
| CLS-A29 | Financial Instruments integration | External integration |
| CLS-A30 | Jurisdiction and Calendar integration | External integration |
| CLS-A31 | Analytics and Statistics integration | External integration |
| CLS-A32 | Legacy migration | External integration |
| CLS-A33 | Acyclic dependency verification | Independent design/assurance |
| CLS-A34 | Individual file specifications | Independent design/assurance |
| CLS-A35 | Verification specifications | Independent design/assurance |
| CLS-A36 | Independent D4 assessment | Final assessment |

Independent legacy facade compatibility remains mandatory even though consumer migration is external. No original criterion is waived. Authentication, durable activation and recovery execution are external; Classification validates semantic candidates and binds evidence.

### Reference package acceptance
Require a manifest binding scheme identity, issuer, edition, schema, effective/recorded intervals, source revision, content digest and rights evidence. Rights records identify license, attribution, redistribution and modification permissions, applicable scope and evidence reference. Unknown or incompatible redistribution rights block bundled publication; do not fabricate licensing. Imported records are staged, validated against pinned schema and semantic constraints, then handed to external activation authority. Failure leaves active snapshot unchanged. Readers pin immutable snapshots; no network dependency for installed data. Missing edition is unavailable, not latest substitution. Data package physical placement remains collective approval, not a new admitted path.

### Original verification inventory
Preserve all 25 suites: identity, codes, schemes, concepts, taxonomy, traversal, relationships, assignments, dimensions, crosswalks, allocation, historical, localisation, search, rules, registry, integrity, recovery, compatibility, interoperability, concurrency, fuzz, property, scale, integration. Integration uses generic fixtures for independent assurance; named consumer tests remain external. Add round-trip vectors for leading zeros, separators, Unicode labels and historical revisions; compare semantic equality and original lexical evidence separately. Concurrent readers must see one pinned edition even during candidate activation. Reject forged packages via external authenticity evidence; never equate a digest with authorization. Scale tests report dataset size, depth, fanout, budget and memory; no fixed business ceilings.

### Original acceptance metrics
100% of approved legally usable baseline datasets, historical revisions, authoritative crosswalks, authoritative provenance and canonical code preservation. Zero duplicate canonical identities, unauthorized namespace overwrites, invalid hierarchical cycles, silent mapping loss, silent historical reclassification, fabricated official codes, duplicate taxonomy engines, duplicate Ledger Core or accounting recognition engines, unsafe owned Rust, arbitrary classification-count limits. These are targets, not measurements. Coverage denominator is a pinned approved inventory; undocumented private/historical schemes are not claimed complete.

### Individual file specification completeness
Apply all original 21 headings to each FC-208–222 contract via shared clauses plus file-specific clauses: PURPOSE, STATUS, SCOPE, NON_SCOPE, PUBLIC_CONTRACTS, DEPENDENCIES, INVARIANTS, DATA_MODEL, ALGORITHMS, SEMANTIC_RULES, TEMPORAL_SEMANTICS, ERROR_SEMANTICS, SECURITY, CONCURRENCY, RESOURCE_MANAGEMENT, PROVENANCE, INTEROPERABILITY, COMPATIBILITY, VERIFICATION, ACCEPTANCE_CRITERIA, FREEZE_CRITERIA. Facades are assembly only; no invented algorithm for facade. Empty modules, fabricated datasets, placeholder mappings and unimplemented algorithms fail implementation acceptance. Existing seven signatures remain controlling proposals. Additional semantic APIs require collective admission. No Rust tests executed; licensing evidence not acquired; source confirmation remains partial. Accounting and Ledger Core unchanged.


## B291 — Targeted feature confirmation and disposition

Pinned repository commit 20489782b237c1f0b01303cb5a7a3be3f03eb7d7; blob b56c73111d55faf0e16dea4d5e64b85ee1e7723e; characters 31001–46000 confirmed. Reuse existing contracts; the following additions are proposed semantic obligations, not new physical files or admitted interfaces.

| Original feature family | Disposition |
|---|---|
| Discovery of schemes, concepts, jurisdictions, editions, applicability and coverage | FC-221 metadata and FC-209/216 matching; generic retrieval external |
| Standard profiles, national adaptations and custom templates | FC-221 scheme metadata, FC-212 namespace isolation, FC-218 crosswalks; data-driven, no country-specific Rust |
| Lifecycle introduction, publication, activation, revision, deprecation, withdrawal, replacement, split, merge, reclassification | FC-214 historical semantics; external publication and activation |
| Historical schemes, concepts, codes, mappings, effective and knowledge time | FC-214 with immutable edition references; FC-218 mapping evidence |
| Translated labels, definitions, synonyms, transliteration, regional terminology and fallback | FC-216 classification label semantics; shared Internationalisation mechanisms pending qualification |
| Registry readers, builders, registration, lookup, query, indexes and snapshots | FC-221 semantic registry candidate; indexes for scheme, code, concept, hierarchy, mapping, language, jurisdiction and time; shared persistence external |
| Organisation, book, local and federated overlays | FC-212 generic scoped namespaces, no hardcoded consumer categories |
| Validation of schemes, concepts, codes, hierarchies, relationships, mappings, crosswalks, assignments, temporal validity, namespaces and completeness | Existing seven semantic owners; no second validation engine |
| Source authority, publication, verification, evidence, licensing and history | Shared provenance and rights references; classification-specific evidence binding |
| Canonical representation, digest, signature envelope and manifest verification | Wire and shared integrity providers; no duplicate encoding or crypto |
| JSON, CSV, XML, SKOS, RDF, JSON-LD, SDMX import/export | External adapters and Wire; preserve semantic direction, edition and lexical evidence; no new dependency admitted |
| Legacy categories, codes, mapping, migration plans and reports | FC-209/218/214 semantic mapping; execution external |
| Update packages, manifests, changes, deltas, staging, verification, activation, rollback and recovery | Semantic validation in Classification; external durable activation and recovery |
| Registry health, scheme/mapping coverage, orphan concepts, duplicate codes, unresolved mappings, hierarchy conflicts, stale definitions | Typed semantic diagnostics; external monitoring |

### Identity and representation gaps
Preserve ten original identity concepts: SchemeId, SchemeRevisionId, ConceptId, ConceptRevisionId, ClassificationCode, MappingId, CrosswalkId, AssignmentId, ClassificationSnapshotId and NamespaceId. Names are original conceptual labels, not automatically admitted exports. Bind to existing canonical identity and namespace providers; do not create a second namespace type. A code is scoped to a scheme edition and is never globally unique. ClassificationReference binds scheme, revision and concept; concept revision must resolve unambiguously within the pinned edition or be explicitly supplied. ClassificationConcept preserves identity, revision, lexical code, definition, localised labels, status and provenance. ClassificationScheme preserves identity, revision, namespace, definition and capabilities. Validated constructors reject inconsistent membership; JSON is not the authoritative semantic representation. Preserve numeric-looking, alphabetic, alphanumeric, segmented, hierarchical, nonhierarchical, historical, custom and scheme-permitted Unicode codes. No integer coercion. Normalization is explicit and edition-specific.

### Data and assurance inventory
Preserve reference families for economic activity, products/services, trade, occupations, education, institutional sectors, expenditure, environment, resources, finance, geographical indexes, international/national/inter-revision/cross-domain crosswalks, custom templates, history, localisation, schemas, snapshots, manifests and licenses. These are logical data categories, not admitted physical paths. Preserve benchmark obligations for code lookup, concept search, hierarchy traversal, mapping resolution, crosswalk lookup, aggregation planning, registry loading and concurrent readers. Report dataset size, graph shape, memory, budget, hardware and concurrency; no fabricated throughput targets. Original proposed docs and tests are represented by existing authoritative contracts and assurance obligations; no duplicate source tree admitted.

### Additional verification vectors (not executed)
- Same lexical code in two editions resolves to distinct edition-bound references.
- Unicode code accepted only under declared scheme policy; original bytes retained at the boundary.
- Concept revision inconsistent with edition is rejected.
- Missing translation follows pinned fallback policy with provenance, not silent replacement.
- Split or merge preserves predecessor/successor evidence without automatic equivalence.
- Private overlay cannot overwrite an authoritative concept.
- Missing licensed crosswalk yields unavailable, not fabricated mapping.
- Interrupted delta activation leaves previous snapshot intact through external activation contract.

Remaining original confirmation: characters 46001–85000. Shared provider qualification, physical package placement, licensing evidence and collective freeze remain open. No new FC or dependency edges; no Rust implementation or tests; Accounting and Ledger Core unchanged.


## B292 — Targeted semantic gap closure

Repository confirmation: commit 20489782b237c1f0b01303cb5a7a3be3f03eb7d7, blob b56c73111d55faf0e16dea4d5e64b85ee1e7723e, characters 46001–61000. Existing B289 assignment states describe assignment status, not the complete resolution outcome space. Preserve the distinction; the following candidate refinements supplement rather than replace canonical FC contracts.

### Resolution and assignment
Preserve all ten original resolution outcomes: Resolved, Multiple candidates, Ambiguous, Partial, Unknown, Unclassified, Not applicable, Deprecated, Invalid, Conflicting. Multiple valid candidates need not imply ambiguity if the scheme permits multiple assignments. Partial retains the known broader concept and missing specificity; deprecated retains historical identity; invalid input and operational failure must not be converted into unknown. Conflict retains incompatible evidence. Assignment method is independent of outcome: Official, Declared, Manual, Imported, Rule-derived, Mapped, Suggested, Reviewed. Method alone never proves authority or authorization. A suggestion does not become official through review alone; preserve review evidence and issuer attribution. Subject remains opaque; persistence external. FC-221 candidate semantic ownership; no new exports admitted.

### Relationships and crosswalks
FC-210 preserves broader, narrower, related, equivalent, predecessor, successor, member, partially overlapping and disjoint relationships. Reject cycles only for relations whose declared semantics forbid them; reciprocal related edges are valid. Validate inverse and transitivity only under declared relation semantics. FC-218 preserves Exact, Close, Broader, Narrower, Related, Partial, Unmapped relations; direction and cardinality are independent. One-to-one, one-to-many, many-to-one, many-to-many, conditional, partial and unmapped cases retain source and target revisions, authority, effective period, evidence and limitations. A broader mapping followed by its reverse cannot recover lost specificity. Chaining must retain path evidence and cannot infer exactness without explicit proof. Weighted mapping uses exact shared numeric types: nonnegative weights, explicit basis and coverage; complete allocation requires exact sum one, partial coverage must be declared, missing weights are not zero. Actual allocation remains external. Example 1000 units with weights 1/2, 3/10, 1/5 gives 500, 300, 200 only under an authorized allocation basis; no ledger allocation in Classification.

### Temporal and localization details
FC-214 retains publication, effective, withdrawal, knowledge, assignment, effective assignment period, revision and review dates as distinct metadata. Use shared temporal primitives; do not substitute publication for applicability or review for effective date. Renames, splits, merges, withdrawals and code changes preserve historical records and issued reports. FC-216 retains official and translated labels, synonyms, regional terminology, transliteration, definitions, inclusion/exclusion notes and translation provenance. Machine-generated translation is distinguishable from authoritative translation. Search supports exact codes, labels, synonyms, prefixes, translated names, descriptions and hierarchy, jurisdiction and revision filters; fuzzy results remain suggestions. Generic retrieval external pending qualification.

### Coverage and independence
FC-212/221 preserve international baseline, national adaptation, industry extension and private scoped overlays without hardcoded consumer types or universal precedence. Geographic indexes reference canonical schemes rather than copy datasets. Informal, emerging and undocumented activities may use explicitly attributed provisional/custom definitions; no fabricated official code, legal status, tax treatment or accounting treatment. Multiple independent facets (e.g. product, trade, energy, environmental, procurement) remain separate, not one universal hierarchy. No new source file required for a conforming scheme or custom category. Preserve deterministic declarative rule semantics and explanations under existing B289 boundary; generic predicate provider qualification remains open.

### Additional regression obligations (not executed)
1. Multiple valid candidates under a multi-valued facet do not force ambiguity.
2. Suggested assignment cannot be silently promoted to official.
3. Reciprocal related edges accepted; prohibited hierarchy cycle rejected.
4. Broader then reverse mapping preserves loss and ambiguity.
5. Exact weights 1/2 + 3/10 + 1/5 validate complete coverage; missing weight rejects complete allocation.
6. Historical report resolves original edition after a split.
7. Machine translation retains non-authoritative provenance.
8. Provisional informal activity cannot masquerade as official classification.
9. Geographic indexes reference the same immutable scheme revision.

Remaining source confirmation: 61001–85000. Shared provider qualification, licensing evidence, physical data placement and collective approval remain outstanding. No new FC, dependency edges or Rust files; no implementation tests executed.


## B293 — Final targeted repository confirmation and collective handoff

Source: pinned commit 20489782b237c1f0b01303cb5a7a3be3f03eb7d7, blob b56c73111d55faf0e16dea4d5e64b85ee1e7723e, ranges 61001–76000 and 76001–85000. Completes the remaining confirmation range recorded in B292. This is semantic confirmation, not a verbatim leaf-by-leaf audit. Existing FC-208–222 contracts and signatures remain normative candidates; this section adds obligations, not new admitted exports or dependencies.

### Registry and distribution
Preserve nine logical registry layers: global baseline, national, industry, historical, licensed, organisation, book, local and federated. Represent scope generically; no consumer registration or fixed precedence. Each snapshot identifies exact scheme editions and mapping revisions. Candidate source inventory: UNSD, WCO, ILO, UNESCO UIS, Eurostat, national statistical offices, national customs authorities, IMF, FAO, GS1 and other recognised authorities. These are source candidates, not acquired or licensed datasets. Restricted datasets may be independently installed with verified rights; no unauthorized redistribution. ISO 25964 vocabulary interoperability and BCP 47 language references supplement the previously preserved seven formats. No RDF database, ontology reasoner or statistical exchange server.

Offline lookup, code validation, traversal, search, local mappings, history, custom definitions, local rules, package import and snapshot verification (with trust material) must work without a central service. New publications require acquisition or offline import. Update sequence: approved acquisition; provenance and rights verification; schema/identity/code validation; relationship/hierarchy/mapping validation; compare revisions; immutable candidate construction; shared integrity verification; external transactional activation; retain prior snapshots and recovery evidence. Failed updates leave active snapshot unchanged. Private categories are not rewritten by public updates.

### Boundary and compatibility confirmation
Classification provides descriptive references, not accounting recognition, normal balances, chart policy, financial statements, journal decisions, double-entry validation, hash chains, reversal or ledger durability. Corrections preserve original evidence and never mutate immutable journal entries. Commodity identity/grade/quality, instrument terms and CFI-specific validation, currency and unit semantics, jurisdiction identity, temporal primitives and standards metadata remain with their respective owners. GTIN, SKU, commodity identity and classification code are distinct. Classification does not determine tariffs, tax, security permissions, legal status, stock quantities, procurement obligations, statistical estimates or financial benchmarks. Generic subject and evidence references only; no reverse dependencies. OCR and Intelligence suggestions retain source text and evidence; confirmation external. Legacy migration preserves original code, label, source scheme, mapping method, target, confidence and unresolved cases. Unmapped categories remain recoverable or explicitly custom. Reporting grouping supports any supported instant; distinguish originally recorded classifications from restated newer editions. No accounting period closure required by Classification. Basic recognition/validation independent of subscription entitlements.

### Resource and threat obligations
Immutable concurrent readers; external transactional activation; indexed graphs and crosswalks; iterative deep traversal; paginated/streaming access; version-aware search; bounded caching; selective loading; external synchronization; verified recovery; namespace isolation. No fixed scheme/concept/language/revision/mapping/dimension/depth counts. Enforce representation bounds and shared WorkBudget; incomplete results explicit, never masquerading as complete. Threats: forged packages, code collisions, prohibited cycles, excessive imports, malicious expressions, historical tampering, unauthorized definitions, cross-tenant contamination, misleading mappings, silent reclassification, Unicode spoofing, failed activation, unlicensed disclosure. Scheme-aware Unicode validation preserves lexical identity; display safety is separate from normalization. Safe Rust only; crypto/key management/authentication external.

### Original error vocabulary (semantic trace, not admitted enum)
UnknownScheme, UnknownSchemeRevision, UnknownConcept, UnknownConceptRevision, UnknownCode, UnknownNamespace, UnknownMapping, UnknownCrosswalk, UnknownDimension, InvalidScheme, InvalidConcept, InvalidCode, InvalidRelationship, InvalidHierarchy, InvalidAssignment, InvalidMapping, InvalidCrosswalk, InvalidAllocationWeight, InvalidRule, DuplicateCode, DuplicateIdentity, NamespaceConflict, HierarchyCycle, OrphanConcept, IncompatibleDimensions, AmbiguousClassification, AmbiguousMapping, UnmappedConcept, InformationLoss, ConflictingDefinitions, ConflictingAssignments, DeprecatedConcept, WithdrawnConcept, MissingReferenceData, StaleReferenceData, UnsupportedRevision, UnsupportedSchema, InvalidEffectivePeriod, LicensingRestriction, IntegrityFailure, SignatureVerificationFailure, RegistryUpdateRejected, ResourceBudgetExceeded, CompatibilityFailure. Preserve all 43 meanings through shared typed error and outcome contracts. Ambiguity, unmapped, loss and deprecated may be valid semantic outcomes rather than operational failures; do not duplicate shared errors or silently default missing data. Stable machine-readable diagnostics, localization external.

### Migration and verification handoff
Original M1–31 sequence preserved as obligations: audit, design reconciliation, identities, acyclic dependencies, schemes/concepts, codes, taxonomy, relations, traversal, assignments, dimensions, crosswalks, history, snapshots, search, custom schemes, international and national datasets, localization, interchange, authenticated updates, external Accounting/Analytics/Commodities/Instruments/Jurisdiction/Calendar/Inventory/procurement/government/statistical/storage/sync reconciliation, duplicate retirement, independent verification. Consumer migration is external, not a prerequisite for independent semantic design. No account semantics migrated merely because called classification.

Additional acceptance vectors: offline installed snapshot lookup with network disabled; missing trust material fails verification; restricted package cannot be redistributed; failed candidate activation preserves active snapshot; public update leaves private revision unchanged; identical code in distinct schemes remains distinct; stale data distinct from missing; Unicode confusable does not silently alias; legacy unmapped category survives round trip; historical versus restated report uses distinct pinned editions; exhausted traversal reports incomplete/failure; no authorization from classification label. Tests specified, not executed.

Classification consolidation moves to collective review. Remaining shared-provider qualification (predicate/retrieval, exact type/export binding), physical package placement, actual dataset rights and independent approval remain open. Original source confirmation ranges recorded across B288–293 cover the remaining gap; no new FC, dependency edge, Rust file or implementation admission. Accounting and Ledger Core unchanged. Next specialist: Standards, ZIP-first.
