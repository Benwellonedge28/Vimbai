<!-- Retain declining rate edition and residual bound; planned design only, no implementation claimed. -->

# Ownership

This file owns retain declining rate edition and residual bound for MethodRef, RateEvidence and Residual.

# Does not own

This file does not own physical control, payment execution, Accounting recognition or Ledger posting.

# Invariants

Legacy compatibility not new qualification

# Integration

~~~text
Scoped MethodRef, RateEvidence and Residual
   ↓
Retain declining rate edition and residual bound
   ↓
Authorized reducing balance review
~~~

# Scalability

Index scoped reducing balance at fixed cutoff and return bounded cursor pages.

# Determinism

Freeze exact identities and qualified evidence revisions for reproducible readback.

# Resource safety

Check current authorization to dereference owner records and omit unrelated evidence.

# Errors

EvidenceMissing or RevisionConflict preserves prior reducing balance and history.

# Serialization

Versioned scope, MethodRef, RateEvidence and Residual, evidence cut and separate qualification status.

# Testing

**Proposed; NotRun.** Projected value may not pass approved residual floor.
