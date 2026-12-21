<!-- Declared versus evidenced read capability; planned design only, no implementation claimed. -->

# Ownership

This file owns declared versus evidenced read capability at an authorized read cutoff.

# Does not own

This file does not own generation of owner effects, actual publication, permanent mutation, or widening the audience.

# Invariants

A supported query route is not proof a returned empty projection was executed.

# Integration

~~~text
Qualified data owner or administrative observation
   ↓
Declared versus evidenced read capability
   ↓
Scoped evidence, reconciliation or historical projection reader
~~~

# Scalability

Page bounded capabilities evidence at stable keys and keep exceptional capabilities typed.

# Determinism

Maintain exact source scope, named cut and evidence version when replaying declared versus evidenced read capability.

# Resource safety

Fail closed on missing scope or authority; no silently stronger status or inferred owner outcome.

# Errors

UnqualifiedCapabilitiesEvidence, ScopeMismatch.

# Serialization

Serialize immutable source refs and observation cut distinctly from exact source values and labels.

# Testing

**Proposed; NotRun.** Synthetic: A supported query route is not proof a returned empty projection was executed. Verify no outward sends or original record mutation.
