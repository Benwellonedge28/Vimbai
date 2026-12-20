<!-- Qualify insurance proceeds evidence; planned design only, no implementation claimed. -->

# Ownership

This file owns Verified versus expected proceeds input.

# Does not own

This file does not own Executing financial activity, authorizing funds, posting to ledger or rewriting source evidence.

# Invariants

A claim status is not settled cash.

# Integration

~~~text
Claim event and evidence receipt
   ↓
Qualify insurance proceeds evidence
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

**Proposed; NotRun.** Legacy paid without an independent bank receipt stays unverified. Module-specific invariant: A claim status is not settled cash.
