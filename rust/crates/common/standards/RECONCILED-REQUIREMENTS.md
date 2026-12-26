> **Second half of the design, not a rival to it.** [STANDARDS-DESIGN.md](RECONCILED-REQUIREMENTS.md) governs the scope, file paths and module layout. This file adds the reconciled requirements, interfaces and acceptance cases. Any "authoritative", "replacement" or "candidate" wording below describes an earlier proposal. Paths beginning `common/rust/crates/common/` were moved; see [where each file went](../docs/MOVED-FILES.md).

# Standards — consolidated authoritative design candidate

Batch 294. Baseline B293. Status: proposed; collective freeze and implementation admission pending. Repository confirmation uses pinned commit 20489782b237c1f0b01303cb5a7a3be3f03eb7d7 and original blob 15f8923e25d4163a8f2c3c89e8f33e550484bbed; existing B81 evidence covers opening 14,000 characters and heading inventory only. No fresh repository inspection in this batch. Historical source findings are not current implementation claims.

## Normative precedence and ownership
Retain FC-223–237, CO-09, DA-19 and existing OVL and G3 routes. Existing canonical contracts prevail over additive proposals pending collective approval. Root Common supplies exact primitives, identity and budgets; Standards owns issuer, framework, edition, amendment, provision, adoption and capability evidence semantics. Jurisdiction supplies authority references, Calendar temporal semantics, Classification generic taxonomy, Wire external encoding. External services authenticate, acquire, persist and activate packages. No reverse domain imports, new Cargo edges or package admission. Accounting owns recognition and policy, Compliance assessments, Audit independent assurance, Ledger Core recording. No hardcoded consumers, books, standards counts or subscription dependencies.

## Semantic model and algorithms (proposed refinements)
- Identity: issuer identity is stable across renaming; standard number is scoped to issuer; edition and provision revision references are immutable. Paragraph number reuse does not establish identity. Framework membership and cross-framework relationships are explicit evidence.
- Validity: validate half-open intervals and distinguish publication, effective, withdrawal and recorded times. Filter on both effective and knowledge cutoff; never substitute latest for unavailable pinned revision. Retroactive claims appear only in a view whose knowledge cutoff includes them.
- Adoption: resolve supplied jurisdiction, authority, entity scope and edition against immutable snapshot. Preserve all matching claims, including conflicts and unknown scope evidence. Stable ordering is not precedence. Publication alone is not adoption; adoption alone is not an applicability verdict. Scope matching must distinguish missing evidence from negative evidence.
- Supersession: resolve explicit targeted provision revisions and intervals. Partial amendment leaves unaffected provisions unchanged. Reject dangling references and cycles in replacement relations; related references need not be acyclic. Do not infer equivalence from similar labels. Historical references remain resolvable.
- Policy evidence: bind requirement revision, implementation revision, supported scope, verification artifact and provenance. Missing evidence remains unknown, not pass. No compliance verdict or executable recognition rule. Empty known requirement set differs from unavailable requirements.
- Registry: validate identities, reference endpoints, intervals, scoped claims, rights metadata and revision consistency; preserve conflicting attributed claims rather than treating disagreement as corruption. Construct immutable candidate, verify external integrity evidence, activate transactionally outside Common. Failed activation preserves prior snapshot. Historical snapshots remain addressable. No network or storage dependency in pure semantic operations.
- Resource assurance: indexed lookup and iterative graph traversal; charge WorkBudget for examined records, edges and output construction. Existing signatures without explicit budget must use bounded indexed operations or require additive qualified interface before admitting unbounded work. Never return partial results as complete. Concurrent readers pin immutable snapshots; no hidden global mutable state. Safe Rust only.
- Rights: metadata, permitted excerpts and normative content have separate redistribution rights. Unknown rights prohibit bundling restricted text; support independently installed authorized packages. Never fabricate official text or treat digest as proof of authority.

## Reference data and compatibility
Logical package members: manifest, schema version, issuer/edition/provision records, adoption and supersession claims, capability evidence, provenance, rights and integrity references. Physical placement remains subject to collective approval. Offline lookup requires installed data and trust material; missing or stale evidence is explicit. Preserve legacy framework labels, original source references and historical policy evidence; external migration must not destructively rewrite prior assessments. No default framework, currency or passing assessment on missing evidence.

## Acceptance vectors (specified, not executed)
1. Same standard number from two issuers remains distinct.
2. Issuer rename preserves identity.
3. Published future edition is not yet effective.
4. Two jurisdictions adopt different editions independently.
5. Retroactive claim excluded before knowledge cutoff.
6. Conflicting claims preserved regardless of input order.
7. Partial amendment preserves unaffected provisions.
8. Reused paragraph number does not resolve across editions without explicit mapping.
9. Unknown requirement differs from known empty set.
10. Missing capability evidence never passes.
11. Offline missing edition never substitutes latest.
12. Restricted text cannot be bundled without rights.
13. Dangling issuer or invalid interval rejected.
14. Exhausted budget returns typed failure, not complete result.
15. Failed activation preserves prior snapshot and historical replay.
16. Private namespace cannot overwrite official definitions.

## Individual file contracts
The following existing work packages and signatures are consolidated verbatim as proposed contracts. Shared clauses above apply to all files; exact type qualification and compile verification remain pending.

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



## Existing signature register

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



## Retained evidence: specifications/standards/EDITION-AND-ADOPTION.md

# Standards edition and adoption

Status: proposed normative design; not source verification or approved API. Governing Common ownership and exact numerical specifications apply.

