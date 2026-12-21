<!-- Trace programme impact; planned design only, no implementation claimed. -->

# Ownership

This file owns Versioned impact observation key.

# Does not own

This file does not own Executing financial activity, authorizing funds, posting to ledger or rewriting source evidence.

# Invariants

Equal beneficiary totals by distinct programmes are not interchangeable.

# Integration

~~~text
Programme assessment and geography
   ↓
Trace programme impact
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

**Proposed; NotRun.** Equal results with different cost coverage must not be treated as the same qualified output. Module-specific invariant: Equal beneficiary totals by distinct programmes are not interchangeable.
