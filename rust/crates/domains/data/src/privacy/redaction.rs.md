<!-- Redaction policy evidence; planned design only, no implementation claimed. -->

# Ownership

This file owns redaction policy evidence at an authorized read cutoff.

# Does not own

This file does not own generation of owner effects, actual publication, permanent mutation, or widening the audience.

# Invariants

Remove protected summary and metadata rather than only raw body.

# Integration

~~~text
Qualified data owner or administrative observation
   ↓
Redaction policy evidence
   ↓
Scoped evidence, reconciliation or historical projection reader
~~~

# Scalability

Page bounded redaction evidence at stable keys and keep exceptional capabilities typed.

# Determinism

Maintain exact source scope, named cut and evidence version when replaying redaction policy evidence.

# Resource safety

Fail closed on missing scope or authority; no silently stronger status or inferred owner outcome.

# Errors

UnqualifiedRedactionEvidence, ScopeMismatch.

# Serialization

Serialize immutable source refs and observation cut distinctly from exact source values and labels.

# Testing

**Proposed; NotRun.** Synthetic: Remove protected summary and metadata rather than only raw body. Verify no outward sends or original record mutation.
