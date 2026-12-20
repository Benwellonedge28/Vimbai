<!-- Collect report evidence without ruling; planned design only, no implementation claimed. -->

# Ownership

This file owns Versioned completeness and source list.

# Does not own

This file does not own Executing financial activity, authorizing funds, posting to ledger or rewriting source evidence.

# Invariants

Partial data cannot imply a compliance pass.

# Integration

~~~text
Scoped positions and dated policy references
   ↓
Collect report evidence without ruling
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

**Proposed; NotRun.** Incomplete coverage must not be interpreted as verified liquidity. Module-specific invariant: Partial data cannot imply a compliance pass.
