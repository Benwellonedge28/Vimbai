<!-- Retain exact fulfillment basis and proposal scope; planned design only, no implementation claimed. -->

# Ownership

This file owns retain exact fulfillment basis and proposal scope for LeaseRef, change scope and measured portion.

# Does not own

This file does not own physical control, payment execution, Accounting recognition or Ledger posting.

# Invariants

Candidate does not complete financial action

# Integration

~~~text
Scoped LeaseRef, change scope and measured portion
   ↓
Retain exact fulfillment basis and proposal scope
   ↓
Authorized fulfillment value review
~~~

# Scalability

Index scoped fulfillment value at fixed cutoff and return bounded cursor pages.

# Determinism

Freeze exact identities and qualified evidence revisions for reproducible readback.

# Resource safety

Check current authorization to dereference owner records and omit unrelated evidence.

# Errors

EvidenceMissing or RevisionConflict preserves prior fulfillment value and history.

# Serialization

Versioned scope, LeaseRef, change scope and measured portion, evidence cut and separate qualification status.

# Testing

**Proposed; NotRun.** 1000 minus approved attributed 300 gives candidate 700 only.
