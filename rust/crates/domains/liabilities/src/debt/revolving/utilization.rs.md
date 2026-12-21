<!-- Record denominator and numerator basis explicitly; planned design only, no implementation claimed. -->

# Ownership

This file owns record denominator and numerator basis explicitly for DrawnBasisRef, limit cut and exact currency.

# Does not own

This file does not own physical operations, transactions, title enactment, Accounting recognition or Ledger posting.

# Invariants

Cannot mix different denominations in usage ratio

# Integration

~~~text
Scoped DrawnBasisRef, limit cut and exact currency
   ↓
Record denominator and numerator basis explicitly
   ↓
Authorized utilization review
~~~

# Scalability

Use scoped utilization indexes and bounded pages at a frozen evidence cutoff.

# Determinism

Freeze exact identifiers and qualified model or policy editions before comparisons.

# Resource safety

Verify authorized purpose and scope before accessing independent records.

# Errors

EvidenceMissing or ScopeConflict preserves previous utilization status.

# Serialization

Versioned scope, DrawnBasisRef, limit cut and exact currency, evidence cutoff and distinct qualification state.

# Testing

**Proposed; NotRun.** Report separate denominated exposure when FX absent.
