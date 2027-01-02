## As built, 2026-12-30

This section describes the current code. Everything below it is the earlier design; where it says no Rust file exists, it is out of date.

There is no Rust file for this page. What is built of this part is in `relationships/fulfilment_relationship.rs`; the rest waits for a user that needs it.

<!-- Immutable correction lineage; planned design only, no implementation claimed. -->

# Ownership

This file owns linking qualified predecessor and successor fact revisions.

# Does not own

This file does not own validating the cause or modifying measurements.

# Invariants

Lineage is same-scope and acyclic; it cannot add a second fulfillment for the same corrected fact.

# Integration

~~~text
Qualified fact references
   ↓
Immutable correction lineage
   ↓
Historical reader
~~~

# Scalability

Traverse bounded pages with stable continuations.

# Determinism

Pin recorded times and stable IDs.

# Resource safety

Prevent scope drift and cycles.

# Errors

MissingPredecessor, ScopeConflict and Cycle differ.

# Serialization

Record type, both scoped IDs and edition.

# Testing

**Proposed; NotRun.** Original six and corrected five appear at respective cutoffs, not summed.
