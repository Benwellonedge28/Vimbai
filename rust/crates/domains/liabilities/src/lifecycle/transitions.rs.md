<!-- Recover original transition using scoped operation; planned design only, no implementation claimed. -->

# Ownership

This file owns recover original transition using scoped operation for OriginalOpId, semantic digest and owner outcome.

# Does not own

This file does not own physical operations, transactions, title enactment, Accounting recognition or Ledger posting.

# Invariants

Stale authorized draft cannot reapply as fresh outcome

# Integration

~~~text
Scoped OriginalOpId, semantic digest and owner outcome
   ↓
Recover original transition using scoped operation
   ↓
Authorized transitions review
~~~

# Scalability

Use scoped transitions indexes and bounded pages at a frozen evidence cutoff.

# Determinism

Freeze exact identifiers and qualified model or policy editions before comparisons.

# Resource safety

Verify authorized purpose and scope before accessing independent records.

# Errors

EvidenceMissing or ScopeConflict preserves previous transitions status.

# Serialization

Versioned scope, OriginalOpId, semantic digest and owner outcome, evidence cutoff and distinct qualification state.

# Testing

**Proposed; NotRun.** Revoked grant blocks pending draft while committed replay resolves.
