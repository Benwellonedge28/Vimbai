<!-- Isolate projected shortfall; planned design only, no implementation claimed. -->

# Ownership

This file owns Gap plus role breakdown.

# Does not own

This file does not own Executing financial activity, authorizing funds, posting to ledger or rewriting source evidence.

# Invariants

Expected income cannot cure a current verified shortfall.

# Integration

~~~text
Forecast obligations and categorized funding
   ↓
Isolate projected shortfall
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

**Proposed; NotRun.** USD100 verified less USD40 committed is USD60 uncommitted; independent USD50 forecast is not available. Module-specific invariant: Expected income cannot cure a current verified shortfall.
