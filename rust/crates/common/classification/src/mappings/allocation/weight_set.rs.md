<!-- Crosswalk weights require exact complete eligible targets; planned design only, no implementation claimed. -->

# Ownership

This file owns typed rational mapping weight coverage and conservation.

# Does not own

This file does not own choosing business allocation or financial posting.

# Invariants

Each eligible target distinct with explicit weight and source provenance; absent weight stays unresolved, not zero or equal shares. Qualified normalized exact total must match approved basis.

# Integration

~~~text
Scoped crosswalk and weights
   ↓
Crosswalk weights require exact complete eligible targets
   ↓
Classification rollup
~~~

# Scalability

Stream complete target set under explicit budget.

# Determinism

Canonical order and exact fractions reproduce sum.

# Resource safety

No implicit normalization or floating coercion.

# Errors

MissingWeight, DuplicateTarget, InconsistentTotal.

# Serialization

Source scope, mapping edition, target IDs, exact fractions and coverage.

# Testing

**Proposed; NotRun.** Two eligible targets without weights remain unallocated; no inferred 50/50.
