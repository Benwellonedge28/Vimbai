<!-- Preserve per-component assessment trace; planned design only, no implementation claimed. -->

# Ownership

This file owns preserve per-component assessment trace for OriginalComponentIds and exact allocated amounts.

# Does not own

This file does not own physical operations, transactions, title enactment, Accounting recognition or Ledger posting.

# Invariants

Same total does not certify correct allocation recipients

# Integration

~~~text
Scoped OriginalComponentIds and exact allocated amounts
   ↓
Preserve per-component assessment trace
   ↓
Authorized allocation review
~~~

# Scalability

Use scoped allocation indexes and bounded pages at a frozen evidence cutoff.

# Determinism

Freeze exact identifiers and qualified model or policy editions before comparisons.

# Resource safety

Verify authorized purpose and scope before accessing independent records.

# Errors

EvidenceMissing or ScopeConflict preserves previous allocation status.

# Serialization

Versioned scope, OriginalComponentIds and exact allocated amounts, evidence cutoff and distinct qualification state.

# Testing

**Proposed; NotRun.** Swapped equal-valued components fail comparison.
