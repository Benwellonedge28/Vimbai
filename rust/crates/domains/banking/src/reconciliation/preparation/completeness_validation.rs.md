<!-- Separate complete from partial; planned design only, no implementation claimed. -->

# Ownership

This file owns Covered source extent.

# Does not own

This file does not own Declaring funding availability.

# Invariants

Verify every required page under same cursor cut; cancellation remains partial.

# Integration

~~~text
Frozen statement population
   ↓
Separate complete from partial
   ↓
Reconciliation views
~~~

# Scalability

Bound page budgets.

# Determinism

Pin cut and expected scope.

# Resource safety

No zero fallback.

# Errors

CoverageIncomplete.

# Serialization

Observed ranges and missing pages.

# Testing

**Proposed; NotRun.** 501 rows; last page unavailable means incomplete.
