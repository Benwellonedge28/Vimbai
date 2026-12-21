<!-- Retain previous schedule and estimates; planned design only, no implementation claimed. -->

# Ownership

This file owns retain previous schedule and estimates for EstimateChangeId and historical basis refs.

# Does not own

This file does not own physical control, payment execution, Accounting recognition or Ledger posting.

# Invariants

A new residual estimate never rewrites older cut

# Integration

~~~text
Scoped EstimateChangeId and historical basis refs
   ↓
Retain previous schedule and estimates
   ↓
Authorized estimate changes review
~~~

# Scalability

Index scoped estimate changes at fixed cutoff and return bounded cursor pages.

# Determinism

Freeze exact identities and qualified evidence revisions for reproducible readback.

# Resource safety

Check current authorization to dereference owner records and omit unrelated evidence.

# Errors

EvidenceMissing or RevisionConflict preserves prior estimate changes and history.

# Serialization

Versioned scope, EstimateChangeId and historical basis refs, evidence cut and separate qualification status.

# Testing

**Proposed; NotRun.** Original USD100 floor remains reproducible.
