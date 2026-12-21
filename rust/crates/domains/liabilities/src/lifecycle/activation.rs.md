<!-- Require current authority before activating proposed state; planned design only, no implementation claimed. -->

# Ownership

This file owns require current authority before activating proposed state for ActivationIntent, original operation and grant revision.

# Does not own

This file does not own physical control, payment execution, Accounting recognition or Ledger posting.

# Invariants

Stale authority never changes authoritative status

# Integration

~~~text
Scoped ActivationIntent, original operation and grant revision
   ↓
Require current authority before activating proposed state
   ↓
Authorized activation review
~~~

# Scalability

Index scoped activation at fixed cutoff and return bounded cursor pages.

# Determinism

Freeze exact identities and qualified evidence revisions for reproducible readback.

# Resource safety

Check current authorization to dereference owner records and omit unrelated evidence.

# Errors

EvidenceMissing or RevisionConflict preserves prior activation and history.

# Serialization

Versioned scope, ActivationIntent, original operation and grant revision, evidence cut and separate qualification status.

# Testing

**Proposed; NotRun.** Revoked by rev5 candidate stays provisional.
