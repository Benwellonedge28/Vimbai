<!-- Distinguish indefinite and missing life; planned design only, no implementation claimed. -->

# Ownership

This file owns distinguish indefinite and missing life for LifeState, supporting evidence and method policy.

# Does not own

This file does not own physical control, payment execution, Accounting recognition or Ledger posting.

# Invariants

Missing evidence cannot silently default to indefinite

# Integration

~~~text
Scoped LifeState, supporting evidence and method policy
   ↓
Distinguish indefinite and missing life
   ↓
Authorized indefinite life review
~~~

# Scalability

Index scoped indefinite life at fixed cutoff and return bounded cursor pages.

# Determinism

Freeze exact identities and qualified evidence revisions for reproducible readback.

# Resource safety

Check current authorization to dereference owner records and omit unrelated evidence.

# Errors

EvidenceMissing or RevisionConflict preserves prior indefinite life and history.

# Serialization

Versioned scope, LifeState, supporting evidence and method policy, evidence cut and separate qualification status.

# Testing

**Proposed; NotRun.** Unknown life yields blocked candidate, not confirmed zero.
