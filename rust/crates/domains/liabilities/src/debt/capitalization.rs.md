<!-- Track candidate capitalized items as distinct basis; planned design only, no implementation claimed. -->

# Ownership

This file owns track candidate capitalized items as distinct basis for ChargeEvidence, approval version and prior principal basis.

# Does not own

This file does not own physical control, payment execution, Accounting recognition or Ledger posting.

# Invariants

No silently absorbing fees into principal

# Integration

~~~text
Scoped ChargeEvidence, approval version and prior principal basis
   ↓
Track candidate capitalized items as distinct basis
   ↓
Authorized capitalization review
~~~

# Scalability

Index scoped capitalization at fixed cutoff and return bounded cursor pages.

# Determinism

Freeze exact identities and qualified evidence revisions for reproducible readback.

# Resource safety

Check current authorization to dereference owner records and omit unrelated evidence.

# Errors

EvidenceMissing or RevisionConflict preserves prior capitalization and history.

# Serialization

Versioned scope, ChargeEvidence, approval version and prior principal basis, evidence cut and separate qualification status.

# Testing

**Proposed; NotRun.** Only scoped USD200 principal allocation reduces principal.
