# Ownership

This file owns the proposed typed description contract for `subject_account_binding` at `src/integration/platform_identity/subject_account_binding.rs`. Master anchor: `rust/crates/domains/identity/DOMAINS-IDENTITY-DESIGN.md` line 1515, byte-verified against f92f21c. Its abstract metadata interface is `SubjectAccountAssociationDescription {economic_subject_ref, platform_account_ref, source_scope_ref, owner_reported_state}`. Producer: Domain Identity economic subject descriptor and Platform Identity account descriptor. Consumer: Integration description consumer.

# Does not own

The producer retains ownership of authoritative record meaning and result attribution; the consumer owns its own decisions. This reference contract owns no actual credentials, protected data, permission decisions, provider operation, live evidence, communication, database mutation, identity processing or financial activity.

# Invariants

- An attributed association is distinct from equality of identifiers, legal identity, ownership and authentication; no actual linking is performed.
- Missing owner result must be represented explicitly as Unknown, Unresolved or NotRun according to the observation scope; it may not become proof of success.
- No duplicate ownership of either component is introduced.

# Integration

```text
Domain Identity economic subject descriptor and Platform Identity account descriptor
    ↓
subject_account_binding typed descriptive boundary
    ↓
Integration description consumer
```

This diagram describes owner-specific interface metadata and does not perform an integration operation.

# Scalability

No semantic limit is imposed on the number of independent `subject_account_binding` reference descriptions. Any actual storage, runtime, processing and deployment capacity remain governed by their existing component owners, not by a new business-volume ceiling here.

# Determinism

Identical synthetic references, scopes, editions and attributed outcome labels retain exactly the same documentary meaning. Different scopes, editions and absent outcomes must stay distinct even with matching names.

# Resource safety

Only invented descriptor labels are within scope. No real identity, credential, security context, record content, contact, provider address, private evidence, endpoint, or live operation is used. This interface does not obtain access, send information or perform mutation.

# Errors

A missing source owner, unmatched scope or edition, or absent result evidence yields an unresolved descriptive result. A producer-reported negative or Failed status remains attributed to its owner; a consumer must not invent a new decision based on this metadata.

# Serialization

Illustrative fields are the typed reference and state fields named in Ownership. Preserve owner and scope attribution, edition and reported result label including Unknown. No wire encoding, confidential payload or actual storage format is introduced.

# Testing

Proposed case `ID141C-7791` — NotRun: Mock subject E1 and account A1 have association state Pending; no linkage or authority can be inferred. Synthetic interface semantics or benchmark fixture coverage only; no runtime, authority, credential or live operation has been tested.
