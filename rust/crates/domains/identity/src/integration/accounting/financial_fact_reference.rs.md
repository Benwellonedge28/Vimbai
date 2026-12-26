> **Do not create this Rust file.** It comes from the earlier identity design. [`attributes/economic/financial_relationship_reference.rs`](../../attributes/economic/financial_relationship_reference.rs.md) does this job and must also meet the requirements below.

# Ownership

This file owns the descriptive design of Accounting financial-fact reference boundary, at the planned owner-local path `src/integration/accounting/financial_fact_reference.rs`. Exact architecture anchor: `rust/crates/domains/identity/DOMAINS-IDENTITY-DESIGN.md` line 4762. The contract concerns fictional opaque reference metadata only.

# Does not own

This document does not own identity proof, authorization, credentials, actual protected information, personal data, governing authority, financial posting, recovery mechanisms or operational processing. Existing authoritative record-kind owners retain responsibility.

# Invariants

- A reference to financial evidence does not constitute a financial measurement or proof that a journal was posted. Accounting and Ledger remain authoritative.
- Missing provenance is not proof of identity, completion or current validity.
- Descriptive metadata never confers authority.

# Integration

```text
Accounting financial evidence descriptor
    ↓
financial-fact reference metadata
    ↓
integration documentary design
```

The diagram is documentary only, not a runtime workflow.

# Scalability

No semantic limit is imposed on financial fact references. The document makes no promise about production storage or processing capacity.

# Determinism

The same synthetic description, declared reference kind and edition preserve meaning. Distinct kinds and editions must remain visible rather than merged by display label.

# Resource safety

Invented labels only. No access to databases, personal records, secrets, live identity systems, endpoints, or protected operations is required.

# Errors

Unattributed reference kind, missing source attribution or edition mismatch remains an unresolved documentary observation. It never constitutes a permit, denial, identity determination or implemented failure policy.

# Serialization

Illustrative synthetic metadata: Owner kind, evidence-reference kind and edition label. These are documentary descriptions, not a new wire or persistence interface.

# Testing

Proposed case `ID139-7745` — NotRun: Mock financial fact F1 cites a report edition, while J1 cites a ledger entry. F1 cannot establish J1 commitment merely because both describe the same total. This is a documentary distinction test, not an authentication, financial or authority test.
