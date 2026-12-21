<!-- Separate daily Treasury cash roles; planned design only, no implementation claimed. -->

# Ownership

This file owns Available, restricted and provisional cash partitions.

# Does not own

This file does not own Executing financial activity, authorizing funds, posting to ledger or rewriting source evidence.

# Invariants

Never roll a restricted bank observation into spendable cash.

# Integration

~~~text
Daily closing snapshot and evidence role
   ↓
Separate daily Treasury cash roles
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

**Proposed; NotRun.** USD100 verified and EUR100 restricted remain distinct from USD50 expected. Module-specific invariant: Never roll a restricted bank observation into spendable cash.