Issuer, standard, edition and provision are separate stable references. Publication, effective date, jurisdictional adoption and entity applicability are distinct facts. Adoption binds authority, edition, scope, validity and provenance. Supersession may be partial and must identify affected provisions; historical editions remain resolvable. Policy evidence binds explicit provision references without executing accounting policy or declaring compliance. No invented standard text; references must resolve to qualified evidence and respect source licensing. Registry snapshots reject dangling references and conflicting edition identities. Acceptance: future published edition, two jurisdictions adopting at different dates, partial supersession, unknown issuer, reused paragraph number and missing adoption evidence. Accounting and Compliance retain decision authority.


## Batch 67 — Reference lifecycle reconciliation

Standard edition identity is separate from jurisdiction adoption and effective dates; preserve both in selection evidence.

See `assurance/REFERENCE-DATA-LIFECYCLE-QUALIFICATION.md` under Common for RD-01–12 and release gates.

## Batch 113 — Standards and adoption interface closure

Fresh evidence: `rust/crates/domains/accounting/src/standards.rs`, blob `e9d3c383d375815a9db61c4bd7807cfec0b557d6`, pinned commit `a8b5ac33941a5a008718c45c6771f0d78de503d3`, first 19,000 characters. Embedded catalogue, empty unknown requirements, IFRS/USD defaults, 1,000-row retrieval, default asset category, delete/create configuration and policy replacement observed. Module documentation describes default-pass checks and replacement history; check body not inspected in this batch. Transaction atomicity not established. Preserve Book scope and separate metadata from accounting decisions.

| ID | Registered path | Proposed acceptance contract |
|---|---|---|
| FC-223 | `src/standards/adoption/jurisdiction.rs` | Bind adoption to jurisdiction, authority instrument, entity scope and edition; conflicting claims remain candidates. |
| FC-224 | `src/standards/adoption/mod.rs` | Expose adoption queries without asserting legal applicability. |
| FC-225 | `src/standards/editions/mod.rs` | Expose immutable editions and amendment references. |
| FC-226 | `src/standards/editions/validity.rs` | Separate publication, effective and recorded times; reject invalid intervals. |
| FC-227 | `src/standards/identity/issuers.rs` | Identify issuer by namespace and authority evidence, not display name. |
| FC-228 | `src/standards/identity/mod.rs` | Expose issuer and standard identity types; no implicit alias equivalence. |
| FC-229 | `src/standards/mod.rs` | Facade exposes metadata and evidence only, not accounting policy execution. |
| FC-230 | `src/standards/policy/evidence.rs` | Bind capability evidence to requirement revision, implementation version and scope; absence is unknown. |
| FC-231 | `src/standards/policy/mod.rs` | Expose evidence contracts without issuing compliance verdicts. |
| FC-232 | `src/standards/provisions/mod.rs` | Expose provision references and amendment granularity. |
| FC-233 | `src/standards/provisions/references.rs` | Preserve stable provision identity across editions only with explicit mapping. |
| FC-234 | `src/standards/registry/mod.rs` | Expose snapshot validation and lookup, not persistence. |
| FC-235 | `src/standards/registry/validation.rs` | Reject duplicate conflicting identities, dangling references and invalid dates; preserve unknown fields explicitly. |
| FC-236 | `src/standards/relationships/mod.rs` | Expose typed relationships without assuming equivalence. |
| FC-237 | `src/standards/relationships/supersession.rs` | Supersede only explicitly targeted provisions and intervals; preserve unaffected provisions. |

### Semantic and ownership contract

Publication, adoption, effectiveness, entity applicability, implementation capability and demonstrated compliance are independent. Standards owns issuer/edition/provision identity and adoption evidence; Jurisdiction owns authority claims; Calendar validates time; Security authenticates evidence; Storage persists snapshots; Accounting owns recognition and policy; Compliance assesses evidence; Audit independently assures; Ledger Core commits records. Unknown or unavailable requirements must not produce a passing assessment. Preserve historical configurations and assessments; atomic migration belongs to consuming services. Reference content licensing and redistribution permission must be tracked independently of metadata. No new dependency edges or status promotions.

### Reference verification and pending acceptance

Executed 144 synthetic Python comparisons: 24 permutations of four provision revisions across six effective/recorded cutoff scenarios, compared with explicit expected revision pairs. All passed. The model assumes monotonically numbered revisions and no competing claims; it is not a general adoption engine or Rust test. Pending: partial supersession, conflicting adoption, unknown issuer, missing offline edition, unauthorized evidence, unsupported capability, empty versus unknown requirements, invalid intervals, resource exhaustion, historical replay. All 187 incomplete contracts retain status.


## Retained evidence: specifications/standards/STANDARDS-ADOPTION-CONTRACT.md

# Standards Adoption Contract

Batch 45 — proposed design contract; not implemented or D4-qualified.

## Traceability
CO-09 / DA-19; OVL-074, OVL-149, OVL-154, OVL-187. Existing register identifiers retained. Repository baseline a8b5ac33941a5a008718c45c6771f0d78de503d3; original specialist design blob 15f8923e25d4163a8f2c3c89e8f33e550484bbed; opening sections inspected only.

## Inputs
Issuer identity, edition, provision reference, jurisdiction reference, adoption evidence, valid interval and knowledge cutoff. All references resolve against explicitly supplied immutable snapshots.

## Operation and output
Return edition and adoption evidence separately; preserve supersession and withdrawal; do not decide accounting recognition or legal applicability. Canonical result includes snapshot identifiers, policy edition, provenance and typed status. No network, database writes or implicit wall-clock access.

## Failure contract
Reject unresolved issuer or edition; return ambiguity for overlapping adoption claims; never substitute latest edition. Resource exhaustion returns explicit failure without partial authoritative results; caller supplies resource policy.

