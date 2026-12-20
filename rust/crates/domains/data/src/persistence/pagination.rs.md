<!-- Read pagination scope; planned design only, no implementation claimed. -->

# Ownership

This file owns read pagination scope at an authorized read cutoff.

# Does not own

This file does not own generation of owner effects, actual publication, permanent mutation, or widening the audience.

# Invariants

Previously issued cursor cannot expose protected metadata after access revocation.

# Integration

~~~text
Qualified data owner or administrative observation
   ↓
Read pagination scope
   ↓
Scoped evidence, reconciliation or historical projection reader
~~~

# Scalability

Page bounded pagination evidence at stable keys and keep exceptional capabilities typed.

# Determinism

Maintain exact source scope, named cut and evidence version when replaying read pagination scope.

# Resource safety

Fail closed on missing scope or authority; no silently stronger status or inferred owner outcome.

# Errors

UnqualifiedPaginationEvidence, ScopeMismatch.

# Serialization

Serialize immutable source refs and observation cut distinctly from exact source values and labels.

# Testing

**Proposed; NotRun.** Synthetic: Previously issued cursor cannot expose protected metadata after access revocation. Verify no outward sends or original record mutation.
