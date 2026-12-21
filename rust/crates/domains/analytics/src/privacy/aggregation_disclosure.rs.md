<!-- Aggregate disclosure evidence; planned design only, no implementation claimed. -->

# Ownership

This file owns aggregate disclosure evidence at an authorized read cutoff.

# Does not own

This file does not own generation of owner effects, actual publication, permanent mutation, or widening the audience.

# Invariants

Suppressed private rows cannot be inferred from revoked-view counts.

# Integration

~~~text
Qualified analytics owner or administrative observation
   ↓
Aggregate disclosure evidence
   ↓
Scoped evidence, reconciliation or historical projection reader
~~~

# Scalability

Page bounded aggregation disclosure evidence at stable keys and keep exceptional capabilities typed.

# Determinism

Maintain exact source scope, named cut and evidence version when replaying aggregate disclosure evidence.

# Resource safety

Fail closed on missing scope or authority; no silently stronger status or inferred owner outcome.

# Errors

UnqualifiedAggregationDisclosureEvidence, ScopeMismatch.

# Serialization

Serialize immutable source refs and observation cut distinctly from exact source values and labels.

# Testing

**Proposed; NotRun.** Synthetic: Suppressed private rows cannot be inferred from revoked-view counts. Verify no outward sends or original record mutation.
