<!-- Filter and cursor evidence; planned design only, no implementation claimed. -->

# Ownership

This file owns filter and cursor evidence at an authorized read cutoff.

# Does not own

This file does not own generation of owner effects, actual publication, permanent mutation, or widening the audience.

# Invariants

Prior cursor does not apply after changed filter.

# Integration

~~~text
Qualified analytics owner or administrative observation
   ↓
Filter and cursor evidence
   ↓
Scoped evidence, reconciliation or historical projection reader
~~~

# Scalability

Page bounded query filter evidence at stable keys and keep exceptional capabilities typed.

# Determinism

Maintain exact source scope, named cut and evidence version when replaying filter and cursor evidence.

# Resource safety

Fail closed on missing scope or authority; no silently stronger status or inferred owner outcome.

# Errors

UnqualifiedQueryFilterEvidence, ScopeMismatch.

# Serialization

Serialize immutable source refs and observation cut distinctly from exact source values and labels.

# Testing

**Proposed; NotRun.** Synthetic: Prior cursor does not apply after changed filter. Verify no outward sends or original record mutation.
