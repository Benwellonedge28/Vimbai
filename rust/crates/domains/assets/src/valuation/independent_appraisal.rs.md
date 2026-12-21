<!-- Scope appraisal evidence by record and purpose; planned design only, no implementation claimed. -->

# Ownership

This file owns scope appraisal evidence by record and purpose for AppraiserRef, appraisal date and AssetId.

# Does not own

This file does not own physical control, payment execution, Accounting recognition or Ledger posting.

# Invariants

Independence of appraisal does not make it a payment record

# Integration

~~~text
Scoped AppraiserRef, appraisal date and AssetId
   ↓
Scope appraisal evidence by record and purpose
   ↓
Authorized independent appraisal review
~~~

# Scalability

Index scoped independent appraisal at fixed cutoff and return bounded cursor pages.

# Determinism

Freeze exact identities and qualified evidence revisions for reproducible readback.

# Resource safety

Check current authorization to dereference owner records and omit unrelated evidence.

# Errors

EvidenceMissing or RevisionConflict preserves prior independent appraisal and history.

# Serialization

Versioned scope, AppraiserRef, appraisal date and AssetId, evidence cut and separate qualification status.

# Testing

**Proposed; NotRun.** Retired with appraisal quote still unsettled.
