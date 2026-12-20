<!-- Retain expressly qualified substitute basis; planned design only, no implementation claimed. -->

# Ownership

This file owns retain expressly qualified substitute basis for DeemedBasisRef and exact policy cut.

# Does not own

This file does not own physical control, payment execution, Accounting recognition or Ledger posting.

# Invariants

Estimated basis never becomes retirement evidence

# Integration

~~~text
Scoped DeemedBasisRef and exact policy cut
   ↓
Retain expressly qualified substitute basis
   ↓
Authorized deemed cost review
~~~

# Scalability

Index scoped deemed cost at fixed cutoff and return bounded cursor pages.

# Determinism

Freeze exact identities and qualified evidence revisions for reproducible readback.

# Resource safety

Check current authorization to dereference owner records and omit unrelated evidence.

# Errors

EvidenceMissing or RevisionConflict preserves prior deemed cost and history.

# Serialization

Versioned scope, DeemedBasisRef and exact policy cut, evidence cut and separate qualification status.

# Testing

**Proposed; NotRun.** Residual floor may be reached while asset remains active.
