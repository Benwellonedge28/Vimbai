<!-- Reference original reversal proof separately; planned design only, no implementation claimed. -->

# Ownership

This file owns reference original reversal proof separately for OriginalAccrualRef, authorized correction and Ledger receipt.

# Does not own

This file does not own physical control, payment execution, Accounting recognition or Ledger posting.

# Invariants

No inferred reversal from invoice import

# Integration

~~~text
Scoped OriginalAccrualRef, authorized correction and Ledger receipt
   ↓
Reference original reversal proof separately
   ↓
Authorized reversal review
~~~

# Scalability

Index scoped reversal at fixed cutoff and return bounded cursor pages.

# Determinism

Freeze exact identities and qualified evidence revisions for reproducible readback.

# Resource safety

Check current authorization to dereference owner records and omit unrelated evidence.

# Errors

EvidenceMissing or RevisionConflict preserves prior reversal and history.

# Serialization

Versioned scope, OriginalAccrualRef, authorized correction and Ledger receipt, evidence cut and separate qualification status.

# Testing

**Proposed; NotRun.** USD80 invoice links to same obligation without deleting original journal.
