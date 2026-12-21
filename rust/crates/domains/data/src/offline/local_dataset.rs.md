<!-- Local dataset identity consistency; planned design only, no implementation claimed. -->

# Ownership

This file owns local dataset identity consistency at an authorized read cutoff.

# Does not own

This file does not own generation of owner effects, actual publication, permanent mutation, or widening the audience.

# Invariants

Mismatched tenant record keeps candidate isolated.

# Integration

~~~text
Qualified data owner or administrative observation
   ↓
Local dataset identity consistency
   ↓
Scoped evidence, reconciliation or historical projection reader
~~~

# Scalability

Page bounded local dataset evidence at stable keys and keep exceptional capabilities typed.

# Determinism

Maintain exact source scope, named cut and evidence version when replaying local dataset identity consistency.

# Resource safety

Fail closed on missing scope or authority; no silently stronger status or inferred owner outcome.

# Errors

UnqualifiedLocalDatasetEvidence, ScopeMismatch.

# Serialization

Serialize immutable source refs and observation cut distinctly from exact source values and labels.

# Testing

**Proposed; NotRun.** Synthetic: Mismatched tenant record keeps candidate isolated. Verify no outward sends or original record mutation.
