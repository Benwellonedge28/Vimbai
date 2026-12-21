# Ownership

This file owns the descriptive design of opaque device descriptor kind, at the planned owner-local path `src/device_identity/device_reference.rs`. Exact architecture anchor: `rust/crates/platform/identity/PLATFORM-IDENTITY-DESIGN.md` line 1574. The contract concerns fictional opaque reference metadata only.

# Does not own

This document does not own identity proof, authorization, credentials, actual protected information, personal data, governing authority, financial posting, recovery mechanisms or operational processing. Existing authoritative record-kind owners retain responsibility.

# Invariants

- A device reference is a documentary label, not fingerprint, physical identifier, trust or permission.
- Missing provenance is not proof of identity, completion or current validity.
- Descriptive metadata never confers authority.

# Integration

```text
fictional device-kind reference
    ↓
device descriptor boundary
    ↓
identity integration designers
```

The diagram is documentary only, not a runtime workflow.

# Scalability

No semantic limit is imposed on device reference descriptions. The document makes no promise about production storage or processing capacity.

# Determinism

The same synthetic description, declared reference kind and edition preserve meaning. Distinct kinds and editions must remain visible rather than merged by display label.

# Resource safety

Invented labels only. No access to databases, personal records, secrets, live identity systems, endpoints, or protected operations is required.

# Errors

Unattributed reference kind, missing source attribution or edition mismatch remains an unresolved documentary observation. It never constitutes a permit, denial, identity determination or implemented failure policy.

# Serialization

Illustrative synthetic metadata: Device-kind label and synthetic reference. These are documentary descriptions, not a new wire or persistence interface.

# Testing

Proposed case `ID139-10481` — NotRun: Mock device D1 and workload D1 share invented characters but remain different kinds. This is a documentary distinction test, not an authentication, financial or authority test.
