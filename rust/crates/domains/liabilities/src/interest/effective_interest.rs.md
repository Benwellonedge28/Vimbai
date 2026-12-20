<!-- Preserve approved numerical basis and denomination; planned design only, no implementation claimed. -->

# Ownership

This file owns preserve approved numerical basis and denomination for RecordedRateBasis, dated flows and currency.

# Does not own

This file does not own physical control, payment execution, Accounting recognition or Ledger posting.

# Invariants

Missing rate yields unqualified, not identity estimate

# Integration

~~~text
Scoped RecordedRateBasis, dated flows and currency
   ↓
Preserve approved numerical basis and denomination
   ↓
Authorized effective interest review
~~~

# Scalability

Index scoped effective interest at fixed cutoff and return bounded cursor pages.

# Determinism

Freeze exact identities and qualified evidence revisions for reproducible readback.

# Resource safety

Check current authorization to dereference owner records and omit unrelated evidence.

# Errors

EvidenceMissing or RevisionConflict preserves prior effective interest and history.

# Serialization

Versioned scope, RecordedRateBasis, dated flows and currency, evidence cut and separate qualification status.

# Testing

**Proposed; NotRun.** USD and ZWG remain separate without conversion proof.
