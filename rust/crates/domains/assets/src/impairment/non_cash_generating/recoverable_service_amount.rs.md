<!-- Preserve method and cut of service estimate; planned design only, no implementation claimed. -->

# Ownership

This file owns preserve method and cut of service estimate for RecoveryBasisRef and calculation revision.

# Does not own

This file does not own physical operations, transactions, title enactment, Accounting recognition or Ledger posting.

# Invariants

Result doesn't confirm service return or nonfinancial effect

# Integration

~~~text
Scoped RecoveryBasisRef and calculation revision
   ↓
Preserve method and cut of service estimate
   ↓
Authorized recoverable service amount review
~~~

# Scalability

Use scoped recoverable service amount indexes and bounded pages at a frozen evidence cutoff.

# Determinism

Freeze exact identifiers and qualified model or policy editions before comparisons.

# Resource safety

Verify authorized purpose and scope before accessing independent records.

# Errors

EvidenceMissing or ScopeConflict preserves previous recoverable service amount status.

# Serialization

Versioned scope, RecoveryBasisRef and calculation revision, evidence cutoff and distinct qualification state.

# Testing

**Proposed; NotRun.** USD100 evidence not actual retirement.
