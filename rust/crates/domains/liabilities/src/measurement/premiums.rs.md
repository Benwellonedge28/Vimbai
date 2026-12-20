<!-- Separate documented premium and schedule principal; planned design only, no implementation claimed. -->

# Ownership

This file owns separate documented premium and schedule principal for QualifiedPremiumTerms, dated schedule and exact amount.

# Does not own

This file does not own physical control, payment execution, Accounting recognition or Ledger posting.

# Invariants

Premium not counted as principal without authorized policy

# Integration

~~~text
Scoped QualifiedPremiumTerms, dated schedule and exact amount
   ↓
Separate documented premium and schedule principal
   ↓
Authorized premiums review
~~~

# Scalability

Index scoped premiums at fixed cutoff and return bounded cursor pages.

# Determinism

Freeze exact identities and qualified evidence revisions for reproducible readback.

# Resource safety

Check current authorization to dereference owner records and omit unrelated evidence.

# Errors

EvidenceMissing or RevisionConflict preserves prior premiums and history.

# Serialization

Versioned scope, QualifiedPremiumTerms, dated schedule and exact amount, evidence cut and separate qualification status.

# Testing

**Proposed; NotRun.** USD1000 approved installment total stays unaltered.
