<!-- Reference storage costs; planned design only, no implementation claimed. -->

# Ownership

This file owns Qualify storage burden by ownership and covered interval.

# Does not own

This file does not own Warehouse bookings or rate calculation.

# Invariants

Overlapping billing periods require distinct qualified source evidence

# Integration

~~~text
Warehouse service reference and billing fact
   ↓
Reference storage costs
   ↓
Costing workload
~~~

# Scalability

Process bounded time ranges at pinned cut

# Determinism

Stable intervals and evidence revision

# Resource safety

No arbitrary dates substituted

# Errors

Overlap unresolved if attribution ambiguous

# Serialization

Interval, location ref and exact cost

# Testing

**Proposed; NotRun.** Duplicate storage bill for same interval not counted twice
