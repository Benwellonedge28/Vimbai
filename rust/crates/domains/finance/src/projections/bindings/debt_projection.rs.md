<!-- Bind contractual debt assumptions; planned design only, no implementation claimed. -->

# Ownership

This file owns Dated forecast debt-service rows.

# Does not own

This file does not own Executing financial activity, authorizing funds, posting to ledger or rewriting source evidence.

# Invariants

A scheduled installment does not qualify as paid.

# Integration

~~~text
Repayment schedule and terms revision
   ↓
Bind contractual debt assumptions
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

**Proposed; NotRun.** Legacy paid without an independent bank receipt stays unverified. Module-specific invariant: A scheduled installment does not qualify as paid.
