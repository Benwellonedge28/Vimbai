# Ownership

This file owns the proposed typed description contract for `restoration_binding` at `src/integration/books/restoration_binding.rs`. Master anchor: `rust/crates/domains/identity/DOMAINS-IDENTITY-DESIGN.md` line 1543, byte-verified against f92f21c. Its abstract metadata interface is `BookRestorationObservation {book_ref, snapshot_edition_ref, declared_identity_revision_refs, owner_result_ref?}`. Producer: Books restoration result descriptor. Consumer: Domain Identity historical reference documentation.

# Does not own

The producer retains ownership of authoritative record meaning and result attribution; the consumer owns its own decisions. This reference contract owns no actual credentials, protected data, permission decisions, provider operation, live evidence, communication, database mutation, identity processing or financial activity.

# Invariants

- Restored metadata references do not establish actual content restoration, successful validation or current access.
- Missing owner result must be represented explicitly as Unknown, Unresolved or NotRun according to the observation scope; it may not become proof of success.
- No duplicate ownership of either component is introduced.

# Integration

```text
Books restoration result descriptor
    ↓
restoration_binding typed descriptive boundary
    ↓
Domain Identity historical reference documentation
```

This diagram describes owner-specific interface metadata and does not perform an integration operation.

# Scalability

No semantic limit is imposed on the number of independent `restoration_binding` reference descriptions. Any actual storage, runtime, processing and deployment capacity remain governed by their existing component owners, not by a new business-volume ceiling here.

# Determinism

Identical synthetic references, scopes, editions and attributed outcome labels retain exactly the same documentary meaning. Different scopes, editions and absent outcomes must stay distinct even with matching names.

# Resource safety

Only invented descriptor labels are within scope. No real identity, credential, security context, record content, contact, provider address, private evidence, endpoint, or live operation is used. This interface does not obtain access, send information or perform mutation.

# Errors

A missing source owner, unmatched scope or edition, or absent result evidence yields an unresolved descriptive result. A producer-reported negative or Failed status remains attributed to its owner; a consumer must not invent a new decision based on this metadata.

# Serialization

Illustrative fields are the typed reference and state fields named in Ownership. Preserve owner and scope attribution, edition and reported result label including Unknown. No wire encoding, confidential payload or actual storage format is introduced.

# Testing

Proposed case `ID141C-7757` — NotRun: Mock restoration R1 refers to B1-v1 and R2 B1-v2. R1's reported scope cannot qualify R2. Synthetic interface semantics or benchmark fixture coverage only; no runtime, authority, credential or live operation has been tested.
