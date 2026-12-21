# Ownership

This file owns the descriptive design of Accounting counterparty reference boundary, at the planned owner-local path `src/integration/accounting/counterparty_reference.rs`. Exact architecture anchor: `rust/crates/domains/identity/DOMAINS-IDENTITY-DESIGN.md` line 1578. The contract concerns fictional opaque reference metadata only.

# Does not own

This document does not own identity proof, authorization, credentials, actual protected information, personal data, governing authority, financial posting, recovery mechanisms or operational processing. Existing authoritative record-kind owners retain responsibility.

# Invariants

- A financial role reference can name a counterparty without establishing a new account or posting; related roles may share one economic subject.
- Missing provenance is not proof of identity, completion or current validity.
- Descriptive metadata never confers authority.

# Integration

```text
Accounting counterparty reference descriptor
    ↓
economic counterparty reference boundary
    ↓
integration design review
```

The diagram is documentary only, not a runtime workflow.

# Scalability

No semantic limit is imposed on counterparty role reference descriptions. The document makes no promise about production storage or processing capacity.

# Determinism

The same synthetic description, declared reference kind and edition preserve meaning. Distinct kinds and editions must remain visible rather than merged by display label.

# Resource safety

Invented labels only. No access to databases, personal records, secrets, live identity systems, endpoints, or protected operations is required.

# Errors

Unattributed reference kind, missing source attribution or edition mismatch remains an unresolved documentary observation. It never constitutes a permit, denial, identity determination or implemented failure policy.

# Serialization

Illustrative synthetic metadata: Accounting owner label, counterparty reference kind and synthetic ref. These are documentary descriptions, not a new wire or persistence interface.

# Testing

Proposed case `ID139-7742` — NotRun: Mock buyer B1 and supplier B1 have the same label but separate role descriptors; neither creates a journal. This is a documentary distinction test, not an authentication, financial or authority test.
