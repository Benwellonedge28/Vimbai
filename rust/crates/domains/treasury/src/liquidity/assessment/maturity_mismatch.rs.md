<!-- Align due dates to pinned fiscal buckets; planned design only, no implementation claimed. -->

# Ownership

This file owns Named timing imbalance.

# Does not own

This file does not own Rollover instruction.

# Invariants

Require exact maturity identity; equal amounts due in different periods do not reconcile.

# Integration

~~~text
Qualified maturity sources
   ↓
Align due dates to pinned fiscal buckets
   ↓
Advisory
~~~

# Scalability

Page ordered maturity.

# Determinism

Pin business calendar.

# Resource safety

No roll forward of debt.

# Errors

BucketConflict.

# Serialization

Source and maturity period.

# Testing

**Proposed; NotRun.** Equal USD100 across periods cannot match.
