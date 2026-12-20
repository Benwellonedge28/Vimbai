<!-- Bind appraisal to independent evidence; planned design only, no implementation claimed. -->

# Ownership

This file owns bind appraisal to independent evidence for AppraisalRef and valuation scope.

# Does not own

This file does not own physical control, payment execution, Accounting recognition or Ledger posting.

# Invariants

No receipt implied by a price estimate

# Integration

~~~text
Scoped AppraisalRef and valuation scope
   ↓
Bind appraisal to independent evidence
   ↓
Authorized fair value review
~~~

# Scalability

Index scoped fair value at fixed cutoff and return bounded cursor pages.

# Determinism

Freeze exact identities and qualified evidence revisions for reproducible readback.

# Resource safety

Check current authorization to dereference owner records and omit unrelated evidence.

# Errors

EvidenceMissing or RevisionConflict preserves prior fair value and history.

# Serialization

Versioned scope, AppraisalRef and valuation scope, evidence cut and separate qualification status.

# Testing

**Proposed; NotRun.** USD300 quoted and retired operationally still lacks proceeds.
