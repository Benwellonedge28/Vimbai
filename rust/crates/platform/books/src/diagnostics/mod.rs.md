# Ownership

This file owns the Book-local administrative inspection report and unresolved-scope status descriptor boundary. The [owning design](../../BOOKS-DESIGN.md) declares the exact module directory at line 321. The design gives no more granular child inventory. This is the approved design-only module entry contract, establishing an administrative record boundary without inventing nested files.

# Does not own

This file does not own Book content access, reauthorization, corrective execution, credential handling, protected record retrieval or monitoring of users. Independent owners retain their existing authority and behavior.

# Invariants

A local inspection status must retain its Book-scoped reference, component descriptor, snapshot edition, reported reason and completeness. An absent component report remains explicitly unresolved; an inspection report does not attest Book health, content availability or authorization. Do not infer or reconstruct omitted protected fields.

# Integration

```text
Book component-supplied inspection status records
    ↓
diagnostics module entry
    ↓
Administrative diagnostic summary consumer
```

Importing the module only establishes its interface. It does not cause effects or invoke any external owner.

# Scalability

No semantic limit is imposed on eligible scoped administrative descriptors. A configured work budget bounds read-side report processing, with explicit continuation and incomplete coverage rather than silent truncation.

# Determinism

Identical scope, source revision, independent status observations and completeness yield identical descriptive status with stable reference ordering. Presentation text and arrival order are not evidence identifiers.

# Resource safety

Use Safe Rust and bounded temporary record handling. Preserve existing confirmed reports on cancellation. Process only the redacted administrative descriptors; do not read protected payloads or issue effects.

# Errors

Return typed unknown or incomplete status for absent or insufficient owner evidence. Distinguish malformed or unsupported descriptors. Never imply successful authorization or execution from metadata.

# Serialization

Version `inspection_ref, book_scope_ref, component_ref, inspected_edition, reported_reason, completeness, outcome_status` as the descriptive record boundary. Preserve scope and edition and distinguish missing, explicit unknown and confirmed status. No private payload or credential serialization.

# Testing

**Proposed acceptance (NotRun):** Given a toy Book B with inspection I at revision R1, component descriptors C1 and C2, and a completed component report for C1 only, display C1 complete, C2 unresolved and overall report incomplete. A synthetic private note in test input is absent from output. No corrective action, content access, or Book state change.

This specification does not claim executed tests, runtime verification, or protected authorization.

## As built, 2027-01-02

Built in `mod.rs`. Tested by `a_missing_report_is_not_a_good_one`.
