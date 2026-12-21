# Ownership

This file owns the proposed typed description contract for `reconciliation_binding` at `src/integration/offline_sync/reconciliation_binding.rs`. Master anchor: `rust/crates/domains/identity/DOMAINS-IDENTITY-DESIGN.md` line 1589, byte-verified against f92f21c. Its abstract metadata interface is `OfflineReconciliationRef {change_ref, compared_revision_refs, reported_result_state}`. Producer: Offline Sync reconciliation observation. Consumer: Domain Identity record-history consumer.

# Does not own

The producer retains ownership of authoritative record meaning and result attribution; the consumer owns its own decisions. This reference contract owns no actual credentials, protected data, permission decisions, provider operation, live evidence, communication, database mutation, identity processing or financial activity.

# Invariants

- Offline Sync owns replication; Domain Identity history is not reconciled merely by transport receipt. No mutation or conflict-resolution algorithm is specified.
- Missing owner result must be represented explicitly as Unknown, Unresolved or NotRun according to the observation scope; it may not become proof of success.
- No duplicate ownership of either component is introduced.

# Integration

```text
Offline Sync reconciliation observation
    ↓
reconciliation_binding typed descriptive boundary
    ↓
Domain Identity record-history consumer
```

This diagram describes owner-specific interface metadata and does not perform an integration operation.

# Scalability

No semantic limit is imposed on the number of independent `reconciliation_binding` reference descriptions. Any actual storage, runtime, processing and deployment capacity remain governed by their existing component owners, not by a new business-volume ceiling here.

# Determinism

Identical synthetic references, scopes, editions and attributed outcome labels retain exactly the same documentary meaning. Different scopes, editions and absent outcomes must stay distinct even with matching names.

# Resource safety

Only invented descriptor labels are within scope. No real identity, credential, security context, record content, contact, provider address, private evidence, endpoint, or live operation is used. This interface does not obtain access, send information or perform mutation.

# Errors

A missing source owner, unmatched scope or edition, or absent result evidence yields an unresolved descriptive result. A producer-reported negative or Failed status remains attributed to its owner; a consumer must not invent a new decision based on this metadata.

# Serialization

Illustrative fields are the typed reference and state fields named in Ownership. Preserve owner and scope attribution, edition and reported result label including Unknown. No wire encoding, confidential payload or actual storage format is introduced.

# Testing

Proposed case `ID141C-7780` — NotRun: Mock receipt R1 TransportAcknowledged, record reconciliation NotRun. Record status remains NotRun. Synthetic interface semantics or benchmark fixture coverage only; no runtime, authority, credential or live operation has been tested.
