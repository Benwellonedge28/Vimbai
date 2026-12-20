<!-- Compute derived accrued candidate at explicit dates; planned design only, no implementation claimed. -->

# Ownership

This file owns compute derived accrued candidate at explicit dates for InterestTerms, day-count refs and effective cutoff.

# Does not own

This file does not own physical control, payment execution, Accounting recognition or Ledger posting.

# Invariants

Calculation is not bank movement, recognition or posting

# Integration

~~~text
Scoped InterestTerms, day-count refs and effective cutoff
   ↓
Compute derived accrued candidate at explicit dates
   ↓
Authorized accrued interest review
~~~

# Scalability

Index scoped accrued interest at fixed cutoff and return bounded cursor pages.

# Determinism

Freeze exact identities and qualified evidence revisions for reproducible readback.

# Resource safety

Check current authorization to dereference owner records and omit unrelated evidence.

# Errors

EvidenceMissing or RevisionConflict preserves prior accrued interest and history.

# Serialization

Versioned scope, InterestTerms, day-count refs and effective cutoff, evidence cut and separate qualification status.

# Testing

**Proposed; NotRun.** Irregular dates respected without monthly default.
