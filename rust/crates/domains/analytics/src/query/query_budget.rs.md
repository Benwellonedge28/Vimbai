<!-- Budget-guarded read state; planned design only, no implementation claimed. -->

# Ownership

This file owns budget-guarded read state at an authorized read cutoff.

# Does not own

This file does not own generation of owner effects, actual publication, permanent mutation, or widening the audience.

# Invariants

Cancellation yields incomplete readiness, not zero matches.

# Integration

~~~text
Qualified analytics owner or administrative observation
   ↓
Budget-guarded read state
   ↓
Scoped evidence, reconciliation or historical projection reader
~~~

# Scalability

Page bounded query budget evidence at stable keys and keep exceptional capabilities typed.

# Determinism

Maintain exact source scope, named cut and evidence version when replaying budget-guarded read state.

# Resource safety

Fail closed on missing scope or authority; no silently stronger status or inferred owner outcome.

# Errors

UnqualifiedQueryBudgetEvidence, ScopeMismatch.

# Serialization

Serialize immutable source refs and observation cut distinctly from exact source values and labels.

# Testing

**Proposed; NotRun.** Synthetic: Cancellation yields incomplete readiness, not zero matches. Verify no outward sends or original record mutation.
