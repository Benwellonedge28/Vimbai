<!-- Deletion intent status view; planned design only, no implementation claimed. -->

# Ownership

This file owns deletion intent status view at an authorized read cutoff.

# Does not own

This file does not own generation of owner effects, actual publication, permanent mutation, or widening the audience.

# Invariants

A request record alone never proves deletion or grants visibility.

# Integration

~~~text
Qualified data owner or administrative observation
   ↓
Deletion intent status view
   ↓
Scoped evidence, reconciliation or historical projection reader
~~~

# Scalability

Page bounded deletion request evidence at stable keys and keep exceptional capabilities typed.

# Determinism

Maintain exact source scope, named cut and evidence version when replaying deletion intent status view.

# Resource safety

Fail closed on missing scope or authority; no silently stronger status or inferred owner outcome.

# Errors

UnqualifiedDeletionRequestEvidence, ScopeMismatch.

# Serialization

Serialize immutable source refs and observation cut distinctly from exact source values and labels.

# Testing

**Proposed; NotRun.** Synthetic: A request record alone never proves deletion or grants visibility. Verify no outward sends or original record mutation.
