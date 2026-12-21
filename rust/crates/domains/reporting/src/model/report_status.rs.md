<!-- Report phases; planned design only, no implementation claimed. -->

# Ownership

This file owns report phases.

# Does not own

This file does not own source-domain mutation, journal commitment or external publication.

# Invariants

Rendered, reviewed and issued are not interchangeable.

# Integration

~~~text
owner receipts
   ↓
Report phases
   ↓
scoped administrative report consumer
~~~

# Scalability

Bound paged processing by configured resources and scope; continuation stays pinned to the original revision.

# Determinism

Replay the same canonical inputs at the fixed cut; order by stable scoped IDs.

# Resource safety

Use Safe Rust, scoped reads and no external side effects; reject work exceeding the configured budget.

# Errors

Return typed unavailable, conflict or scope denial and preserve existing evidence.

# Serialization

Version status enum, receipt ID; encode exact values without floats.

# Testing

**Proposed; NotRun.** Fixture: rendered-without-issued proof stays unissued.
