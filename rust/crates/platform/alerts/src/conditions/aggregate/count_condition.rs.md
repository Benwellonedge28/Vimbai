# Ownership

This file owns the integer cardinality of distinct eligible observation IDs. Proposed, not implemented. Target is listed at line 652 of the [pinned Alerts design](../../../ALERTS-DESIGN.md).

# Does not own

This file does not own the [shared eligibility rules](aggregate_evaluation.rs.md), alert admission or delivery.

# Invariants

Count distinct observations, not bytes, deliveries, retries or numeric values. A valid observation whose value is zero still counts. Verified empty coverage produces zero; incomplete coverage never does.

# Integration

~~~text
Qualified aggregate snapshot
   ↓
count condition
   ↓
Like-unit comparator and occurrence owner
~~~

# Scalability

Use a bounded ID index or ordered unique snapshot; approximation is not allowed for this rule kind.

# Determinism

Stable scoped identity, revision and eligibility determine count, independent of ingestion order.

# Resource safety

Store only the necessary identity/evidence references under budget.

# Errors

CoverageUnknown, ObservationConflict, BudgetExceeded.

# Serialization

Exact nonnegative matched_observation_count and coverage reference.

# Testing

**NotRun.** A with value 0, an exact retry of A, and B with value 8 yields count 2. Complete empty means 0, unavailable coverage means unknown.
