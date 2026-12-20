<!-- Historical journal dimension context; planned design only, no implementation claimed. -->

# Ownership

This file owns preserve posted journal provenance at original period.

# Does not own

This file does not own reclassifying past journals.

# Invariants

Authorized dimension changes after date cannot change previous posted dimension.

# Integration

~~~text
Original posting receipt and qualified dated mapping
   ↓
Historical journal dimension context
   ↓
Department history
~~~

# Scalability

Lookup immutable links scoped by journal ID.

# Determinism

Read historical dimension effective at posting.

# Resource safety

Never use current manager to derive old journal classification.

# Errors

HistoricalDimensionUnknown.

# Serialization

Store original receipt, scope and prior dimension.

# Testing

**Proposed; NotRun.** Rename manager and verify old posted dimensions unchanged.
