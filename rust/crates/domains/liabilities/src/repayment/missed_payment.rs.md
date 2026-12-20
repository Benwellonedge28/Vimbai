<!-- Keep missed due candidate and observed evidence independent; planned design only, no implementation claimed. -->

# Ownership

This file owns keep missed due candidate and observed evidence independent for DueScheduleLine, receipt cut and match status.

# Does not own

This file does not own physical control, payment execution, Accounting recognition or Ledger posting.

# Invariants

Stale offline capture cannot mark verified outcome

# Integration

~~~text
Scoped DueScheduleLine, receipt cut and match status
   ↓
Keep missed due candidate and observed evidence independent
   ↓
Authorized missed payment review
~~~

# Scalability

Index scoped missed payment at fixed cutoff and return bounded cursor pages.

# Determinism

Freeze exact identities and qualified evidence revisions for reproducible readback.

# Resource safety

Check current authorization to dereference owner records and omit unrelated evidence.

# Errors

EvidenceMissing or RevisionConflict preserves prior missed payment and history.

# Serialization

Versioned scope, DueScheduleLine, receipt cut and match status, evidence cut and separate qualification status.

# Testing

**Proposed; NotRun.** Revoked candidate remains provisional.
