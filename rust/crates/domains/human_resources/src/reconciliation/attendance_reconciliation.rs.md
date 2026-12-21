<!-- Aggregate equality not attendance equivalence; planned design only, no implementation claimed. -->

# Ownership

This file owns compare independent source, worker, period and assignment refs.

# Does not own

This file does not own correcting or paying based solely on totals.

# Invariants

W1/A1 and W1/A2 same hours remain incompatible scope.

# Integration

~~~text
Approved evidence and candidate workload cut
   ↓
Aggregate equality not attendance equivalence
   ↓
HR verification
~~~

# Scalability

Compare scope IDs then exact durations in bounded groups.

# Determinism

Pin original source revision.

# Resource safety

Don't substitute by numerical hours.

# Errors

ApprovalScopeMismatch.

# Serialization

Retain source IDs, periods and safe discrepancy type.

# Testing

**Proposed; NotRun.** Same aggregate from A2 not accepted under A1.
