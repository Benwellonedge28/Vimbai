<!-- Bind exact advisory run evidence; planned design only, no implementation claimed. -->

# Ownership

This file owns Run provenance reference.

# Does not own

This file does not own Executing financial activity, authorizing funds, posting to ledger or rewriting source evidence.

# Invariants

A rerun at a newer revision is not a recovery of the original.

# Integration

~~~text
Model run result and original plan revision
   ↓
Bind exact advisory run evidence
   ↓
Authorized advisory and original-record evidence readers
~~~

# Scalability

Page scoped inputs at a pinned cut; separate coverage from returned count.

# Determinism

Pin typed roles, owner revision, scope and input evidence; preserve original history.

# Resource safety

Bound retained inputs and computation by authorized resource budgets; return no qualified result from partial coverage.

# Errors

ScopeMismatch, InvalidEvidence, EvidenceIncomplete or SourceRevisionConflict.

# Serialization

Preserve typed Money, relationships, coverage, and qualifiers without fuzzy name matching.

# Testing

**Proposed; NotRun.** Lost outcome resolves against original plan revision, never newest. Module-specific invariant: A rerun at a newer revision is not a recovery of the original.
