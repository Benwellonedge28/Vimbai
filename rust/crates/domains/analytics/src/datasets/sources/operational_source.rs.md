<!-- Operational source adapter; planned design only, no implementation claimed. -->

# Ownership

This file owns operational source adapter.

# Does not own

This file does not own source-domain mutation, journal commitment or external publication.

# Invariants

Only admitted observations captured and no implied posting.

# Integration

~~~text
owner event stream
   ↓
Operational source adapter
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

Version event IDs, owner cut; encode exact values without floats.

# Testing

**Proposed; NotRun.** Fixture: draft status is not committed movement.
