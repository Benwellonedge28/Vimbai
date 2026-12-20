<!-- Stable scoped cursors; planned design only, no implementation claimed. -->

# Ownership

This file owns stable scoped cursors at an authorized read cutoff.

# Does not own

This file does not own generation of owner effects, actual publication, permanent mutation, or widening the audience.

# Invariants

Changing filter invalidates previous continuation.

# Integration

~~~text
Qualified analytics owner or administrative observation
   ↓
Stable scoped cursors
   ↓
Scoped evidence, reconciliation or historical projection reader
~~~

# Scalability

Page bounded pagination evidence at stable keys and keep exceptional capabilities typed.

# Determinism

Maintain exact source scope, named cut and evidence version when replaying stable scoped cursors.

# Resource safety

Fail closed on missing scope or authority; no silently stronger status or inferred owner outcome.

# Errors

UnqualifiedPaginationEvidence, ScopeMismatch.

# Serialization

Serialize immutable source refs and observation cut distinctly from exact source values and labels.

# Testing

**Proposed; NotRun.** Synthetic: Changing filter invalidates previous continuation. Verify no outward sends or original record mutation.
