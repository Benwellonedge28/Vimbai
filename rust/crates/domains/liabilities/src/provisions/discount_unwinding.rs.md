<!-- Compute candidate movement only under signed basis; planned design only, no implementation claimed. -->

# Ownership

This file owns compute candidate movement only under signed basis for OpeningBasis, rate and eligible cut.

# Does not own

This file does not own physical operations, transactions, title enactment, Accounting recognition or Ledger posting.

# Invariants

Calculation not posted expense

# Integration

~~~text
Scoped OpeningBasis, rate and eligible cut
   ↓
Compute candidate movement only under signed basis
   ↓
Authorized discount unwinding review
~~~

# Scalability

Use scoped discount unwinding indexes and bounded pages at a frozen evidence cutoff.

# Determinism

Freeze exact identifiers and qualified model or policy editions before comparisons.

# Resource safety

Verify authorized purpose and scope before accessing independent records.

# Errors

EvidenceMissing or ScopeConflict preserves previous discount unwinding status.

# Serialization

Versioned scope, OpeningBasis, rate and eligible cut, evidence cutoff and distinct qualification state.

# Testing

**Proposed; NotRun.** Unknown probability still blocks qualified proposal.
