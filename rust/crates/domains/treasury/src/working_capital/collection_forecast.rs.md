<!-- Forecast collection timing; planned design only, no implementation claimed. -->

# Ownership

This file owns Collection estimates by horizon.

# Does not own

This file does not own Executing financial activity, authorizing funds, posting to ledger or rewriting source evidence.

# Invariants

Promise to pay is not a receipt or settled cash.

# Integration

~~~text
Open Receivables and dated assumptions
   ↓
Forecast collection timing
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

**Proposed; NotRun.** Predicted USD20 is not current cash. Module-specific invariant: Promise to pay is not a receipt or settled cash.
