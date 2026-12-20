<!-- Dataset access evidence reference; planned design only, no implementation claimed. -->

# Ownership

This file owns dataset access evidence reference at an authorized read cutoff.

# Does not own

This file does not own generation of owner effects, actual publication, permanent mutation, or widening the audience.

# Invariants

Check current read decision before returning cached dataset label.

# Integration

~~~text
Qualified data owner or administrative observation
   ↓
Dataset access evidence reference
   ↓
Scoped evidence, reconciliation or historical projection reader
~~~

# Scalability

Page bounded dataset access evidence at stable keys and keep exceptional capabilities typed.

# Determinism

Maintain exact source scope, named cut and evidence version when replaying dataset access evidence reference.

# Resource safety

Fail closed on missing scope or authority; no silently stronger status or inferred owner outcome.

# Errors

UnqualifiedDatasetAccessEvidence, ScopeMismatch.

# Serialization

Serialize immutable source refs and observation cut distinctly from exact source values and labels.

# Testing

**Proposed; NotRun.** Synthetic: Check current read decision before returning cached dataset label. Verify no outward sends or original record mutation.
