# Ownership

This file owns the local Book aggregate administrative status and evidence coverage descriptor boundary. The [owning design](../../BOOKS-DESIGN.md) declares the exact module directory at line 319. The design gives no more granular child inventory. This is the approved design-only module entry contract, establishing an administrative record boundary without inventing nested files.

# Does not own

This file does not own User surveillance, collection of private logs, Book contents, raw event payloads, credentials, telemetry transmission, financial totals or accounting evidence. Independent owners retain their existing authority and behavior.

# Invariants

Reported aggregate status counts describe only the declared report scope and observation interval. An incomplete report may expose the observed descriptor count with an explicit incomplete marker, never assert a complete total or healthy Book. Allow only approved non-identifying summary fields; omit arbitrary notes and private payloads.

# Integration

```text
Independently supplied redacted aggregate component status reports
    ↓
observability module entry
    ↓
Book aggregate status summary reader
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

Version `summary_ref, book_scope_ref, observation_interval, source_edition, observed_component_count, coverage_state, completeness` as the descriptive record boundary. Preserve scope and edition and distinguish missing, explicit unknown and confirmed status. No private payload or credential serialization.

# Testing

**Proposed acceptance (NotRun):** Given a toy summary S of Book B with two report pages expected, first page reports three covered components and the second page is absent, output observed count 3 and total coverage Unknown; do not report all components healthy. Synthetic private note is not included. No telemetry transmission, content access or action.

This specification does not claim executed tests, runtime verification, or protected authorization.

## As built, 2027-01-02

Built in `mod.rs`. Tested by `a_partial_count_says_it_is_partial`.
