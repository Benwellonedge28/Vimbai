# Ownership

This file owns the descriptive design of opaque automation principal descriptor kind, at the planned owner-local path `src/automation_identity/automation_reference.rs`. Exact architecture anchor: `rust/crates/platform/identity/PLATFORM-IDENTITY-DESIGN.md` line 1618. The contract concerns fictional opaque reference metadata only.

# Does not own

This document does not own identity proof, authorization, credentials, actual protected information, personal data, governing authority, financial posting, recovery mechanisms or operational processing. Existing authoritative record-kind owners retain responsibility.

# Invariants

- An automation reference does not establish identity proof, a delegation of authority, a scheduled job, or actual execution.
- Missing provenance is not proof of identity, completion or current validity.
- Descriptive metadata never confers authority.

# Integration

```text
fictional automation component reference
    ↓
automation descriptor boundary
    ↓
identity design reviewers
```

The diagram is documentary only, not a runtime workflow.

# Scalability

No semantic limit is imposed on automation reference descriptions. The document makes no promise about production storage or processing capacity.

# Determinism

The same synthetic description, declared reference kind and edition preserve meaning. Distinct kinds and editions must remain visible rather than merged by display label.

# Resource safety

Invented labels only. No access to databases, personal records, secrets, live identity systems, endpoints, or protected operations is required.

# Errors

Unattributed reference kind, missing source attribution or edition mismatch remains an unresolved documentary observation. It never constitutes a permit, denial, identity determination or implemented failure policy.

# Serialization

Illustrative synthetic metadata: Opaque automation kind and synthetic reference. These are documentary descriptions, not a new wire or persistence interface.

# Testing

Proposed case `ID139-10364` — NotRun: Mock automation A1 and service A1 refer to distinct declared kinds even when their labels match. This is a documentary distinction test, not an authentication, financial or authority test.
