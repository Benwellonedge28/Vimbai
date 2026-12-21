<!-- Stable dataset registration lookup; planned design only, no implementation claimed. -->

# Ownership

This file owns stable dataset registration lookup at an authorized read cutoff.

# Does not own

This file does not own generation of owner effects, actual publication, permanent mutation, or widening the audience.

# Invariants

Two matching labels require explicit scoped lookup instead of unqualified fallback.

# Integration

~~~text
Qualified data owner or administrative observation
   ↓
Stable dataset registration lookup
   ↓
Scoped evidence, reconciliation or historical projection reader
~~~

# Scalability

Page bounded registry evidence at stable keys and keep exceptional capabilities typed.

# Determinism

Maintain exact source scope, named cut and evidence version when replaying stable dataset registration lookup.

# Resource safety

Fail closed on missing scope or authority; no silently stronger status or inferred owner outcome.

# Errors

UnqualifiedRegistryEvidence, ScopeMismatch.

# Serialization

Serialize immutable source refs and observation cut distinctly from exact source values and labels.

# Testing

**Proposed; NotRun.** Synthetic: Two matching labels require explicit scoped lookup instead of unqualified fallback. Verify no outward sends or original record mutation.
