<!-- Measured cost drivers versus equal-share fallback; planned design only, no implementation claimed. -->

# Ownership

This file owns versioned driver source, units, coverage and method reference.

# Does not own

This file does not own owning Costing result, changing prior allocations or posting.

# Invariants

Pin driver source, exact measured units, eligible recipient set and Cutoff. Missing qualified measurement is not inferred from possible department count; equal shares remain separately labelled. Partial Costing result is incomplete for the full pool.

# Integration

~~~text
Approved pool and qualifying driver data
   ↓
Measured cost drivers versus equal-share fallback
   ↓
Costing and departmental reconciliation
~~~

# Scalability

Page fixed population denominator with omissions explicit.

# Determinism

Record method and stable department ordering.

# Resource safety

Use exact positive basis and scoped evidence.

# Errors

DriverCoverageIncomplete, MethodMismatch, PoolResultUnverified.

# Serialization

Pool/driver IDs, unit, expected population and owner result reference.

# Testing

**Proposed; NotRun.** USD90 with measured 2:1 gives USD60/30; USD45/45 compatibility response does not qualify.
