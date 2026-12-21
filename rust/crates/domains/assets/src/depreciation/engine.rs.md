<!-- Return exact schedule calculation evidence only; planned design only, no implementation claimed. -->

# Ownership

This file owns return exact schedule calculation evidence only for MethodRef, residual and approved basis.

# Does not own

This file does not own physical control, payment execution, Accounting recognition or Ledger posting.

# Invariants

No ledger or retirement effect from engine output

# Integration

~~~text
Scoped MethodRef, residual and approved basis
   ↓
Return exact schedule calculation evidence only
   ↓
Authorized engine review
~~~

# Scalability

Index scoped engine at fixed cutoff and return bounded cursor pages.

# Determinism

Freeze exact identities and qualified evidence revisions for reproducible readback.

# Resource safety

Check current authorization to dereference owner records and omit unrelated evidence.

# Errors

EvidenceMissing or RevisionConflict preserves prior engine and history.

# Serialization

Versioned scope, MethodRef, residual and approved basis, evidence cut and separate qualification status.

# Testing

**Proposed; NotRun.** USD100 floor may be computed while active.
