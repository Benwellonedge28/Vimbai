<!-- Financial solver convergence evidence; planned design only, no implementation claimed. -->

# Ownership

This file owns residual, search coverage and termination evidence for financial roots.

# Does not own

This file does not own selection of one preferred rate or posting an outcome.

# Invariants

Every qualified candidate carries a checked residual and precision; incomplete search may not claim uniqueness or no root.

# Integration

~~~text
Financial solver result
   ↓
Financial solver convergence evidence
   ↓
Review and reproduction
~~~

# Scalability

Bound work through the supplied evaluation budget while retaining partial evidence.

# Determinism

Sort candidates by exact value and stable method-defined ties, independent of discovery order.

# Resource safety

Stream intermediate observations; cancellation retains coverage bounds without qualifying the search.

# Errors

Distinguish Ambiguous, BudgetExhausted and UnqualifiedResidual.

# Serialization

Persist method revision, rate domain, residual, tolerances and completion flag.

# Testing

**Proposed; NotRun.** For -USD100/+USD230/-USD132 verify candidates at 10% and 20%; force early exhaustion and check coverage is incomplete.
