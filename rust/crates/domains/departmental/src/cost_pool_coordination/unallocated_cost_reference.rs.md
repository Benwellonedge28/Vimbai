<!-- Pool residual evidence; planned design only, no implementation claimed. -->

# Ownership

This file owns bind owner-qualified unallocated cost separately from applied parts.

# Does not own

This file does not own running Costing or posting residual.

# Invariants

USD90 headcounts 2:1 requires actual 60/30 final Costing receipt; per-line result does not establish zero residual.

# Integration

~~~text
Costing owner pool completeness and residual proof
   ↓
Pool residual evidence
   ↓
Pool reconciliation report
~~~

# Scalability

Page certified line outcomes before summary.

# Determinism

Same pool edition and exact native currency.

# Resource safety

Never infer residual zero from missing line outcomes.

# Errors

ResidualUnknown, PoolIncomplete.

# Serialization

Keep qualified residual and across-cut part refs.

# Testing

**Proposed; NotRun.** Supply one USD60 line only and residual stays uncertain.
