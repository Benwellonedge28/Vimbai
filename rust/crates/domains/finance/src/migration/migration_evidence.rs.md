<!-- Keep migration source proof; planned design only, no implementation claimed. -->

# Ownership

This file owns Migration evidence chain.

# Does not own

This file does not own Executing financial activity, authorizing funds, posting to ledger or rewriting source evidence.

# Invariants

Bind predecessor revision and successor without reissuing the plan.

# Integration

~~~text
Old/new plan mapping
   ↓
Keep migration source proof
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

**Proposed; NotRun.** Lost outcome resolves against original plan revision, never newest. Module-specific invariant: Bind predecessor revision and successor without reissuing the plan.
