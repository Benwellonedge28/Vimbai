# Ownership

This file owns the abstract typed design of `document_requirements` at `src/evidence/documents/document_requirements.rs`, based on `rust/crates/domains/identity/DOMAINS-IDENTITY-DESIGN.md` line 568. DocumentRequirementRef binds an owner-defined requirement edition to an expected document-kind label; applicability/assessment are independent reported states.

# Does not own

The authoritative component retains actual decisions and outcomes. This module has no credentials, identity data, legal decisions, data movement, grants, operational mechanisms, or ability to execute or mutate a record; it does not replace Security, Access Control, Database, Documents, Multimodal or Events.

# Invariants

- A document-kind label can satisfy no requirement solely by being present; requirement owner remains authoritative.
- Owner-attributed observation and a proposed interface description are separate.
- Type labels do not replace the owning contract or imply implemented behavior.

# Integration

```text
synthetic typed owner-observation references
    ↓
document_requirements abstract record interface
    ↓
documentary and design-verification consumer
```

The interface exposes descriptive record metadata and explicit observation states only. No effect-producing call is defined.

# Scalability

No semantic limit is imposed on the number of typed `document_requirements` reference entries. Any actual processing budgets remain with the authoritative owning components; these examples operate on invented descriptors.

# Determinism

For identical opaque reference kinds, editions and reported observations, the result description is identical. Unknown, missing, negative and positive owner observations must remain distinct, and scope differences may not be resolved by display labels.

# Resource safety

Use only synthetic opaque reference labels, with no actual data, credentials, network endpoints, personal attributes or operational state. This design neither performs proof processing nor requests mutation or external communication.

# Errors

Missing scope, absent owner attribution and mismatched editions yield a separate unresolved-description state. An upstream denied or failed outcome remains attributed to that owner; this interface neither issues a decision nor changes an observation.

# Serialization

Illustrative typed fields are precisely the reference, edition, kind and reported-state fields described in Ownership. Retain explicit Unknown distinct from missing and an owner-reported negative state. This document does not establish a wire format or serialize credentials or actual evidence.

# Testing

Proposed synthetic case `ID140B-7548` — NotRun: Synthetic Q1 asks for evidence-kind A and D1 claims A but assessment NotRun; result remains NotRun. Test uses inert typed descriptors only; no runtime behavior, policy or authority result has been executed.


---

## Decision supplement ID146 — proposed owner-local preservation (not adopted)

Predecessor SHA-256: `b616a43120e27e19836545f2c0e793359be3dcfd1ad99062f28780f980e4c270`.
Exact canonical source companion: `rust/crates/domains/identity/src/evidence/documents/document_requirements.rs.md` (revised master line 568).
Proposal basis: `rust/crates/domains/identity/DOMAINS-IDENTITY-DESIGN.md` lines 568,625–645,2743,2513,2779, `rust/crates/domains/identity/DOMAINS-IDENTITY-DESIGN.md` named roles: rust/crates/domains/identity/src/documents/mod.rs (675); rust/crates/domains/identity/src/documents/organisational/constitutional_document.rs (695); rust/crates/domains/identity/src/documents/organisational/incorporation_certificate.rs (693); rust/crates/domains/identity/src/documents/organisational/institutional_document.rs (698); rust/crates/domains/identity/src/documents/organisational/mod.rs (692); rust/crates/domains/identity/src/documents/organisational/operating_licence.rs (697); rust/crates/domains/identity/src/documents/organisational/registration_certificate.rs (694); rust/crates/domains/identity/src/documents/organisational/tax_certificate.rs (696); rust/crates/domains/identity/src/documents/personal/alternative_document.rs (689); rust/crates/domains/identity/src/documents/personal/birth_certificate.rs (687); rust/crates/domains/identity/src/documents/personal/driving_licence.rs (686); rust/crates/domains/identity/src/documents/personal/mod.rs (683); rust/crates/domains/identity/src/documents/personal/national_identity.rs (685); rust/crates/domains/identity/src/documents/personal/passport.rs (684); rust/crates/domains/identity/src/documents/personal/residence_permit.rs (688); rust/crates/domains/identity/src/documents/processing/mod.rs (709); rust/crates/domains/identity/src/documents/supporting/address_evidence.rs (702); rust/crates/domains/identity/src/documents/supporting/employment_evidence.rs (703); rust/crates/domains/identity/src/documents/supporting/mod.rs (701); rust/crates/domains/identity/src/documents/supporting/ownership_evidence_binding.rs (706). Both original master documents remain source references. This supplement proposes a documentary contract; owner approval, compatibility review and actual implementation remain separate.

### Ownership

This file owns the following proposed refinement of its existing documentary role: The existing DocumentRequirementRef holds an owner-defined document-kind; preserve each explicit legacy kind through a versioned mapping rather than a second file/module hierarchy. Mapping entries: passport, national ID, driving licence → Personal identity; birth certificate → Civil identity; residence permit and address-support tenancy/utility → Residency; incorporation certificate and registration certificate → Business identity; government establishment instrument or charter → Institutional identity; tax registration/clearance certificate → Tax identity; employment contract/appointment → Employment; constitution, board resolution or trust deed → Governance; ownership declaration/share register → Ownership; operating licence/official certificate → Regulatory identity; alternative document → configurable Other evidence. Preserve raw source kind identifier and version even when two labels share a category, not a category-only alias. Income and representation retain their Financial identity and Representation roles. Kind meanings, issuer and original document bytes remain Documents-owned. Scope-specific requirement association can use a configured alternative only under authority-supplied policy.

### Does not own

This file does not own authentication credentials, real personal information, legal or operational authority, biometric methods or data, protected record processing, actual screening, payment or accounting effects, active policy/configuration or data mutation. It creates no duplicate authority, new dependency, active route or runtime operation. Existing implementation and prior documentation remain unchanged pending coordinated approval.

### Invariants

Keep original scope, record identity, source revision and independent authority evidence distinguishable. Input synthetic owner-defined kind ref, namespace, source edition, document revision ref, claim scope and requirement edition; output accepted mapping ref or Unknown/Unsupported/Ambiguous, separate applicability and assessment owner evidence. Never infer a document authenticity, subject match, legal status or requirement satisfaction from kind mapping. Unknown, missing, qualified current and historical states remain distinct. No inferred owner result from mere presence of a reference.

### Integration

```text
synthetic owner-attributed observations and exact scoped references
    ↓
evidence/documents/document_requirements preservation observation adapter (proposed)
    ↓
documentary consumer / authorized owner-evidence result
```

Input synthetic owner-defined kind ref, namespace, source edition, document revision ref, claim scope and requirement edition; output accepted mapping ref or Unknown/Unsupported/Ambiguous, separate applicability and assessment owner evidence. Never infer a document authenticity, subject match, legal status or requirement satisfaction from kind mapping. The external authority remains responsible for its own result and any real effect.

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

**Proposed; NotRun.** ID146-DOC-01: given equally categorized synthetic birth and marriage evidence kinds, retain distinct original kind IDs; an unknown alternative kind remains unresolved. A valid-kind label with absent authenticity and requirement results never qualifies evidence; two copies of the same original document cannot count independently. Compare exact record identities, scope, source revision and independent observation state; no runtime or production qualification asserted.
