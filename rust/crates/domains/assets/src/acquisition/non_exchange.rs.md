<!-- Scope nonexchange acquisition observation; planned design only, no implementation claimed. -->

# Ownership

This file owns scope nonexchange acquisition observation for ObservationId and exact owning Book.

# Does not own

This file does not own physical control, payment execution, Accounting recognition or Ledger posting.

# Invariants

Recognition independent of observation

# Integration

~~~text
Scoped ObservationId and exact owning Book
   ↓
Scope nonexchange acquisition observation
   ↓
Authorized non exchange review
~~~

# Scalability

Index scoped non exchange at fixed cutoff and return bounded cursor pages.

# Determinism

Freeze exact identities and qualified evidence revisions for reproducible readback.

# Resource safety

Check current authorization to dereference owner records and omit unrelated evidence.

# Errors

EvidenceMissing or RevisionConflict preserves prior non exchange and history.

# Serialization

Versioned scope, ObservationId and exact owning Book, evidence cut and separate qualification status.

# Testing

**Proposed; NotRun.** Valid acquisition evidence not durable Ledger proof.
