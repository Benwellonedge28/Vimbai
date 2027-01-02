# Ownership

This file owns the Book-local typed outcome classification boundary and reason descriptor for read-side administrative records. The [owning design](../../BOOKS-DESIGN.md) declares the exact module directory at line 322. The design gives no more granular child inventory. This is the approved design-only module entry contract, establishing an administrative record boundary without inventing nested files.

# Does not own

This file does not own Common shared error primitives, credential failure analysis, protected execution, retry decisions, recovery operations, rollback or ledger commitments. Independent owners retain their existing authority and behavior.

# Invariants

Preserve distinct InvalidDescriptor, UnsupportedEdition, IncompleteEvidence and UnknownOutcome categories when the corresponding typed source status is supplied. A classification cannot convert absent evidence into success, grant rights or infer that an operation committed or aborted. Keep the original opaque operation and source edition references.

# Integration

```text
Book component-provided typed outcome metadata
    ↓
errors module entry
    ↓
Book administrative error/status reader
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

Version `operation_ref, book_scope_ref, source_component_ref, observed_edition, error_kind, reason_ref` as the descriptive record boundary. Preserve scope and edition and distinguish missing, explicit unknown and confirmed status. No private payload or credential serialization.

# Testing

**Proposed acceptance (NotRun):** Given toy operation O on Book B with reported UnknownOutcome and prior confirmed edition R1, classify the observation UnknownOutcome, not InvalidDescriptor or Success. The reader preserves O and R1, omits a synthetic private payload and does not create any receipt, retry or new operation.

This specification does not claim executed tests, runtime verification, or protected authorization.

## As built, 2027-01-02

Built in `mod.rs`. Tested by `each_category_keeps_its_own_code_and_an_unknown_outcome_is_never_a_refusal`.
