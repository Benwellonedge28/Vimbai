<!-- Read distinct cached cash roles; planned design only, no implementation claimed. -->

# Ownership

This file owns Historical cached position or unknown availability.

# Does not own

This file does not own Executing financial activity, authorizing funds, posting to ledger or rewriting source evidence.

# Invariants

Stale observation never implies current unrestricted funds.

# Integration

~~~text
Cached snapshot and observed validity
   ↓
Read distinct cached cash roles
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

**Proposed; NotRun.** USD100 verified and EUR100 restricted remain distinct from USD50 expected. Module-specific invariant: Stale observation never implies current unrestricted funds.
