<!-- Read a historical Treasury position; planned design only, no implementation claimed. -->

# Ownership

This file owns Stable position cursor.

# Does not own

This file does not own Executing financial activity, authorizing funds, posting to ledger or rewriting source evidence.

# Invariants

Current position is not silently substituted for historical request.

# Integration

~~~text
Authorized scope and fiscal cut
   ↓
Read a historical Treasury position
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

**Proposed; NotRun.** Read original fiscal cut despite a later edition. Module-specific invariant: Current position is not silently substituted for historical request.
