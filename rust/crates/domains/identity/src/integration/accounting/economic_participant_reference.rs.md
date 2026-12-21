# Ownership

This file owns the descriptive design of Accounting economic participant reference boundary, at the planned owner-local path `src/integration/accounting/economic_participant_reference.rs`. Exact architecture anchor: `rust/crates/domains/identity/DOMAINS-IDENTITY-DESIGN.md` line 1577. The contract concerns fictional opaque reference metadata only.

# Does not own

This document does not own identity proof, authorization, credentials, actual protected information, personal data, governing authority, financial posting, recovery mechanisms or operational processing. Existing authoritative record-kind owners retain responsibility.

# Invariants

- Economic participant reference is not an authentication principal or a transaction authorization.
- Missing provenance is not proof of identity, completion or current validity.
- Descriptive metadata never confers authority.

# Integration

```text
Accounting participant descriptor
    ↓
economic participant compatibility reference
    ↓
integration design review
```

The diagram is documentary only, not a runtime workflow.

# Scalability

No semantic limit is imposed on participant reference descriptions. The document makes no promise about production storage or processing capacity.

# Determinism

The same synthetic description, declared reference kind and edition preserve meaning. Distinct kinds and editions must remain visible rather than merged by display label.

# Resource safety

Invented labels only. No access to databases, personal records, secrets, live identity systems, endpoints, or protected operations is required.

# Errors

Unattributed reference kind, missing source attribution or edition mismatch remains an unresolved documentary observation. It never constitutes a permit, denial, identity determination or implemented failure policy.

# Serialization

Illustrative synthetic metadata: Owner kind, participant-kind label and opaque synthetic ref. These are documentary descriptions, not a new wire or persistence interface.

# Testing

Proposed case `ID139-7744` — NotRun: Fake participant P1 corresponds to a descriptor and principal P1 corresponds to a different kind; neither is implied by identical characters. This is a documentary distinction test, not an authentication, financial or authority test.