## Dependency and ownership
Jurisdiction supplies authority identity; Calendar supplies intervals; Accounting selects applicable policy. No reverse dependency from root into specialist implementation. No new candidate file identifiers allocated by this supplement.

## Acceptance and verification
Test withdrawn edition lookup, conflicting adoption, future publication exclusion and historical replay. Verify canonical bytes across locales and supported platforms, checked resource bounds, and unchanged historical results after snapshot update. Tests are required, not executed.

## Migration gate
Inventory actual consumers, compare complete original specialist design, approve interface and dependency graph, then implement and run conformance tests before retiring any compatibility path.


## Batch 66 — Temporal and historical qualification

TC-05 distinguishes publication, effective date and jurisdiction adoption; retroactive editions require separate as-known and restated views.


## Batch 72 policy qualification
CP-03/04 require explicit edition and scope, never latest substitution. See `assurance/CONFIGURATION-POLICY-EXTENSIBILITY-QUALIFICATION.md`.

## Batch 113 — Standards and adoption interface closure

Fresh evidence: `rust/crates/domains/accounting/src/standards.rs`, blob `e9d3c383d375815a9db61c4bd7807cfec0b557d6`, pinned commit `a8b5ac33941a5a008718c45c6771f0d78de503d3`, first 19,000 characters. Embedded catalogue, empty unknown requirements, IFRS/USD defaults, 1,000-row retrieval, default asset category, delete/create configuration and policy replacement observed. Module documentation describes default-pass checks and replacement history; check body not inspected in this batch. Transaction atomicity not established. Preserve Book scope and separate metadata from accounting decisions.

| ID | Registered path | Proposed acceptance contract |
|---|---|---|
| FC-223 | `src/standards/adoption/jurisdiction.rs` | Bind adoption to jurisdiction, authority instrument, entity scope and edition; conflicting claims remain candidates. |
| FC-224 | `src/standards/adoption/mod.rs` | Expose adoption queries without asserting legal applicability. |
| FC-225 | `src/standards/editions/mod.rs` | Expose immutable editions and amendment references. |
| FC-226 | `src/standards/editions/validity.rs` | Separate publication, effective and recorded times; reject invalid intervals. |
| FC-227 | `src/standards/identity/issuers.rs` | Identify issuer by namespace and authority evidence, not display name. |
| FC-228 | `src/standards/identity/mod.rs` | Expose issuer and standard identity types; no implicit alias equivalence. |
| FC-229 | `src/standards/mod.rs` | Facade exposes metadata and evidence only, not accounting policy execution. |
| FC-230 | `src/standards/policy/evidence.rs` | Bind capability evidence to requirement revision, implementation version and scope; absence is unknown. |
| FC-231 | `src/standards/policy/mod.rs` | Expose evidence contracts without issuing compliance verdicts. |
| FC-232 | `src/standards/provisions/mod.rs` | Expose provision references and amendment granularity. |
| FC-233 | `src/standards/provisions/references.rs` | Preserve stable provision identity across editions only with explicit mapping. |
| FC-234 | `src/standards/registry/mod.rs` | Expose snapshot validation and lookup, not persistence. |
| FC-235 | `src/standards/registry/validation.rs` | Reject duplicate conflicting identities, dangling references and invalid dates; preserve unknown fields explicitly. |
| FC-236 | `src/standards/relationships/mod.rs` | Expose typed relationships without assuming equivalence. |
| FC-237 | `src/standards/relationships/supersession.rs` | Supersede only explicitly targeted provisions and intervals; preserve unaffected provisions. |

### Semantic and ownership contract

Publication, adoption, effectiveness, entity applicability, implementation capability and demonstrated compliance are independent. Standards owns issuer/edition/provision identity and adoption evidence; Jurisdiction owns authority claims; Calendar validates time; Security authenticates evidence; Storage persists snapshots; Accounting owns recognition and policy; Compliance assesses evidence; Audit independently assures; Ledger Core commits records. Unknown or unavailable requirements must not produce a passing assessment. Preserve historical configurations and assessments; atomic migration belongs to consuming services. Reference content licensing and redistribution permission must be tracked independently of metadata. No new dependency edges or status promotions.

### Reference verification and pending acceptance

Executed 144 synthetic Python comparisons: 24 permutations of four provision revisions across six effective/recorded cutoff scenarios, compared with explicit expected revision pairs. All passed. The model assumes monotonically numbered revisions and no competing claims; it is not a general adoption engine or Rust test. Pending: partial supersession, conflicting adoption, unknown issuer, missing offline edition, unauthorized evidence, unsupported capability, empty versus unknown requirements, invalid intervals, resource exhaustion, historical replay. All 187 incomplete contracts retain status.


## Retained evidence: assurance/STANDARDS-ADOPTION-INTERFACE-CLOSURE.md

# Standards and adoption interface closure

## Batch 113 — Standards and adoption interface closure

Fresh evidence: `rust/crates/domains/accounting/src/standards.rs`, blob `e9d3c383d375815a9db61c4bd7807cfec0b557d6`, pinned commit `a8b5ac33941a5a008718c45c6771f0d78de503d3`, first 19,000 characters. Embedded catalogue, empty unknown requirements, IFRS/USD defaults, 1,000-row retrieval, default asset category, delete/create configuration and policy replacement observed. Module documentation describes default-pass checks and replacement history; check body not inspected in this batch. Transaction atomicity not established. Preserve Book scope and separate metadata from accounting decisions.

