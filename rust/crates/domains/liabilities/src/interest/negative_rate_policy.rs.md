<!-- Represent signed supported rate and approved policy; planned design only, no implementation claimed. -->

# Ownership

This file owns represent signed supported rate and approved policy for RateRevision and policy state for negatives.

# Does not own

This file does not own physical control, payment execution, Accounting recognition or Ledger posting.

# Invariants

Unsupported candidate must not be clamped silently

# Integration

~~~text
Scoped RateRevision and policy state for negatives
   ↓
Represent signed supported rate and approved policy
   ↓
Authorized negative rate policy review
~~~

# Scalability

Index scoped negative rate policy at fixed cutoff and return bounded cursor pages.

# Determinism

Freeze exact identities and qualified evidence revisions for reproducible readback.

# Resource safety

Check current authorization to dereference owner records and omit unrelated evidence.

# Errors

EvidenceMissing or RevisionConflict preserves prior negative rate policy and history.

# Serialization

Versioned scope, RateRevision and policy state for negatives, evidence cut and separate qualification status.

# Testing

**Proposed; NotRun.** Rejected signed input leaves prior schedule intact.
