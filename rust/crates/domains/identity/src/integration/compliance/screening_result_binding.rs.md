# Ownership

This file owns the proposed typed domain identity reference interface for screening_result_binding at src/integration/compliance/screening_result_binding.rs. Exact revised architecture: rust/crates/domains/identity/DOMAINS-IDENTITY-DESIGN.md line 1556, pinned bytes checked f92f21c. ComplianceScreeningResultReference {result_ref, assessed_scope_ref, policy_edition, owner_reported_status}

# Does not own

This file does not own actual identity data, credentials, protected evidence content, legal or access decisions, authorization, financial effects, active code/configuration, data disclosure, provider operations or live workload execution. Domain Identity owns economic identity descriptor meaning; relevant authoritative owners retain their actual decisions and behavior.

# Invariants

- Compliance owns screening results; Identity may not interpret adverse findings, score or grant permissions.
- Scope, reference kind, edition and owner attribution remain explicit.
- Documentary qualification is not implementation, successful test execution or authority.

# Integration

```text
synthetic owner-attributed reference description
    ↓
screening_result_binding abstract domain-specific interface
    ↓
design review/evidence consumer
```

No actual operation or real data processing is specified.

# Scalability

No semantic limit is imposed on the number of typed scope-specific screening_result_binding descriptions. Existing resource governance belongs to Runtime/Database and actual owning components.

# Determinism

Equal synthetic reference metadata and owner-observation states retain meaning. Missing, Unknown, NotRun and reported outcomes stay distinct; unlike scope or edition may not merge merely because a label matches.

# Resource safety

Only invented descriptor labels, no personal records, real identifiers, credential material, actual evidence, authority operations, private information, network endpoints, live queries or external communication.

# Errors

Missing owner attribution, mismatched scope/edition, absent or unsupported observation is a separate unresolved descriptor state. Retain an upstream negative result as an observation, not a new governance decision.

# Serialization

Illustrative typed fields in Ownership are metadata-reference, scope, edition and reported-state descriptions. Preserve absent versus explicit Unknown. No credential, actual record, wire or persistence format defined.

# Testing

Proposed synthetic case ID144-7764 — NotRun: Mock result R1 scope S1 unknown and R2 another scope favorable, neither result can transfer. No actual identity, protected operation or runtime behavior tested.


---

## Decision supplement ID146 — proposed owner-local preservation (not adopted)

Predecessor SHA-256: `173b98a882f77ccabbcd40959b82d5c194f68967b9d5439d0dee7506337c2808`.
Exact canonical source companion: `rust/crates/domains/identity/src/integration/compliance/screening_result_binding.rs.md` (revised master line 1556).
Proposal basis: `rust/crates/domains/identity/DOMAINS-IDENTITY-DESIGN.md` lines 1551–1557,2749,2779, `rust/crates/domains/identity/DOMAINS-IDENTITY-DESIGN.md` named roles: rust/crates/domains/identity/src/screening/adverse_information_binding.rs (977); rust/crates/domains/identity/src/screening/false_positive_review.rs (980); rust/crates/domains/identity/src/screening/politically_exposed_person_binding.rs (976); rust/crates/domains/identity/src/screening/potential_match.rs (979); rust/crates/domains/identity/src/screening/sanctions_binding.rs (975). Both original master documents remain source references. This supplement proposes a documentary contract; owner approval, compatibility review and actual implementation remain separate.

### Ownership

This file owns the following proposed refinement of its existing documentary role: Preserve owner-reported screening result categories, reviewed resolution and result freshness through opaque refs rather than implementation. Proposed ScopedScreeningObservation {request_ref, result_ref, external_owner_scope_ref, declared_result_kind_ref, policy_revision_ref, observed_validity_ref, owner_review_ref?, owner_review_result_ref?, owner_reported_state}. Category identifier is a supplied document descriptor, not a person classification or an inferred verdict. Original potential-match and reviewed-result references are distinct; any actual Compliance interpretation remains external.

### Does not own

This file does not own authentication credentials, real personal information, legal or operational authority, biometric methods or data, protected record processing, actual screening, payment or accounting effects, active policy/configuration or data mutation. It creates no duplicate authority, new dependency, active route or runtime operation. Existing implementation and prior documentation remain unchanged pending coordinated approval.

### Invariants

Keep original scope, record identity, source revision and independent authority evidence distinguishable. Input opaque owner result ref, exact purpose/scope and validity; output correlation or Unknown/Mismatch. No list matching, adverse interpretation, profiling, real screening, or AML/payment/access approval. Avoid private identity payloads. Unknown, missing, qualified current and historical states remain distinct. No inferred owner result from mere presence of a reference.

### Integration

```text
synthetic owner-attributed observations and exact scoped references
    ↓
integration/compliance/screening_result_binding preservation observation adapter (proposed)
    ↓
documentary consumer / authorized owner-evidence result
```

Input opaque owner result ref, exact purpose/scope and validity; output correlation or Unknown/Mismatch. No list matching, adverse interpretation, profiling, real screening, or AML/payment/access approval. Avoid private identity payloads. The external authority remains responsible for its own result and any real effect.

### Scalability

No semantic limit is imposed on the number of legitimate scoped reference records by this proposal; bound resource use and work by explicit policy, preserve completeness and cancellation status.

### Determinism

Pin typed record identities, owner evidence revisions, requirement edition and subject/purpose scope; compare identical reference inputs and source snapshots deterministically. Do not infer a result from unavailable external observations.

### Resource safety

Future Safe Rust implementation, bounded reference validation and cleanup; no raw biometric/credential material, protected contents, live data access, external calls or actual state changes in this documentary proposal.

### Errors

Distinguish missing owner result, incompatible scope/revision, ambiguous mapping, unknown required semantics and incomplete work. Preserve original identity and history and return explicit unresolved observation, not success or authorization.

### Serialization

Version only the proposed typed opaque reference record. Retain original owner, scope, identity, edition, attributed result and explicit unknown status; no personal payload, private evidence content, executable instructions or inferred authority.

### Testing

**Proposed; NotRun.** ID146-SCR-01: potential-match observation S1 exists without owner review resolution; no cleared or confirmed classification inferred. Owner result revision S2 arrives with different scope; historical S1 remains distinct, S2 cannot qualify current scope. Compare exact record identities, scope, source revision and independent observation state; no runtime or production qualification asserted.
