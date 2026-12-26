# Ownership

This file owns the design contract for opaque business registration source record reference. The planned source placement is `rust/crates/domains/identity/src/business_identity/registration/registration_evidence.rs`, listed in `rust/crates/domains/identity/DOMAINS-IDENTITY-DESIGN.md` at line 856 (20\. Know Your Business). This companion specifies documentary record semantics only, not active processing or assurance behavior.

# Does not own

This file does not own Platform Identity accounts or credentials, current authentication, permission evaluation, Security decisions, Tenancy grants, external data collection, confidential attribute values, financial posting or evidence validation. It does not create a duplicate repository or an independent source of authority.

# Invariants

- Distinct economic record references retain their source namespace, recorded revision and explicit unresolved status; a reference is not equivalent to proof.
- For this contract: Two registration records cite different namespaces. The source distinctions remain intact.
- Recording a business reference cannot establish operational permission, legal entitlement, or a posted financial effect.

# Integration

```text
economic record source (opaque documentary reference)
    ↓
business_identity/registration/registration_evidence
    ↓
domain identity administrative reference consumer
```

Only existing approved owner contracts may provide the documentary reference. The consumer must not reinterpret it as a current Security decision or as an authoritative financial receipt.

# Scalability

No semantic limit is imposed on the number of independent documentary references for opaque business registration source record reference. Resource capacity is handled by existing owner-managed storage and explicit resource budgets; resource exhaustion does not justify discarding historical entries.

# Determinism

For an identical set of source record references, recorded revisions and explicit unresolved markers, the documentary interpretation does not depend on incidental display labels or arrival order. This does not prescribe an authentication or assessment algorithm.

# Resource safety

Use only opaque references and record annotations; the design requires no original confidential documents, personal identifiers, credentials, external access, network requests or biometric material. No protected fields are to be included in diagnostics.

# Errors

A missing reference remains unresolved, a contradictory source annotation remains disputed, and an unsupported source format remains unqualified. These conditions are distinct from an established source fact; no inferred grant, assurance upgrade or financial result is permitted.

# Serialization

Preserve the reference type, source namespace, original revision, documentary effective and recorded dates where supplied, and unknown/disputed annotations. Reuse canonical Common/date and approved storage contracts, not a newly invented wire schema. Do not serialize raw sensitive source values.

# Testing

Proposed DI138-7331 (NotRun). Fixture: Two registration records cite different namespaces. Expected: The source distinctions remain intact. Check the distinct documentary reference identities and their recorded revisions, not only counts or display strings. No runtime implementation or protected-operation approval is implied by this fixture.


---

## Decision supplement ID146 — proposed owner-local preservation (not adopted)

Predecessor SHA-256: `83a329b59862363067fd40bbfb122efbbecb2a6db240fe3f078a2b38f2886a32`.
Exact canonical source companion: `rust/crates/domains/identity/src/business_identity/registration/registration_evidence.rs.md` (revised master line 856).
Proposal basis: `rust/crates/domains/identity/DOMAINS-IDENTITY-DESIGN.md` lines 856–859,2747, `rust/crates/domains/identity/DOMAINS-IDENTITY-DESIGN.md` named roles: rust/crates/domains/identity/src/kyb/registration/operating_authority.rs (908). Both original master documents remain source references. This supplement proposes a documentary contract; owner approval, compatibility review and actual implementation remain separate.

### Ownership

This file owns the following proposed refinement of its existing documentary role: Preserve separately sourced operating authority alongside registration and incorporation evidence using OperatingAuthorityObservation {business_ref, authority_evidence_ref, issuer_ref, source_revision, reported_scope_ref, valid_interval_ref?, status_ref, owner_result_ref?}. Registration metadata cannot substitute for the separately issued authority. Proposed distinct role fits registration evidence reference; no new policy or licence issuance logic.

### Does not own

This file does not own authentication credentials, real personal information, legal or operational authority, biometric methods or data, protected record processing, actual screening, payment or accounting effects, active policy/configuration or data mutation. It creates no duplicate authority, new dependency, active route or runtime operation. Existing implementation and prior documentation remain unchanged pending coordinated approval.

### Invariants

Keep original scope, record identity, source revision and independent authority evidence distinguishable. Input opaque authority observation and business/registration refs. Output correlated reference with explicit missing/expired/conflicting status and scope; applicable regulatory decision and operational permission remain external. No actual operation, authorization or data disclosure. Unknown, missing, qualified current and historical states remain distinct. No inferred owner result from mere presence of a reference.

### Integration

```text
synthetic owner-attributed observations and exact scoped references
    ↓
business_identity/registration/registration_evidence preservation observation adapter (proposed)
    ↓
documentary consumer / authorized owner-evidence result
```

Input opaque authority observation and business/registration refs. Output correlated reference with explicit missing/expired/conflicting status and scope; applicable regulatory decision and operational permission remain external. No actual operation, authorization or data disclosure. The external authority remains responsible for its own result and any real effect.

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

**Proposed; NotRun.** ID146-KYB-02: registered synthetic business B1 has an expired authority observation A1; registration remains true while current authority unresolved or expired. A2 belongs to different business scope; reject correlation without inferring illegal operation. No external decision is made. Compare exact record identities, scope, source revision and independent observation state; no runtime or production qualification asserted.
