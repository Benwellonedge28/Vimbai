<!-- Preserve licence terms separately from value; planned design only, no implementation claimed. -->

# Ownership

This file owns preserve licence terms separately from value for LicenceId, agreement version and residual basis.

# Does not own

This file does not own physical control, payment execution, Accounting recognition or Ledger posting.

# Invariants

Valuation cannot decide validity or termination

# Integration

~~~text
Scoped LicenceId, agreement version and residual basis
   ↓
Preserve licence terms separately from value
   ↓
Authorized licences review
~~~

# Scalability

Index scoped licences at fixed cutoff and return bounded cursor pages.

# Determinism

Freeze exact identities and qualified evidence revisions for reproducible readback.

# Resource safety

Check current authorization to dereference owner records and omit unrelated evidence.

# Errors

EvidenceMissing or RevisionConflict preserves prior licences and history.

# Serialization

Versioned scope, LicenceId, agreement version and residual basis, evidence cut and separate qualification status.

# Testing

**Proposed; NotRun.** Fully amortized record still references active agreement.
