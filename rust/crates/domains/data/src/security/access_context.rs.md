<!-- Scoped access context reader; planned design only, no implementation claimed. -->

# Ownership

This file owns scoped access context reader at an authorized read cutoff.

# Does not own

This file does not own generation of owner effects, actual publication, permanent mutation, or widening the audience.

# Invariants

Old authenticated request does not establish current permission.

# Integration

~~~text
Qualified data owner or administrative observation
   ↓
Scoped access context reader
   ↓
Scoped evidence, reconciliation or historical projection reader
~~~

# Scalability

Page bounded access context evidence at stable keys and keep exceptional capabilities typed.

# Determinism

Maintain exact source scope, named cut and evidence version when replaying scoped access context reader.

# Resource safety

Fail closed on missing scope or authority; no silently stronger status or inferred owner outcome.

# Errors

UnqualifiedAccessContextEvidence, ScopeMismatch.

# Serialization

Serialize immutable source refs and observation cut distinctly from exact source values and labels.

# Testing

**Proposed; NotRun.** Synthetic: Old authenticated request does not establish current permission. Verify no outward sends or original record mutation.
