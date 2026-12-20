<!-- Customer open balance dimension; planned design only, no implementation claimed. -->

# Ownership

This file owns customer open balance dimension at an authorized read cutoff.

# Does not own

This file does not own generation of owner effects, actual publication, permanent mutation, or widening the audience.

# Invariants

Unapplied receipt does not reduce linked customer invoice prematurely.

# Integration

~~~text
Qualified analytics owner or administrative observation
   ↓
Customer open balance dimension
   ↓
Scoped evidence, reconciliation or historical projection reader
~~~

# Scalability

Page bounded customer evidence at stable keys and keep exceptional capabilities typed.

# Determinism

Maintain exact source scope, named cut and evidence version when replaying customer open balance dimension.

# Resource safety

Fail closed on missing scope or authority; no silently stronger status or inferred owner outcome.

# Errors

UnqualifiedCustomerEvidence, ScopeMismatch.

# Serialization

Serialize immutable source refs and observation cut distinctly from exact source values and labels.

# Testing

**Proposed; NotRun.** Synthetic: Unapplied receipt does not reduce linked customer invoice prematurely. Verify no outward sends or original record mutation.
