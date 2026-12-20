<!-- Apply only scoped incremental evidence; planned design only, no implementation claimed. -->

# Ownership

This file owns apply only scoped incremental evidence for OriginalObligation, same-supplier fact and revision.

# Does not own

This file does not own physical control, payment execution, Accounting recognition or Ledger posting.

# Invariants

Repeated invoice does not raise total estimated liability

# Integration

~~~text
Scoped OriginalObligation, same-supplier fact and revision
   ↓
Apply only scoped incremental evidence
   ↓
Authorized accrual increment review
~~~

# Scalability

Index scoped accrual increment at fixed cutoff and return bounded cursor pages.

# Determinism

Freeze exact identities and qualified evidence revisions for reproducible readback.

# Resource safety

Check current authorization to dereference owner records and omit unrelated evidence.

# Errors

EvidenceMissing or RevisionConflict preserves prior accrual increment and history.

# Serialization

Versioned scope, OriginalObligation, same-supplier fact and revision, evidence cut and separate qualification status.

# Testing

**Proposed; NotRun.** Exact replay keeps USD20 unbilled and USD80 invoiced.
