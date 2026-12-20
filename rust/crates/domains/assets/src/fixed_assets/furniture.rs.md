<!-- Record ordinary furniture class without title inference; planned design only, no implementation claimed. -->

# Ownership

This file owns record ordinary furniture class without title inference for FurnitureRef, AssetId and right-of-use proof.

# Does not own

This file does not own physical control, payment execution, Accounting recognition or Ledger posting.

# Invariants

Equal serial tags do not identify owner

# Integration

~~~text
Scoped FurnitureRef, AssetId and right-of-use proof
   ↓
Record ordinary furniture class without title inference
   ↓
Authorized furniture review
~~~

# Scalability

Index scoped furniture at fixed cutoff and return bounded cursor pages.

# Determinism

Freeze exact identities and qualified evidence revisions for reproducible readback.

# Resource safety

Check current authorization to dereference owner records and omit unrelated evidence.

# Errors

EvidenceMissing or RevisionConflict preserves prior furniture and history.

# Serialization

Versioned scope, FurnitureRef, AssetId and right-of-use proof, evidence cut and separate qualification status.

# Testing

**Proposed; NotRun.** Owned and leased furniture retain separate identifiers.
