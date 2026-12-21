<!-- Canonical scope-aware identity; planned design only, no implementation claimed. -->

# Ownership

This file owns canonical scope-aware identity at an authorized read cutoff.

# Does not own

This file does not own generation of owner effects, actual publication, permanent mutation, or widening the audience.

# Invariants

Same label in separate scopes maps to independent stable keys.

# Integration

~~~text
Qualified data owner or administrative observation
   ↓
Canonical scope-aware identity
   ↓
Scoped evidence, reconciliation or historical projection reader
~~~

# Scalability

Page bounded identifiers evidence at stable keys and keep exceptional capabilities typed.

# Determinism

Maintain exact source scope, named cut and evidence version when replaying canonical scope-aware identity.

# Resource safety

Fail closed on missing scope or authority; no silently stronger status or inferred owner outcome.

# Errors

UnqualifiedIdentifiersEvidence, ScopeMismatch.

# Serialization

Serialize immutable source refs and observation cut distinctly from exact source values and labels.

# Testing

**Proposed; NotRun.** Synthetic: Same label in separate scopes maps to independent stable keys. Verify no outward sends or original record mutation.
