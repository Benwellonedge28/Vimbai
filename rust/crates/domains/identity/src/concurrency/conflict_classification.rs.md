> **Do not create this Rust file.** It comes from the earlier identity design. [`lifecycle/reconciliation/reconciliation_result.rs`](../lifecycle/reconciliation/reconciliation_result.rs.md) does this job and must also meet the requirements below.

# Ownership

This file owns the descriptive design of record-revision conflict description, at the planned owner-local path `src/concurrency/conflict_classification.rs`. Exact architecture anchor: `rust/crates/domains/identity/DOMAINS-IDENTITY-DESIGN.md` line 4579. The contract concerns fictional opaque reference metadata only.

# Does not own

This document does not own identity proof, authorization, credentials, actual protected information, personal data, governing authority, financial posting, recovery mechanisms or operational processing. Existing authoritative record-kind owners retain responsibility.

# Invariants

- A mismatch in revision labels is distinct from contradictory record descriptions; neither classification resolves or changes the actual record.
- Missing provenance is not proof of identity, completion or current validity.
- Descriptive metadata never confers authority.

# Integration

```text
two synthetic record-edition evidence cards
    ↓
conflict category descriptor
    ↓
design review
```

The diagram is documentary only, not a runtime workflow.

# Scalability

No semantic limit is imposed on record conflict descriptions. The document makes no promise about production storage or processing capacity.

# Determinism

The same synthetic description, declared reference kind and edition preserve meaning. Distinct kinds and editions must remain visible rather than merged by display label.

# Resource safety

Invented labels only. No access to databases, personal records, secrets, live identity systems, endpoints, or protected operations is required.

# Errors

Unattributed reference kind, missing source attribution or edition mismatch remains an unresolved documentary observation. It never constitutes a permit, denial, identity determination or implemented failure policy.

# Serialization

Illustrative synthetic metadata: Record reference, compared editions, category label. These are documentary descriptions, not a new wire or persistence interface.

# Testing

Proposed case `ID139-7343` — NotRun: Mock record E1 edition 2 vs edition 3 is an edition mismatch, whereas the two cards at edition 2 with inconsistent kind are a description contradiction. This is a documentary distinction test, not an authentication, financial or authority test.
