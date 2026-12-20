<!-- Bind term modification to affected portion; planned design only, no implementation claimed. -->

# Ownership

This file owns bind term modification to affected portion for EffectiveCut, authority and scoped modification receipt.

# Does not own

This file does not own physical control, payment execution, Accounting recognition or Ledger posting.

# Invariants

Term evidence relinks rather than rewriting original lease

# Integration

~~~text
Scoped EffectiveCut, authority and scoped modification receipt
   ↓
Bind term modification to affected portion
   ↓
Authorized modifications review
~~~

# Scalability

Index scoped modifications at fixed cutoff and return bounded cursor pages.

# Determinism

Freeze exact identities and qualified evidence revisions for reproducible readback.

# Resource safety

Check current authorization to dereference owner records and omit unrelated evidence.

# Errors

EvidenceMissing or RevisionConflict preserves prior modifications and history.

# Serialization

Versioned scope, EffectiveCut, authority and scoped modification receipt, evidence cut and separate qualification status.

# Testing

**Proposed; NotRun.** Partial termination retains old edition and proposed USD700 distinct.
