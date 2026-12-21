<!-- Report structural reconciliation; planned design only, no implementation claimed. -->

# Ownership

This file owns Mismatch findings by constituent.

# Does not own

This file does not own Executing financial activity, authorizing funds, posting to ledger or rewriting source evidence.

# Invariants

Equal totals do not clear wrong account relationships.

# Integration

~~~text
Positions and original identity joins
   ↓
Report structural reconciliation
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

**Proposed; NotRun.** Equal totals with swapped scoped account or fiscal associations fail comparison. Module-specific invariant: Equal totals do not clear wrong account relationships.
