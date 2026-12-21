# Ownership

This file owns the descriptive design of evidence-to-document-edition reference, at the planned owner-local path `src/evidence/documents/document_revision_reference.rs`. Exact architecture anchor: `rust/crates/domains/identity/DOMAINS-IDENTITY-DESIGN.md` line 566. The contract concerns fictional opaque reference metadata only.

# Does not own

This document does not own identity proof, authorization, credentials, actual protected information, personal data, governing authority, financial posting, recovery mechanisms or operational processing. Existing authoritative record-kind owners retain responsibility.

# Invariants

- Evidence tied to one document edition cannot be transferred to another solely because the document label matches. Documents owns the actual edition and content.
- Missing provenance is not proof of identity, completion or current validity.
- Descriptive metadata never confers authority.

# Integration

```text
synthetic document evidence card
    ↓
document revision reference
    ↓
evidence review documentation
```

The diagram is documentary only, not a runtime workflow.

# Scalability

No semantic limit is imposed on document-edition evidence references. The document makes no promise about production storage or processing capacity.

# Determinism

The same synthetic description, declared reference kind and edition preserve meaning. Distinct kinds and editions must remain visible rather than merged by display label.

# Resource safety

Invented labels only. No access to databases, personal records, secrets, live identity systems, endpoints, or protected operations is required.

# Errors

Unattributed reference kind, missing source attribution or edition mismatch remains an unresolved documentary observation. It never constitutes a permit, denial, identity determination or implemented failure policy.

# Serialization

Illustrative synthetic metadata: Document reference, edition label and evidence metadata reference. These are documentary descriptions, not a new wire or persistence interface.

# Testing

Proposed case `ID139-7549` — NotRun: Fake evidence E1 names document D1 revision 1, while E2 names D1 revision 2. They remain distinct, and E1 does not qualify revision 2. This is a documentary distinction test, not an authentication, financial or authority test.
