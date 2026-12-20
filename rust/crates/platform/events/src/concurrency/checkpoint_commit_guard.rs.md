<!-- Checkpoint revision race; planned design only, no implementation claimed. -->

# Ownership

This file owns guard against stale or duplicate checkpoint advancement.

# Does not own

This file does not own claiming effect on redelivery alone.

# Invariants

Lost ACK of effect7 cannot allow checkpoint to advance twice or skip 8.

# Integration

~~~text
Expected revision and consumer effect receipt
   ↓
Checkpoint revision race
   ↓
Checkpoint owner
~~~

# Scalability

Serialize per consumer partition.

# Determinism

Compare version and qualified contiguous range atomically.

# Resource safety

Rejected stale mutation does not change current coverage.

# Errors

StaleCheckpoint, MissingPredecessor.

# Serialization

Store revision and committed receipt reference.

# Testing

**Proposed; NotRun.** Race retries of same receipt 7; one change at most.
