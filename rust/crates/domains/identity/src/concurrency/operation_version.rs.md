> **Do not create this Rust file.** It comes from the earlier identity design. [`lifecycle/revisions/revision_guard.rs`](../lifecycle/revisions/revision_guard.rs.md) does this job and must also meet the requirements below.

# Ownership

This file owns the descriptive design of operation-document version label, at the planned owner-local path `src/concurrency/operation_version.rs`. Exact architecture anchor: `rust/crates/domains/identity/DOMAINS-IDENTITY-DESIGN.md` line 4570. The contract concerns fictional opaque reference metadata only.

# Does not own

This document does not own identity proof, authorization, credentials, actual protected information, personal data, governing authority, financial posting, recovery mechanisms or operational processing. Existing authoritative record-kind owners retain responsibility.

# Invariants

- An operation-document edition is distinct from a record revision or evidence of a completed operation.
- Missing provenance is not proof of identity, completion or current validity.
- Descriptive metadata never confers authority.

# Integration

```text
synthetic operation description edition
    ↓
operation version reference
    ↓
compatibility reviewer
```

The diagram is documentary only, not a runtime workflow.

# Scalability

No semantic limit is imposed on operation document editions. The document makes no promise about production storage or processing capacity.

# Determinism

The same synthetic description, declared reference kind and edition preserve meaning. Distinct kinds and editions must remain visible rather than merged by display label.

# Resource safety

Invented labels only. No access to databases, personal records, secrets, live identity systems, endpoints, or protected operations is required.

# Errors

Unattributed reference kind, missing source attribution or edition mismatch remains an unresolved documentary observation. It never constitutes a permit, denial, identity determination or implemented failure policy.

# Serialization

Illustrative synthetic metadata: Operation-document ref and edition label. These are documentary descriptions, not a new wire or persistence interface.

# Testing

Proposed case `ID139-7349` — NotRun: Synthetic operation O1 version 3 and record R1 revision 3 share digits but neither identifies the other or proves execution. This is a documentary distinction test, not an authentication, financial or authority test.