| ID | Registered path | Proposed acceptance contract |
|---|---|---|
| FC-223 | `src/standards/adoption/jurisdiction.rs` | Bind adoption to jurisdiction, authority instrument, entity scope and edition; conflicting claims remain candidates. |
| FC-224 | `src/standards/adoption/mod.rs` | Expose adoption queries without asserting legal applicability. |
| FC-225 | `src/standards/editions/mod.rs` | Expose immutable editions and amendment references. |
| FC-226 | `src/standards/editions/validity.rs` | Separate publication, effective and recorded times; reject invalid intervals. |
| FC-227 | `src/standards/identity/issuers.rs` | Identify issuer by namespace and authority evidence, not display name. |
| FC-228 | `src/standards/identity/mod.rs` | Expose issuer and standard identity types; no implicit alias equivalence. |
| FC-229 | `src/standards/mod.rs` | Facade exposes metadata and evidence only, not accounting policy execution. |
| FC-230 | `src/standards/policy/evidence.rs` | Bind capability evidence to requirement revision, implementation version and scope; absence is unknown. |
| FC-231 | `src/standards/policy/mod.rs` | Expose evidence contracts without issuing compliance verdicts. |
| FC-232 | `src/standards/provisions/mod.rs` | Expose provision references and amendment granularity. |
| FC-233 | `src/standards/provisions/references.rs` | Preserve stable provision identity across editions only with explicit mapping. |
| FC-234 | `src/standards/registry/mod.rs` | Expose snapshot validation and lookup, not persistence. |
| FC-235 | `src/standards/registry/validation.rs` | Reject duplicate conflicting identities, dangling references and invalid dates; preserve unknown fields explicitly. |
| FC-236 | `src/standards/relationships/mod.rs` | Expose typed relationships without assuming equivalence. |
| FC-237 | `src/standards/relationships/supersession.rs` | Supersede only explicitly targeted provisions and intervals; preserve unaffected provisions. |

### Semantic and ownership contract

Publication, adoption, effectiveness, entity applicability, implementation capability and demonstrated compliance are independent. Standards owns issuer/edition/provision identity and adoption evidence; Jurisdiction owns authority claims; Calendar validates time; Security authenticates evidence; Storage persists snapshots; Accounting owns recognition and policy; Compliance assesses evidence; Audit independently assures; Ledger Core commits records. Unknown or unavailable requirements must not produce a passing assessment. Preserve historical configurations and assessments; atomic migration belongs to consuming services. Reference content licensing and redistribution permission must be tracked independently of metadata. No new dependency edges or status promotions.

### Reference verification and pending acceptance

Executed 144 synthetic Python comparisons: 24 permutations of four provision revisions across six effective/recorded cutoff scenarios, compared with explicit expected revision pairs. All passed. The model assumes monotonically numbered revisions and no competing claims; it is not a general adoption engine or Rust test. Pending: partial supersession, conflicting adoption, unknown issuer, missing offline edition, unauthorized evidence, unsupported capability, empty versus unknown requirements, invalid intervals, resource exhaustion, historical replay. All 187 incomplete contracts retain status.


## Retained evidence: assurance/STANDARDS-ORIGINAL-CLOSURE-REVIEW.md

# Batch 81 — Standards original closure review

Proposed dispositions only. Pinned commit a8b5ac33941a5a008718c45c6771f0d78de503d3.

## Evidence
- common/standards/STANDARDS-DESIGN.md blob 15f8923e25d4163a8f2c3c89e8f33e550484bbed: opening 14,000 characters and heading inventory (65 numbered sections) reviewed. Independent package proposal remains subject to collective package approval.
- domains/accounting/src/standards.rs blob e9d3c383d375815a9db61c4bd7807cfec0b557d6: selected source excerpts confirm embedded JSON catalogue parsed through OnceLock, empty-list fallback, delete/create configuration and policy replacement, and deletion of prior organisation compliance checks before storing new ones. Transaction boundaries not established by excerpts. Original design reports default pass semantics; full check body still requires review.
- domains/accounting/src/measures.rs blob dc3b7145293f51943be5b280100db4183e46ec63: opening source confirms six source kinds, three measurement units, 5000-row default installation scan and silent zero fallback on malformed document/tax amounts. These are Accounting/Units migration concerns, not Standards algorithms.

## Existing finding review scopes
Retain CO-09 / DA-19 and existing links in STANDARDS-ADOPTION-CONTRACT.md. Proposed dispositions do not supersede original finding text.
| ID | Proposed contribution | Evidence required |
|---|---|---|
| OVL-074 | Edition-aware standards references and adoption metadata; Accounting owns interpretation. | Verify actual framework consumers and requirement coverage. |
| OVL-149 | Versioned requirement references and explicit capability evidence, not catalogue presence. | Map applicable provisions to owning implementations and independent tests. |
| OVL-154 | Standards supplies adoption evidence; Taxation owns enacted rules and Accounting tax recognition. | Verify tax policy selection and historical adoption evidence. |
| OVL-187 | Standards references measurement requirements; Valuation and Financial Math own model computation, Accounting owns selection. | Verify model version, inputs, policy and reproducibility. |

## Contract refinement
Separate issuer, standard, edition, amendment, provision, adoption and implementation capability identities. Store immutable revisions with effective and recorded intervals, source digest and distribution rights. Adoption is scoped by authority, entity class and period; publication is not adoption. Partial supersession preserves unaffected provisions. Return unknown, unavailable, ambiguous or conflicting evidence explicitly. A capability claim must bind provision revision, implementation revision, supported scope and verification evidence; catalogue presence is never compliance. Compliance owns assessment records, Audit owns independent assurance, Accounting owns policy and recognition. No reverse domain imports, no duplicate ledger or accounting engine. Licensed normative text is distributed only with rights; metadata and permitted references may be retained separately. No new FCs or edges admitted.

