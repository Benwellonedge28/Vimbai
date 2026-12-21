<!-- Record administrative exchange source refs; planned design only, no implementation claimed. -->

# Ownership

This file owns record administrative exchange source refs for IncomingAssetRef and prior asset evidence.

# Does not own

This file does not own physical control, payment execution, Accounting recognition or Ledger posting.

# Invariants

No cash, title or posting inference from source attachment

# Integration

~~~text
Scoped IncomingAssetRef and prior asset evidence
   ↓
Record administrative exchange source refs
   ↓
Authorized exchange review
~~~

# Scalability

Index scoped exchange at fixed cutoff and return bounded cursor pages.

# Determinism

Freeze exact identities and qualified evidence revisions for reproducible readback.

# Resource safety

Check current authorization to dereference owner records and omit unrelated evidence.

# Errors

EvidenceMissing or RevisionConflict preserves prior exchange and history.

# Serialization

Versioned scope, IncomingAssetRef and prior asset evidence, evidence cut and separate qualification status.

# Testing

**Proposed; NotRun.** Accepted inbound unit appears with unconfirmed posting.
