<!-- Exact qualified sample median; planned design only, no implementation claimed. -->

# Ownership

This file owns median over comparable qualified observations.

# Does not own

This file does not own choosing population, benchmarking decisions or imputing.

# Invariants

Order only eligible same-unit observations. Empty is Undefined; approved exact average of middle pair for even samples retains rational result.

# Integration

~~~text
Qualified sample and method edition
   ↓
Exact qualified sample median
   ↓
Descriptive reader
~~~

# Scalability

Use bounded sorting or external paging under caller budget.

# Determinism

Stable ordering and exact unit comparison define the result.

# Resource safety

Budget exhaustion is incomplete, never zero.

# Errors

Undefined, UnitMismatch and BudgetExceeded differ.

# Serialization

Record sample revision, count, exact result, unit and status.

# Testing

**Proposed; NotRun.** Median of [1,3,5] is 3; even [1,4] yields 5/2 under midpoint policy.
