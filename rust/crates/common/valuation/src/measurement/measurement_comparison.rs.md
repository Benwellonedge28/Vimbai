<!-- Comparable valuation measurements; planned design only, no implementation claimed. -->

# Ownership

This file owns checking whether two qualified measurement records can be compared.

# Does not own

This file does not own committing adjustments or revaluing holdings.

# Invariants

Value comparison requires matching subject, compatible unit and exact basis; equal nominal numbers alone do not prove parity.

# Integration

~~~text
Qualified valuation result pair
   ↓
Comparable valuation measurements
   ↓
Review and analytics
~~~

# Scalability

Page named comparisons from stable IDs.

# Determinism

Pin cutoffs, exact values and basis editions.

# Resource safety

Keep previous outputs available even if comparison fails.

# Errors

IncomparableBasis and DifferentSubject differ.

# Serialization

Serialize both measurement refs, explicit comparability state and reason.

# Testing

**Proposed; NotRun.** Two equal displayed figures with different stock/quote units cannot carry over or rewrite old measurement.