## Acceptance vectors (not executed)
| Case | Expected |
|---|---|
| Unknown standard vs known edition with no applicable provisions | Distinct typed outcomes |
| Published edition not yet adopted | No automatic applicability |
| Partial amendment | Unaffected provisions remain resolvable |
| Retroactive adoption recorded after knowledge cutoff | Excluded from as-known view; restated view explicitly labelled |
| Conflicting adoption claims | Conflict or explicit policy resolution, never input-order selection |
| Requirement with no test evidence | Unverified, never pass by absence |
| Repeat compliance assessment | Previous evidence preserved by owning domain |
| Offline missing edition | Unavailable, no latest substitution |
| Restricted normative text | No unauthorised redistribution |
| Registry update | Historical report references remain reproducible |

## Remaining prerequisites
18 candidate FCs require individual binding. Full clause comparison, catalogue asset audit, full compliance evaluation body review, consumer inventory, package approval, rights verification and executable qualification remain open. See EDITION-AND-ADOPTION.md and STANDARDS-ADOPTION-CONTRACT.md. No source modification or D4 promotion.


## Closure status
Existing work consolidated; original feature confirmation remains partial. Verify missing original features only, qualify shared types and rights, resolve normative conflicts collectively. No implementation or D4 claim.


## B295 — targeted original feature confirmation

Source: pinned commit 20489782b237c1f0b01303cb5a7a3be3f03eb7d7, blob 15f8923e25d4163a8f2c3c89e8f33e550484bbed, characters 14001–29000 of 114009. The following is an additive semantic disposition, not approval of the original proposed separate package or physical source tree. Existing FC contracts take precedence.

### Coverage and issuer metadata
Support data-driven families for financial and public-sector accounting, Islamic finance, audit, assurance, ethics, sustainability, reporting, economic statistics, currency, instruments, messaging, industrial classification, trade, measurement, quality, environment, security, privacy, risk, continuity, compliance management, assets, occupational safety, records, accessibility, internet, cryptography, exchange, national, private and future standards. Catalogue coverage is not certification. Preserve issuer succession, renaming, transfer and cessation. Issuer, publisher, maintenance agency, endorsement and accreditation roles must be distinguishable. No fixed issuer enumeration or consumer registration.

### Original feature disposition (proposed, no new FCs)
| Original feature group | Canonical owner |
|---|---|
| Identity, authority roles, family/series/collection/framework identity | FC-227 |
| Designation, title, abstract, purpose, scope, exclusions, normative and publication status | FC-235 registry records; FC-233 references |
| Edition/revision/version labels, publication history, language editions, official source and document digest references | FC-226, FC-235; shared integrity and locale providers |
| Document part/chapter/section/clause/subclause/paragraph/appendix/annex/footnote/table/figure locators | FC-233 |
| Obligation, prohibition, recommendation, permission, conditions, exceptions, alternatives, requirement groups, evidence expectations | FC-233 semantic references; FC-230 evidence; no compliance execution |
| Normative/informative terminology and scoped definitions | FC-233; no duplicate taxonomy engine |
| Normative/informative, dated/undated and unresolved references | FC-233 |
| Supersedes, replaces, amends, corrects, supplements, depends on, interprets, adopts, derives from, equivalent to, conflicts with | FC-237; adoption evidence FC-223 |
| Corrigenda, addenda, supplements, affected provisions and consolidation plans | FC-237 |
| Interpretations, guidance, explanatory material, FAQ and authoritative status | FC-233, FC-235 |
| Proposal, consultation, draft, approval, publication, effectiveness, early adoption, transition, reaffirmation, deprecation, withdrawal, replacement | FC-226; FC-223 for adoption |
| Jurisdiction/entity/industry/activity/reporting/time scopes, exemptions, exclusions, conditional applicability and missing context | FC-223 and FC-230 evidence only |
| Endorsement, incorporation, national/regional adaptation, partial/modified adoption | FC-223 |

### Additional acceptance rules
- A dated reference selects its pinned edition; an undated reference requires an explicit resolution policy and cutoff, never implicit latest substitution. Persist the resolved revision and evidence.
- Structural locators are scoped to a document revision; repeated clause numbers across editions are not identity equivalence.
- Informative guidance and normative obligations remain distinct. Interpretation authority and scope are recorded, not inferred from document title.
- A consolidation plan records amendment order, affected provisions and unresolved conflicts; no automatic precedence based on ingestion order.
- Draft, published, effective, withdrawn and adopted states are independently represented; early adoption requires explicit evidence.
- Preserve publication language and source digest references without duplicating shared localization or cryptographic implementations.
- Preserve missing applicability context as unknown; no legal, accounting or compliance decision is made here.

Verification vectors: issuer rename preserves identity; identical clause labels in different revisions remain distinct; undated reference without policy is unresolved; informative guidance cannot become mandatory by default; conflicting amendments produce explicit conflict; partial adoption preserves exclusions; draft publication does not establish effectiveness. These are design tests, not executed Rust tests.

Remaining confirmation starts at character 29001. Shared provider qualification, physical placement, licensing and collective approval remain open. No new dependency edges, Rust admissions or implementation readiness claims.


## B296 — targeted feature disposition: profiles, capabilities and registry

Confirmed against pinned commit 20489782b237c1f0b01303cb5a7a3be3f03eb7d7, blob 15f8923e25d4163a8f2c3c89e8f33e550484bbed, characters 29001–44000 of 114009. Retain existing canonical contracts; the original proposed physical tree is not admitted.

