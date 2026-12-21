<!-- Map documented obligations to classification candidates; planned design only, no implementation claimed. -->

# Ownership

This file owns map documented obligations to classification candidates for ClassId, Book and scoped evidence.

# Does not own

This file does not own physical control, payment execution, Accounting recognition or Ledger posting.

# Invariants

Candidate classification pending Accounting confirmation

# Integration

~~~text
Scoped ClassId, Book and scoped evidence
   ↓
Map documented obligations to classification candidates
   ↓
Authorized liability classes review
~~~

# Scalability

Index scoped liability classes at fixed cutoff and return bounded cursor pages.

# Determinism

Freeze exact identities and qualified evidence revisions for reproducible readback.

# Resource safety

Check current authorization to dereference owner records and omit unrelated evidence.

# Errors

EvidenceMissing or RevisionConflict preserves prior liability classes and history.

# Serialization

Versioned scope, ClassId, Book and scoped evidence, evidence cut and separate qualification status.

# Testing

**Proposed; NotRun.** L1 and L2 stable at revision two.
