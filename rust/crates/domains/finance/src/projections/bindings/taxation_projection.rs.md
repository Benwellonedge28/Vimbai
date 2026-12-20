<!-- Bind tax assumptions; planned design only, no implementation claimed. -->

# Ownership

This file owns Forecast tax input with unresolved flags.

# Does not own

This file does not own Executing financial activity, authorizing funds, posting to ledger or rewriting source evidence.

# Invariants

Do not replace missing assumptions with a zero estimate.

# Integration

~~~text
Taxation estimate and policy version
   ↓
Bind tax assumptions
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

**Proposed; NotRun.** Equal results with different cost coverage must not be treated as the same qualified output. Module-specific invariant: Do not replace missing assumptions with a zero estimate.
