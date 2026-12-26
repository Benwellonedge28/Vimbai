> **Do not create this Rust file.** It comes from the earlier identity design. [`integration/audit/assessment_evidence_reference.rs`](assessment_evidence_reference.rs.md) does this job and must also meet the requirements below.

# Ownership

This file owns the proposed typed description contract for `verification_evidence` at `src/integration/audit/verification_evidence.rs`. Master anchor: `rust/crates/domains/identity/DOMAINS-IDENTITY-DESIGN.md` line 4766, byte-verified against f92f21c. Its abstract metadata interface is `VerificationEvidenceBinding {case_ref, case_edition, assessed_claim_scope_ref, owner_result_ref, reported_status}`. Producer: Domain Identity scoped verification result reference. Consumer: Audit review documentation.

# Does not own

The producer retains ownership of authoritative record meaning and result attribution; the consumer owns its own decisions. This reference contract owns no actual credentials, protected data, permission decisions, provider operation, live evidence, communication, database mutation, identity processing or financial activity.

# Invariants

- Audit evidence attribution and independent audit assurance are separate from identity verification; a favorable claim result cannot expand beyond scope.
- Missing owner result must be represented explicitly as Unknown, Unresolved or NotRun according to the observation scope; it may not become proof of success.
- No duplicate ownership of either component is introduced.

# Integration

```text
Domain Identity scoped verification result reference
    ↓
verification_evidence typed descriptive boundary
    ↓
Audit review documentation
```

This diagram describes owner-specific interface metadata and does not perform an integration operation.

# Scalability

No semantic limit is imposed on the number of independent `verification_evidence` reference descriptions. Any actual storage, runtime, processing and deployment capacity remain governed by their existing component owners, not by a new business-volume ceiling here.

# Determinism

Identical synthetic references, scopes, editions and attributed outcome labels retain exactly the same documentary meaning. Different scopes, editions and absent outcomes must stay distinct even with matching names.

# Resource safety

Only invented descriptor labels are within scope. No real identity, credential, security context, record content, contact, provider address, private evidence, endpoint, or live operation is used. This interface does not obtain access, send information or perform mutation.

# Errors

A missing source owner, unmatched scope or edition, or absent result evidence yields an unresolved descriptive result. A producer-reported negative or Failed status remains attributed to its owner; a consumer must not invent a new decision based on this metadata.

# Serialization

Illustrative fields are the typed reference and state fields named in Ownership. Preserve owner and scope attribution, edition and reported result label including Unknown. No wire encoding, confidential payload or actual storage format is introduced.

# Testing

Proposed case `ID141C-7752` — NotRun: Mock K1 favorable reported result and K2 NotRun under same case; Audit evidence reference remains scoped to K1. Synthetic interface semantics or benchmark fixture coverage only; no runtime, authority, credential or live operation has been tested.
