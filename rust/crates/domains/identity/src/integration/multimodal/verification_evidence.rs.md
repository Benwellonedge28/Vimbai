> **Do not create this Rust file.** It comes from the earlier identity design. [`integration/multimodal/extraction_result_reference.rs`](extraction_result_reference.rs.md) does this job and must also meet the requirements below.

# Ownership

This file owns the proposed typed description contract for `verification_evidence` at `src/integration/multimodal/verification_evidence.rs`. Master anchor: `rust/crates/domains/identity/DOMAINS-IDENTITY-DESIGN.md` line 4756, byte-verified against f92f21c. Its abstract metadata interface is `MultimodalEvidenceBinding {result_ref, evidence_ref, document_edition_ref, owner_reported_state}`. Producer: Multimodal result-evidence descriptor. Consumer: Domain Identity assessment evidence consumer.

# Does not own

The producer retains ownership of authoritative record meaning and result attribution; the consumer owns its own decisions. This reference contract owns no actual credentials, protected data, permission decisions, provider operation, live evidence, communication, database mutation, identity processing or financial activity.

# Invariants

- Multimodal result evidence is not a Domain Identity verification decision; it must remain source and scope attributed.
- Missing owner result must be represented explicitly as Unknown, Unresolved or NotRun according to the observation scope; it may not become proof of success.
- No duplicate ownership of either component is introduced.

# Integration

```text
Multimodal result-evidence descriptor
    ↓
verification_evidence typed descriptive boundary
    ↓
Domain Identity assessment evidence consumer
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

Proposed case `ID141C-7777` — NotRun: Mock X1 scope D1-v1 reports extraction complete; assessment for claim K1 remains NotRun. Synthetic interface semantics or benchmark fixture coverage only; no runtime, authority, credential or live operation has been tested.
