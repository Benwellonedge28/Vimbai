<!-- Identify useful-life evidence edition; planned design only, no implementation claimed. -->

# Ownership

This file owns identify useful-life evidence edition for LifeAssessment, approving policy and source cut.

# Does not own

This file does not own physical control, payment execution, Accounting recognition or Ledger posting.

# Invariants

Unsupported duration must not silently set zero

# Integration

~~~text
Scoped LifeAssessment, approving policy and source cut
   ↓
Identify useful-life evidence edition
   ↓
Authorized useful life review
~~~

# Scalability

Index scoped useful life at fixed cutoff and return bounded cursor pages.

# Determinism

Freeze exact identities and qualified evidence revisions for reproducible readback.

# Resource safety

Check current authorization to dereference owner records and omit unrelated evidence.

# Errors

EvidenceMissing or RevisionConflict preserves prior useful life and history.

# Serialization

Versioned scope, LifeAssessment, approving policy and source cut, evidence cut and separate qualification status.

# Testing

**Proposed; NotRun.** Valid estimate and residual still do not retire.
