<!-- Derive exact unbilled amount on linked evidence; planned design only, no implementation claimed. -->

# Ownership

This file owns derive exact unbilled amount on linked evidence for OriginalAccrualRef and confirmed invoice edges.

# Does not own

This file does not own physical control, payment execution, Accounting recognition or Ledger posting.

# Invariants

Omit unrelated supplier invoices from applied balance

# Integration

~~~text
Scoped OriginalAccrualRef and confirmed invoice edges
   ↓
Derive exact unbilled amount on linked evidence
   ↓
Authorized unbilled expense review
~~~

# Scalability

Index scoped unbilled expense at fixed cutoff and return bounded cursor pages.

# Determinism

Freeze exact identities and qualified evidence revisions for reproducible readback.

# Resource safety

Check current authorization to dereference owner records and omit unrelated evidence.

# Errors

EvidenceMissing or RevisionConflict preserves prior unbilled expense and history.

# Serialization

Versioned scope, OriginalAccrualRef and confirmed invoice edges, evidence cut and separate qualification status.

# Testing

**Proposed; NotRun.** USD80 matched leaves USD20 unbilled.
