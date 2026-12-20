<!-- Bind a time-cut cash position; planned design only, no implementation claimed. -->

# Ownership

This file owns As-of scoped cash view.

# Does not own

This file does not own Executing financial activity, authorizing funds, posting to ledger or rewriting source evidence.

# Invariants

Respect both event time and knowledge cut for late corrections.

# Integration

~~~text
Source effective and recorded timestamps
   ↓
Bind a time-cut cash position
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

**Proposed; NotRun.** Read original fiscal cut despite a later edition. Module-specific invariant: Respect both event time and knowledge cut for late corrections.
