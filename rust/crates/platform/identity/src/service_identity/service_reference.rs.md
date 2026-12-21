# Ownership

This file owns the descriptive design of opaque service-principal descriptor boundary, at the planned owner-local path `src/service_identity/service_reference.rs`. Exact architecture anchor: `rust/crates/platform/identity/PLATFORM-IDENTITY-DESIGN.md` line 1553. The contract concerns fictional opaque reference metadata only.

# Does not own

This document does not own identity proof, authorization, credentials, actual protected information, personal data, governing authority, financial posting, recovery mechanisms or operational processing. Existing authoritative record-kind owners retain responsibility.

# Invariants

- A service label is not operational identity proof, permission or service session.
- Missing provenance is not proof of identity, completion or current validity.
- Descriptive metadata never confers authority.

# Integration

```text
fictional service reference descriptor
    ↓
service reference metadata
    ↓
identity architecture reviewers
```

The diagram is documentary only, not a runtime workflow.

# Scalability

No semantic limit is imposed on service reference descriptions. The document makes no promise about production storage or processing capacity.

# Determinism

The same synthetic description, declared reference kind and edition preserve meaning. Distinct kinds and editions must remain visible rather than merged by display label.

# Resource safety

Invented labels only. No access to databases, personal records, secrets, live identity systems, endpoints, or protected operations is required.

# Errors

Unattributed reference kind, missing source attribution or edition mismatch remains an unresolved documentary observation. It never constitutes a permit, denial, identity determination or implemented failure policy.

# Serialization

Illustrative synthetic metadata: Service-kind reference and fictitious label. These are documentary descriptions, not a new wire or persistence interface.

# Testing

Proposed case `ID139-10863` — NotRun: Mock services S1 and S2 have one display label but distinct opaque references. Workload S1 is not service S1. This is a documentary distinction test, not an authentication, financial or authority test.
