<!-- Dataset catalogue lifecycle state; planned design only, no implementation claimed. -->

# Ownership

This file owns dataset catalogue lifecycle state at an authorized read cutoff.

# Does not own

This file does not own generation of owner effects, actual publication, permanent mutation, or widening the audience.

# Invariants

Rejected candidate does not supersede original qualified data.

# Integration

~~~text
Qualified data owner or administrative observation
   ↓
Dataset catalogue lifecycle state
   ↓
Scoped evidence, reconciliation or historical projection reader
~~~

# Scalability

Page bounded lifecycle evidence at stable keys and keep exceptional capabilities typed.

# Determinism

Maintain exact source scope, named cut and evidence version when replaying dataset catalogue lifecycle state.

# Resource safety

Fail closed on missing scope or authority; no silently stronger status or inferred owner outcome.

# Errors

UnqualifiedLifecycleEvidence, ScopeMismatch.

# Serialization

Serialize immutable source refs and observation cut distinctly from exact source values and labels.

# Testing

**Proposed; NotRun.** Synthetic: Rejected candidate does not supersede original qualified data. Verify no outward sends or original record mutation.
