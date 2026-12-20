<!-- Typed acyclic query plan; planned design only, no implementation claimed. -->

# Ownership

This file owns typed acyclic query plan at an authorized read cutoff.

# Does not own

This file does not own generation of owner effects, actual publication, permanent mutation, or widening the audience.

# Invariants

Reject dependency cycle before evaluation.

# Integration

~~~text
Qualified analytics owner or administrative observation
   ↓
Typed acyclic query plan
   ↓
Scoped evidence, reconciliation or historical projection reader
~~~

# Scalability

Page bounded logical plan evidence at stable keys and keep exceptional capabilities typed.

# Determinism

Maintain exact source scope, named cut and evidence version when replaying typed acyclic query plan.

# Resource safety

Fail closed on missing scope or authority; no silently stronger status or inferred owner outcome.

# Errors

UnqualifiedLogicalPlanEvidence, ScopeMismatch.

# Serialization

Serialize immutable source refs and observation cut distinctly from exact source values and labels.

# Testing

**Proposed; NotRun.** Synthetic: Reject dependency cycle before evaluation. Verify no outward sends or original record mutation.
