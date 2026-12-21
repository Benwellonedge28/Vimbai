<!-- Preserve non-monetary obligations distinctly; planned design only, no implementation claimed. -->

# Ownership

This file owns preserve non-monetary obligations distinctly for ObligationId, typed quantity and recognition status.

# Does not own

This file does not own physical control, payment execution, Accounting recognition or Ledger posting.

# Invariants

Nonfinancial designation does not set money zero or trigger posting

# Integration

~~~text
Scoped ObligationId, typed quantity and recognition status
   ↓
Preserve non-monetary obligations distinctly
   ↓
Authorized non financial review
~~~

# Scalability

Index scoped non financial at fixed cutoff and return bounded cursor pages.

# Determinism

Freeze exact identities and qualified evidence revisions for reproducible readback.

# Resource safety

Check current authorization to dereference owner records and omit unrelated evidence.

# Errors

EvidenceMissing or RevisionConflict preserves prior non financial and history.

# Serialization

Versioned scope, ObligationId, typed quantity and recognition status, evidence cut and separate qualification status.

# Testing

**Proposed; NotRun.** Missing owner receipt retains unconfirmed classification.
