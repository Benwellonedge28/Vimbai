<!-- Project pension inflows; planned design only, no implementation claimed. -->

# Ownership

This file owns Future inflows with confidence status.

# Does not own

This file does not own Executing financial activity, authorizing funds, posting to ledger or rewriting source evidence.

# Invariants

Payroll deduction is not receipt of contribution.

# Integration

~~~text
Contribution assumptions and reporting horizon
   ↓
Project pension inflows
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

**Proposed; NotRun.** Predicted USD20 is not current cash. Module-specific invariant: Payroll deduction is not receipt of contribution.
