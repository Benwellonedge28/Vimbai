<!-- Accounting input contract; planned design only, no implementation claimed. -->

# Ownership

This file owns Accounting input contract.

# Does not own

This file does not own source-domain mutation, journal commitment or external publication.

# Invariants

Missing or contradictory control basis blocks qualification.

# Integration

~~~text
scoped owner dataset
   ↓
Accounting input contract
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

Version owner rev, exact measure, watermark; encode exact values without floats.

# Testing

**Proposed; NotRun.** Fixture: equal totals but missing owner receipt block.
