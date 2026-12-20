<!-- Emit exact straight-line candidate; planned design only, no implementation claimed. -->

# Ownership

This file owns emit exact straight-line candidate for MethodVersion, basis, residual and eligible life.

# Does not own

This file does not own physical control, payment execution, Accounting recognition or Ledger posting.

# Invariants

Candidate amount not booked

# Integration

~~~text
Scoped MethodVersion, basis, residual and eligible life
   ↓
Emit exact straight-line candidate
   ↓
Authorized straight line review
~~~

# Scalability

Index scoped straight line at fixed cutoff and return bounded cursor pages.

# Determinism

Freeze exact identities and qualified evidence revisions for reproducible readback.

# Resource safety

Check current authorization to dereference owner records and omit unrelated evidence.

# Errors

EvidenceMissing or RevisionConflict preserves prior straight line and history.

# Serialization

Versioned scope, MethodVersion, basis, residual and eligible life, evidence cut and separate qualification status.

# Testing

**Proposed; NotRun.** 1000 minus 100 yields 900 depreciable basis only.
