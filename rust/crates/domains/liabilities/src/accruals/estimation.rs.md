<!-- Represent estimated basis separately from verified closure; planned design only, no implementation claimed. -->

# Ownership

This file owns represent estimated basis separately from verified closure for EstimateCut, accepted service scope and linked document refs.

# Does not own

This file does not own physical control, payment execution, Accounting recognition or Ledger posting.

# Invariants

Estimate cannot prove recognition or external settlement

# Integration

~~~text
Scoped EstimateCut, accepted service scope and linked document refs
   ↓
Represent estimated basis separately from verified closure
   ↓
Authorized estimation review
~~~

# Scalability

Index scoped estimation at fixed cutoff and return bounded cursor pages.

# Determinism

Freeze exact identities and qualified evidence revisions for reproducible readback.

# Resource safety

Check current authorization to dereference owner records and omit unrelated evidence.

# Errors

EvidenceMissing or RevisionConflict preserves prior estimation and history.

# Serialization

Versioned scope, EstimateCut, accepted service scope and linked document refs, evidence cut and separate qualification status.

# Testing

**Proposed; NotRun.** USD100 amount remains initial basis, USD80 invoice tracked separately.
