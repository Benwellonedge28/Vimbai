<!-- Query completion under resource limits; planned design only, no implementation claimed. -->

# Ownership

This file owns query completion under resource limits at an authorized read cutoff.

# Does not own

This file does not own generation of owner effects, actual publication, permanent mutation, or widening the audience.

# Invariants

A read halted by limits remains incomplete, not verified zero.

# Integration

~~~text
Qualified data owner or administrative observation
   ↓
Query completion under resource limits
   ↓
Scoped evidence, reconciliation or historical projection reader
~~~

# Scalability

Page bounded limits evidence at stable keys and keep exceptional capabilities typed.

# Determinism

Maintain exact source scope, named cut and evidence version when replaying query completion under resource limits.

# Resource safety

Fail closed on missing scope or authority; no silently stronger status or inferred owner outcome.

# Errors

UnqualifiedLimitsEvidence, ScopeMismatch.

# Serialization

Serialize immutable source refs and observation cut distinctly from exact source values and labels.

# Testing

**Proposed; NotRun.** Synthetic: A read halted by limits remains incomplete, not verified zero. Verify no outward sends or original record mutation.