| Feature family | Proposed semantic owner |
|---|---|
| Adoption exceptions, transitions and history | FC-223, FC-226 |
| Profile identity, revision, scope, baseline, inclusion/exclusion, mandatory/optional requirements, alternatives, inheritance and composition | FC-230; identity FC-227; validation FC-235 |
| Precedence, authority, specificity, explicit override and conflict sets | FC-230 evidence only; applicable domain decides legal effect |
| Standard, edition and requirement mappings, equivalence, partial equivalence, differences and gaps | FC-237; generic mapping mechanisms reused subject to qualification |
| Capability manifests, component/version references, supported and unsupported scopes, limitations, verification status and coverage | FC-230 |
| Conformance claims, assessment, certification and attestation references | FC-230; assessment and assurance remain external |
| National adaptations and deviations, custom standards and profiles | FC-223, FC-235, FC-227 |
| Historical editions, requirements, adoptions, profiles and capabilities | FC-226 |
| Official/unofficial translations and provenance | FC-235 metadata; shared locale provider |
| Discovery by designation, issuer, family, edition, jurisdiction, capability and relationship | FC-235 semantic query contract; generic search provider pending |
| Registry indexes, immutable snapshots, comparison, retention and overlays | FC-235; external persistence and activation |
| Provenance, source conflict, rights and licensing | FC-235; shared evidence contracts |
| Canonical representation, digest, signature envelope | Wire and shared integrity providers; no duplicate crypto |
| JSON, CSV, XML, OSCAL metadata and schema versions | Wire/adapters; Standards semantic validation |
| Legacy keys, catalogue, requirement and profile migration | FC-235 semantic mapping candidate; preserve original evidence |
| Update packages, delta, staging, activation, rollback and recovery | FC-235 validation; external transactional infrastructure |
| Missing, outdated, conflicting, unsupported and licensing diagnostics | Typed semantic diagnostics under existing owners |

### Profile and capability correctness
A profile is an immutable scoped composition, not a certification. Resolve inheritance iteratively with cycle detection and WorkBudget; preserve source revision and explicit exclusions. Conflicting mandatory requirements remain a conflict unless an authorized, versioned precedence rule resolves them. Specificity alone cannot establish legal priority. Mappings are directional and evidence-bound; partial equivalence cannot establish complete conformance. Capability composition must retain unsupported scopes and limitations; a missing test is not a successful test. Certification and attestation references require issuer, scope, validity and evidence; the registry does not issue certificates. No consumer-specific registration.

### Data and verification disposition
Original family-specific source modules become validated reference data by default; specialist parsing requires separate admission. Preserve logical data families for authorities, accounting, auditing, sustainability, statistics, finance, reporting, management, security/privacy, technical standards, adoption, mappings, profiles, capability schemas, history, localisation, schemas, snapshots, manifests and licenses. Geographic indexes reference canonical records. Rights to reproduce, distribute, translate and access are distinct. No new physical paths approved.

Retain original test families for identity, authorities, families, definitions, editions, publications, structure, requirements, references, relationships, amendments, interpretations, lifecycle, applicability, adoption, profiles, precedence, mappings, capabilities, conformance, national/custom/history/localisation, discovery/search, registry/validation/provenance/licensing/integrity/interoperability/compatibility/updates/recovery/completeness/concurrency/property/fuzz/offline/scale/integration. Ten benchmark families: standard lookup, edition resolution, requirement lookup, applicability, adoption, relationship traversal, profile resolution, capability resolution, registry loading, concurrent readers. Measure pinned dataset and hardware, memory and concurrency; no fabricated throughput claims.

Regression obligations: cyclic profile inheritance rejected; incompatible mandatory requirements unresolved; partial mapping never establishes equivalence; unsupported capability scope retained; expired attestation not current; unauthorized translation not bundled; failed activation preserves previous snapshot; private overlay cannot overwrite official identity; budget exhaustion typed; legacy unmapped key preserved. Tests specified, not executed.

Remaining source confirmation starts at 44001. Shared provider qualification, physical placement, rights verification and collective approval remain open. No new FCs, dependency edges or Rust admissions.


## B297 — Targeted original feature confirmation (44001–59000)
Source: pinned commit 20489782b237c1f0b01303cb5a7a3be3f03eb7d7, blob 15f8923e25d4163a8f2c3c89e8f33e550484bbed. Existing canonical contracts prevail; following are semantic requirements, not new exports or admissions.

FC-227 preserves StandardId, StandardFamilyId, AuthorityId, EditionId, RevisionId, PublicationId, AmendmentId, RequirementId, ClauseId, InterpretationId, AdoptionId, ProfileId, CapabilityId and SnapshotId concepts, with ownership of shared identity machinery external to specialist. External designations are issuer-scoped; year is not effective date; version labels are authority-defined, not necessarily SemVer. Preserve lexical designation and source location.

FC-233 original StandardReference fields standard, edition, revision; StandardDefinition identity, authority, designation, title, family, scope, provenance (definition ownership FC-235); StandardEdition identity, standard, version, publication, lifecycle, effective_period (FC-226); RequirementReference standard, requirement, locator; StandardRequirement identity, reference, normative_level, applicability, exceptions, provenance. Validated construction, typed internal representations, approved extension preservation and Wire encoding. Exact type qualification remains collective. Arbitrary documented structural nesting with WorkBudget; preserve part/chapter/section/clause/subclause/paragraph/requirement/reference/definitions/appendices/normative and informative annexes/bibliography. No fixed nesting count.

