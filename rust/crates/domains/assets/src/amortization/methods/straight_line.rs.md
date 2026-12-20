<!-- Calculate exact candidate with approved life; planned design only, no implementation claimed. -->

# Ownership

This file owns calculate exact candidate with approved life for BasisRef, residual and calendar edition.

# Does not own

This file does not own physical control, payment execution, Accounting recognition or Ledger posting.

# Invariants

No financial effect by calculation

# Integration

~~~text
Scoped BasisRef, residual and calendar edition
   ↓
Calculate exact candidate with approved life
   ↓
Authorized straight line review
~~~

# Scalability

Index scoped straight line at fixed cutoff and return bounded cursor pages.

# Determinism

Freeze exact identities and qualified evidence revisions for reproducible readback.

# Resource safety

Check current authorization to dereference owner records and omit unrelated evidence.

# Errors

EvidenceMissing or RevisionConflict preserves prior straight line and history.

# Serialization

Versioned scope, BasisRef, residual and calendar edition, evidence cut and separate qualification status.

# Testing

**Proposed; NotRun.** Terminal value bounded at residual without retiring asset.
