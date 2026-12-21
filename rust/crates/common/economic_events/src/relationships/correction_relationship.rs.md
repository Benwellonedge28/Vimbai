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
