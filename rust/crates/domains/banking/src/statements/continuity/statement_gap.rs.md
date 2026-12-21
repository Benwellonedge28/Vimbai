<!-- Statement coverage gaps; planned design only, no implementation claimed. -->

# Ownership

This file owns identifying gaps between qualified statement slices.

# Does not own

This file does not own deduplicating entries or posting.

# Invariants

Incomplete statement coverage does not erase valid rows, and equal amounts do not identify equal entries.

# Integration

~~~text
Scoped statement slices
   ↓
Statement coverage gaps
   ↓
Reconciliation reader
~~~

# Scalability

Stream slice references.

# Determinism

Pin interval and original sequence.

# Resource safety

Keep sensitive feed bytes out of diagnostics.

# Errors

Gap, Overlap and Unknown differ from Complete.

# Serialization

Record scoped interval and adjacent slice refs.

# Testing

**Proposed; NotRun.** Two USD20 rows with different IDs survive replay once each while missing continuation stays flagged.