Nine normative categories: mandatory, prohibition, recommendation, permission, conditional, alternative, exception, informative, unknown. Authority-specific drafting conventions govern SHALL/MUST/SHOULD/MAY. Preserve licensed references without reproducing restricted text. Six reference kinds: dated normative (pinned edition), undated normative (issuer rule), informative, clause, historical, unresolved. Never default undated to latest without evidence.

FC-237 distinguishes amendment, corrigendum, addendum, interpretation, consolidated edition, replacement and reaffirmation. Preserve applicable change set and scope, reject conflicting change sequence unless explicit resolution. Locally composed metadata must not be represented as official consolidated publication. Lifecycle authority-specific, missing history explicit, draft never automatically mandatory.

FC-226 ten temporal properties: approval, publication, effectiveness, early adoption, mandatory adoption, transition interval, amendment effectiveness, withdrawal, knowledge time, assessment. Shared temporal primitives; effective and knowledge cutoffs independently pinned. Later correction cannot rewrite original decision evidence.

FC-223/230 original ApplicabilityContext jurisdiction, entity, activity, effective_at, reporting_scope; generic opaque scope references, no consumer imports. Context may also include industry, public accountability, contractual commitments, regulatory status and exemptions. Nine outcomes: applicable, not applicable, conditional, optional, exempt, transitional, conflicting, indeterminate, unsupported. Declared metadata and structural predicates only; specialist interpretation external. No evidence of adoption is not evidence of non-adoption. Preserve identical, modified, partial, delayed adoption, endorsement, incorporation by reference, exemption and withdrawal with original edition linkage. Worldwide coverage data-driven; country or Book alone never determines framework. Profiles versioned and composable across independent authorities; preserve scope and identities.

Regression obligations: identical designation across issuers distinct; publication year not effective date; non-SemVer edition accepted under issuer policy; deep nesting bounded by explicit budget; unknown normative status retained; undated reference without rule unresolved; local consolidation not official; later correction reproducible at earlier knowledge cutoff; optional versus exempt distinct; missing context indeterminate; partial adoption retains exclusions; multi-authority profile preserves identity. Tests specified, not executed. No new FCs, dependency edges or Rust admissions. Next source confirmation offset 59001 of 114009. Dataset rights and collective qualification remain open.


## B298 — Remaining original feature confirmation and handoff candidate
Source: pinned commit 20489782b237c1f0b01303cb5a7a3be3f03eb7d7, blob 15f8923e25d4163a8f2c3c89e8f33e550484bbed. Visible source ranges 59001–89000 and 104001–114009, plus visible latter portion of 89001–104000. Earlier multi-read output truncated part of 89001–104000; recover that portion before declaring complete source confirmation. Existing FCs and approved interfaces prevail.

FC-230: simultaneous independent profiles, explicit sourced precedence, conflict sets, resolution context/result and override references; no universal newest/international precedence. Capability states registered, analysed, designed, partially implemented, implemented, tested, independently verified, unsupported, deprecated require distinct evidence. Original capability fields component, component_version, requirement, status, supported_scope, limitations, evidence; opaque component reference, no hardcoded registrations. Coverage denominator pinned to requirement set, edition, scope, exclusions and verification basis; mandatory prerequisite failure cannot be masked by aggregate percentage. Support, verification, conformance, organisational compliance, certification and audit opinion distinct. No automatic claims. FC-237 mappings distinguish exact, partial, broader, narrower, conflicting and unmapped; no inferred compliance or duplicated graph engine.

FC-235: six registry scope layers international, regional, national, industry, organisation, book are generic namespaces, not precedence. Six access models public metadata, openly licensed, copyright restricted, organisation licensed, restricted translation, unknown licence; unknown rights deny redistribution. Ten provenance properties issuer, publication, edition, structural locator, source location, acquisition date, verification status, digest where available, licence, supersession. Official, authorised, unofficial, independent summary and machine translation distinct; fallback display never changes normative source. Seven interchange formats JSON, CSV, XML, NISO STS, OSCAL, JSON-LD, URI references; encoding and specialist processing external. Search by designation, authority, title, requirement, edition, jurisdiction, lifecycle, profile and capability; exact identity distinct from ranked discovery.

Offline installed lookup, historical edition, requirement, profile, capability, adoption, custom registration, import and verification with trust material; acquisition may be online or offline import; restricted publication access depends on rights and availability. Installed freshness distinct from validity and regulatory completeness. Ten update stages acquisition, source/rights verification, integrity/authentication, identity/edition/requirement validation, reference/relationship/adoption validation, impact identification, immutable candidate, external transactional activation, retention/recovery, external event notification. No automatic activation of unsupported behaviour. Seven structural impacts new/revised/withdrawn requirement, new adoption/exemption, replaced edition, revised interpretation. Return affected references and evidence, not consumer-specific execution. Historical, current, restated, comparative and multi-scope reporting references preserved without closure dependency or statutory compliance inference. Extracted designations are candidates, not authoritative evidence; OCR external. Custom standards cannot overwrite official identities or acquire legal status by assertion.

Preserve original M1–M37 migration sequence as evidence, not admission order: governance, consumer audit, foundation reconciliation, identities, acyclic dependencies, authorities, families, editions, structural references, requirements, relationships, amendments, lifecycle, temporal resolution, adoption, applicability, profiles, conflicts, correspondence, capabilities, conformance, snapshots, custom/national, localisation, search, licensing, data acquisition, updates, catalogue migration, Accounting, Compliance/Audit, common foundations, Reporting/statistics, Security/technical, offline/distributed, duplicate retirement, independent verification. Consumer migrations external; no reverse dependency.

