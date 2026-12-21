<!-- Keep asset linkage independent from liability measurement; planned design only, no implementation claimed. -->

# Ownership

This file owns keep asset linkage independent from liability measurement for AssetRef, LeaseRef and durable owner evidence.

# Does not own

This file does not own physical control, payment execution, Accounting recognition or Ledger posting.

# Invariants

Cross-link not proof of updates or postings

# Integration

~~~text
Scoped AssetRef, LeaseRef and durable owner evidence
   ↓
Keep asset linkage independent from liability measurement
   ↓
Authorized asset linkage review
~~~

# Scalability

Index scoped asset linkage at fixed cutoff and return bounded cursor pages.

# Determinism

Freeze exact identities and qualified evidence revisions for reproducible readback.

# Resource safety

Check current authorization to dereference owner records and omit unrelated evidence.

# Errors

EvidenceMissing or RevisionConflict preserves prior asset linkage and history.

# Serialization

Versioned scope, AssetRef, LeaseRef and durable owner evidence, evidence cut and separate qualification status.

# Testing

**Proposed; NotRun.** One measurement receipt cannot qualify an asset mutation.
