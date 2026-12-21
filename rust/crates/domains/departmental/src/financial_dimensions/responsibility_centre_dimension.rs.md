<!-- Independent service and profit-centre dimensions; planned design only, no implementation claimed. -->

# Ownership

This file owns represent qualified linked dimensions with common fact deduplication.

# Does not own

This file does not own duplicating revenue across centre views.

# Invariants

Recognized USD50 shared across service and profit views contributes one owning fact.

# Integration

~~~text
Scoped department link and original qualified revenue reference
   ↓
Independent service and profit-centre dimensions
   ↓
Reporting attribution
~~~

# Scalability

Partition dimension readback by same covered period.

# Determinism

Dedup by authoritative financial fact identity.

# Resource safety

No billing status used as posting.

# Errors

DimensionCoverageUnverified.

# Serialization

Keep multiple permitted dimension views and one source fact ID.

# Testing

**Proposed; NotRun.** Measure service7 and financial50 independently, no double count.