Fifteen invariants: identity, edition integrity, history, authority, applicability, adoption, requirements, capability, conformance, licensing, determinism, isolation, security, resilience, nonduplication. Twenty-seven verification suites: identity, authorities, editions, publications, requirements, relationships, amendments, lifecycle, applicability, adoption, profiles, precedence, mappings, capabilities, conformance, history, licensing, registry, integrity, recovery, compatibility, concurrency, property, fuzz, offline, scale, integration. Five 100% targets limited to approved metadata, historical editions, provenance, identifiers and verified capability evidence; eleven zero targets duplicate identities, fabricated requirements, silent replacement, false compliance, unauthorized copyright distribution, namespace overwrite, duplicate accounting/ledger/security engines, unsafe owned Rust, arbitrary count limits. Targets not measured.

Original 22 file contract headings: PURPOSE STATUS SCOPE NON_SCOPE PUBLIC_CONTRACTS DEPENDENCIES INVARIANTS DATA_MODEL ALGORITHMS NORMATIVE_SEMANTICS TEMPORAL_SEMANTICS ERROR_SEMANTICS SECURITY CONCURRENCY RESOURCE_MANAGEMENT PROVENANCE LICENSING INTEROPERABILITY COMPATIBILITY VERIFICATION ACCEPTANCE_CRITERIA FREEZE_CRITERIA. Preserve original 36 D4 criteria; consumer audit and integration/migration remain external evidence, independent D4 separate from design freeze. Original separate package proposal not approved. No new FCs, paths, edges or implementation admission. No tests executed. Remaining truncated source section, collective provider qualification, licensing and owner approval open.


## B299 — Close outstanding Standards source confirmation
Pinned commit 20489782b237c1f0b01303cb5a7a3be3f03eb7d7; blob 15f8923e25d4163a8f2c3c89e8f33e550484bbed; recovered complete range 89001–104000. This closes the truncation recorded in B298. Earlier range coverage is inherited from prior reconciliation records, not independently re-audited here.

### Error semantics (existing owners; no new exported enum approved)
Preserve all 50 original error meanings: UnknownStandard, UnknownAuthority, UnknownFamily, UnknownEdition, UnknownRevision, UnknownPublication, UnknownRequirement, UnknownClause, UnknownAmendment, UnknownInterpretation, UnknownProfile, UnknownAdoption, UnknownCapability; InvalidDesignation, InvalidAuthority, InvalidEdition, InvalidRequirement, InvalidDocumentStructure, InvalidReference, InvalidRelationship, InvalidAmendment, InvalidAdoption, InvalidProfile, InvalidApplicability, InvalidCapability, InvalidConformanceClaim, InvalidEffectivePeriod; DuplicateIdentity, NamespaceConflict, AmbiguousEdition, AmbiguousReference, UnresolvedReference, UnresolvedConflict, ConflictingRequirements, ConflictingAdoptions, UnsupportedRequirement, UnsupportedEdition, MissingApplicabilityContext, MissingVerificationEvidence, MissingReferenceData, StaleReferenceData, WithdrawnStandard, DraftStandard, LicensingRestriction, IntegrityFailure, SignatureVerificationFailure, UnsupportedSchema, RegistryUpdateRejected, ResourceBudgetExceeded, CompatibilityFailure. Typed machine-readable localisable diagnostics; shared errors reused; semantic outcomes remain distinct from operational failures. Missing requirement cannot imply compliance.

### Security and resource obligations
Fourteen original threats and protections: forged package/authenticated verification; false issuer/provenance; requirement substitution/immutable revision and integrity; unauthorized update/external authorization; historical tampering/retention; false compliance/evidence validation; cross-tenant contamination/namespace isolation; malicious references/safe parsing; oversized packages/WorkBudget; unauthorized copyrighted content/rights checks; silent replacement/explicit lifecycle; failed activation/transactional recovery; rollback attack/authorized rollback and anti-rollback policy; conflicting amendments/explicit conflict. External security providers own enforcement and cryptography. All owned Rust forbids unsafe code. Selective loading, bounded snapshot-aware caching, isolated overlays, external sync, staging and recovery, immutable history. No arbitrary counts for standards, authorities, editions, requirements, profiles, amendments, jurisdictions or languages; representation and resource bounds explicit.

### Legacy catalogue disposition (migration evidence only)
Original source identifies rust/crates/domains/accounting/assets/accounting-standards.json. Do not copy wholesale. Six generic metadata families: identity, designation, issuer, publication/edition, effective date, requirement references. Five Accounting-owned families: principles interpretation, measurement basis, consolidation, policy configuration, account mappings. Assessment history remains with responsible assessment owner; implementation verification evidence remains with originating owner. Standards consumes generic evidence references. No Accounting file edits or migration authorization. Preserve compatible API behavior; incorrect automatic compliance claims require documented correction and regression tests, not silent preservation. Basic recognition independent of entitlement; licensed content access subject to rights. New consumer or Book requires no Standards rewrite.

### Handoff checks
Add regression obligations for forged issuer, substituted requirement, malicious locator, cross-scope leakage, rollback without authorization, conflicting amendments, stale vs missing data, unknown licence, unsupported capability, legacy metadata with embedded accounting policy. All specified, not executed. Existing 15 FCs and seven functions prevail. B298 invariants, 27 suites, 16 metrics, 37 phases and 36 original D4 criteria retained. Source confirmation gap closed; specialist consolidation ready for collective review, not freeze or implementation admission. Provider qualification, physical placement, actual rights, independent review and owner approval remain open. No new dependency edges or files. Next specialist Commodities; use ZIP first.
