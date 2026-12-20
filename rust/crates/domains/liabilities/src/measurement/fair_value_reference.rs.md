<!-- Keep appraisal scope separate from recognition; planned design only, no implementation claimed. -->

# Ownership

This file owns keep appraisal scope separate from recognition for ValueRef, LeaseTermCut and source owner identity.

# Does not own

This file does not own physical control, payment execution, Accounting recognition or Ledger posting.

# Invariants

Candidate proof cannot update asset or Ledger status

# Integration

~~~text
Scoped ValueRef, LeaseTermCut and source owner identity
   ↓
Keep appraisal scope separate from recognition
   ↓
Authorized fair value reference review
~~~

# Scalability

Index scoped fair value reference at fixed cutoff and return bounded cursor pages.

# Determinism

Freeze exact identities and qualified evidence revisions for reproducible readback.

# Resource safety

Check current authorization to dereference owner records and omit unrelated evidence.

# Errors

EvidenceMissing or RevisionConflict preserves prior fair value reference and history.

# Serialization

Versioned scope, ValueRef, LeaseTermCut and source owner identity, evidence cut and separate qualification status.

# Testing

**Proposed; NotRun.** Missing qualified valuation leaves old basis readable.
