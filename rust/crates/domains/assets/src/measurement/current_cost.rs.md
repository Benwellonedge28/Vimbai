<!-- Keep current measure separate from historical basis; planned design only, no implementation claimed. -->

# Ownership

This file owns keep current measure separate from historical basis for MeasurementCut and qualified source cost.

# Does not own

This file does not own physical control, payment execution, Accounting recognition or Ledger posting.

# Invariants

Do not overwrite historical cost

# Integration

~~~text
Scoped MeasurementCut and qualified source cost
   ↓
Keep current measure separate from historical basis
   ↓
Authorized current cost review
~~~

# Scalability

Index scoped current cost at fixed cutoff and return bounded cursor pages.

# Determinism

Freeze exact identities and qualified evidence revisions for reproducible readback.

# Resource safety

Check current authorization to dereference owner records and omit unrelated evidence.

# Errors

EvidenceMissing or RevisionConflict preserves prior current cost and history.

# Serialization

Versioned scope, MeasurementCut and qualified source cost, evidence cut and separate qualification status.

# Testing

**Proposed; NotRun.** New current measurement leaves USD100 original residual inspectable.
