> **Do not create this Rust file.** It comes from the earlier identity design. [`evidence/evidence_type.rs`](../evidence/evidence_type.rs.md) does this job and must also meet the requirements below.

# Ownership

This file owns the descriptive design of document type reference descriptor, at the planned owner-local path `src/documents/document_type.rs`. Exact architecture anchor: `rust/crates/domains/identity/DOMAINS-IDENTITY-DESIGN.md` line 3811. The contract concerns fictional opaque reference metadata only.

# Does not own

This document does not own identity proof, authorization, credentials, actual protected information, personal data, governing authority, financial posting, recovery mechanisms or operational processing. Existing authoritative record-kind owners retain responsibility.

# Invariants

- Document type identifies an owner-defined category and does not establish content validity or economic identity.
- Missing provenance is not proof of identity, completion or current validity.
- Descriptive metadata never confers authority.

# Integration

```text
Documents registry type declaration
    ↓
document type metadata boundary
    ↓
economic identity design reviewers
```

The diagram is documentary only, not a runtime workflow.

# Scalability

No semantic limit is imposed on document type labels. The document makes no promise about production storage or processing capacity.

# Determinism

The same synthetic description, declared reference kind and edition preserve meaning. Distinct kinds and editions must remain visible rather than merged by display label.

# Resource safety

Invented labels only. No access to databases, personal records, secrets, live identity systems, endpoints, or protected operations is required.

# Errors

Unattributed reference kind, missing source attribution or edition mismatch remains an unresolved documentary observation. It never constitutes a permit, denial, identity determination or implemented failure policy.

# Serialization

Illustrative synthetic metadata: Documents owner, type label, edition. These are documentary descriptions, not a new wire or persistence interface.

# Testing

Proposed case `ID139-7483` — NotRun: Mock document labels Contract and Receipt are distinct owner-defined types, even with identical synthetic document names. This is a documentary distinction test, not an authentication, financial or authority test.
