# Ownership

This file owns the proposed descriptive domain identity interface at src/evidence/biometric/evidence_reference.rs, exact revised master rust/crates/domains/identity/DOMAINS-IDENTITY-DESIGN.md line 576; master bytes verified f92f21c4bca020860b7ecc05f7cb6133a3fa2a87. OpaqueEvidenceCategoryRef {evidence_kind_ref, owner_reference, revision, attributed_status}

# Does not own

No actual identity information, biometric content or measurement, recognition/matching, liveness method, credential, verification procedure, real evidence handling, permission decision, legal authority, notification, privacy processing, mutation or runtime operation. External owner components remain authoritative; Domain Identity owns descriptor meaning only.

# Invariants

- Reference kind describes a separately owned evidence category only, never biometric template, measurement, value, matching material, person identity or evidence acquisition. A reference does not establish authenticity or verification.
- Owner-attributed outcomes remain scoped to their exact reference, edition and claim context; unknown evidence cannot become successful verification.
- This is documentary design, not an implementation or execution claim.

# Integration

```text
fictional owner-attributed scope and reference label
    ↓
evidence_reference descriptive domain interface
    ↓
design evidence reviewer
```

No actual provider call or real content is processed.

# Scalability

No semantic limit is imposed on the number of scope-qualified reference or observation descriptions. Runtime/Database retains physical resource governance; a documentary interface does not consume actual evidence resources.

# Determinism

Identical synthetic descriptors, kinds, editions, scopes and attributed statuses have the same documentary meaning. Missing, Unknown, NotRun and owner-reported outcomes remain distinct; no conclusion is inferred by equal display label.

# Resource safety

Use only inert invented labels; no real person, biometric data/template/measurement, personal record, credential, actual assessment, private content, live network, collection, access or operation is supplied. No storage, disclosure, processing or deletion occurs.

# Errors

Absent source attribution, mismatched scope or edition, missing observation or unsupported descriptor kind remains explicit unresolved state. A reported negative owner outcome stays scoped and attributed rather than a new determination.

# Serialization

Proposed illustrative fields in Ownership carry reference labels and declared status only, preserving absent versus Unknown and scope/edition. No real biometric/evidence data, credentials, wire or persistence structure is defined.

# Testing

Proposed synthetic case ID145-7533 — NotRun: Mock label E1-v1 category BioRef and E1-v2 category BioRef differ by revision; E1-v2 has no owner observation and remains unqualified. No actual biometric content. Any child-path closure is a separate documentary check, not executed implementation or evidence handling.


---

## Decision supplement ID146 — proposed owner-local preservation (not adopted)

Predecessor SHA-256: `6e6273928710cabe06e460594233d1cf32aae8465625bd3e68d9e22a6cad0d89`.
Exact canonical source companion: `rust/crates/domains/identity/src/evidence/biometric/evidence_reference.rs.md` (revised master line 576).
Proposal basis: `rust/crates/domains/identity/DOMAINS-IDENTITY-DESIGN.md` lines 574–581,621,2742,2752,2779, `rust/crates/domains/identity/DOMAINS-IDENTITY-DESIGN.md` named roles: rust/crates/domains/identity/src/biometric_evidence/collection_authorisation.rs (1270); rust/crates/domains/identity/src/biometric_evidence/processing_purpose.rs (1271). Both original master documents remain source references. This supplement proposes a documentary contract; owner approval, compatibility review and actual implementation remain separate.

### Ownership

This file owns the following proposed refinement of its existing documentary role: Preserve documentary correlation to independent owner-supplied processing-purpose and collection-authorization evidence, not acquisition or processing. Proposed BiometricAuthorityObservation {opaque_category_ref, scope_ref, purpose_ref, external_lawful_basis_reference?, external_authorization_result_ref?, effective_revision_ref, owner_reported_state}. Keep consent reference, legal basis and collection authorization distinct; the applicable authority defines requirements, not Domain Identity. Do not retain raw material or method/measurement information.

### Does not own

This file does not own authentication credentials, real personal information, legal or operational authority, biometric methods or data, protected record processing, actual screening, payment or accounting effects, active policy/configuration or data mutation. It creates no duplicate authority, new dependency, active route or runtime operation. Existing implementation and prior documentation remain unchanged pending coordinated approval.

### Invariants

Keep original scope, record identity, source revision and independent authority evidence distinguishable. Input only opaque synthetic descriptor and external evidence refs; output scoped association or Unresolved. Purpose change requires independently supplied applicable result; do not infer permission from prior verification result, and no actual collection or authorization evaluation. Unknown, missing, qualified current and historical states remain distinct. No inferred owner result from mere presence of a reference.

### Integration

```text
synthetic owner-attributed observations and exact scoped references
    ↓
evidence/biometric/evidence_reference preservation observation adapter (proposed)
    ↓
documentary consumer / authorized owner-evidence result
```

Input only opaque synthetic descriptor and external evidence refs; output scoped association or Unresolved. Purpose change requires independently supplied applicable result; do not infer permission from prior verification result, and no actual collection or authorization evaluation. The external authority remains responsible for its own result and any real effect.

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

**Proposed; NotRun.** ID146-BIO-01: synthetic category E1 has observed provider verification reference and no separately attributed collection-authority result; permission remains unknown. A purpose-A reference cannot qualify purpose-B. No biometric values, methods, real subjects or operations. Compare exact record identities, scope, source revision and independent observation state; no runtime or production qualification asserted.
