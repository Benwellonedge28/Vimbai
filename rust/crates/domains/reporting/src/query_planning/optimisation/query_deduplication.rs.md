<!-- Query-to-event dedup proof; planned design only, no implementation claimed. -->

# Ownership

This file owns query-to-event dedup proof at an authorized read cutoff.

# Does not own

This file does not own generation of owner effects, actual publication, permanent mutation, or widening the audience.

# Invariants

Duplicate event7 may refresh projection once but not change issued report.

# Integration

~~~text
Qualified reporting owner or administrative observation
   ↓
Query-to-event dedup proof
   ↓
Scoped evidence, reconciliation or historical projection reader
~~~

# Scalability

Page bounded query deduplication evidence at stable keys and keep exceptional capabilities typed.

# Determinism

Maintain exact source scope, named cut and evidence version when replaying query-to-event dedup proof.

# Resource safety

Fail closed on missing scope or authority; no silently stronger status or inferred owner outcome.

# Errors

UnqualifiedQueryDeduplicationEvidence, ScopeMismatch.

# Serialization

Serialize immutable source refs and observation cut distinctly from exact source values and labels.

# Testing

**Proposed; NotRun.** Synthetic: Duplicate event7 may refresh projection once but not change issued report. Verify no outward sends or original record mutation.
