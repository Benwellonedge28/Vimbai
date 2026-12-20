<!-- Represent replacement estimate as assumption; planned design only, no implementation claimed. -->

# Ownership

This file owns represent replacement estimate as assumption for EstimateId and replacement price provenance.

# Does not own

This file does not own physical control, payment execution, Accounting recognition or Ledger posting.

# Invariants

No procurement or settlement from estimate

# Integration

~~~text
Scoped EstimateId and replacement price provenance
   ↓
Represent replacement estimate as assumption
   ↓
Authorized replacement cost review
~~~

# Scalability

Index scoped replacement cost at fixed cutoff and return bounded cursor pages.

# Determinism

Freeze exact identities and qualified evidence revisions for reproducible readback.

# Resource safety

Check current authorization to dereference owner records and omit unrelated evidence.

# Errors

EvidenceMissing or RevisionConflict preserves prior replacement cost and history.

# Serialization

Versioned scope, EstimateId and replacement price provenance, evidence cut and separate qualification status.

# Testing

**Proposed; NotRun.** USD300 quote remains scenario evidence alone.
