<!-- Ledger read evidence; planned design only, no implementation claimed. -->

# Ownership

This file owns Ledger read evidence.

# Does not own

This file does not own source-domain mutation, journal commitment or external publication.

# Invariants

Exclude pending entries and treat gaps as incomplete.

# Integration

~~~text
qualified commit range
   ↓
Ledger read evidence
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

Version ledger ID, sequence range, receipt refs; encode exact values without floats.

# Testing

**Proposed; NotRun.** Fixture: created intent absent commit stays excluded.
