<!-- Bind unbilled source service before duplication; planned design only, no implementation claimed. -->

# Ownership

This file owns bind unbilled source service before duplication for AcceptedServiceRef, exact obligation and supplier.

# Does not own

This file does not own physical control, payment execution, Accounting recognition or Ledger posting.

# Invariants

Adjusted invoice does not create separate underlying obligation

# Integration

~~~text
Scoped AcceptedServiceRef, exact obligation and supplier
   ↓
Bind unbilled source service before duplication
   ↓
Authorized accrued obligation review
~~~

# Scalability

Index scoped accrued obligation at fixed cutoff and return bounded cursor pages.

# Determinism

Freeze exact identities and qualified evidence revisions for reproducible readback.

# Resource safety

Check current authorization to dereference owner records and omit unrelated evidence.

# Errors

EvidenceMissing or RevisionConflict preserves prior accrued obligation and history.

# Serialization

Versioned scope, AcceptedServiceRef, exact obligation and supplier, evidence cut and separate qualification status.

# Testing

**Proposed; NotRun.** USD100 supported by accepted service remains one obligation.
