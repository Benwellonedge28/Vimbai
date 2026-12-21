<!-- Identify qualified method and basis explicitly; planned design only, no implementation claimed. -->

# Ownership

This file owns identify qualified method and basis explicitly for MethodApproval, asset class and basis cut.

# Does not own

This file does not own physical control, payment execution, Accounting recognition or Ledger posting.

# Invariants

Unsupported method not treated as zero/write-off

# Integration

~~~text
Scoped MethodApproval, asset class and basis cut
   ↓
Identify qualified method and basis explicitly
   ↓
Authorized method selection review
~~~

# Scalability

Index scoped method selection at fixed cutoff and return bounded cursor pages.

# Determinism

Freeze exact identities and qualified evidence revisions for reproducible readback.

# Resource safety

Check current authorization to dereference owner records and omit unrelated evidence.

# Errors

EvidenceMissing or RevisionConflict preserves prior method selection and history.

# Serialization

Versioned scope, MethodApproval, asset class and basis cut, evidence cut and separate qualification status.

# Testing

**Proposed; NotRun.** USD100 residual remains independently retained.
