<!-- Record unsecured class only with scoped proof; planned design only, no implementation claimed. -->

# Ownership

This file owns record unsecured class only with scoped proof for DocumentedBasis and obligor scope.

# Does not own

This file does not own physical control, payment execution, Accounting recognition or Ledger posting.

# Invariants

Missing evidence alone cannot establish unsecured classification

# Integration

~~~text
Scoped DocumentedBasis and obligor scope
   ↓
Record unsecured class only with scoped proof
   ↓
Authorized unsecured review
~~~

# Scalability

Index scoped unsecured at fixed cutoff and return bounded cursor pages.

# Determinism

Freeze exact identities and qualified evidence revisions for reproducible readback.

# Resource safety

Check current authorization to dereference owner records and omit unrelated evidence.

# Errors

EvidenceMissing or RevisionConflict preserves prior unsecured and history.

# Serialization

Versioned scope, DocumentedBasis and obligor scope, evidence cut and separate qualification status.

# Testing

**Proposed; NotRun.** Wrong Book evidence does not revise L1.
