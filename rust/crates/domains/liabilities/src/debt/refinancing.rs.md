<!-- Retain proposed and prior instrument editions; planned design only, no implementation claimed. -->

# Ownership

This file owns retain proposed and prior instrument editions for PriorDebtRef, proposed terms and approved effective cut.

# Does not own

This file does not own physical control, payment execution, Accounting recognition or Ledger posting.

# Invariants

No retirement of original debt merely from candidate terms

# Integration

~~~text
Scoped PriorDebtRef, proposed terms and approved effective cut
   ↓
Retain proposed and prior instrument editions
   ↓
Authorized refinancing review
~~~

# Scalability

Index scoped refinancing at fixed cutoff and return bounded cursor pages.

# Determinism

Freeze exact identities and qualified evidence revisions for reproducible readback.

# Resource safety

Check current authorization to dereference owner records and omit unrelated evidence.

# Errors

EvidenceMissing or RevisionConflict preserves prior refinancing and history.

# Serialization

Versioned scope, PriorDebtRef, proposed terms and approved effective cut, evidence cut and separate qualification status.

# Testing

**Proposed; NotRun.** Original dated schedule remains viewable.
