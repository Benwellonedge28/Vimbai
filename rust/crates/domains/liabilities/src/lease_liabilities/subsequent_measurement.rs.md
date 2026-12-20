<!-- Separate later basis candidate from accepted edition; planned design only, no implementation claimed. -->

# Ownership

This file owns separate later basis candidate from accepted edition for NewMeasureRef, prior cut and approval provenance.

# Does not own

This file does not own physical control, payment execution, Accounting recognition or Ledger posting.

# Invariants

Missing valuation cannot revise original recognized amount

# Integration

~~~text
Scoped NewMeasureRef, prior cut and approval provenance
   ↓
Separate later basis candidate from accepted edition
   ↓
Authorized subsequent measurement review
~~~

# Scalability

Index scoped subsequent measurement at fixed cutoff and return bounded cursor pages.

# Determinism

Freeze exact identities and qualified evidence revisions for reproducible readback.

# Resource safety

Check current authorization to dereference owner records and omit unrelated evidence.

# Errors

EvidenceMissing or RevisionConflict preserves prior subsequent measurement and history.

# Serialization

Versioned scope, NewMeasureRef, prior cut and approval provenance, evidence cut and separate qualification status.

# Testing

**Proposed; NotRun.** USD300 attributable reduction gives USD700 candidate only.
